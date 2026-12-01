use std::env;
use std::process;

fn main() {
    if let Err(message) = run() {
        eprintln!("error: {message}");
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    let program = args.first().map(String::as_str).unwrap_or("eip55-checksum");

    if args.len() == 2 && (args[1] == "--help" || args[1] == "-h") {
        println!("usage: {program} checksum <address>");
        return Ok(());
    }

    if args.len() != 3 || args[1] != "checksum" {
        return Err(format!("usage: {program} checksum <address>"));
    }

    match eip55_checksum::checksum(&args[2]) {
        Ok(value) => {
            println!("{value}");
            Ok(())
        }
        Err(error) => Err(error.to_string()),
    }
}
