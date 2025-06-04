use std::{iter::Peekable, str::CharIndices};

use crate::{
    ast::{AstNode, BinaryOp, UnaryOp},
    program::{Instruction, Program},
};

#[derive(Debug)]
struct ParserState<'a> {
    iter: Peekable<CharIndices<'a>>,
}

impl<'a> ParserState<'a> {
    fn new(slice: &'a str) -> Self {
        Self {
            iter: slice.char_indices().peekable(),
        }
    }

    fn advance(&mut self) {
        self.iter.next();
    }

    fn consume_pattern<F>(&mut self, matcher: F, skip_whitespaces: bool) -> Option<char>
    where
        F: Fn(char) -> bool,
    {
        if skip_whitespaces {
            self.consume_whitespaces();
        }

        if self.is_at_end() {
            return None;
        }

        if let Some((_, c)) = self.peek() {
            if matcher(c) {
                self.advance();
                return Some(c);
            }
        }

        None
    }

    fn consume_char(&mut self, c: char, skip_whitespaces: bool) -> Option<char> {
        self.consume_pattern(|ch| ch == c, skip_whitespaces)
    }

    fn consume_digit(&mut self, skip_whitespaces: bool) -> Option<char> {
        self.consume_pattern(|c| c.is_ascii_digit(), skip_whitespaces)
    }

    fn consume_letter_or_underscore(&mut self, skip_whitespaces: bool) -> Option<char> {
        self.consume_pattern(|c| c.is_alphabetic() || c == '_', skip_whitespaces)
    }

    fn consume_alphanumeric_or_underscore(&mut self, skip_whitespaces: bool) -> Option<char> {
        self.consume_pattern(|c| c.is_alphanumeric() || c == '_', skip_whitespaces)
    }

    fn consume_whitespaces(&mut self) {
        while !self.is_at_end() {
            if self.consume_pattern(char::is_whitespace, false).is_none() {
                break;
            }
        }
    }

    fn peek(&mut self) -> Option<(usize, char)> {
        self.iter.peek().copied()
    }

    fn is_at_end(&mut self) -> bool {
        self.iter.peek().is_none()
    }

    fn cursor_pos(&mut self) -> Option<usize> {
        self.peek().map(|(pos, _)| pos)
    }
}

