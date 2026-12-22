const RED: &str = "\x1b[1;91m";
const CYAN: &str = "\x1b[1;36m";
const RESET: &str = "\x1b[0m";
const GREEN: &str = "\x1b[1;92m";
const BOLD: &str = "\x1b[1m";
const DIM_ITALIC: &str = "\x1b[2;3m";

pub fn print_success(password: &[u8]) {
    println!();
    println!("{GREEN}  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━{RESET}");
    println!();
    println!("{GREEN}              FLY, YOU FOOLS!{RESET}");
    println!();
    println!("{GREEN}  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━{RESET}");
    println!();

    println!(
        "  {CYAN}Password:{RESET}  {BOLD}{}{RESET}",
        String::from_utf8_lossy(password)
    );

    println!("  {CYAN}Length:{RESET}    {} characters", password.len());

    println!();
    println!("  {DIM_ITALIC}Keep it secret. Keep it safe.{RESET}");
    println!();
}

fn print_banner() {
    eprintln!();
    eprintln!("{RED}  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━{RESET}");
    eprintln!();
    eprintln!("{RED}           YOU SHALL NOT PASS!{RESET}");
    eprintln!();
    eprintln!("{RED}  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━{RESET}");
    eprintln!();
}

pub fn print_error(message: &str, help: &str) {
    print_banner();
    eprintln!("  {RED}error:{RESET} {message}");
    eprintln!("   {CYAN}help:{RESET} {help}");
    eprintln!();
}
