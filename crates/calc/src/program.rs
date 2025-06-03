use num_traits::{Num, Pow};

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
    ReadVariable,
    EvalFunction(u32),
}

#[derive(Debug, Clone)]
pub struct Program {
    input_variables: std::collections::HashMap<String, f64>,
    instructions: Vec<Instruction>,
}

impl Program {
    pub fn new(instruction: &[Instruction]) -> Self {
        Program {
            input_variables: std::collections::HashMap::new(),
            instructions: instruction.to_vec(),
        }
    }

    pub fn set_variable(&mut self, name: &str, value: f64) {
        self.input_variables.insert(name.to_string(), value);
    }

    pub fn with_variables(mut self, variables: &[(&str, f64)]) -> Self {
        for &(name, value) in variables {
            self.set_variable(name, value);
        }
        self
    }

    fn binary_numeric_op<T>(a: T, b: T, op: &Instruction) -> T
    where
        T: Num + Pow<T, Output = T>,
    {
        match op {
            Instruction::Add => a + b,
            Instruction::Sub => a - b,
            Instruction::Mul => a * b,
            Instruction::Div => a / b,
            Instruction::Pow => a.pow(b),
            _ => unimplemented!("Unsupported operation"),
        }
    }

    fn run_instruction(
        &self,
        instruction: &Instruction,
        stack: &mut Vec<Value>,
    ) -> Result<(), String> {
        match instruction {
            Instruction::PushScalar(value) => {
                stack.push(Value::Scalar(*value));
                Ok(())
            }
            Instruction::PushIdentifier(name) => {
                stack.push(Value::Identifier(name.to_owned()));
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
                        Value::Scalar(Self::binary_numeric_op(x, y, instruction))
                    }
                    _ => return Err("Type mismatch for addition".to_string()),
                };
                stack.push(result);

                Ok(())
            }
            Instruction::ReadVariable => {
                let identifier = stack.pop().ok_or("Stack underflow")?;
                if let Value::Identifier(name) = identifier {
                    if let Some(value) = self.input_variables.get(&name) {
                        stack.push(Value::Scalar(*value));
                        Ok(())
                    } else {
                        Err(format!("Variable '{}' not found", name))
                    }
                } else {
                    Err("Expected an identifier on the stack".to_string())
                }
            }
            Instruction::EvalFunction(_) => {
                unimplemented!("Function evaluation not implemented yet");
            }
        }
    }

    pub fn evaluate(&self) -> Result<Value, String> {
        let mut stack: Vec<Value> = Vec::new();

        for instruction in &self.instructions {
            self.run_instruction(instruction, &mut stack)?;
        }

        if let Some(value) = stack.pop() {
            Ok(value)
        } else {
            Err("Evaluation did not yield a float result".to_string())
        }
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
        let program = Program::new(&instructions);
        let result = program.evaluate().unwrap();
        assert_eq!(result, Value::Scalar(8.0));
    }

    #[test]
    fn test_program_with_variable() {
        let mut program = Program::new(&[
            Instruction::PushIdentifier("x".to_string()),
            Instruction::ReadVariable,
            Instruction::PushScalar(2.0),
            Instruction::Add,
        ]);
        program.set_variable("x", 3.0);
        let result = program.evaluate().unwrap();
        assert_eq!(result, Value::Scalar(5.0));
    }
}
