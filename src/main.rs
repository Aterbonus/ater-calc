#![warn(clippy::pedantic)]
use std::env::Args;
use ater_calc::{evaluate_expression};
use std::error::Error;
use std::io::Write;

fn args_to_expression(args: Args) -> String {
    let mut args = args.skip(1).peekable();

    if args.peek().is_none() {
        return String::new()
    }

    args.collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    let expr = args_to_expression(std::env::args());

    let result = match expr.as_str() {
        "" => {
            let stdin = std::io::stdin();
            let mut stdout = std::io::stdout();
            let mut line = String::new();
            print!("Give me some operations: ");
            stdout.flush()?;
            stdin.read_line(&mut line)?;
            evaluate_expression(&line)?
        },
        expr => {
            evaluate_expression(expr)?
        }
    };

    println!("{result}");

    Ok(())
}
