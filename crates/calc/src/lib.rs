pub mod parser;
pub mod program;
pub mod ast;

use math::linalg::Vec2;
use num_traits::Float;

use crate::program::Value;

pub type RealFunction2<T> = Box<dyn Fn(Vec2<T>) -> T>;

pub fn parse<T: Float + From<f64> + Into<f64>>(input: &str) -> Result<RealFunction2<T>, String> {
    let program = parser::parse(input)?;

    Ok(Box::new(move |p: Vec2<T>| {
        let result = program
            .clone()
            .with_named_values(&[("x", p.x.into()), ("y", p.y.into())])
            .evaluate();

        if let Ok(Value::Scalar(result)) = result {
            result.into()
        } else {
            T::nan()
        }
    }))
}

pub fn render(input: &str) -> Result<String, String> {
    let source_function = input
        .replace("*", "\\cdot ")
        .replace("pi", "\\pi ")
        .replace("cos", "\\cos ")
        .replace("sin", "\\sin ")
        .replace("tan", "\\tan ");

    Ok(source_function)
}
