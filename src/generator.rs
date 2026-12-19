const MIN_PASS_LENGTH: usize = 8;

pub fn generate() {
    println!("Genereting password...");
}

pub fn is_valid_length(length: usize) -> bool {
    length >= MIN_PASS_LENGTH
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
}
