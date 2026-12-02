use ater_calc::*;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    let tokens = tokenize(&line)?;
    println!("tokens: {:?}", tokens);
    let rpn = to_rpn(tokens);
    println!("reverse polish notation: {:?}", rpn);
    println!("result: {}", evaluate_rpn(&rpn));
    println!("{}", 1.0 == 1.0);
    Ok(())
}
