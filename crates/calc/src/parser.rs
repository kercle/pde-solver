use std::{iter::Peekable, str::CharIndices};

use crate::program::{Instruction, Program};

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

    fn consume_pattern<F>(&mut self, matcher: F) -> Option<char>
    where
        F: Fn(char) -> bool,
    {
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
    parser_state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> Result<(), String> {
    // <digit>+ ("." <digit>*)? ( "e" ["+"|"-"] <digit>+ )?

    parser_state.consume_whitespaces();

    let mut matched_string = String::new();
    while let Some(c) = parser_state.consume_digit() {
        matched_string.push(c);
    }

    if matched_string.is_empty() {
        return Err("Expected a number, but found none".to_string());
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
            return Err("Expected digits after exponent".to_string());
        }

        while let Some(c) = parser_state.consume_digit() {
            matched_string.push(c);
        }
    }

    let parsed_value = matched_string.parse::<f64>();

    if parsed_value.is_err() {
        return Err(format!("Failed to parse number: {}", matched_string));
    }

    instructions.push(Instruction::PushScalar(parsed_value.unwrap()));
    Ok(())
}

fn parse_identifier(
    parser_state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> Result<(), String> {
    // <identifier> ::= <letter> { <letter> | <digit> }*

    parser_state.consume_whitespaces();

    let mut matched_string = String::new();

    if let Some(c) = parser_state.consume_letter() {
        matched_string.push(c);
    } else {
        return Err("Expected a letter to start an identifier".to_string());
    }

    while let Some(c) = parser_state.consume_alphanumeric() {
        matched_string.push(c);
    }

    instructions.push(Instruction::PushIdentifier(matched_string));
    Ok(())
}

fn parse_atom(
    parser_state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> Result<(), String> {
    // <atom> ::= <number>
    //    | "(" <expression> ")"
    //    | <identifier>
    //    | <identifier> "(" ")"
    //    | <identifier> "(" <expression> { "," <expression> }* ")"

    if parser_state.consume_char('(').is_some() {
        parse_expression(parser_state, instructions)?;

        if parser_state.consume_char(')').is_some() {
            return Ok(());
        } else {
            return Err("Expected closing parenthesis ')'".to_string());
        }
    }

    let Some((_, c)) = parser_state.peek() else {
        return Err("Unexpected end of input".to_string());
    };

    if c.is_alphabetic() {
        if parse_identifier(parser_state, instructions).is_err() {
            return Err("Expected an number, a nested expression, or an identifier".to_string());
        }

        if parser_state.consume_char('(').is_none() {
            instructions.push(Instruction::ReadNamedValue);
            return Ok(());
        }

        parser_state.consume_whitespaces();
        if parser_state.consume_char(')').is_some() {
            instructions.push(Instruction::EvalFunction(0));
            return Ok(()); // Function call with no arguments
        }

        parse_expression(parser_state, instructions)?;

        let mut arg_count = 1;
        loop {
            parser_state.consume_whitespaces();
            if parser_state.consume_char(',').is_none() {
                break; // No more arguments
            }

            arg_count += 1;

            parse_expression(parser_state, instructions)?;
        }

        parser_state.consume_whitespaces();
        if parser_state.consume_char(')').is_none() {
            return Err("Expected closing parenthesis ')'".to_string());
        }

        instructions.push(Instruction::EvalFunction(arg_count));
        Ok(())
    } else {
        parse_number(parser_state, instructions)
    }
}

fn parse_power(
    parser_state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> Result<(), String> {
    // <power> ::= <atom> { "^" <atom> }*

    parse_atom(parser_state, instructions)?;

    parser_state.consume_whitespaces();

    if parser_state.consume_char('^').is_some() {
        parse_power(parser_state, instructions)?;
        instructions.push(Instruction::Pow);
    }

    Ok(())
}

fn parse_signed_power(
    parser_state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> Result<(), String> {
    // <signed_power> ::= { "+" | "-" }* power

    parser_state.consume_whitespaces();

    let c = parser_state.consume_pattern(|c| c == '+' || c == '-');
    if c == Some('+') || c == Some('-') {
        parse_signed_power(parser_state, instructions)?;

        if c == Some('-') {
            instructions.push(Instruction::InvertSign);
        }

        return Ok(());
    }

    parse_power(parser_state, instructions)
}

fn parse_product(
    parser_state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> Result<(), String> {
    // <product> ::= <match_signed_power> { ("*"|"/") <match_signed_power> }*

    parse_signed_power(parser_state, instructions)?;

    loop {
        parser_state.consume_whitespaces();

        let c = parser_state.consume_pattern(|c| c == '*' || c == '/');
        if c.is_none() {
            break; // No more operators
        }

        parse_signed_power(parser_state, instructions)?;

        instructions.push(match c {
            Some('*') => Instruction::Mul,
            Some('/') => Instruction::Div,
            _ => unreachable!(),
        });
    }

    Ok(())
}

fn parse_sum(
    parser_state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> Result<(), String> {
    // <sum> ::= <product> { ("+"|"-") <product> }*

    parse_product(parser_state, instructions)?;

    loop {
        parser_state.consume_whitespaces();

        let op = parser_state.consume_pattern(|c| c == '+' || c == '-');
        if op.is_none() {
            break; // No more operators
        }

        parser_state.consume_whitespaces();

        parse_product(parser_state, instructions)?;

        instructions.push(match op {
            Some('+') => Instruction::Add,
            Some('-') => Instruction::Sub,
            _ => unreachable!(),
        });
    }

    Ok(())
}

fn parse_expression(
    parser_state: &mut ParserState<'_>,
    instructions: &mut Vec<Instruction>,
) -> Result<(), String> {
    // <expression> ::= <sum>

    parse_sum(parser_state, instructions)
}

pub fn parse(input: &str) -> Result<Program, String> {
    let mut instructions = Vec::new();
    let mut parser_state = ParserState::new(&input);

    if let Err(err) = parse_expression(&mut parser_state, &mut instructions) {
        return Err(format!(
            "Error at position {}: {}",
            parser_state.cursor_pos().unwrap_or(input.len()),
            err
        ));
    } else {
        if parser_state.is_at_end() {
            Ok(Program::new(&instructions))
        } else {
            return Err(format!(
                "Error at position {}: Unexpected characters after expression",
                parser_state.cursor_pos().unwrap_or(input.len())
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::program::Value;

    use super::*;

    #[test]
    fn test_parse_expression() {
        let input = "3+ 5 -  2";
        let program = parse(input).unwrap();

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
        let program = parse(input).unwrap();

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
        let program = parse(input).unwrap();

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
        let program = parse(input).unwrap();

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
        let program = parse(input).unwrap();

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
        let program = parse(input).unwrap();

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
        let program = parse(input).unwrap();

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
        let program = parse(input).unwrap();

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
        let program = parse(input).unwrap();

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
        let program = parse(input).unwrap();

        let result = program.evaluate().unwrap();

        if let Value::Scalar(value) = result {
            assert!((value + 9.0).abs() < f64::EPSILON);
        } else {
            panic!("Expected an integer result, got {:?}", result);
        }
    }

    #[test]
    fn test_right_associativity_of_power() {
        let input = "2 ^ 3 ^ 2";
        let program = parse(input).unwrap();

        let result = program.evaluate().unwrap();

        if let Value::Scalar(value) = result {
            assert!((value - 512.0).abs() < f64::EPSILON);
        } else {
            panic!("Expected an integer result, got {:?}", result);
        }
    }

    #[test]
    fn test_multiple_subtraction() {
        let input = "10 - 2 - 7 - -5";
        let program = parse(input).unwrap();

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
        assert!(
            result
                .unwrap_err()
                .contains("Expected a number, but found none")
        );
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
