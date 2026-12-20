const RED: &str = "\x1b[1;91m";
const CYAN: &str = "\x1b[1;36m";
const RESET: &str = "\x1b[0m";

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
