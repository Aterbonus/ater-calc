use crate::OperatorError;
use crate::token::Token;

pub fn evaluate_rpn(tokens: &[Token]) -> Result<f64, OperatorError> {
    let mut values = Vec::<f64>::new();

    for token in tokens {
        match token {
            Token::Operator(op) => {
                let n = (op.apply)(&values.split_off(values.len() - op.arity))?;
                values.push(n);
            }
            Token::Number(n) => {
                values.push(*n);
            }
            _ => {}
        }
    }

    Ok(values.pop().unwrap())
}
