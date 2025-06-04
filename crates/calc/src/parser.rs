use crate::program::{Instruction, Program};

#[derive(Debug, Clone)]
struct ParserState<'a> {
    pos: usize,
    data: &'a [char],
}

impl<'a> ParserState<'a> {
    fn new(data: &'a [char]) -> ParserState<'a> {
        ParserState { pos: 0, data }
    }

    fn advance(&mut self, count: usize) {
        self.pos += count;
    }

    fn consume_pattern<F>(&mut self, matcher: F) -> Option<char>
    where
        F: Fn(char) -> bool,
    {
        if self.is_at_end() {
            return None;
        }

        if let Some(c) = self.current_char() {
            if matcher(c) {
                self.advance(1);
                return Some(c);
            }
        }

        None
    }

    fn consume_char(&mut self, c: char) -> Option<char> {
        self.consume_pattern(|ch| ch == c)
    }

    fn consume_digit(&mut self) -> Option<char> {
        self.consume_pattern(|c| c.is_ascii_digit())
    }

    fn consume_letter(&mut self) -> Option<char> {
        self.consume_pattern(|c| c.is_alphabetic())
    }

    fn consume_alphanumeric(&mut self) -> Option<char> {
        self.consume_pattern(|c| c.is_alphanumeric())
    }

    fn consume_whitespaces(&mut self) {
        while !self.is_at_end() {
            if self.consume_pattern(char::is_whitespace).is_none() {
                break;
            }
        }
    }

    fn current_char(&self) -> Option<char> {
        if self.is_at_end() {
            return None;
        }

        Some(self.data[self.pos])
    }

    fn is_at_end(&self) -> bool {
        self.pos >= self.data.len()
    }
}

fn match_number(parser_state: &mut ParserState<'_>, instructions: &mut Vec<Instruction>) -> bool {
    // <digit>+ ("." <digit>*)? ( "e" ["+"|"-"] <digit>+ )?

    let mut matched_string = String::new();
    while let Some(c) = parser_state.consume_digit() {
        matched_string.push(c);
    }

    if matched_string.is_empty() {
        return false;
    }

    if parser_state.consume_char('.').is_some() {
        matched_string.push('.');
        while let Some(c) = parser_state.consume_digit() {
            matched_string.push(c);
        }
    }

    if parser_state
        .consume_pattern(|c| c == 'e' || c == 'E')
        .is_some()
    {
        matched_string.push('e');

        if let Some(c) = parser_state.consume_pattern(|c| c == '+' || c == '-') {
            matched_string.push(c);
        }

        if let Some(c) = parser_state.consume_digit() {
            matched_string.push(c);
        } else {
            return false; // Must have at least one digit after 'e' or 'E'
        }

        while let Some(c) = parser_state.consume_digit() {
            matched_string.push(c);
        }
    }

    let parsed_value = matched_string.parse::<f64>();

    if parsed_value.is_err() {
        return false; // Parsing failed
    }

    instructions.push(Instruction::PushScalar(parsed_value.unwrap()));
    true
}

fn match_identifier(
    parser_state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> bool {
    // <identifier> ::= <letter> { <letter> | <digit> }*

    let mut matched_string = String::new();

    if let Some(c) = parser_state.consume_letter() {
        matched_string.push(c);
    } else {
        return false; // Must start with a letter
    }

    while let Some(c) = parser_state.consume_alphanumeric() {
        matched_string.push(c);
    }

    instructions.push(Instruction::PushIdentifier(matched_string));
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

    if parser_state.consume_char('(').is_some() && match_expression(parser_state, instructions) {
        return parser_state.consume_char(')').is_some();
    }

    if !match_identifier(parser_state, instructions) {
        return false;
    }

    if parser_state.consume_char('(').is_none() {
        instructions.push(Instruction::ReadNamedValue);
        return true;
    }

    if parser_state.consume_char(')').is_some() {
        instructions.push(Instruction::EvalFunction(0));
        return true; // Function call with no arguments
    }

    if !match_expression(parser_state, instructions) {
        return false;
    }

    let mut arg_count = 1;
    while parser_state.consume_char(',').is_some() {
        arg_count += 1;

        if !match_expression(parser_state, instructions) {
            return false; // Failed to match function argument
        }
    }

    if parser_state.consume_char(')').is_none() {
        return false; // Function call must end with ')'
    }

    instructions.push(Instruction::EvalFunction(arg_count));
    true
}

fn match_infix_operators(
    parser_state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
    operators: &[(char, Instruction)],
    l_matcher: fn(&mut ParserState<'_>, &mut Vec<Instruction>) -> bool,
    r_matcher: fn(&mut ParserState<'_>, &mut Vec<Instruction>) -> bool,
) -> bool {
    // <sum> ::= <l_matcher> { "op" <r_matcher> }*

    if !l_matcher(parser_state, instructions) {
        return false; // Failed to match the first value left of operator
    }

    while !parser_state.is_at_end() {
        parser_state.consume_whitespaces();

        let operator = parser_state.current_char();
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

        parser_state.advance(1); // Consume the operator
        parser_state.consume_whitespaces();

        if !r_matcher(parser_state, instructions) {
            return false; // Failed to match the next atom
        }

        instructions.push(instruction.unwrap().to_owned()); // Add the instruction for the operator
    }

    true
}

fn match_power(parser_state: &mut ParserState<'_>, instructions: &mut Vec<Instruction>) -> bool {
    // <power> ::= <atom> { "^" <atom> }*

    let operators = vec![('^', Instruction::Pow)];

    match_infix_operators(
        parser_state,
        instructions,
        &operators,
        match_atom,
        match_power,
    )
}

fn match_signed_power(
    parser_state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> bool {
    // <signed_power> ::= { "+" | "-" }* power

    let c = parser_state.current_char();
    if c == Some('+') || c == Some('-') {
        parser_state.advance(1); // Consume the sign
        parser_state.consume_whitespaces();

        if !match_signed_power(parser_state, instructions) {
            return false;
        }

        instructions.push(Instruction::InvertSign);
        return true; // Successfully matched a negative atom
    }

    if match_power(parser_state, instructions) {
        true
    } else {
        false
    }
}

fn match_product(parser_state: &mut ParserState<'_>, instructions: &mut Vec<Instruction>) -> bool {
    // <product> ::= <atom> { ("*"|"/") <atom> }*

    let operators = vec![('*', Instruction::Mul), ('/', Instruction::Div)];

    match_infix_operators(
        parser_state,
        instructions,
        &operators,
        match_signed_power,
        match_signed_power,
    )
}

fn match_sum(parser_state: &mut ParserState<'_>, instructions: &mut Vec<Instruction>) -> bool {
    // <sum> ::= <atom> { ("+"|"-") <atom> }*

    let operators = vec![('+', Instruction::Add), ('-', Instruction::Sub)];

    match_infix_operators(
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
    // <expression> ::= <sum>

    parser_state.consume_whitespaces();

    if match_sum(parser_state, instructions) {
        parser_state.consume_whitespaces();
        true
    } else {
        false
    }
}

pub fn parse_expression(input: &str) -> Result<Program, String> {
    let input_chars = input.chars().collect::<Vec<_>>();

    let mut instructions = Vec::new();
    let mut parser_state = ParserState::new(&input_chars);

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

        let result = program
            .with_named_values(&[("x", 1.0), ("y", 1.0)])
            .evaluate()
            .unwrap();

        if let Value::Scalar(value) = result {
            assert!(
                (value
                    - 5.0 * std::f64::consts::PI.powi(2) / 4.0
                        * (std::f64::consts::PI / 2.0).cos()
                        * (std::f64::consts::PI / 2.0).sin())
                .abs()
                    < f64::EPSILON
            );
        } else {
            panic!("Expected a float result, got {:?}", result);
        }
    }

    #[test]
    fn test_negative_of_expression() {
        let input = "- - -(3 + 5)";
        let program = parse_expression(input).unwrap();

        let result = program.evaluate().unwrap();

        if let Value::Scalar(value) = result {
            assert!((value + 8.0).abs() < f64::EPSILON);
        } else {
            panic!("Expected an integer result, got {:?}", result);
        }
    }

    #[test]
    fn test_negative_of_expression_in_sum() {
        let input = "2 + --5";
        let program = parse_expression(input).unwrap();

        let result = program.evaluate().unwrap();

        if let Value::Scalar(value) = result {
            assert!((value - 7.0).abs() < f64::EPSILON);
        } else {
            panic!("Expected an integer result, got {:?}", result);
        }
    }

    #[test]
    fn test_negative_of_expression_with_pow() {
        let input = "-3^2)";
        let program = parse_expression(input).unwrap();

        let result = program.evaluate().unwrap();

        if let Value::Scalar(value) = result {
            assert!((value + 9.0).abs() < f64::EPSILON);
        } else {
            panic!("Expected an integer result, got {:?}", result);
        }
    }
}
