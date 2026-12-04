use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum TokenizeError {
    MultipleDecimalPoints(usize),
    UnexpectedCharacter(char, usize),
}

impl Error for TokenizeError {}

impl Display for TokenizeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MultipleDecimalPoints(p) => {
                write!(f, "A second dot was found in a number at position {p}")
            }
            Self::UnexpectedCharacter(c, p) => {
                write!(f, "The character {c} is not recognized at position {p}")
            }
        }
    }
}

#[derive(Debug)]
pub enum OperatorError {
    DivisionByZero,
}

impl Error for OperatorError {}

impl Display for OperatorError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DivisionByZero => write!(f, "Hey, don't explode the universe"),
        }
    }
}

#[derive(Debug)]
pub enum ShuntingYardError {
    MismatchedParenthesis,
}

impl Error for ShuntingYardError {}

impl Display for ShuntingYardError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MismatchedParenthesis => write!(f, "Mismatched parenthesis at position"),
        }
    }
}
