use std::{env, path::PathBuf};

fn main() {
    println!("cargo::rerun-if-env-changed=LOADER_LDSCRIPT");

    let ld = env::var("LOADER_LDSCRIPT").expect("set LOADER_LDSCRIPT to the board's linker script");
    let ld = PathBuf::from(ld);

    let ld = ld
        .canonicalize()
        .unwrap_or_else(|e| panic!("LOADER_LDSCRIPT={}: {e}", ld.display()));

    println!("cargo::rustc-link-arg=-T{}", ld.display());
    println!("cargo::rerun-if-changed={}", ld.display());
}
