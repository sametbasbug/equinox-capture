use std::{env, path::PathBuf, process::Command};

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
            Ok("aarch64") => "arm64", Ok("x86_64") => "x86_64", _ => panic!("unsupported macOS target"),
        };
        let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
        let object = output.join("macos_startup.o");
        let pick = output.join("macos_window_pick.o");
        let archive = output.join("libcapture_startup.a");
        println!("cargo:rerun-if-changed=src/macos_startup.m");
        assert!(Command::new("xcrun").args(["--sdk", "macosx", "clang", "-arch", arch,
            "-mmacosx-version-min=14.0", "-c", "src/macos_startup.m", "-o"])
            .arg(&object).status().expect("run clang").success(), "could not compile login item");
        println!("cargo:rerun-if-changed=src/macos_window_pick.m");
        assert!(Command::new("xcrun").args(["--sdk", "macosx", "clang", "-arch", arch,
            "-mmacosx-version-min=14.0", "-c", "src/macos_window_pick.m", "-o"])
            .arg(&pick).status().expect("run clang").success(), "could not compile window picker");
        assert!(Command::new("xcrun").args(["--sdk", "macosx", "libtool", "-static", "-o"])
            .arg(archive).arg(object).arg(pick).status().expect("run libtool").success(), "could not archive login item");
        println!("cargo:rustc-link-search=native={}", output.display());
        println!("cargo:rustc-link-lib=static=capture_startup");
        println!("cargo:rustc-link-lib=framework=ServiceManagement");
        println!("cargo:rustc-link-lib=framework=Foundation");
        println!("cargo:rustc-link-lib=framework=CoreGraphics");
    }
    tauri_build::build()
}
