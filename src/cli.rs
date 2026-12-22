use clap::{Args, Parser, Subcommand};
use edam::generator::PasswordOptions;

#[derive(Parser)]
#[command(name = "edam")]
#[command(version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Forge a random password
    #[command(visible_alias = "fg")]
    Forge(ForgeArgs),
}

#[derive(Args)]
pub struct ForgeArgs {
    /// Password length
    #[arg(short, long, default_value_t = 16)]
    pub length: usize,

    /// Include lowercase letters
    #[arg(short = 'a', long)]
    pub lowercase: bool,

    /// Include uppercase letters
    #[arg(short = 'A', long)]
    pub uppercase: bool,

    /// Include digits
    #[arg(short = 'd', long)]
    pub digits: bool,

    /// Include symbols
    #[arg(short = 's', long)]
    pub symbols: bool,
}

impl From<ForgeArgs> for PasswordOptions {
    fn from(args: ForgeArgs) -> Self {
        Self {
            length: args.length,
            lowercase: args.lowercase,
            uppercase: args.uppercase,
            digits: args.digits,
            symbols: args.symbols,
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::error::ErrorKind;

    use super::*;

    #[test]
    fn should_parse_forge_command_with_defaults() {
        let cli = Cli::try_parse_from(["edam", "forge"]).expect("Expected a valid forge command");

        match cli.command {
            Commands::Forge(args) => {
                assert_eq!(args.length, 16);
                assert!(!args.lowercase);
                assert!(!args.uppercase);
                assert!(!args.digits);
                assert!(!args.symbols);
            }
        }
    }

    #[test]
    fn should_parse_short_length_arg() {
        let cli = Cli::try_parse_from(["edam", "forge", "-l", "12"])
            .expect("Expected a valid forge command");

        match cli.command {
            Commands::Forge(args) => {
                assert_eq!(args.length, 12);
            }
        }
    }

    #[test]
    fn should_parse_long_length_arg() {
        let cli = Cli::try_parse_from(["edam", "forge", "--length", "10"])
            .expect("Expected a valid forge command");

        match cli.command {
            Commands::Forge(args) => {
                assert_eq!(args.length, 10);
            }
        }
    }

    #[test]
    fn should_parse_lowercase_and_digits() {
        let cli = Cli::try_parse_from(["edam", "forge", "-a", "-d"])
            .expect("Expected a valid forge command");

        match cli.command {
            Commands::Forge(args) => {
                assert!(args.lowercase);
                assert!(args.digits);
                assert!(!args.uppercase);
                assert!(!args.symbols);
            }
        }
    }

    #[test]
    fn should_parse_uppercase_and_symbols() {
        let cli = Cli::try_parse_from(["edam", "forge", "-A", "-s"])
            .expect("Expected a valid forge command");

        match cli.command {
            Commands::Forge(args) => {
                assert!(!args.lowercase);
                assert!(!args.digits);
                assert!(args.uppercase);
                assert!(args.symbols);
            }
        }
    }

    #[test]
    fn should_reject_non_numeric_length() {
        let result = Cli::try_parse_from(["edam", "forge", "--length", "abc"]);

        assert!(matches!(
            result,
            Err(error) if error.kind() == ErrorKind::ValueValidation
        ));
    }

    #[test]
    fn should_reject_unknown_command() {
        let result = Cli::try_parse_from(["edam", "unknown"]);

        assert!(matches!(
            result,
            Err(error) if error.kind() == ErrorKind::InvalidSubcommand
        ));
    }

    #[test]
    fn should_reject_unknown_argument() {
        let result = Cli::try_parse_from(["edam", "forge", "--unknown"]);

        assert!(matches!(
            result,
            Err(error) if error.kind() == ErrorKind::UnknownArgument
        ));
    }
}
