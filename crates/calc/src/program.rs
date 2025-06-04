use std::collections::HashMap;

use crate::ast::{AstNode, BinaryOp, UnaryOp};

pub type ScalarType = f64;

#[derive(Debug, Clone, PartialEq)]
pub enum Instruction {
    PushScalar(ScalarType),
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    InvertSign,
    PushNamedValue(String),
    CallFunction { name: String, arg_count: usize },
}

#[derive(Debug, Clone)]
pub struct Program {
    variables: std::collections::HashMap<String, ScalarType>,
    constants: std::collections::HashMap<String, ScalarType>,
    instructions: Vec<Instruction>,
    ast: AstNode,
}

impl Program {
    pub fn new(instruction: &[Instruction], ast: AstNode) -> Self {
        let constants = HashMap::from([
            ("pi".to_string(), std::f64::consts::PI),
            ("e".to_string(), std::f64::consts::E),
        ]);

        Program {
            variables: HashMap::new(),
            constants,
            instructions: instruction.to_vec(),
            ast,
        }
    }

    pub fn set_variable(&mut self, name: &str, value: ScalarType) {
        self.variables.insert(name.to_string(), value);
    }

    pub fn get_named_value(&self, name: &str) -> Option<&ScalarType> {
        self.variables
            .get(name)
            .or_else(|| self.constants.get(name))
    }

    pub fn get_constant(&self, name: &str) -> Option<&ScalarType> {
        self.constants.get(name)
    }

    pub fn with_variables(mut self, named_values: &[(&str, ScalarType)]) -> Self {
        for &(name, value) in named_values {
            self.set_variable(name, value);
        }
        self
    }

    fn binary_numeric_op(a: ScalarType, b: ScalarType, op: &Instruction) -> ScalarType {
        match op {
            Instruction::Add => a + b,
            Instruction::Sub => a - b,
            Instruction::Mul => a * b,
            Instruction::Div => a / b,
            Instruction::Pow => a.powf(b),
            _ => unimplemented!("Unsupported operation"),
        }
    }

    fn eval_function(
        &self,
        function_name: &str,
        args: &[ScalarType],
    ) -> Result<ScalarType, String> {
        match function_name {
            "sin" => {
                if let [x] = args {
                    Ok(x.sin())
                } else {
                    Err("sin function expects one argument".to_string())
                }
            }
            "cos" => {
                if let [x] = args {
                    Ok(x.cos())
                } else {
                    Err("cos function expects one argument".to_string())
                }
            }
            "tan" => {
                if let [x] = args {
                    Ok(x.tan())
                } else {
                    Err("tan function expects one argument".to_string())
                }
            }
            _ => Err(format!("Function '{}' not implemented", function_name)),
        }
    }

    fn run_instruction(
        &self,
        instruction: Instruction,
        stack: &mut Vec<ScalarType>,
    ) -> Result<(), String> {
        match instruction {
            Instruction::PushScalar(value) => {
                stack.push(value);
                Ok(())
            }
            Instruction::Add
            | Instruction::Sub
            | Instruction::Mul
            | Instruction::Div
            | Instruction::Pow => {
                let y = stack.pop().ok_or("Stack underflow")?;
                let x = stack.pop().ok_or("Stack underflow")?;

                stack.push(Self::binary_numeric_op(x, y, &instruction));
                Ok(())
            }
            Instruction::InvertSign => {
                let x: f64 = stack.pop().ok_or("Stack underflow")?;
                stack.push(-x);
                Ok(())
            }
            Instruction::PushNamedValue(name) => {
                if let Some(value) = self.get_named_value(&name) {
                    stack.push(*value);
                    Ok(())
                } else {
                    Err(format!("Named value '{}' not found", name))
                }
            }
            Instruction::CallFunction { name, arg_count } => {
                let args = stack.split_off(stack.len() - arg_count);

                let result = self.eval_function(&name, &args)?;
                stack.push(result);
                Ok(())
            }
        }
    }

    pub fn ast(&self) -> &AstNode {
        &self.ast
    }

    pub fn optimize(&mut self) {}

    pub fn evaluate(&self) -> Result<ScalarType, String> {
        let mut stack: Vec<ScalarType> = Vec::new();

        for instruction in self.instructions.iter() {
            self.run_instruction(instruction.to_owned(), &mut stack)?;
        }

        if let Some(value) = stack.pop() {
            Ok(value)
        } else {
            Err("Evaluation did not yield a float result".to_string())
        }
    }

    fn ast_to_instructions_recursive(&self, ast: &AstNode, instructions: &mut Vec<Instruction>) {
        match ast {
            AstNode::Number(value) => {
                instructions.push(Instruction::PushScalar(*value));
            }
            AstNode::NamedValue(name) => {
                instructions.push(Instruction::PushNamedValue(name.clone()));
            }
            AstNode::UnaryOp { op, expr } => {
                self.ast_to_instructions_recursive(expr, instructions);
                match op {
                    UnaryOp::Negate => instructions.push(Instruction::InvertSign),
                }
            }
            AstNode::BinaryOp { op, lhs, rhs } => {
                self.ast_to_instructions_recursive(lhs, instructions);
                self.ast_to_instructions_recursive(rhs, instructions);

                match op {
                    BinaryOp::Add => instructions.push(Instruction::Add),
                    BinaryOp::Sub => instructions.push(Instruction::Sub),
                    BinaryOp::Mul => instructions.push(Instruction::Mul),
                    BinaryOp::Div => instructions.push(Instruction::Div),
                    BinaryOp::Pow => instructions.push(Instruction::Pow),
                }
            }
            AstNode::FunctionCall { name, args } => {
                for arg in args {
                    self.ast_to_instructions_recursive(arg, instructions);
                }

                instructions.push(Instruction::CallFunction {
                    name: name.clone(),
                    arg_count: args.len(),
                });
            }
        }
    }

    pub fn ast_to_instructions(&mut self) {
        let mut instructions = Vec::new();
        self.ast_to_instructions_recursive(&self.ast, &mut instructions);

        self.instructions = instructions;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_program_evaluation() {
        let instructions = vec![
            Instruction::PushScalar(5.0),
            Instruction::PushScalar(3.0),
            Instruction::Add,
        ];
        let program = Program::new(&instructions, AstNode::Number(0.0));
        let result = program.evaluate().unwrap();
        assert_eq!(result, 8.0);
    }

    #[test]
    fn test_program_with_named_value() {
        let mut program = Program::new(
            &[
                Instruction::PushNamedValue("x".to_string()),
                Instruction::PushScalar(2.0),
                Instruction::Add,
            ],
            AstNode::Number(0.0),
        );
        program.set_variable("x", 3.0);
        let result = program.evaluate().unwrap();
        assert_eq!(result, 5.0);
    }
}
