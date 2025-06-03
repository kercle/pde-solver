pub mod parser;
pub mod program;

use std::f64::consts;

use math::linalg::Vec2;
use num_traits::Float;

pub type RealFunction2<T> = fn(Vec2<T>) -> T;

pub fn demo_f1(x: f64, y: f64) -> f64 {
    5.0 * consts::PI.powi(2) / 4.0 * (consts::PI * x / 2.0).cos() * (consts::PI * y / 2.0).sin()
}

pub fn demo_f2(x: f64, y: f64) -> f64 {
    -2.0 * (x.powi(2) + y.powi(2) - 2.0)
}

pub fn demo_f3(x: f64, y: f64) -> f64 {
    -12.0 * (x.powi(2) + y.powi(2))
}

pub fn parse<T: Float + From<f64> + Into<f64>>(input: &str) -> RealFunction2<T> {
    // This is a placeholder implementation. In a real application, you would use a proper parser

    match input {
        "5*pi^2/4*cos(pi*x/2)*sin(pi*y/2)" => |p: Vec2<T>| demo_f1(p.x.into(), p.y.into()).into(),
        "-2*(x^2+y^2-2)" => |p: Vec2<T>| demo_f2(p.x.into(), p.y.into()).into(),
        "-12*(x^2+y^2)" => |p: Vec2<T>| demo_f3(p.x.into(), p.y.into()).into(),
        "0" => |_: Vec2<T>| T::zero(),
        _ => todo!("Implement proper parser"),
    }
}
