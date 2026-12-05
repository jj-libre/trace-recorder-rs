//! Sets `cortex_m` on bare-metal Cortex-M targets, which Rust has no cfg for,
//! and `itm` on those with an ITM.

use std::env;

fn main() {
    println!("cargo::rustc-check-cfg=cfg(cortex_m, itm)");
    let target = env::var("TARGET").unwrap();
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    if is_any(&CORTEX_M, &target, &os) {
        println!("cargo::rustc-cfg=cortex_m");
    }
    if is_any(&ITM, &target, &os) {
        println!("cargo::rustc-cfg=itm");
    }
}

/// The M-profile architectures; other Thumb targets, such as `thumbv4t`, are
/// not Cortex-M.
const CORTEX_M: [&str; 4] = ["thumbv6m-", "thumbv7m-", "thumbv7em-", "thumbv8m."];

/// The M-profile architectures with an ITM: ARMv7-M and ARMv8-M Mainline.
const ITM: [&str; 3] = ["thumbv7m-", "thumbv7em-", "thumbv8m.main-"];

fn is_any(prefixes: &[&str], target: &str, os: &str) -> bool {
    os == "none" && prefixes.iter().any(|prefix| target.starts_with(prefix))
}
