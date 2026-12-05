use std::error::Error;
use std::fmt::{Debug, Display, Formatter};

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
            Self::MismatchedParenthesis => write!(f, "Mismatched parenthesis"),
        }
    }
}

#[derive(Debug)]
pub enum CalcError {
    Operator(OperatorError),
    ShuntingYard(ShuntingYardError),
    Tokenize(TokenizeError),
}

impl Display for CalcError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Operator(e) => Display::fmt(e, f),
            Self::ShuntingYard(e) => Display::fmt(e, f),
            Self::Tokenize(e) => Display::fmt(e, f),
        }
    }
}

impl Error for CalcError { }

impl From<OperatorError> for CalcError {
    fn from(value: OperatorError) -> Self {
        CalcError::Operator(value)
    }
}

impl From<TokenizeError> for CalcError {
    fn from(value: TokenizeError) -> Self {
        CalcError::Tokenize(value)
    }
}

impl From<ShuntingYardError> for CalcError {
    fn from(value: ShuntingYardError) -> Self {
        CalcError::ShuntingYard(value)
    }
}