//! Builds the store as a static library, with the `blood` on the path.

use std::env;
use std::path::Path;
use std::process::Command;

fn main() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
    // Blood refuses to build in a new clone without the package that tests use. This gets it once,
    // and the build says so if it could not.
    let _ = Command::new("blood")
        .current_dir(root)
        .args(["pkg", "fetch"])
        .output();
    let out = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    let library = Path::new(&out).join("libxf_embed.a");
    let mut build = Command::new("blood");
    build
        .current_dir(root)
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
        .expect("`blood` must be on the path: see README.md");
    assert!(status.success(), "blood build failed");
    println!("cargo:rustc-link-search=native={out}");
    println!("cargo:rustc-link-lib=static=xf_embed");
    println!("cargo:rerun-if-env-changed=XF_SANITIZER");
    for sources in ["..", "../disk", "../embed"] {
        for entry in std::fs::read_dir(sources).expect("the sources are there") {
            let path = entry.expect("a readable entry").path();
            if path.extension().is_some_and(|e| e == "blood") {
                println!("cargo:rerun-if-changed={}", path.display());
            }
        }
    }
}
