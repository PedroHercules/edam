use you_shall_not_pass::generator::{PasswordOptions, generate};

fn main() {
    let options = PasswordOptions {
        length: 8,
        lowercase: true,
        uppercase: true,
        digits: true,
        symbols: true,
    };

    generate(&options);
}
