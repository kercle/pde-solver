use crate::program::{Instruction, Program};

#[derive(Debug, Clone)]
struct ParserState<'a> {
    pos: usize,
    data: &'a str,
}

impl<'a> ParserState<'a> {
    fn new(data: &'a str) -> ParserState<'a> {
        ParserState { pos: 0, data }
    }

    fn advance(&mut self, count: usize) {
        self.pos += count;
    }

    fn consume_pattern<F>(&mut self, matcher: F) -> bool
    where
        F: Fn(char) -> bool,
    {
        if self.is_at_end() {
            return false;
        }

        if let Some(c) = self.current_char() {
            if matcher(c) {
                self.advance(1);
                return true;
            }
        }

        false
    }

    fn consume_char(&mut self, c: char) -> bool {
        self.consume_pattern(|ch| ch == c)
    }

    fn consume_digit(&mut self) -> bool {
        self.consume_pattern(|c| c.is_ascii_digit())
    }

    fn consume_letter(&mut self) -> bool {
        self.consume_pattern(|c| c.is_alphabetic())
    }

    fn consume_alphanumeric(&mut self) -> bool {
        self.consume_pattern(|c| c.is_alphanumeric())
    }

    fn consume_whitespaces(&mut self) {
        while !self.is_at_end() {
            if !self.consume_pattern(char::is_whitespace) {
                break;
            }
        }
    }

    fn current_char(&self) -> Option<char> {
        self.data.chars().nth(self.pos)
    }

    fn slice_from_pos_to(&self, end: usize) -> &'a str {
        &self.data[self.pos..end]
    }

    fn is_at_end(&self) -> bool {
        self.pos >= self.data.len()
    }

    fn update_from(&mut self, other: &ParserState<'a>) {
        self.pos = other.pos;
    }
}

fn match_number(parser_state: &mut ParserState<'_>, instructions: &mut Vec<Instruction>) -> bool {
    // <digit>+ ("." <digit>*)? ( "e" ["+"|"-"] <digit>+ )?

    let mut new_parser_state = parser_state.clone();

    while new_parser_state.consume_digit() {}

    if new_parser_state.pos == parser_state.pos {
        // No digits found
        return false;
    }

    if new_parser_state.consume_char('.') {
        while new_parser_state.consume_digit() {}
    }

    if new_parser_state.consume_pattern(|c| c == 'e' || c == 'E') {
        new_parser_state.consume_pattern(|c| c == '+' || c == '-');

        if !new_parser_state.consume_digit() {
            return false;
        }

        while new_parser_state.consume_digit() {}
    }

    let number_str = parser_state.slice_from_pos_to(new_parser_state.pos);
    let parsed_value = number_str.parse::<f64>();

    if parsed_value.is_err() {
        return false; // Parsing failed
    }

    instructions.push(Instruction::PushScalar(parsed_value.unwrap()));

    parser_state.update_from(&new_parser_state);
    true
}

