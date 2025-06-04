use std::collections::HashMap;

use crate::ast::{AstNode, BinaryOp, UnaryOp};

pub type ScalarType = f64;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Scalar(ScalarType),
    Identifier(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Instruction {
    PushScalar(ScalarType),
    PushIdentifier(String),
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    InvertSign,
    ReadNamedValue,
    EvalFunction(usize),
    PushNamedValue(String),
    Evaluate { name: String, arg_count: usize },
}

#[derive(Debug, Clone)]
pub struct Program {
    named_values: std::collections::HashMap<String, ScalarType>,
    instructions: Vec<Instruction>,
    ast: AstNode,
}

impl Program {
    pub fn new(instruction: &[Instruction], ast: AstNode) -> Self {
        let named_values = HashMap::from([
            ("pi".to_string(), std::f64::consts::PI),
            ("e".to_string(), std::f64::consts::E),
        ]);

        Program {
            named_values,
            instructions: instruction.to_vec(),
            ast,
        }
    }

    pub fn set_named_value(&mut self, name: &str, value: ScalarType) {
        self.named_values.insert(name.to_string(), value);
    }

    pub fn with_named_values(mut self, named_values: &[(&str, ScalarType)]) -> Self {
        for &(name, value) in named_values {
            self.set_named_value(name, value);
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

    fn eval_function(&self, function_name: &str, args: &[Value]) -> Result<Value, String> {
        match function_name {
            "sin" => {
                if let [Value::Scalar(x)] = args {
                    Ok(Value::Scalar(x.sin()))
                } else {
                    Err("sin function expects one argument".to_string())
                }
            }
            "cos" => {
                if let [Value::Scalar(x)] = args {
                    Ok(Value::Scalar(x.cos()))
                } else {
                    Err("cos function expects one argument".to_string())
                }
            }
            "tan" => {
                if let [Value::Scalar(x)] = args {
                    Ok(Value::Scalar(x.tan()))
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
        stack: &mut Vec<Value>,
    ) -> Result<(), String> {
        match instruction {
            Instruction::PushScalar(value) => {
                stack.push(Value::Scalar(value));
                Ok(())
            }
            Instruction::PushIdentifier(name) => {
                stack.push(Value::Identifier(name));
                Ok(())
            }
            Instruction::Add
            | Instruction::Sub
            | Instruction::Mul
            | Instruction::Div
            | Instruction::Pow => {
                let b = stack.pop().ok_or("Stack underflow")?;
                let a = stack.pop().ok_or("Stack underflow")?;

                let result = match (a, b) {
                    (Value::Scalar(x), Value::Scalar(y)) => {
                        Value::Scalar(Self::binary_numeric_op(x, y, &instruction))
                    }
                    _ => return Err("Type mismatch for addition".to_string()),
                };
                stack.push(result);

                Ok(())
            }
            Instruction::InvertSign => {
                let value = stack.pop().ok_or("Stack underflow")?;
                if let Value::Scalar(x) = value {
                    stack.push(Value::Scalar(-x));
                    Ok(())
                } else {
                    Err("Expected a scalar value for negation".to_string())
                }
            }
            Instruction::ReadNamedValue => {
                let identifier = stack.pop().ok_or("Stack underflow")?;
                if let Value::Identifier(name) = identifier {
                    if let Some(value) = self.named_values.get(&name) {
                        stack.push(Value::Scalar(*value));
                        Ok(())
                    } else {
                        Err(format!("Variable '{}' not found", name))
                    }
                } else {
                    Err("Expected an identifier on the stack".to_string())
                }
            }
            Instruction::EvalFunction(arg_count) => {
                let args = stack.split_off(stack.len() - arg_count);
                let function_name = stack.pop().ok_or("Stack underflow")?;

                if let Value::Identifier(function_name) = function_name {
                    let result = self.eval_function(&function_name, &args)?;
                    stack.push(result);
                    Ok(())
                } else {
                    Err("First argument must be a function identifier".to_string())
                }
            }
            Instruction::PushNamedValue(name) => {
                if let Some(value) = self.named_values.get(&name) {
                    stack.push(Value::Scalar(*value));
                    Ok(())
                } else {
                    Err(format!("Named value '{}' not found", name))
                }
            }
            Instruction::Evaluate { name, arg_count } => {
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

    pub fn evaluate(&self) -> Result<Value, String> {
        let mut stack: Vec<Value> = Vec::new();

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

                instructions.push(Instruction::Evaluate {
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
        assert_eq!(result, Value::Scalar(8.0));
    }

    #[test]
    fn test_program_with_named_value() {
        let mut program = Program::new(
            &[
                Instruction::PushIdentifier("x".to_string()),
                Instruction::ReadNamedValue,
                Instruction::PushScalar(2.0),
                Instruction::Add,
            ],
            AstNode::Number(0.0),
        );
        program.set_named_value("x", 3.0);
        let result = program.evaluate().unwrap();
        assert_eq!(result, Value::Scalar(5.0));
    }
}
