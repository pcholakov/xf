//! Builds the store as a static library, with the `blood` on the path.

use std::env;
use std::path::Path;
use std::process::Command;

fn main() {
    let out = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    let library = Path::new(&out).join("libxf_embed.a");
    let mut build = Command::new("blood");
    build
        .current_dir("../..")
        .args(["build", "xf.embed", "--release", "--emit", "staticlib"]);
    // `address`, `thread` or `undefined`. The host must then link with clang and the same
    // sanitizer.
    match env::var("XF_SANITIZER").as_deref() {
        Ok("address") => drop(build.arg("--asan")),
        Ok("thread") => drop(build.arg("--tsan")),
        Ok("undefined") => drop(build.arg("--ubsan")),
        Ok(other) => panic!("unknown XF_SANITIZER: {other}"),
        Err(_) => {}
    }
    let status = build
        .arg("-o")
        .arg(&library)
        .status()
        .expect("blood is on the path");
    assert!(status.success(), "blood build failed");
    println!("cargo:rustc-link-search=native={out}");
    println!("cargo:rustc-link-lib=static=xf_embed");
    println!("cargo:rerun-if-env-changed=XF_SANITIZER");
    for sources in ["../..", "../../disk", ".."] {
        for entry in std::fs::read_dir(sources).expect("the sources are there") {
            let path = entry.expect("a readable entry").path();
            if path.extension().is_some_and(|e| e == "blood") {
                println!("cargo:rerun-if-changed={}", path.display());
            }
        }
    }
}
