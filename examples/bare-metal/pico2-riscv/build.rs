use std::path::PathBuf;

/// Puts rp235x-hal's RISC-V linker script where the linker finds it.
fn main() {
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    println!("cargo:rustc-link-search={}", out.display());
    std::fs::write(out.join("rp235x_riscv.x"), include_bytes!("rp235x_riscv.x")).unwrap();
    println!("cargo:rerun-if-changed=rp235x_riscv.x");
}
