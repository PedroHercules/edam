use std::process::ExitCode;

use you_shall_not_pass::{
    generator::{MAX_PASS_LENGTH, MIN_PASS_LENGTH, PasswordError, PasswordOptions, generate},
    terminal,
};

fn main() -> ExitCode {
    let options = PasswordOptions {
        length: 8,
        lowercase: true,
        uppercase: true,
        digits: true,
        symbols: true,
    };

    match generate(&options) {
        Ok(charset) => {
            println!("{}", String::from_utf8_lossy(&charset));

            ExitCode::SUCCESS
        }

        Err(PasswordError::InvalidLength) => {
            terminal::print_error(
                &format!("invalid password length '{}'", options.length),
                &format!("expected between {MIN_PASS_LENGTH} and {MAX_PASS_LENGTH} characters"),
            );

            ExitCode::from(2)
        }
    }
}
