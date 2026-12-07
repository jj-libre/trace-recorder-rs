//! Checks trace-recorder with a configuration header.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn check(name: &str, content: &str) -> Output {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    Command::new(cargo)
        .args(["check", "--lib", "--quiet"])
        .arg("--manifest-path")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .arg("--target-dir")
        .arg(dir.join("config-check").join(name))
        .env("TRACE_RECORDER_CONFIG", header(dir, name, content))
        .output()
        .unwrap()
}

fn header(dir: &Path, name: &str, content: &str) -> PathBuf {
    let dir = dir.join("config-check-headers");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    if fs::read_to_string(&path).ok().as_deref() != Some(content) {
        fs::write(&path, content).unwrap();
    }
    path
}

#[track_caller]
fn assert_fails_with(output: &Output, message: &str) {
    assert!(!output.status.success(), "the check succeeded");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(message),
        "expected {message:?} in:\n{stderr}"
    );
}

#[test]
fn test_rejects_custom_allocation() {
    let output = check(
        "custom.h",
        "#define TRC_CFG_RECORDER_BUFFER_ALLOCATION TRC_RECORDER_BUFFER_ALLOCATION_CUSTOM\n",
    );

    assert_fails_with(&output, "needs static recorder allocation");
}

#[test]
fn test_rejects_dynamic_allocation() {
    let output = check(
        "dynamic.h",
        "#define TRC_CFG_RECORDER_BUFFER_ALLOCATION TRC_RECORDER_BUFFER_ALLOCATION_DYNAMIC\n",
    );

    assert_fails_with(&output, "needs static recorder allocation");
}

#[test]
fn test_rejects_recorder_data_without_initial_value() {
    let output = check("no_data_init.h", "#define TRC_CFG_RECORDER_DATA_INIT 0\n");

    assert_fails_with(&output, "needs TRC_CFG_RECORDER_DATA_INIT 1");
}

#[test]
fn test_rejects_multiple_cores() {
    let output = check(
        "two_cores.h",
        "#define TRC_CFG_CORE_COUNT 2\n#define TRC_CFG_GET_CURRENT_CORE() 0\n",
    );

    assert_fails_with(&output, "needs TRC_CFG_CORE_COUNT 1");
}

#[test]
fn test_disabled_recorder_accepts_any_allocation() {
    let output = check(
        "disabled_custom.h",
        "#define TRC_CFG_USE_TRACEALYZER_RECORDER 0\n\
         #define TRC_CFG_RECORDER_BUFFER_ALLOCATION TRC_RECORDER_BUFFER_ALLOCATION_CUSTOM\n",
    );

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
