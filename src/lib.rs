#![warn(clippy::pedantic)]
mod error;
mod lexer;
mod operator;
mod rpn;
mod shunting_yard;
mod token;

pub use error::{OperatorError, ShuntingYardError, TokenizeError, CalcError};
pub use lexer::tokenize;
pub use operator::Operator;
pub use rpn::evaluate_rpn;
pub use shunting_yard::to_rpn;
pub use token::Token;

pub fn evaluate_expression(expr: &str) -> Result<f64, CalcError> {
    Ok(evaluate_rpn(&to_rpn(tokenize(expr)?)?)?)
}