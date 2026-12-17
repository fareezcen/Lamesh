use lamesh::source::SourceManager;
use std::{env, process::ExitCode};
fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() == 2 && (args[1] == "version" || args[1] == "--version") {
        println!("lamesh 0.2.0 (experimental)");
        return ExitCode::SUCCESS;
    }
    if args.len() == 2 && (args[1] == "help" || args[1] == "--help") {
        println!("Usage: lamesh <run|check|ir> FILE\n       lamesh explain ERROR_CODE\n       lamesh <version|help>");
        return ExitCode::SUCCESS;
    }
    if args.len() == 3 && args[1] == "explain" {
        return match lamesh::source::explain(&args[2]) {
            Some(description) => {
                println!("{}: {description}", args[2]);
                ExitCode::SUCCESS
            }
            None => {
                eprintln!("Unknown diagnostic code: {}", args[2]);
                ExitCode::FAILURE
            }
        };
    }
    if args.len() != 3 || !["run", "check", "ir"].contains(&args[1].as_str()) {
        eprintln!("Usage: lamesh <run|check|ir> FILE");
        return ExitCode::FAILURE;
    }
    let mut sources = SourceManager::new();
    let source_id = match sources.load(&args[2]) {
        Ok(id) => id,
        Err(e) => {
            eprintln!("{}: {e}", args[2]);
            return ExitCode::FAILURE;
        }
    };
    let source = sources
        .get(source_id)
        .expect("registered source must exist");
    let src = source.text();
    let result = lamesh::compile(src).and_then(|ir| match args[1].as_str() {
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
            let (line, col) = source
                .position(e.span.start)
                .unwrap_or_else(|| e.position(src));
            eprintln!("{e}\n --> {}:{line}:{col}", args[2]);
            if let Some(text) = source.line(line) {
                eprintln!(" {line} | {text}");
            }
            for label in &e.secondary {
                if let Some((line, col)) = source.position(label.span.start) {
                    eprintln!(" ::: {}:{line}:{col}: {}", source.name(), label.message);
                    if let Some(text) = source.line(line) {
                        eprintln!(" {line} | {text}");
                    }
                }
            }
            if let Some(help) = &e.help {
                eprintln!("help: {help}");
            }
            ExitCode::FAILURE
        }
    }
}
