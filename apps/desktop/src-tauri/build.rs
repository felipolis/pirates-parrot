//! Prepares what goes into the installers: Tauri's generated code and the
//! speech engine's libraries.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// Where the bundler finds the libraries, as named in `tauri.windows.conf.json`
/// and `tauri.linux.conf.json`.
const LIBRARIES: &str = "engine-libs";

fn main() {
    // tauri-build embeds `icons/icon.ico` as the Windows executable resource, which
    // is also where windows and the tray take their icon from, but it only asks to
    // rerun when the configuration changes. Track the icons too, so regenerating
    // them never leaves a stale icon in the binary.
    println!("cargo::rerun-if-changed=icons");
    println!("cargo::rerun-if-changed=build.rs");

    stage_libraries().expect("the speech engine's libraries could not be prepared");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        // The packages install the libraries there; see `tauri.linux.conf.json`.
        println!("cargo::rustc-link-arg-bins=-Wl,-rpath,$ORIGIN/../lib/pirates-parrot");
    }
    tauri_build::build();
}

/// Copies the libraries the app loads when it starts to [`LIBRARIES`]. There
/// are none where the engine is part of the executable, as on macOS.
///
/// Only release builds do it, because installers are made from them: a debug
/// build would replace the libraries, and Cargo would not know that the release
/// build has to put them back. It only needs the folder to exist.
fn stage_libraries() -> io::Result<()> {
    let destination = Path::new(LIBRARIES);
    if env::var("PROFILE").as_deref() != Ok("release") {
        return fs::create_dir_all(destination);
    }

    let mut sources = Vec::new();
    for variable in ["DEP_PARROT_CORE_RUNTIME_DIR", "DEP_PARROT_CORE_MODULE_DIR"] {
        println!("cargo::rerun-if-env-changed={variable}");
        sources.extend(env::var_os(variable).map(PathBuf::from));
    }
    if sources.is_empty() {
        return Ok(());
    }
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        sources.push(visual_cpp_runtime()?);
    }

    // Start over, so a library that no longer exists is never shipped.
    if destination.exists() {
        fs::remove_dir_all(destination)?;
    }
    fs::create_dir(destination)?;
    for source in sources {
        println!("cargo::rerun-if-changed={}", source.display());
        let libraries = libraries_in(&source)?;
        assert!(
            !libraries.is_empty(),
            "there are no libraries in {}",
            source.display()
        );
        for library in libraries {
            // Follows links, so what ships is always the library itself.
            fs::copy(source.join(&library), destination.join(&library))?;
        }
    }
    Ok(())
}

/// Names of the libraries in `dir`.
///
/// On Linux a library goes by several names that lead to the same file:
/// `libggml.so`, `libggml.so.0` and `libggml.so.0.9.4`. Programs ask for the
/// shortest one with a version, or for the bare one if no other exists.
fn libraries_in(dir: &Path) -> io::Result<Vec<String>> {
    let mut chosen: BTreeMap<String, String> = BTreeMap::new();
    for entry in fs::read_dir(dir)? {
        let Ok(name) = entry?.file_name().into_string() else {
            continue;
        };
        let library = if name.ends_with(".dll") {
            name.clone()
        } else if let Some((library, _)) = name.split_once(".so") {
            library.to_owned()
        } else {
            continue;
        };
        let preference = |name: &str| (name.ends_with(".so"), name.len());
        chosen
            .entry(library)
            .and_modify(|current| {
                if preference(&name) < preference(current) {
                    current.clone_from(&name);
                }
            })
            .or_insert(name);
    }
    Ok(chosen.into_values().collect())
}

/// The folder with Visual C++'s own libraries, which the engine needs and not
/// every computer has. They come with the compiler that built the engine.
fn visual_cpp_runtime() -> io::Result<PathBuf> {
    let missing = || {
        io::Error::other(
            "Visual C++'s redistributable libraries were not found; \
             add them in the Visual Studio Installer",
        )
    };
    let compiler = cc::windows_registry::find_tool("x86_64", "cl.exe").ok_or_else(missing)?;
    // The compiler is in VC/Tools/MSVC/<version>/bin/Hostx64/x64, and its
    // libraries in VC/Redist/MSVC/<version>/x64/Microsoft.VC<number>.CRT.
    let visual_cpp = compiler.path().ancestors().nth(7).ok_or_else(missing)?;
    let mut found = Vec::new();
    for version in fs::read_dir(visual_cpp.join("Redist").join("MSVC"))? {
        let Ok(folders) = fs::read_dir(version?.path().join("x64")) else {
            continue;
        };
        for folder in folders {
            let path = folder?.path();
            if path.extension().is_some_and(|extension| extension == "CRT") {
                found.push(path);
            }
        }
    }
    found.into_iter().max().ok_or_else(missing)
}
