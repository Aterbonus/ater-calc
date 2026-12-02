use crate::operator::{Associativity, Operator};
use crate::token::Token;
use std::collections::VecDeque;

pub fn to_rpn(tokens: Vec<Token>) -> VecDeque<Token> {
    let mut output = VecDeque::<Token>::with_capacity(tokens.len());
    let mut operators = Vec::<&'static Operator>::new();

    for token in tokens {
        match token {
            Token::Number(_) => {
                output.push_back(token);
            }
            Token::Operator(op) => {
                while let Some(top) = operators.pop_if(|top_op| {
                    top_op.precedence > op.precedence
                        || (top_op.precedence == op.precedence
                            && op.associativity == Associativity::Left)
                }) {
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