fn match_identifier(
    parser_state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> bool {
    // <identifier> ::= <letter> { <letter> | <digit> }*

    let mut new_parser_state = parser_state.clone();

    if !new_parser_state.consume_letter() {
        return false; // Must start with a letter
    }

    while new_parser_state.consume_alphanumeric() {}

    let identifier_str = parser_state.slice_from_pos_to(new_parser_state.pos);
    instructions.push(Instruction::PushIdentifier(identifier_str.to_string()));
    parser_state.update_from(&new_parser_state);

    true
}

fn match_atom(parser_state: &mut ParserState<'_>, instructions: &mut Vec<Instruction>) -> bool {
    // <atom> ::= <number>
    //    | "(" <expression> ")"
    //    | <identifier>
    //    | <identifier> "(" ")"
    //    | <identifier> "(" <expression> { "," <expression> }* ")"

    if match_number(parser_state, instructions) {
        return true; // Successfully matched a number
    }

    if parser_state.consume_char('(') && match_expression(parser_state, instructions) {
        return parser_state.consume_char(')');
    }

    let mut new_parser_state = parser_state.clone();

    if !match_identifier(&mut new_parser_state, instructions) {
        return false;
    }

    if !new_parser_state.consume_char('(') {
        instructions.push(Instruction::ReadVariable);
        parser_state.update_from(&new_parser_state);
        return true;
    }

    if !match_expression(&mut new_parser_state, instructions) {
        if !new_parser_state.consume_char(')') {
            return false;
        }

        instructions.push(Instruction::EvalFunction(0));
        parser_state.update_from(&new_parser_state);
        return true;
    }

    let mut arg_count = 1;
    while new_parser_state.consume_char(',') {
        arg_count += 1;

        if !match_expression(&mut new_parser_state, instructions) {
            return false; // Failed to match function argument
        }
    }

    if !new_parser_state.consume_char(')') {
        return false; // Function call must end with ')'
    }

    instructions.push(Instruction::EvalFunction(arg_count));
    parser_state.update_from(&new_parser_state);
    true
}

fn match_binary_operators(
    parser_state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
    operators: &[(char, Instruction)],
    l_matcher: fn(&mut ParserState<'_>, &mut Vec<Instruction>) -> bool,
    r_matcher: fn(&mut ParserState<'_>, &mut Vec<Instruction>) -> bool,
) -> bool {
    // <sum> ::= <atom> { ("+"|"-") <atom> }*

    let mut new_parser_state = parser_state.clone();

    new_parser_state.consume_whitespaces();
    if !l_matcher(&mut new_parser_state, instructions) {
        return false; // Failed to match the first value left of operator
    }

    while !new_parser_state.is_at_end() {
        new_parser_state.consume_whitespaces();

        let operator = new_parser_state.current_char();
        if operator.is_none() {
            break; // No more operators
        }

        let mut instruction = None;

        for (op_char, op_instr) in operators {
            if operator.unwrap() == *op_char {
                instruction = Some(op_instr);
            }
        }

        if instruction.is_none() {
            break; // Not a valid operator
        }

        new_parser_state.advance(1); // Consume the operator
        new_parser_state.consume_whitespaces();

        if !r_matcher(&mut new_parser_state, instructions) {
            return false; // Failed to match the next atom
        }

        instructions.push(instruction.unwrap().to_owned()); // Add the instruction for the operator
    }

    parser_state.update_from(&new_parser_state);
    true
}

fn match_power(parser_state: &mut ParserState<'_>, instructions: &mut Vec<Instruction>) -> bool {
    // <power> ::= <atom> { "^" <atom> }*

    let operators = vec![('^', Instruction::Pow)];

    match_binary_operators(
        parser_state,
        instructions,
        &operators,
        match_atom,
        match_power,
    )
}

fn match_product(parser_state: &mut ParserState<'_>, instructions: &mut Vec<Instruction>) -> bool {
    // <product> ::= <atom> { ("*"|"/") <atom> }*

    let operators = vec![('*', Instruction::Mul), ('/', Instruction::Div)];

    match_binary_operators(
        parser_state,
        instructions,
        &operators,
        match_power,
        match_power,
    )
}

fn match_sum(parser_state: &mut ParserState<'_>, instructions: &mut Vec<Instruction>) -> bool {
    // <sum> ::= <atom> { ("+"|"-") <atom> }*

    let operators = vec![('+', Instruction::Add), ('-', Instruction::Sub)];

    match_binary_operators(
        parser_state,
        instructions,
        &operators,
        match_product,
        match_product,
    )
}

fn match_expression(
    parser_state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> bool {
    parser_state.consume_whitespaces();
    if match_sum(parser_state, instructions) {
        parser_state.consume_whitespaces();
        true
    } else {
        false
    }
}

pub fn parse_expression(input: &str) -> Result<Program, String> {
    let mut instructions = Vec::new();
    let mut parser_state = ParserState::new(input);

    if match_expression(&mut parser_state, &mut instructions) {
        Ok(Program::new(&instructions))
    } else {
        Err(format!("Failed to parse expression: {}", input))
    }
}

#[cfg(test)]
mod tests {
    use crate::program::Value;

    use super::*;

    #[test]
    fn test_parse_expression() {
        let input = "3+ 5 -  2";
        let program = parse_expression(input).unwrap();

        let result = program.evaluate().unwrap();

        if let Value::Scalar(value) = result {
            assert!((value - 6.0).abs() < f64::EPSILON);
        } else {
            panic!("Expected an integer result, got {:?}", result);
        }
    }

    #[test]
    fn test_parse_expression_with_float() {
        let input = "3.14 + 2.71";
        let program = parse_expression(input).unwrap();

        let result = program.evaluate().unwrap();

        if let Value::Scalar(value) = result {
            assert!((value - 5.85).abs() < f64::EPSILON);
        } else {
            panic!("Expected a float result, got {:?}", result);
        }
    }

    #[test]
    fn test_parse_expression_with_invalid_input() {
        let input = "3 + * 5";
        let result = parse_expression(input);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_expression_with_products() {
        let input = "3 + 5 * 2";
        let program = parse_expression(input).unwrap();

        let result = program.evaluate().unwrap();

        if let Value::Scalar(value) = result {
            assert!((value - 13.0).abs() < f64::EPSILON);
        } else {
            panic!("Expected an integer result, got {:?}", result);
        }
    }

    #[test]
    fn test_parse_expression_with_powers() {
        let input = "7 * 2^3 + 4";
        let program = parse_expression(input).unwrap();

        let result = program.evaluate().unwrap();

        if let Value::Scalar(value) = result {
            assert!((value - 60.0).abs() < f64::EPSILON);
        } else {
            panic!("Expected an integer result, got {:?}", result);
        }
    }

    #[test]
    fn test_parse_expression_with_parentheses() {
        let input = "(3 + 5) * 2";
        let program = parse_expression(input).unwrap();

        let result = program.evaluate().unwrap();

        if let Value::Scalar(value) = result {
            assert!((value - 16.0).abs() < f64::EPSILON);
        } else {
            panic!("Expected an integer result, got {:?}", result);
        }
    }

    #[test]
    fn test_parse_expression_with_nested_parentheses() {
        let input = "3 + (2 * (5 - 1))^2";
        let program = parse_expression(input).unwrap();

        let result = program.evaluate().unwrap();

        if let Value::Scalar(value) = result {
            assert!((value - 67.0).abs() < f64::EPSILON);
        } else {
            panic!("Expected an integer result, got {:?}", result);
        }
    }

    #[test]
    fn test_parse_expression_with_function_call() {
        let input = "5*pi^2/4*cos(pi*x/2)*sin(pi*y/2)";
        let program = parse_expression(input).unwrap();

        dbg!(&program);
    }
}
