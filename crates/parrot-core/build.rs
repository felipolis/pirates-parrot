//! Tells the crates that build an app out of this one where the speech
//! engine's libraries are, and links what the engine needs on macOS.

use std::env;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");

    // Cargo hands a library's metadata only to the crates that depend on it
    // directly, so it is passed on here. Both are missing where the engine is
    // part of the executable, as on macOS.
    for key in ["RUNTIME_DIR", "MODULE_DIR"] {
        let variable = format!("DEP_TRANSCRIBE_CPP_{key}");
        println!("cargo::rerun-if-env-changed={variable}");
        if let Ok(dir) = env::var(&variable) {
            println!("cargo::metadata={key}={dir}");
        }
    }

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        link_clang_runtime();
    }
}

/// The engine checks at run time which version of macOS it is on, through a
/// function that lives in clang's own runtime library. Rust does not link it.
fn link_clang_runtime() {
    let output = std::process::Command::new("clang")
        .arg("--print-resource-dir")
        .output()
        .expect("clang comes with Xcode's command line tools, which building on macOS requires");
    let resources = String::from_utf8(output.stdout).expect("clang prints its paths as UTF-8");
    println!(
        "cargo::rustc-link-search=native={}/lib/darwin",
        resources.trim()
    );
    println!("cargo::rustc-link-lib=static=clang_rt.osx");
}
