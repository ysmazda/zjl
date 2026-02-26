use std::path::PathBuf;
use std::process::Command;

fn zjl_bin() -> PathBuf {
    let mut path = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    path.push("zjl");
    path
}

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

#[test]
fn binary_exists() {
    let bin = zjl_bin();
    assert!(bin.exists(), "zjl binary not found: {:?}", bin);
}

#[test]
fn help_flag() {
    let output = Command::new(zjl_bin())
        .arg("--help")
        .output()
        .expect("failed to run zjl");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("zjl"));
    assert!(output.status.success());
}

#[test]
fn nonexistent_file() {
    let output = Command::new(zjl_bin())
        .arg("/nonexistent/file.json")
        .output()
        .expect("failed to run zjl");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("file not found"));
}

#[test]
fn stdin_json_flag() {
    let output = Command::new(zjl_bin())
        .args(["--json", "--help"])
        .output()
        .expect("failed to run zjl");
    assert!(output.status.success());
}

#[test]
fn fixture_files_exist() {
    let dir = fixtures_dir();
    let expected = [
        "sample.json",
        "sample.json.gz",
        "sample.json.xz",
        "sample.json.zst",
        "sample.jsonl",
        "sample.jsonl.gz",
        "sample.jsonl.xz",
        "sample.jsonl.zst",
        "sample.txt",
        "sample.txt.gz",
    ];
    for name in expected {
        let path = dir.join(name);
        assert!(path.exists(), "fixture not found: {:?}", path);
    }
}
