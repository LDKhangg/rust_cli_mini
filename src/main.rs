use std::{
    env::{self},
    fs::{self, File},
    io::{self, BufReader, Read, Write},
    iter,
    process::ExitCode,
};

fn main() -> ExitCode {
    loop {
        let curr_div = match env::current_dir() {
            Ok(dir) => dir.display().to_string(),
            Err(_) => String::from("?"),
        };
        print!("\x1b[32m{} >\x1b[0m", curr_div);
        io::stdout().flush().unwrap();
        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(0) => {
                println!();
                break;
            }
            Ok(_) => {}
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        };
        let agrs: Vec<&str> = input.split_whitespace().collect();

        match agrs.as_slice() {
            [] => continue,
            ["exit"] => break,
            ["exit", ..] => eprintln!("exit: không nhận argument"),
            ["cat"] => {
                let file = match File::open(agrs[1]) {
                    Ok(f) => f,
                    Err(e) => {
                        eprintln!("{e}");
                        continue;
                    }
                };
                let mut buf_reader = BufReader::new(file);
                let mut contents = String::new();
                if let Err(e) = buf_reader.read_to_string(&mut contents) {
                    eprintln!("{e}");
                    continue;
                }
                println!("{contents}")
            }
            ["pwd"] => {
                println!("{curr_div}")
            }
            // ["cd"] => {todo},
            // ["cd", _path] => { /* todo */ },
            // ["cd", ..] => eprintln!("cd: quá nhiều argument"),
            ["ls"] => {
                let entries = match fs::read_dir(".") {
                    Ok(rd) => rd,
                    Err(e) => {
                        eprintln!("{e}");
                        continue;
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
            ["ls", path] => {
                let entries = match fs::read_dir(path) {
                    Ok(entries) => entries,
                    Err(e) => {
                        eprintln!("{e}");
                        continue;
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
            ["ls", ..] => eprintln!("cách dùng: ls [thư mục]"),
            ["touch"] => {
                if let Err(e) = File::create_new(agrs[1]) {
                    eprintln!("{} {e}", agrs[1]);
                    continue;
                };
            }
            ["mkdir"] => {
                if let Err(e) = fs::create_dir(agrs[1]) {
                    eprintln!("{} {e}", agrs[1]);
                    continue;
                }
            }
            ["rm"] => {
                if let Err(e) = fs::remove_file(agrs[1]) {
                    eprintln!("{} {e}", agrs[1]);
                    continue;
                }
            }
            ["cp"] => {
                if let Err(e) = fs::copy(agrs[1], agrs[2]) {
                    eprintln!("{e}");
                    continue;
                }
            }
            _ => eprintln!("không biết lệnh"),
        }
    }
    ExitCode::SUCCESS
}
