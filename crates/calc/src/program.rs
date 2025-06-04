use std::collections::HashMap;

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
}

impl Program {
    pub fn new(instruction: &[Instruction]) -> Self {
        let constants = HashMap::from([
            ("pi".to_string(), std::f64::consts::PI),
            ("e".to_string(), std::f64::consts::E),
        ]);

        Program {
            variables: HashMap::new(),
            constants,
            instructions: instruction.to_vec(),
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
        if let [x] = args {
            match function_name {
                "sqrt" =>  Ok(x.sqrt()),
                "abs" => Ok(x.abs()),
                "log" => Ok(x.ln()),
                "exp" => Ok(x.exp()),
                "sin" => Ok(x.sin()),
                "cos" => Ok(x.cos()),
                "tan" => Ok(x.tan()),
                "asin" => Ok(x.asin()),
                "acos" => Ok(x.acos()),
                "atan" => Ok(x.atan()),
                "sinh" => Ok(x.sinh()),
                "cosh" => Ok(x.cosh()),
                "tanh" => Ok(x.tanh()),
                "asinh" => Ok(x.asinh()),
                "acosh" => Ok(x.acosh()),
                "atanh" => Ok(x.atanh()),
                "floor" => Ok(x.floor()),
                "ceil" => Ok(x.ceil()),
                "round" => Ok(x.round()),
                "signum" => Ok(x.signum()),
                _ => Err(format!("Function '{}' not implemented", function_name))
            }
        } else {
            Err("sin function expects one argument".to_string())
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
        assert_eq!(result, 8.0);
    }

    #[test]
    fn test_program_with_named_value() {
        let mut program = Program::new(&[
            Instruction::PushNamedValue("x".to_string()),
            Instruction::PushScalar(2.0),
            Instruction::Add,
        ]);
        program.set_variable("x", 3.0);
        let result = program.evaluate().unwrap();
        assert_eq!(result, 5.0);
    }
}
