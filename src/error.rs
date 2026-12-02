use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum TokenizeError {
    MultipleDecimalPoints(usize),
    UnexpectedCharacter(char, usize),
    InvalidNumber(String, usize),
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
            Self::InvalidNumber(text, position) => {
                write!(f, "Invalid number '{text}' at position {position}")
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
