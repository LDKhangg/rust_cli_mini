use std::{
    env,
    io::{self, Write},
    process::ExitCode,
};

fn main() -> ExitCode {
    let curr_div = env::current_dir().unwrap();
    print!("\x1b[32m {} \x1b[0m", curr_div.display());
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let input = input.trim();

    //    let agrvs: Vec<&str> = input.split(' ').collect();

    println!("{input}");
    ExitCode::SUCCESS
}
