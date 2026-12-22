use std::process::Command;

#[test]
fn should_execute_forge_command() {
    let output = Command::new(env!("CARGO_BIN_EXE_edam"))
        .arg("forge")
        .output()
        .expect("Failed to execute edam");

    println!("{output:?}");
}
