//! Command line front end for the size parser.

use std::env;
use std::process::ExitCode;

use sizeparse::{parse, unit_index};

const USAGE: &str = "usage: sizeparse <size> [options]

  <size>       literal such as 10MiB, 1.5 GB or 4096
  --to UNIT    convert to UNIT before printing (bytes, KiB, MB, ...)
  --list       print the suffix index and exit
  --json       emit a JSON object instead of plain text
  -h, --help   show this message
";

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => ExitCode::from(code),
    }
}

fn run(args: Vec<String>) -> Result<(), u8> {
    let mut literal: Option<String> = None;
    let mut target: Option<String> = None;
    let mut json = false;
    let mut cursor = 0;
    while cursor < args.len() {
        match args[cursor].as_str() {
            "--to" => {
                cursor += 1;
                match args.get(cursor) {
                    Some(unit) => target = Some(unit.clone()),
                    None => {
                        eprintln!("error: --to requires a unit name");
                        return Err(2);
                    }
                }
            }
            "--json" => json = true,
            "--list" => {
                print_index();
                return Ok(());
            }
            "-h" | "--help" => {
                print!("{}", USAGE);
                return Ok(());
            }
            other if other.starts_with("--") => {
                eprintln!("error: unknown option {}", other);
                return Err(2);
            }
            other => {
                if literal.is_some() {
                    eprintln!("error: unexpected argument {}", other);
                    return Err(2);
                }
                literal = Some(other.to_string());
            }
        }
        cursor += 1;
    }
    let literal = match literal {
        Some(value) => value,
        None => {
            eprint!("{}", USAGE);
            return Err(2);
        }
    };
    let size = match parse(&literal) {
        Ok(size) => size,
        Err(error) => {
            eprintln!("error: {}", error);
            return Err(1);
        }
    };
    match target.as_deref() {
        None => {
            if json {
                println!("{{\"input\": \"{}\", \"unit\": \"bytes\", \"value\": {}}}", literal, size.bytes());
            } else {
                println!("{} = {} bytes", size.best_binary(), size.bytes());
            }
        }
        Some(unit) if unit.eq_ignore_ascii_case("bytes") => {
            if json {
                println!("{{\"input\": \"{}\", \"unit\": \"bytes\", \"value\": {}}}", literal, size.bytes());
            } else {
                println!("{} bytes", size.bytes());
            }
        }
        Some(unit) => {
            let value = match size.as_unit(unit) {
                Ok(value) => value,
                Err(error) => {
                    eprintln!("error: {}", error);
                    return Err(1);
                }
            };
            if json {
                println!(
                    "{{\"input\": \"{}\", \"unit\": \"{}\", \"value\": {:.6}}}",
                    literal, unit, value
                );
            } else {
                println!("{:.4} {}", value, unit);
            }
        }
    }
    Ok(())
}

fn print_index() {
    let index = unit_index();
    let mut names: Vec<&str> = index.keys().copied().collect();
    names.sort_unstable();
    for name in names {
        println!("{:<4} {}", name, index.get(name).copied().unwrap_or(0));
    }
}
