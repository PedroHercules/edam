const RED: &str = "\x1b[1;91m";
const CYAN: &str = "\x1b[1;36m";
const RESET: &str = "\x1b[0m";

const MIN_PASS_LENGTH: usize = 8;
const MAX_PASS_LENGTH: usize = 16;

const LOWERCASE: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
const UPPERCASE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &[u8] = b"0123456789";
const SYMBOLS: &[u8] = b"!@#$%^&*()-_=+";

pub struct PasswordOptions {
    pub length: usize,
    pub lowercase: bool,
    pub uppercase: bool,
    pub digits: bool,
    pub symbols: bool,
}

pub fn generate(options: &PasswordOptions) {
    if !is_valid_length(options.length) {
        eprintln!();
        eprintln!("{RED}  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━{RESET}");
        eprintln!();
        eprintln!("{RED}           YOU SHALL NOT PASS!{RESET}");
        eprintln!();
        eprintln!("{RED}  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━{RESET}");
        eprintln!();

        eprintln!(
            "  {RED}error:{RESET} invalid password length '{}'",
            options.length
        );

        eprintln!(
            "   {CYAN}help:{RESET} expected between {MIN_PASS_LENGTH} and {MAX_PASS_LENGTH} characters"
        );

        eprintln!();
        return;
    }
    println!("Genereting password with {} bits", options.length);
    let charset = build_charset(options);
    println!("{}", String::from_utf8_lossy(&charset));
}

pub fn is_valid_length(length: usize) -> bool {
    length >= MIN_PASS_LENGTH && length <= MAX_PASS_LENGTH
}

fn build_charset(options: &PasswordOptions) -> Vec<u8> {
    let categories = [
        (options.lowercase, LOWERCASE),
        (options.uppercase, UPPERCASE),
        (options.digits, DIGITS),
        (options.symbols, SYMBOLS),
    ];

    let mut charset_capacity: usize = 0;

    for &(enabled, characters) in &categories {
        if enabled {
            charset_capacity += characters.len();
        }
    }

    let mut charset: Vec<u8> = Vec::with_capacity(charset_capacity);

    for &(enabled, characters) in &categories {
        if enabled {
            charset.extend_from_slice(characters);
        }
    }

    charset
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_accept_valid_length() {
        assert!(is_valid_length(16));
    }

    #[test]
    fn should_accept_minimum_length() {
        assert!(is_valid_length(8));
    }

    #[test]
    fn should_reject_invalid_length() {
        assert!(!is_valid_length(0));
        assert!(!is_valid_length(6));
        assert!(!is_valid_length(7));
    }

    #[test]
    fn should_build_only_lowercase() {
        let charset = build_charset(&PasswordOptions {
            length: 8, // tamanho de exemplo
            lowercase: true,
            uppercase: false,
            digits: false,
            symbols: false,
        });
        assert_eq!(charset, LOWERCASE);
    }

    #[test]
    fn should_build_only_uppercase() {
        let charset = build_charset(&PasswordOptions {
            length: 8,
            lowercase: false,
            uppercase: true,
            digits: false,
            symbols: false,
        });
        assert_eq!(charset, UPPERCASE);
    }

    #[test]
    fn should_build_only_digits() {
        let charset = build_charset(&PasswordOptions {
            length: 8,
            lowercase: false,
            uppercase: false,
            digits: true,
            symbols: false,
        });
        assert_eq!(charset, DIGITS);
    }

    #[test]
    fn should_build_only_symbols() {
        let charset = build_charset(&PasswordOptions {
            length: 8,
            lowercase: false,
            uppercase: false,
            digits: false,
            symbols: true,
        });
        assert_eq!(charset, SYMBOLS);
    }

    #[test]
    fn should_build_lowercase_digits() {
        let expected = [LOWERCASE, DIGITS].concat();
        let charset = build_charset(&PasswordOptions {
            length: 8,
            lowercase: true,
            uppercase: false,
            digits: true,
            symbols: false,
        });
        assert_eq!(charset, expected);
    }

    #[test]
    fn should_build_all() {
        let expected = [LOWERCASE, UPPERCASE, DIGITS, SYMBOLS].concat();
        let charset = build_charset(&PasswordOptions {
            length: 8,
            lowercase: true,
            uppercase: true,
            digits: true,
            symbols: true,
        });
        assert_eq!(charset, expected);
    }

    #[test]
    fn should_return_empty() {
        let charset = build_charset(&PasswordOptions {
            length: 8,
            lowercase: false,
            uppercase: false,
            digits: false,
            symbols: false,
        });

        assert!(charset.is_empty());
    }
}
