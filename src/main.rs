mod cli;

use std::process::ExitCode;

use clap::Parser;

use cli::{Cli, Commands, ForgeArgs};
use edam::{
    generator::{MAX_PASS_LENGTH, MIN_PASS_LENGTH, PasswordError, generate},
    terminal,
};

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        Commands::Forge(args) => handle_forge(args),
    }
}

fn handle_forge(args: ForgeArgs) -> ExitCode {
    match generate(args.into()) {
        Ok(password) => {
            terminal::print_success(&password);

            ExitCode::SUCCESS
        }

        Err(PasswordError::InvalidLength(length)) => {
            terminal::print_error(
                &format!("invalid password length '{length}'"),
                &format!("expected between {MIN_PASS_LENGTH} and {MAX_PASS_LENGTH} characters"),
            );

            ExitCode::from(2)
        }

        Err(PasswordError::EmptyCharset) => {
            terminal::print_error(
                "empty character set",
                "enable at least one character category",
            );

            ExitCode::from(2)
        }
    }
}
