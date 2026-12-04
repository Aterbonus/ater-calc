use crate::error::TokenizeError;
use crate::operator::{ADDITION, DIVISION, MULTIPLICATION, SUBTRACTION};
use crate::token::Token;

pub fn tokenize(s: &str) -> Result<Vec<Token>, TokenizeError> {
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

            tokens.push(Token::Number(number_text.parse().unwrap_or_else(|_| {
                panic!("The number '{number_text}' can't be parsed")
            })));
            continue;
        }

        match c {
            '+' => tokens.push(Token::Operator(&ADDITION)),
            '-' => tokens.push(Token::Operator(&SUBTRACTION)),
            '*' => tokens.push(Token::Operator(&MULTIPLICATION)),
            '/' => tokens.push(Token::Operator(&DIVISION)),
            '(' => tokens.push(Token::LeftParenthesis),
            ')' => tokens.push(Token::RightParenthesis),
            _ if c.is_whitespace() => (),
            c => return Err(TokenizeError::UnexpectedCharacter(c, i)),
        }

        chars.next();
    }

    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    #[test]
    fn tokenize_empty_string() {
        assert_eq!(tokenize("").unwrap(), []);
    }

    #[test]
    fn tokenize_single_number() {
        assert_eq!(tokenize("1").unwrap(), [Token::Number(1.0)]);
        assert_eq!(tokenize("42").unwrap(), [Token::Number(42.0)]);
    }

    #[test]
    fn tokenize_addition() {
        assert_eq!(
            tokenize("1+2").unwrap(),
            [
                Token::Number(1.0),
                Token::Operator(&ADDITION),
                Token::Number(2.0)
            ]
        );
    }

    #[test]
    fn tokenize_subtraction() {
        assert_eq!(
            tokenize("1-2").unwrap(),
            [
                Token::Number(1.0),
                Token::Operator(&SUBTRACTION),
                Token::Number(2.0)
            ]
        );
    }

    #[test]
    fn tokenize_multiplication() {
        assert_eq!(
            tokenize("2*2").unwrap(),
            [
                Token::Number(2.0),
                Token::Operator(&MULTIPLICATION),
                Token::Number(2.0)
            ]
        );
    }

    #[test]
    fn tokenize_division() {
        assert_eq!(
            tokenize("2/2").unwrap(),
            [
                Token::Number(2.0),
                Token::Operator(&DIVISION),
                Token::Number(2.0)
            ]
        );
    }

    #[test]
    fn tokenize_with_parenthesis() {
        assert_eq!(
            tokenize("3*(10+3)").unwrap(),
            [
                Token::Number(3.0),
                Token::Operator(&MULTIPLICATION),
                Token::LeftParenthesis,
                Token::Number(10.0),
                Token::Operator(&ADDITION),
                Token::Number(3.0),
                Token::RightParenthesis
            ]
        );
    }

    #[test]
    fn tokenize_with_spaces() {
        assert_eq!(
            tokenize("1\n+ 2\t*3-4/5").unwrap(),
            [
                Token::Number(1.0),
                Token::Operator(&ADDITION),
                Token::Number(2.0),
                Token::Operator(&MULTIPLICATION),
                Token::Number(3.0),
                Token::Operator(&SUBTRACTION),
                Token::Number(4.0),
                Token::Operator(&DIVISION),
                Token::Number(5.0)
            ]
        );
    }

    #[test]
    fn tokenize_fails_on_multiple_decimal_points() {
        assert_matches!(
            tokenize("2.2.2"),
            Err(TokenizeError::MultipleDecimalPoints(3))
        );
    }

    #[test]
    fn tokenize_fails_on_unexpected_character() {
        assert_matches!(
            tokenize("2$3"),
            Err(TokenizeError::UnexpectedCharacter('$', 1))
        );
    }
}
