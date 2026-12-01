//! Sets `cortex_m` on bare-metal Cortex-M targets, which Rust has no cfg for.

use std::env;

fn main() {
    println!("cargo::rustc-check-cfg=cfg(cortex_m)");
    let target = env::var("TARGET").unwrap();
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    if is_cortex_m(&target, &os) {
        println!("cargo::rustc-cfg=cortex_m");
    }
}

/// The M-profile architectures; other Thumb targets, such as `thumbv4t`, are
/// not Cortex-M.
const CORTEX_M: [&str; 4] = ["thumbv6m-", "thumbv7m-", "thumbv7em-", "thumbv8m."];

fn is_cortex_m(target: &str, os: &str) -> bool {
    os == "none" && CORTEX_M.iter().any(|prefix| target.starts_with(prefix))
}
