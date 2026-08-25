mod eip55;
mod keccak;

use eip55::checksum;
use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        return run_reader(io::stdin().lock());
    }

    if args[0] == "--help" || args[0] == "-h" {
        print_help();
        return ExitCode::SUCCESS;
    }

    if args[0] == "--file" {
        if args.len() != 2 {
            eprintln!("usage: checksum --file PATH");
            return ExitCode::from(2);
        }
        return match File::open(&args[1]) {
            Ok(file) => run_reader(BufReader::new(file)),
            Err(error) => {
                eprintln!("cannot open {}: {error}", args[1]);
                ExitCode::from(1)
            }
        };
    }

    let mut failed = false;
    for address in &args {
        match checksum(address) {
            Ok(value) => println!("{value}"),
            Err(error) => {
                eprintln!("{address}: {error}");
                failed = true;
            }
        }
    }
    if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn run_reader<R: BufRead>(mut reader: R) -> ExitCode {
    let mut failed = false;
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                let address = line.trim();
                if address.is_empty() {
                    continue;
                }
                match checksum(address) {
                    Ok(value) => println!("{value}"),
                    Err(error) => {
                        eprintln!("{address}: {error}");
                        failed = true;
                    }
                }
            }
            Err(error) => {
                eprintln!("read error: {error}");
                return ExitCode::from(1);
            }
        }
    }
    if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn print_help() {
    println!("checksum 0xADDRESS");
    println!("checksum --file addresses.txt");
    println!("checksum < addresses.txt");
}
