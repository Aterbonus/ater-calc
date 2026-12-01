use std::collections::VecDeque;
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug, PartialEq)]
enum Token {
    Number(f64),
    Operator(Operator)
}

#[derive(Debug)]
enum TokenizeError {
    MultipleDecimalPoints(usize),
    UnexpectedCharacter(char, usize),
    InvalidNumber(String, usize)
}

impl Error for TokenizeError {}

impl Display for TokenizeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MultipleDecimalPoints(p) => write!(f, "A second dot was found in a number at position {p}"),
            Self::UnexpectedCharacter(c, p) => write!(f, "The character {c} is not recognized at position {p}"),
            Self::InvalidNumber(text, position) => write!(f, "Invalid number '{text}' at position {position}")
        }
    }
}

#[derive(Debug)]
enum OperatorError {
    DivisionByZero
}

impl Error for OperatorError {}

impl Display for OperatorError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DivisionByZero => write!(f, "Hey, don't explode the universe")
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
enum Associativity {
    Left,
    Right
}

#[derive(Copy, Clone, Debug, PartialEq)]
struct Operator {
    symbol: &'static str,
    arity: usize,
    precedence: u8,
    associativity: Associativity,
    apply: fn(&[f64]) -> Result<f64, OperatorError>
}

static ADDITION: Operator = Operator {
    symbol: "+",
    arity: 2,
    precedence: 1,
    associativity: Associativity::Left,
    apply: |args| Ok(args[0] + args[1]),
};

static SUBTRACTION: Operator = Operator {
    symbol: "-",
    arity: 2,
    precedence: 1,
    associativity: Associativity::Left,
    apply: |args| Ok(args[0] - args[1]),
};

static MULTIPLICATION: Operator = Operator {
    symbol: "*",
    arity: 2,
    precedence: 2,
    associativity: Associativity::Left,
    apply: |args| Ok(args[0] * args[1]),
};

static DIVISION: Operator = Operator {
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

fn tokenize(s: &str) -> Result<Vec<Token>, TokenizeError> {
    let mut chars = s.chars().enumerate().peekable();
    let mut tokens: Vec<Token> = Vec::new();

    while let Some(&(i, c)) = chars.peek() {

        if c.is_ascii_digit() {
            let mut number_text = String::new();
            let mut already_a_dot = false;

            while let Some(&(i, c)) = chars.peek() {
                if c.is_ascii_digit() {
                    number_text.push(c);
                    chars.next();
                } else if c == '.' {
                    if already_a_dot {
                        return Err(TokenizeError::MultipleDecimalPoints(i));
                    }
                    number_text.push(c);
                    already_a_dot = true;
                    chars.next();
                } else {
                    break;
                }
            }

            tokens.push(Token::Number(number_text.parse().map_err(|_| TokenizeError::InvalidNumber(number_text, i))?));
            continue;
        }

        match c {
            '+' => tokens.push(Token::Operator(ADDITION)),
            '-' => tokens.push(Token::Operator(SUBTRACTION)),
            '*' => tokens.push(Token::Operator(MULTIPLICATION)),
            '/' => tokens.push(Token::Operator(DIVISION)),
            _ if c.is_whitespace() => (),
            c => return Err(TokenizeError::UnexpectedCharacter(c, i))
        }

        chars.next();
    }

    Ok(tokens)
}

fn to_rpn(tokens: Vec<Token>) -> VecDeque<Token> {
    let mut output = VecDeque::<Token>::with_capacity(tokens.len());
    let mut operators = Vec::<Operator>::new();

    for token in tokens {
        match token {
            Token::Number(_) => {
                output.push_back(token);
            },
            Token::Operator(op) => {
                while let Some(top) = operators.pop_if(|top_op|
                    top_op.precedence > op.precedence || (top_op.precedence == op.precedence && op.associativity == Associativity::Left)
                ) {
                    output.push_back(Token::Operator(top));
                }

                operators.push(op);
            }
        }
    }

    while let Some(op) = operators.pop() {
        output.push_back(Token::Operator(op));
    }

    output
}

fn evaluate_rpn(tokens: &VecDeque<Token>) -> f64 {
    let mut values = Vec::<f64>::new();

    for token in tokens {
        match token {
            &Token::Operator(op) => {
                if let Ok(n) = (op.apply)(&values.split_off(values.len() - op.arity)) {
                    values.push(n);
                }
            }
            &Token::Number(n) => {
                values.push(n);
            }
        }
    }

    values.pop().unwrap()
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    let tokens = tokenize(&line)?;
    println!("tokens: {:?}", tokens);
    let rpn = to_rpn(tokens);
    println!("reverse polish notation: {:?}", rpn);
    println!("result: {}", evaluate_rpn(&rpn));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tokenize_single_number() {
        assert_eq!(tokenize("1").unwrap(), [Token::Number(1.0)]);
        assert_eq!(tokenize("42").unwrap(), [Token::Number(42.0)]);
    }

    #[test]
    fn tokenize_addition() {
        assert_eq!(tokenize("1+2").unwrap(), [Token::Number(1.0), Token::Operator(ADDITION), Token::Number(2.0)]);
    }
}