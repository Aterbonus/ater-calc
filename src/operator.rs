use crate::error::OperatorError;

#[derive(Debug, PartialEq)]
pub enum Associativity {
    Left,
    Right,
}

#[derive(Debug)]
pub struct Operator {
    symbol: &'static str,
    pub arity: usize,
    pub precedence: u8,
    pub associativity: Associativity,
    pub apply: fn(&[f64]) -> Result<f64, OperatorError>,
}

impl PartialEq for Operator {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

pub static ADDITION: Operator = Operator {
    symbol: "+",
    arity: 2,
    precedence: 1,
    associativity: Associativity::Left,
    apply: |args| Ok(args[0] + args[1]),
};

pub static SUBTRACTION: Operator = Operator {
    symbol: "-",
    arity: 2,
    precedence: 1,
    associativity: Associativity::Left,
    apply: |args| Ok(args[0] - args[1]),
};

pub static MULTIPLICATION: Operator = Operator {
    symbol: "*",
    arity: 2,
    precedence: 2,
    associativity: Associativity::Left,
    apply: |args| Ok(args[0] * args[1]),
};

pub static DIVISION: Operator = Operator {
    symbol: "/",
    arity: 2,
    precedence: 2,
    associativity: Associativity::Left,
    apply: |args| {
        if args[1] == 0.0 {
            return Err(OperatorError::DivisionByZero);
        }
        Ok(args[0] / args[1])
    },
};
