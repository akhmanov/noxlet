mod cli;
mod decisions;
mod events;
mod execution;
mod goals;
mod jobs;
mod lead;
mod operator;
mod project;
mod store;
mod supervisor;
mod team;
mod worker;
mod workflow;

use std::process::ExitCode;

use clap::Parser;
use serde::Serialize;

#[derive(Serialize)]
struct Error {
    code: String,
    message: String,
}

impl Error {
    fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            message: message.into(),
        }
    }

    fn report(&self, json: bool) {
        if json {
            eprintln!("{}", serde_json::json!({"error": self}));
        } else {
            eprintln!("error: {}", self.message);
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Self::new("io_error", err.to_string())
    }
}

impl From<rusqlite::Error> for Error {
    fn from(err: rusqlite::Error) -> Self {
        Self::new("database_error", err.to_string())
    }
}

fn main() -> ExitCode {
    let cli = match cli::Cli::try_parse() {
        Ok(cli) => cli,
        Err(err) => {
            let json = std::env::args_os()
                .skip(1)
                .take_while(|arg| arg != "--")
                .any(|arg| arg == "--json");
            if !json || !err.use_stderr() {
                err.exit();
            }
            Error::new("invalid_usage", err.to_string()).report(true);
            return ExitCode::from(2);
        }
    };
    match cli.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            err.report(cli.json);
            ExitCode::FAILURE
        }
    }
}
