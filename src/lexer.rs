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

            tokens.push(Token::Number(
                number_text
                    .parse()
                    .map_err(|_| TokenizeError::InvalidNumber(number_text, i))?,
            ));
            continue;
        }

        match c {
            '+' => tokens.push(Token::Operator(&ADDITION)),
            '-' => tokens.push(Token::Operator(&SUBTRACTION)),
            '*' => tokens.push(Token::Operator(&MULTIPLICATION)),
            '/' => tokens.push(Token::Operator(&DIVISION)),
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
}
