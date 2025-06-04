use std::collections::HashMap;

use crate::program::{Instruction, Program, ScalarType};

pub trait Operator {
    fn precedence(&self) -> u8;
    fn is_left_associative(&self) -> bool;
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Negate,
}

impl Operator for UnaryOp {
    fn precedence(&self) -> u8 {
        3
    }

    fn is_left_associative(&self) -> bool {
        false
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
}

impl Operator for BinaryOp {
    fn precedence(&self) -> u8 {
        match self {
            BinaryOp::Add | BinaryOp::Sub => 1,
            BinaryOp::Mul | BinaryOp::Div => 2,
            BinaryOp::Pow => 4,
        }
    }

    fn is_left_associative(&self) -> bool {
        match self {
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div => true,
            BinaryOp::Pow => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum AstNode {
    Number(ScalarType),
    NamedValue(String),
    UnaryOp {
        op: UnaryOp,
        expr: Box<AstNode>,
    },
    BinaryOp {
        op: BinaryOp,
        lhs: Box<AstNode>,
        rhs: Box<AstNode>,
    },
    FunctionCall {
        name: String,
        args: Vec<AstNode>,
    },
}

impl AstNode {
    fn ast_to_instructions(
        ast: &AstNode,
        instructions: &mut Vec<Instruction>,
        constants: &HashMap<String, ScalarType>,
    ) {
        match ast {
            AstNode::Number(value) => {
                instructions.push(Instruction::PushScalar(*value));
            }
            AstNode::NamedValue(name) => {
                if let Some(value) = constants.get(name) {
                    instructions.push(Instruction::PushScalar(*value));
                } else {
                    instructions.push(Instruction::PushNamedValue(name.clone()));
                }
            }
            AstNode::UnaryOp { op, expr } => {
                Self::ast_to_instructions(expr, instructions, constants);
                match op {
                    UnaryOp::Negate => instructions.push(Instruction::InvertSign),
                }
            }
            AstNode::BinaryOp { op, lhs, rhs } => {
                Self::ast_to_instructions(lhs, instructions, constants);
                Self::ast_to_instructions(rhs, instructions, constants);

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
                    Self::ast_to_instructions(arg, instructions, constants);
                }

                instructions.push(Instruction::CallFunction {
                    name: name.clone(),
                    arg_count: args.len(),
                });
            }
        }
    }

    pub fn build_program(&self, constants: &HashMap<String, ScalarType>) -> Program {
        let mut instructions = Vec::new();
        Self::ast_to_instructions(self, &mut instructions, constants);
        Program::new(&instructions)
    }
}
