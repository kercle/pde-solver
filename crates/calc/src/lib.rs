pub mod parser;
pub mod program;

use math::linalg::Vec2;
use num_traits::Float;

use crate::{parser::parse_expression, program::Value};

pub type RealFunction2<T> = Box<dyn Fn(Vec2<T>) -> T>;

pub fn parse<T: Float + From<f64> + Into<f64>>(input: &str) -> RealFunction2<T> {
    let program = parse_expression(input).expect("Failed to parse expression");

    Box::new(move |p: Vec2<T>| {
        let result = program
            .clone()
            .with_named_values(&[("x", p.x.into()), ("y", p.y.into())])
            .evaluate();

        if let Ok(Value::Scalar(result)) = result {
            result.into()
        } else {
            T::nan()
        }
    })
}
