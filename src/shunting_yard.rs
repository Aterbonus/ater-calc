use crate::error::ShuntingYardError;
use crate::operator::Associativity;
use crate::token::Token;

pub fn to_rpn(tokens: Vec<Token>) -> Result<Vec<Token>, ShuntingYardError> {
    let mut output = Vec::<Token>::with_capacity(tokens.len());
    let mut operators = Vec::<Token>::new();

    'outside:
    for token in tokens {
        match token {
            Token::Number(_) => {
                output.push(token);
            }
            Token::Operator(op) => {
                while let Some(top) = operators.pop_if(|top| match top {
                    Token::Operator(top_op) => {
                        top_op.precedence > op.precedence
                            || (top_op.precedence == op.precedence
                                && op.associativity == Associativity::Left)
                    }
                    _ => false,
                }) {
                    output.push(top);
                }

                operators.push(token);
            }
            Token::LeftParenthesis => {
                operators.push(token);
            }
            Token::RightParenthesis => {
                while let Some(top) = operators.pop() {
                    match top {
                        Token::LeftParenthesis => continue 'outside,
                        _ => output.push(top)
                    }
                }

                return Err(ShuntingYardError::MismatchedParenthesis);
            }
        }
    }

    while let Some(op) = operators.pop() {
        match op {
            Token::LeftParenthesis => return Err(ShuntingYardError::MismatchedParenthesis),
            _ => output.push(op)
        }
    }

    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operator::{ADDITION, MULTIPLICATION};
    use std::assert_matches;

    #[test]
    fn convert_empty_operation() {
        assert_eq!(to_rpn(vec!()).unwrap(), []);
    }

    #[test]
    fn convert_infix_operation() {
        assert_eq!(
            to_rpn(vec!(
                Token::Number(1.0),
                Token::Operator(&ADDITION),
                Token::Number(1.0)
            ))
            .unwrap(),
            [
                Token::Number(1.0),
                Token::Number(1.0),
                Token::Operator(&ADDITION),
            ]
        );
    }

    #[test]
    fn convert_infix_operation_with_parenthesis() {
        assert_eq!(
            to_rpn(vec!(
                Token::LeftParenthesis,
                Token::Number(1.0),
                Token::Operator(&ADDITION),
                Token::Number(2.0),
                Token::RightParenthesis,
                Token::Operator(&MULTIPLICATION),
                Token::Number(10.0)
            ))
            .unwrap(),
            [
                Token::Number(1.0),
                Token::Number(2.0),
                Token::Operator(&ADDITION),
                Token::Number(10.0),
                Token::Operator(&MULTIPLICATION)
            ]
        );
    }

    #[test]
    fn conversion_fails_with_wrong_number_of_parenthesis() {
        assert_matches!(
            to_rpn(vec!(
                Token::LeftParenthesis,
                Token::Number(1.0),
                Token::Operator(&ADDITION),
                Token::Number(2.0),
                Token::RightParenthesis,
                Token::RightParenthesis,
                Token::Operator(&MULTIPLICATION),
                Token::Number(10.0)
            )),
            Err(ShuntingYardError::MismatchedParenthesis)
        );
    }
}
