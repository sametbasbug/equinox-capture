use std::{env, path::PathBuf, process::Command};

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
            Ok("aarch64") => "arm64",
            Ok("x86_64") => "x86_64",
            _ => panic!("unsupported macOS target"),
        };
        let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
        let mut objects = Vec::new();
        let archive = output.join("libcapture_startup.a");
        for name in ["macos_startup", "macos_window_pick", "macos_pin"] {
            let source = format!("src/{name}.m");
            let object = output.join(format!("{name}.o"));
            println!("cargo:rerun-if-changed={source}");
            assert!(
                Command::new("xcrun")
                    .args([
                        "--sdk",
                        "macosx",
                        "clang",
                        "-arch",
                        arch,
                        "-mmacosx-version-min=14.0",
                        "-c",
                        &source,
                        "-o"
                    ])
                    .arg(&object)
                    .status()
                    .expect("run clang")
                    .success(),
                "could not compile {name}"
            );
            objects.push(object);
        }
        assert!(
            Command::new("xcrun")
                .args(["--sdk", "macosx", "libtool", "-static", "-o"])
                .arg(archive)
                .args(objects)
                .status()
                .expect("run libtool")
                .success(),
            "could not archive macOS helpers"
        );
        println!("cargo:rustc-link-search=native={}", output.display());
        println!("cargo:rustc-link-lib=static=capture_startup");
        println!("cargo:rustc-link-lib=framework=ServiceManagement");
        println!("cargo:rustc-link-lib=framework=Foundation");
        println!("cargo:rustc-link-lib=framework=AppKit");
        println!("cargo:rustc-link-lib=framework=CoreGraphics");
    }
    tauri_build::build()
}
