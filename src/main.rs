use std::{
    env,
    fs::{self, File},
    io::{self, BufReader, Read, Write},
    process::ExitCode,
};

fn main() -> ExitCode {
    let curr_div = match env::current_dir() {
        Ok(dir) => dir.display().to_string(),
        Err(_) => String::from("?"),
    };
    print!("\x1b[32m{} >\x1b[0m", curr_div);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let agrs: Vec<&str> = input.split_whitespace().collect();
    println!("{:?}", agrs);
    match agrs[0] {
        "cat" => {
            println!("cat function:");
            let file = match File::open(agrs[1]) {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            };
            let mut buf_reader = BufReader::new(file);
            let mut contents = String::new();
            if let Err(e) = buf_reader.read_to_string(&mut contents) {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
            println!("{contents}")
        }
        "ls" => {
            println!("list function:");
            let entries = match fs::read_dir(".") {
                Ok(rd) => rd,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            };
            let mut iter = entries.peekable();
            while let Some(entry) = iter.next() {
                let is_last = iter.peek().is_none();
                let entry = entry.unwrap();
                if is_last {
                    println!("{}", entry.file_name().display());
                } else {
                    print!("{}\t", entry.file_name().display());
                }
            }
        }
        "touch" => {
            println!("touch function:");
            if let Err(e) = File::create_new(agrs[1]) {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            };
        }
        "mkdir" => {
            println!("make folder function:");
            if let Err(e) = fs::create_dir(agrs[1]) {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        }
        "rm" => {
            println!("remove function:");
            if let Err(e) = fs::remove_file(agrs[1]) {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        }
        "cp" => {
            println!("copy function:");
            if let Err(e) = fs::copy(agrs[1], agrs[2]) {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        }
        other => eprintln!("không biết lệnh: {other}"),
    }
    ExitCode::SUCCESS
}
