use crate::token::Token;
use std::collections::VecDeque;

pub fn evaluate_rpn(tokens: &VecDeque<Token>) -> f64 {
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
