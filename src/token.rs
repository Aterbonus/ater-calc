use crate::operator::Operator;

#[derive(Debug, PartialEq)]
pub enum Token {
    Number(f64),
    Operator(&'static Operator),
    LeftParenthesis,
    RightParenthesis,
}