fn parse_number(
    state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> Result<AstNode, String> {
    // <digit>+ ("." <digit>*)? ( "e" ["+"|"-"] <digit>+ )?

    let mut matched_string = String::new();

    state.consume_whitespaces();
    while let Some(c) = state.consume_digit(false) {
        matched_string.push(c);
    }

    if matched_string.is_empty() {
        return Err("Expected a digit".to_string());
    }

    if state.consume_char('.', false).is_some() {
        matched_string.push('.');
        while let Some(c) = state.consume_digit(false) {
            matched_string.push(c);
        }
    }

    if state
        .consume_pattern(|c| c == 'e' || c == 'E', false)
        .is_some()
    {
        matched_string.push('e');

        if let Some(c) = state.consume_pattern(|c| c == '+' || c == '-', false) {
            matched_string.push(c);
        }

        if let Some(c) = state.consume_digit(false) {
            matched_string.push(c);
        } else {
            return Err("Expected digits after exponent".to_string());
        }

        while let Some(c) = state.consume_digit(false) {
            matched_string.push(c);
        }
    }

    let parsed_value = matched_string.parse::<f64>();

    if parsed_value.is_err() {
        return Err(format!("Failed to parse number: {}", matched_string));
    }

    let parsed_value = parsed_value.unwrap();
    instructions.push(Instruction::PushScalar(parsed_value));

    Ok(AstNode::Number(parsed_value))
}

fn parse_identifier(
    state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> Result<String, String> {
    // <identifier> ::= <letter> { <letter> | <digit> }*

    let mut matched_string = String::new();

    if let Some(c) = state.consume_letter_or_underscore(true) {
        matched_string.push(c);
    } else {
        return Err("Expected a letter to start an identifier".to_string());
    }

    while let Some(c) = state.consume_alphanumeric_or_underscore(false) {
        matched_string.push(c);
    }

    instructions.push(Instruction::PushIdentifier(matched_string.clone()));
    Ok(matched_string)
}

fn parse_named_value_or_function_call(
    state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> Result<AstNode, String> {
    // <named_value_or_function_call> ::= <identifier>
    //    | <identifier> "(" ")"
    //    | <identifier> "(" <expression> { "," <expression> }* ")"

    let identifier = parse_identifier(state, instructions)?;

    if state.consume_char('(', true).is_none() {
        instructions.push(Instruction::ReadNamedValue);
        return Ok(AstNode::NamedValue(identifier));
    }

    if state.consume_char(')', true).is_some() {
        instructions.push(Instruction::EvalFunction(0));
        return Ok(AstNode::FunctionCall {
            name: identifier,
            args: Vec::new(),
        });
    }

    let mut args = vec![parse_expression(state, instructions)?];
    loop {
        if state.consume_char(',', true).is_none() {
            break; // No more arguments
        }

        args.push(parse_expression(state, instructions)?);
    }

    if state.consume_char(')', true).is_none() {
        return Err("Expected closing parenthesis ')'".to_string());
    }

    instructions.push(Instruction::EvalFunction(args.len()));
    Ok(AstNode::FunctionCall {
        name: identifier,
        args,
    })
}

fn parse_atom(
    state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> Result<AstNode, String> {
    // <atom> ::= <number>
    //    | "(" <expression> ")"
    //    | <named_value_or_function_call>

    if state.consume_char('(', true).is_some() {
        let expr = parse_expression(state, instructions)?;

        if state.consume_char(')', true).is_some() {
            return Ok(expr);
        } else {
            return Err("Expected closing parenthesis ')'".to_string());
        }
    }

    let Some((_, c)) = state.peek() else {
        return Err("Unexpected end of input".to_string());
    };

    if c.is_alphabetic() {
        parse_named_value_or_function_call(state, instructions)
    } else {
        parse_number(state, instructions)
    }
}

fn parse_power(
    state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> Result<AstNode, String> {
    // <power> ::= <atom> { "^" <power> }*

    let mut result = parse_atom(state, instructions)?;

    if state.consume_char('^', true).is_some() {
        result = AstNode::BinaryOp {
            op: BinaryOp::Pow,
            lhs: Box::new(result),
            rhs: Box::new(parse_power(state, instructions)?),
        };
        instructions.push(Instruction::Pow);
    }

    Ok(result)
}

fn parse_signed_power(
    state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> Result<AstNode, String> {
    // <signed_power> ::= { "+" | "-" }* power

    let c = state.consume_pattern(|c| c == '+' || c == '-', true);
    if c == Some('+') || c == Some('-') {
        let ast = parse_signed_power(state, instructions)?;

        if c == Some('-') {
            instructions.push(Instruction::InvertSign);
            return Ok(AstNode::UnaryOp {
                op: UnaryOp::Negate,
                expr: Box::new(ast),
            });
        } else {
            return Ok(ast);
        }
    }

    parse_power(state, instructions)
}

fn parse_product(
    state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> Result<AstNode, String> {
    // <product> ::= <match_signed_power> { ("*"|"/") <match_signed_power> }*

    let mut result = parse_signed_power(state, instructions)?;

    loop {
        let c = state.consume_pattern(|c| c == '*' || c == '/', true);
        if c.is_none() {
            break; // No more operators
        }

        result = AstNode::BinaryOp {
            op: match c {
                Some('*') => BinaryOp::Mul,
                Some('/') => BinaryOp::Div,
                _ => unreachable!(),
            },
            lhs: Box::new(result),
            rhs: Box::new(parse_signed_power(state, instructions)?),
        };

        instructions.push(match c {
            Some('*') => Instruction::Mul,
            Some('/') => Instruction::Div,
            _ => unreachable!(),
        });
    }

    Ok(result)
}

fn parse_sum(
    state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> Result<AstNode, String> {
    // <sum> ::= <product> { ("+"|"-") <product> }*

    let mut result = parse_product(state, instructions)?;

    loop {
        let op = state.consume_pattern(|c| c == '+' || c == '-', true);
        if op.is_none() {
            break; // No more operators
        }

        result = AstNode::BinaryOp {
            op: match op {
                Some('+') => BinaryOp::Add,
                Some('-') => BinaryOp::Sub,
                _ => unreachable!(),
            },
            lhs: Box::new(result),
            rhs: Box::new(parse_product(state, instructions)?),
        };

        instructions.push(match op {
            Some('+') => Instruction::Add,
            Some('-') => Instruction::Sub,
            _ => unreachable!(),
        });
    }

    Ok(result)
}

fn parse_expression(
    state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> Result<AstNode, String> {
    // <expression> ::= <sum>

    parse_sum(state, instructions)
}

pub fn parse(input: &str) -> Result<Program, String> {
    let mut instructions = Vec::new();

    let mut state = ParserState::new(&input);
    let ast = parse_expression(&mut state, &mut instructions);

    if ast.is_ok() && !state.is_at_end() {
        return Err(format!(
            "Error at position {}: Unexpected characters after expression",
            state.cursor_pos().unwrap_or(input.len())
        ));
    }

    match ast {
        Ok(ast) => Ok(Program::new(&instructions, ast)),
        Err(err) => Err(format!(
            "Error at position {}: {}",
            state.cursor_pos().unwrap_or(input.len()),
            err
        )),
    }
}

#[cfg(test)]
mod tests {
    use crate::program::Value;

    use super::*;

    #[test]
    fn test_parse_expression() {
        let input = "3+ 5 -  2";
        let mut program = parse(input).unwrap();
        program.ast_to_instructions();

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
        let mut program = parse(input).unwrap();
        program.ast_to_instructions();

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
        let result = parse(input);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_expression_with_products() {
        let input = "3 + 5 * 2";
        let mut program = parse(input).unwrap();
        program.ast_to_instructions();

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
        let mut program = parse(input).unwrap();
        program.ast_to_instructions();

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
        let mut program = parse(input).unwrap();
        program.ast_to_instructions();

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
        let mut program = parse(input).unwrap();
        program.ast_to_instructions();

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
        let mut program = parse(input).unwrap();
        program.ast_to_instructions();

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
        let mut program = parse(input).unwrap();
        program.ast_to_instructions();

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
        let mut program = parse(input).unwrap();
        program.ast_to_instructions();

        let result = program.evaluate().unwrap();

        if let Value::Scalar(value) = result {
            assert!((value - 7.0).abs() < f64::EPSILON);
        } else {
            panic!("Expected an integer result, got {:?}", result);
        }
    }

    #[test]
    fn test_negative_of_expression_with_pow() {
        let input = "-3^2";
        let mut program = parse(input).unwrap();
        program.ast_to_instructions();

        let result = program.evaluate().unwrap();

        if let Value::Scalar(value) = result {
            assert!((value + 9.0).abs() < f64::EPSILON);
        } else {
            panic!("Expected an integer result, got {:?}", result);
        }
    }

    #[test]
    fn test_negative_of_expression_with_pow_in_parenthesis() {
        let input = "(-3)^2";
        let mut program = parse(input).unwrap();
        program.ast_to_instructions();

        let result = program.evaluate().unwrap();

        if let Value::Scalar(value) = result {
            assert!((value - 9.0).abs() < f64::EPSILON);
        } else {
            panic!("Expected an integer result, got {:?}", result);
        }
    }

    #[test]
    fn test_underscores_in_identifiers() {
        let input = "a_b";
        let program = parse(input);
        assert!(
            program.is_ok(),
            "Failed to parse identifier with underscore"
        );
    }

    #[test]
    fn test_right_associativity_of_power() {
        let input = "5 ^ 3 ^ 2";
        let mut program = parse(input).unwrap();
        program.ast_to_instructions();

        let result = program.evaluate().unwrap();

        if let Value::Scalar(value) = result {
            assert!((value - 1953125.0).abs() < f64::EPSILON);
        } else {
            panic!("Expected an integer result, got {:?}", result);
        }
    }

    #[test]
    fn test_multiple_subtraction() {
        let input = "10 - 2 - 7 - -5";
        let mut program = parse(input).unwrap();
        program.ast_to_instructions();

        let result = program.evaluate().unwrap();

        if let Value::Scalar(value) = result {
            assert!((value - 6.0).abs() < f64::EPSILON);
        } else {
            panic!("Expected an integer result, got {:?}", result);
        }
    }

    #[test]
    fn test_invalid_expression_missing_closing_parenthesis() {
        let input = "3 + (5 - 2";
        let result: Result<Program, String> = parse(input);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Expected closing parenthesis"));
    }

    #[test]
    fn test_invalid_expression_unexpected_character() {
        let input = "3 + 5 * @ 2";
        let result = parse(input);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Expected a digit"));
    }

    #[test]
    fn test_invalid_expression_missing_operator() {
        let input = "3 + 5 2";
        let result = parse(input);
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .contains("Unexpected characters after expression")
        );
    }

    #[test]
    fn test_invalid_expression_missing_number_after_exponent() {
        let input = "2^";
        let result = parse(input);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Unexpected end of input"));
    }
}
