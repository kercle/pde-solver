use crate::program::ScalarType;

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
