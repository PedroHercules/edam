use rand::seq::IndexedRandom;

pub const MIN_PASS_LENGTH: usize = 8;
pub const MAX_PASS_LENGTH: usize = 16;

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

#[derive(Debug)]
pub enum PasswordError {
    InvalidLength(usize),
    EmptyCharset,
}

pub fn generate(options: PasswordOptions) -> Result<Vec<u8>, PasswordError> {
    if !is_valid_length(options.length) {
        return Err(PasswordError::InvalidLength(options.length));
    }

    let options = resolve_options(options);
    let charset = build_charset(&options);

    loop {
        let candidate = generate_candidate(&charset, options.length)?;

        if matches_policy(&candidate, &options) {
            return Ok(candidate);
        }
    }
}

pub fn is_valid_length(length: usize) -> bool {
    (MIN_PASS_LENGTH..=MAX_PASS_LENGTH).contains(&length)
}

fn resolve_options(options: PasswordOptions) -> PasswordOptions {
    if options.lowercase || options.uppercase || options.digits || options.symbols {
        return options;
    }

    PasswordOptions {
        lowercase: true,
        uppercase: true,
        digits: true,
        symbols: true,
        ..options
    }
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

fn generate_candidate(charset: &[u8], length: usize) -> Result<Vec<u8>, PasswordError> {
    if charset.is_empty() {
        return Err(PasswordError::EmptyCharset);
    }

    let mut rng = rand::rng();

    let mut password: Vec<u8> = Vec::with_capacity(length);

    for _ in 0..length {
        let value = charset
            .choose(&mut rng)
            .ok_or(PasswordError::EmptyCharset)?;

        password.push(*value);
    }

    Ok(password)
}

fn matches_policy(password: &[u8], options: &PasswordOptions) -> bool {
    let mut categories: [(bool, &[u8]); 4] = [
        (options.lowercase, LOWERCASE),
        (options.uppercase, UPPERCASE),
        (options.digits, DIGITS),
        (options.symbols, SYMBOLS),
    ];

    for (enabled, category) in &mut categories {
        if !*enabled {
            continue;
        }

        let mut found = false;

        for byte in password {
            if category.contains(byte) {
                found = true;
                break;
            }
        }

        if !found {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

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

    #[test]
    fn should_enable_all_categories_when_none_are_provided() {
        let options = resolve_options(PasswordOptions {
            length: 8,
            lowercase: false,
            uppercase: false,
            digits: false,
            symbols: false,
        });

        assert!(options.lowercase);
        assert!(options.uppercase);
        assert!(options.digits);
        assert!(options.symbols);
    }

    #[test]
    fn should_generate_candidate_with_requested_length() {
        let password =
            generate_candidate(b"ABCDE", 8).expect("Expected a valid password candidate");
        assert_eq!(password.len(), 8);
    }

    #[test]
    fn should_only_contain_allowed_characters() {
        let charset = b"abc123";
        let password =
            generate_candidate(charset, 16).expect("Expected a valid password candidate");

        for byte in &password {
            assert!(charset.contains(byte));
        }
    }

    #[test]
    fn should_return_error_when_charset_is_empty() {
        let charset = b"";
        let result = generate_candidate(charset, 16);

        assert_matches!(result, Err(PasswordError::EmptyCharset));
    }

    #[test]
    fn should_generate_candidate_with_single_character_charset() {
        let charset = b"A";
        let password = generate_candidate(charset, 8).expect("Expected a valid password candidate");

        assert_eq!(password, b"AAAAAAAA");
    }

    #[test]
    fn should_match_lowercase_and_digits() {
        let options = PasswordOptions {
            length: 8,
            lowercase: true,
            uppercase: false,
            digits: true,
            symbols: false,
        };

        let password = b"teste123";

        let is_valid = matches_policy(password, &options);

        assert!(is_valid);
    }

    #[test]
    fn should_match_all_required_categories() {
        let options = PasswordOptions {
            length: 9,
            lowercase: true,
            uppercase: true,
            digits: true,
            symbols: true,
        };

        let password = b"Teste123@";

        let is_valid = matches_policy(password, &options);

        assert!(is_valid);
    }

    #[test]
    fn should_reject_password_without_lowercase() {
        let options = PasswordOptions {
            length: 9,
            lowercase: true,
            uppercase: true,
            digits: true,
            symbols: true,
        };

        let password = b"TESTE1234@";

        let is_valid = matches_policy(password, &options);

        assert!(!is_valid);
    }

    #[test]
    fn should_reject_password_without_uppercase() {
        let options = PasswordOptions {
            length: 9,
            lowercase: true,
            uppercase: true,
            digits: true,
            symbols: true,
        };

        let password = b"TESTE1234@";

        let is_valid = matches_policy(password, &options);

        assert!(!is_valid);
    }

    #[test]
    fn should_reject_password_without_symbols() {
        let options = PasswordOptions {
            length: 9,
            lowercase: true,
            uppercase: true,
            digits: true,
            symbols: true,
        };

        let password = b"Teste1234";

        let is_valid = matches_policy(password, &options);

        assert!(!is_valid);
    }
}
