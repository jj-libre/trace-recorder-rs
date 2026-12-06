//! Builds TraceRecorder and generates its bindings.

use std::env;
use std::path::{Path, PathBuf};
use std::process;

const CONFIG_VAR: &str = "TRACE_RECORDER_CONFIG";

fn main() {
    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let csrc = manifest_dir.join("csrc");
    let vendor = manifest_dir.join("vendor").join("TraceRecorderSource");

    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed={}", csrc.display());
    println!("cargo::rerun-if-changed={}", vendor.display());
    println!("cargo::rerun-if-env-changed={CONFIG_VAR}");
    println!("cargo::rerun-if-env-changed=DOCS_RS");

    assert!(
        vendor.join("include").join("trcRecorder.h").exists(),
        "TraceRecorder sources not found at {}; run `git submodule update --init`",
        vendor.display()
    );

    let upstream_kernel_port = vendor.join("kernelports").join("BareMetal");
    let custom_kernel_port = csrc.join("kernelports").join("baremetal");
    let custom_stream_port = csrc.join("streamports").join("rust");
    let include_dirs = [
        csrc.join("config"),
        custom_kernel_port.join("config"),
        custom_stream_port.join("config"),
        csrc.join("include"),
        custom_stream_port.join("include"),
        vendor.join("include"),
        upstream_kernel_port.join("include"),
    ];

    let mut sources = c_files(&vendor);
    sources.push(upstream_kernel_port.join("trcKernelPort.c"));
    sources.push(custom_stream_port.join("trcStreamPort.c"));
    sources.push(csrc.join("src").join("trc_rs_shim.c"));

    // trcConfig.h includes the user's header through this macro.
    let config_header = env::var_os(CONFIG_VAR).map(|header| {
        let header = PathBuf::from(header);
        if !header.is_absolute() {
            fail(&format!(
                "{CONFIG_VAR}={}: must be an absolute path; in .cargo/config.toml, use \
                 `{{ value = \"...\", relative = true }}`",
                header.display()
            ));
        }
        let Some(path) = header.to_str().filter(|path| !path.contains('"')) else {
            fail(&format!(
                "{CONFIG_VAR}={}: the path must be valid UTF-8 without `\"`",
                header.display()
            ));
        };
        println!("cargo::rerun-if-changed={path}");
        let path = if cfg!(windows) {
            path.replace('\\', "/")
        } else {
            path.to_owned()
        };
        format!("\"{path}\"")
    });

    // docs.rs has no C compiler for embedded targets, and the docs only need
    // the bindings.
    if env::var_os("DOCS_RS").is_none() {
        let mut build = cc::Build::new();
        build.files(&sources).includes(&include_dirs);
        if let Some(header) = &config_header {
            build.define("TRC_RS_CONFIG_HEADER", header.as_str());
        }
        build.compile("tracerecorder");
    }

    // The host's system headers don't fit other targets, and clang's own
    // headers cover what the recorder includes.
    let cross = env::var_os("TARGET") != env::var_os("HOST");

    bindgen::Builder::default()
        .header(csrc.join("include").join("wrapper.h").to_string_lossy())
        .clang_args(
            include_dirs
                .iter()
                .map(|dir| format!("-I{}", dir.display())),
        )
        .clang_args(
            config_header
                .iter()
                .map(|header| format!("-DTRC_RS_CONFIG_HEADER={header}")),
        )
        .use_core()
        .ctypes_prefix("core::ffi")
        .rust_edition(bindgen::RustEdition::Edition2024)
        .layout_tests(false)
        .clang_macro_fallback()
        .clang_macro_fallback_build_dir(&out_dir)
        // Upstream's API, plus the shim and the symbols defined by Rust.
        .allowlist_function("xTrace.*|trc_rs_.*")
        .allowlist_type("Trace.*|traceResult")
        .allowlist_var("TRC_.*|TRACE_KERNEL_VERSION|PSF_EVENT_.*")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .detect_include_paths(!cross)
        .generate()
        .expect("failed to generate TraceRecorder bindings")
        .write_to_file(out_dir.join("bindings.rs"))
        .expect("failed to write TraceRecorder bindings");
}

fn c_files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", dir.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "c"))
        .collect();
    files.sort();
    files
}

fn fail(message: &str) -> ! {
    eprintln!("error: {message}");
    process::exit(1);
}
