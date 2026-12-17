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
#[test]
fn diagnostics_include_unicode_source_context() {
    let path = std::env::temp_dir().join(format!("lamesh-cli-{}-unicode.lmsh", std::process::id()));
    std::fs::write(&path, "fn main() {\n  print(猫);\n}\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_lamesh"))
        .arg("check")
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("E0200"));
    assert!(stderr.contains(":2:9"));
    assert!(stderr.contains("2 |   print(猫);"));
}
#[test]
fn diagnostics_include_secondary_label_and_help() {
    let path =
        std::env::temp_dir().join(format!("lamesh-cli-{}-duplicate.lmsh", std::process::id()));
    std::fs::write(
        &path,
        "fn main() {\n let nama: I64 = 1;\n let nama: I64 = 2;\n}\n",
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_lamesh"))
        .arg("check")
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(path).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success());
    assert!(stderr.contains("E0202"));
    assert!(stderr.contains(":2:6: first declared here"));
    assert!(stderr.contains("help: choose a different binding name"));
}
