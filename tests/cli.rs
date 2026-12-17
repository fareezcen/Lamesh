use std::process::Command;
#[test]
fn explains_known_and_rejects_unknown_codes() {
    let binary = env!("CARGO_BIN_EXE_lamesh");
    let known = Command::new(binary)
        .args(["explain", "E0501"])
        .output()
        .unwrap();
    assert!(known.status.success());
    assert!(String::from_utf8(known.stdout).unwrap().contains("zero"));
    let unknown = Command::new(binary)
        .args(["explain", "E9999"])
        .output()
        .unwrap();
    assert!(!unknown.status.success());
    assert!(String::from_utf8(unknown.stderr).unwrap().contains("E9999"));
}
