use std::env;
use std::fs::File;
use std::path::PathBuf;

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rustc-link-search={}", out.display());
    // Bern's `new_process!` appends its sections, so the script starts empty
    // on every build.
    File::create(out.join("bern_user.x")).unwrap();
    println!("cargo:rerun-if-changed=bern_user.x");
}
