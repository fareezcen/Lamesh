use std::{env, fs, process::ExitCode};
fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() == 2 && (args[1] == "version" || args[1] == "--version") {
        println!("lamesh 0.2.0 (experimental)");
        return ExitCode::SUCCESS;
    }
    if args.len() == 2 && (args[1] == "help" || args[1] == "--help") {
        println!("Usage: lamesh <run|check|ir> FILE\n       lamesh <version|help>");
        return ExitCode::SUCCESS;
    }
    if args.len() != 3 || !["run", "check", "ir"].contains(&args[1].as_str()) {
        eprintln!("Usage: lamesh <run|check|ir> FILE");
        return ExitCode::FAILURE;
    }
    let src = match fs::read_to_string(&args[2]) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{}: {e}", args[2]);
            return ExitCode::FAILURE;
        }
    };
    let result = lamesh::compile(&src).and_then(|ir| match args[1].as_str() {
        "run" => lamesh::interpreter::execute(&ir),
        "ir" => Ok(format!("{ir:#?}\n")),
        _ => Ok(String::new()),
    });
    match result {
        Ok(out) => {
            print!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            let (line, col) = e.position(&src);
            eprintln!("{e}\n --> {}:{line}:{col}", args[2]);
            ExitCode::FAILURE
        }
    }
}
