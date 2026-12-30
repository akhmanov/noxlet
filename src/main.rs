mod assignment;
mod cli;
mod collaboration;
mod connection;
mod conversation;
mod cycle;
mod decisions;
mod events;
mod execution;
mod jobs;
mod member;
mod onboarding;
mod operator;
mod project;
mod recovery;
mod skills;
mod store;
mod supervisor;
mod team;
mod trace;
mod ui;
mod worker;

use std::process::ExitCode;

use clap::{CommandFactory, Parser};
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

    fn report(&self, json: bool, verbose: bool) {
        if json {
            eprintln!("{}", serde_json::json!({"error": self}));
        } else {
            ui::diagnostic(self, verbose);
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
    let mut args = std::env::args_os().collect::<Vec<_>>();
    if args.len() == 3
        && args[1..].iter().any(|a| a == "--verbose")
        && args[1..].iter().any(|a| a == "--version")
    {
        use sha2::{Digest, Sha256};
        let Ok(bytes) = std::env::current_exe().and_then(std::fs::read) else {
            return ExitCode::FAILURE;
        };
        println!(
            "noxlet {}\nSchema: {}\nBinary SHA-256: {:x}",
            env!("CARGO_PKG_VERSION"),
            store::VERSION,
            Sha256::digest(bytes)
        );
        return ExitCode::SUCCESS;
    }
    let index = 1 + args
        .iter()
        .skip(1)
        .take_while(|s| *s == "--json" || *s == "--verbose")
        .count();
    if let Some(first) = args.get(index).and_then(|s| s.to_str()) {
        if matches!(first, "ask" | "send")
            && args
                .get(index + 2)
                .is_some_and(|s| !s.to_string_lossy().starts_with('-'))
            && let Some(id) = args[index + 1]
                .to_str()
                .and_then(|v| v.strip_prefix('@'))
                .map(str::to_owned)
        {
            args.splice(index + 1..=index + 1, ["--to".into(), id.into()]);
        } else if let Some(id) = first.strip_prefix('@').map(str::to_owned) {
            args.splice(index..=index, ["send".into(), "--to".into(), id.into()]);
        } else if !first.starts_with('-')
            && first != "help"
            && cli::Cli::command().find_subcommand(first).is_none()
            && !matches!(
                first,
                "agents"
                    | "roles"
                    | "goals"
                    | "workflows"
                    | "backlog"
                    | "events"
                    | "run"
                    | "decisions"
                    | "message"
                    | "messages"
                    | "initiatives"
                    | "missions"
                    | "findings"
                    | "reconcile-lead"
            )
        {
            args.insert(index, "send".into());
        }
    }
    let member = std::env::var_os("NOXLET_CALLER");
    let help = args
        .iter()
        .skip(1)
        .take_while(|a| *a != "--")
        .any(|a| a == "--help" || a == "-h")
        || args.get(index).is_none_or(|a| a == "help");
    if help && let Some(ctx) = member.as_ref() {
        match collaboration::call(ctx.to_str().unwrap_or_default(), member::Request::Help) {
            Ok(identity) => cli::member_help(&identity, &args[index.min(args.len())..]),
            Err(error) => {
                error.report(args.iter().any(|a| a == "--json"), false);
                return ExitCode::FAILURE;
            }
        }
        return ExitCode::SUCCESS;
    }
    let cli = match cli::Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(err) => {
            let json = std::env::args_os()
                .skip(1)
                .take_while(|arg| arg != "--")
                .any(|arg| arg == "--json");
            if !json || !err.use_stderr() {
                err.exit();
            }
            Error::new("invalid_usage", err.to_string()).report(true, false);
            return ExitCode::from(2);
        }
    };
    match cli.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            err.report(cli.json, cli.verbose);
            ExitCode::FAILURE
        }
    }
}
