use std::process::ExitCode;

use you_shall_not_pass::{
    generator::{
        MAX_PASS_LENGTH, MIN_PASS_LENGTH,
        PasswordError::{self},
        PasswordOptions, generate,
    },
    terminal,
};

fn main() -> ExitCode {
    let options = PasswordOptions {
        length: 8,
        lowercase: false,
        uppercase: false,
        digits: false,
        symbols: true,
    };

    match generate(options) {
        Ok(charset) => {
            println!("{}", String::from_utf8_lossy(&charset));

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
                &format!("Empty charset"),
                &format!("expected between {MIN_PASS_LENGTH} and {MAX_PASS_LENGTH} characters"),
            );

            ExitCode::from(2)
        }
    }
}
