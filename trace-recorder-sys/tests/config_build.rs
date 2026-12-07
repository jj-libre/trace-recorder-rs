//! Builds trace-recorder-sys with a configuration header.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn build(config: &str) -> Output {
    command(config).output().unwrap()
}

fn command(config: &str) -> Command {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut command = Command::new(cargo);
    command
        .args(["build", "--quiet", "--message-format=json"])
        .arg("--manifest-path")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .arg("--target-dir")
        .arg(Path::new(env!("CARGO_TARGET_TMPDIR")).join("config-build"))
        .env("TRACE_RECORDER_CONFIG", config)
        // A default that precedes the user's header would be redefined by it.
        .env("BINDGEN_EXTRA_CLANG_ARGS", "-Werror=macro-redefined");
    command
}

fn build_without_c_compiler(docs_rs: bool) -> Output {
    let path = header("no_c_compiler.h", "");
    let mut command = command(path.to_str().unwrap());
    command.env("CC", "trc-rs-missing-cc");
    if docs_rs {
        command.env("DOCS_RS", "1");
    }
    command.output().unwrap()
}

fn header(name: &str, content: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("config-headers");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    fs::write(&path, content).unwrap();
    path
}

#[track_caller]
fn assert_succeeds(output: &Output) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[track_caller]
fn assert_fails_with(output: &Output, message: &str) {
    assert!(!output.status.success(), "the build succeeded");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(message),
        "expected {message:?} in:\n{stderr}"
    );
}

fn bindings(output: &Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let message = stdout
        .lines()
        .find(|line| {
            line.contains(r#""reason":"build-script-executed""#)
                && line.contains("trace-recorder-sys")
        })
        .expect("no build script message");
    let out_dir = message
        .split_once(r#""out_dir":""#)
        .and_then(|(_, rest)| rest.split_once('"'))
        .expect("no out_dir in the build script message")
        .0
        .replace(r"\\", r"\");
    fs::read_to_string(Path::new(&out_dir).join("bindings.rs")).unwrap()
}

#[test]
fn test_header_with_upstream_include_guard_sets_options() {
    let path = header(
        "valid.h",
        "#ifndef TRC_CONFIG_H\n#define TRC_CONFIG_H\n\
         #define TRC_CFG_ENTRY_SLOTS 16\n\
         #define TRC_CFG_CPU_CLOCK_HZ 1000\n\
         #define TRC_CFG_STREAM_PORT_INTERNAL_BUFFER_SIZE 1024\n\
         #endif\n",
    );

    let output = build(path.to_str().unwrap());

    assert_succeeds(&output);
    let bindings = bindings(&output);
    for constant in [
        "TRC_CFG_ENTRY_SLOTS: u32 = 16;",
        "TRC_CFG_CPU_CLOCK_HZ: u32 = 1000;",
        "TRC_CFG_STREAM_PORT_INTERNAL_BUFFER_SIZE: u32 = 1024;",
    ] {
        assert!(bindings.contains(constant), "missing {constant}");
    }
}

#[test]
fn test_c_build_includes_header_before_bindgen() {
    let path = header("error.h", "#error \"config header reached\"\n");

    let output = build(path.to_str().unwrap());

    assert_fails_with(&output, "config header reached");
    assert!(
        !String::from_utf8_lossy(&output.stderr)
            .contains("failed to generate TraceRecorder bindings"),
        "only bindgen saw the header"
    );
}

#[test]
fn test_builds_with_recorder_disabled() {
    let path = header("disabled.h", "#define TRC_CFG_USE_TRACEALYZER_RECORDER 0\n");

    let output = build(path.to_str().unwrap());

    assert_succeeds(&output);
}

#[test]
fn test_builds_without_isr_tracing() {
    let path = header(
        "no_isr_tracing.h",
        "#define TRC_CFG_INCLUDE_ISR_TRACING 0\n",
    );

    let output = build(path.to_str().unwrap());

    assert_succeeds(&output);
}

#[test]
fn test_builds_without_user_events() {
    let path = header(
        "no_user_events.h",
        "#define TRC_CFG_INCLUDE_USER_EVENTS 0\n",
    );

    let output = build(path.to_str().unwrap());

    assert_succeeds(&output);
}

#[test]
fn test_builds_without_heaps() {
    let path = header("no_heaps.h", "#define TRC_USE_HEAPS 0\n");

    let output = build(path.to_str().unwrap());

    assert_succeeds(&output);
}

#[test]
fn test_builds_with_trace_asserts() {
    let path = header("trace_asserts.h", "#define TRC_CFG_USE_TRACE_ASSERT 1\n");

    let output = build(path.to_str().unwrap());

    assert_succeeds(&output);
}

#[test]
fn test_docs_rs_build_needs_no_c_compiler() {
    let output = build_without_c_compiler(true);

    assert_succeeds(&output);
}

#[test]
fn test_build_without_c_compiler_fails() {
    let output = build_without_c_compiler(false);

    assert!(!output.status.success(), "the build succeeded");
}

#[test]
fn test_rejects_relative_path() {
    let output = build("trc_config.h");

    assert_fails_with(&output, "must be an absolute path");
}

#[test]
fn test_builds_with_most_cores() {
    let path = header(
        "most_cores.h",
        "#define TRC_CFG_CORE_COUNT 14\n#define TRC_CFG_GET_CURRENT_CORE() 0\n",
    );

    let output = build(path.to_str().unwrap());

    assert_succeeds(&output);
}

#[test]
fn test_rejects_multiple_cores_without_core_getter() {
    let path = header("no_core_getter.h", "#define TRC_CFG_CORE_COUNT 2\n");

    let output = build(path.to_str().unwrap());

    assert_fails_with(
        &output,
        "TRC_CFG_CORE_COUNT above 1 needs TRC_CFG_GET_CURRENT_CORE()",
    );
}

#[test]
fn test_rejects_no_cores() {
    let path = header("no_cores.h", "#define TRC_CFG_CORE_COUNT 0\n");

    let output = build(path.to_str().unwrap());

    assert_fails_with(&output, "TRC_CFG_CORE_COUNT must be from 1 to 14");
}

#[test]
fn test_rejects_too_many_cores() {
    let path = header("too_many_cores.h", "#define TRC_CFG_CORE_COUNT 15\n");

    let output = build(path.to_str().unwrap());

    assert_fails_with(&output, "TRC_CFG_CORE_COUNT must be from 1 to 14");
}
