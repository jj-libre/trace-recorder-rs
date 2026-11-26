use std::env;
use std::fs::File;
use std::path::PathBuf;

/// Creates the linker script Bern's `new_process!` appends its sections to.
/// The script runs on every build, so that it starts empty.
fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rustc-link-search={}", out.display());
    File::create(out.join("bern_user.x")).unwrap();
    println!("cargo:rerun-if-changed=bern_user.x");
}
