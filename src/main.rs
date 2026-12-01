use std::collections::VecDeque;
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug, PartialEq)]
enum Token {
    Number(f64),
    Operator(Operation)
}

#[derive(Debug)]
enum ParserError {
    WrongNumberOfDots(usize),
    WrongCharacter(char, usize),
    InvalidNumber(String, usize)
}

impl Error for ParserError {}

impl Display for ParserError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WrongNumberOfDots(p) => write!(f, "A second dot was found in a number at position {p}"),
            Self::WrongCharacter(c, p) => write!(f, "The character {c} is not recognized at position {p}"),
            Self::InvalidNumber(text, position) => write!(f, "Invalid number '{text}' at position {position}")
        }
    }
}

#[derive(Debug)]
enum OperationError {
    DivisionByZero
}

impl Error for OperationError {}

impl Display for OperationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DivisionByZero => write!(f, "Hey, don't explode the universe")
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
enum Direction {
    Left,
    Right
}

#[derive(Copy, Clone, Debug, PartialEq)]
struct Operation {
    symbol: &'static str,
    operands: usize,
    precedence: u8,
    associativity: Direction,
    apply: fn(&[f64]) -> Result<f64, OperationError>
}

static ADDITION: Operation = Operation {
    symbol: "+",
    operands: 2,
    precedence: 1,
    associativity: Direction::Left,
    apply: |args| Ok(args[0] + args[1]),
};

static SUBSTRACTION: Operation = Operation {
    symbol: "-",
    operands: 2,
    precedence: 1,
    associativity: Direction::Left,
    apply: |args| Ok(args[0] - args[1]),
};

static MULTIPLICATION: Operation = Operation {
    symbol: "*",
    operands: 2,
    precedence: 2,
    associativity: Direction::Left,
    apply: |args| Ok(args[0] * args[1]),
};

static DIVISION: Operation = Operation {
    symbol: "/",
    operands: 2,
    precedence: 2,
    associativity: Direction::Left,
    apply: |args| {
        if args[1] == 0.0 {
            return Err(OperationError::DivisionByZero);
        }
        Ok(args[0] / args[1])
    },
};

fn parse(s: &str) -> Result<Vec<Token>, ParserError> {
    let mut chars = s.chars().enumerate().peekable();
    let mut tokens: Vec<Token> = Vec::new();

    while let Some(&(i, c)) = chars.peek() {

        if c.is_ascii_digit() {
            let mut buffer = String::new();
            let mut already_a_dot = false;

            while let Some(&(i, c)) = chars.peek() {
                if c.is_ascii_digit() {
                    buffer.push(c);
                    chars.next();
                } else if c == '.' {
                    if already_a_dot {
                        return Err(ParserError::WrongNumberOfDots(i));
                    }
                    buffer.push(c);
                    already_a_dot = true;
                    chars.next();
                } else {
                    break;
                }
            }

            tokens.push(Token::Number(buffer.parse().map_err(|_| ParserError::InvalidNumber(buffer, i))?));
            continue;
        }

        match c {
            '+' => tokens.push(Token::Operator(ADDITION)),
            '-' => tokens.push(Token::Operator(SUBSTRACTION)),
            '*' => tokens.push(Token::Operator(MULTIPLICATION)),
            '/' => tokens.push(Token::Operator(DIVISION)),
            _ if c.is_whitespace() => (),
            c => return Err(ParserError::WrongCharacter(c, i))
        }

        chars.next();
    }

    Ok(tokens)
}

fn shunting_yard(tokens: Vec<Token>) -> VecDeque<Token> {
    let mut output_queue = VecDeque::<Token>::with_capacity(tokens.len());
    let mut operator_stack = Vec::<Operation>::new();

    for token in tokens {
        match token {
            Token::Number(_) => {
                output_queue.push_back(token);
            },
            Token::Operator(op) => {
                while let Some(top_op_token) = operator_stack.pop_if(|top_op|
                    top_op.precedence > op.precedence || (top_op.precedence == op.precedence && op.associativity == Direction::Left)
                ) {
                    output_queue.push_back(Token::Operator(top_op_token));
                }

                operator_stack.push(op);
            }
        }
    }

    while let Some(op) = operator_stack.pop() {
        output_queue.push_back(Token::Operator(op));
    }

    output_queue
}

fn solve_reverse_polish_notation(tokens: &VecDeque<Token>) -> f64 {
    let mut result_stack = Vec::<f64>::new();

    for token in tokens {
        match token {
            &Token::Operator(op) => {
                if let Ok(n) = (op.apply)(&result_stack.split_off(result_stack.len() - op.operands)) {
                    result_stack.push(n);
                }
            }
            &Token::Number(n) => {
                result_stack.push(n);
            }
        }
    }

    result_stack.pop().unwrap()
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    let tokens = parse(&line)?;
    println!("tokens: {:?}", tokens);
    let reverse_polish_notation = shunting_yard(tokens);
    println!("polish notation: {:?}", reverse_polish_notation);
    println!("result: {}", solve_reverse_polish_notation(&reverse_polish_notation));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_parse() {
        assert_eq!(parse("1").unwrap(), [Token::Number(1.0)]);
        assert_eq!(parse("1+1").unwrap(), [Token::Number(1.0), Token::Operator(ADDITION), Token::Number(1.0)]);
    }
}