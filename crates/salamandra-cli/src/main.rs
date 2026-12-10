use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let first = args.first().map(String::as_str);
    let result = if first == Some("events") {
        salamandra_cli::watch_events()
    } else if first == Some("k500") && args.get(1).map(String::as_str) == Some("watch") {
        salamandra_cli::k500_watch(args.get(2).map(String::as_str))
    } else {
        salamandra_cli::run(&args).map(|text| print!("{text}"))
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
