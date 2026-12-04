use ater_calc::*;
use std::error::Error;
use std::io::Write;

fn main() -> Result<(), Box<dyn Error>> {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    let mut line = String::new();
    print!("Give me some operations: ");
    stdout.flush()?;
    stdin.read_line(&mut line)?;
    let tokens = tokenize(&line)?;
    let rpn = to_rpn(tokens)?;
    println!("result: {}", evaluate_rpn(&rpn));
    Ok(())
}
