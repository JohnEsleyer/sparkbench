use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root_dir = manifest_dir.parent().unwrap();

    let sketch_rel = env::var("SKETCH_PATH")
        .unwrap_or_else(|_| "circuits/default/sketch.cpp".to_string());

    let sketch_path = {
        let p = PathBuf::from(&sketch_rel);
        if p.is_absolute() || p.exists() {
            p
        } else {
            root_dir.join(&p)
        }
    };

    let include_dir = root_dir.join("include");

    cc::Build::new()
        .cpp(true)
        .file(&sketch_path)
        .include(&include_dir)
        .compile("sketch");

    println!("cargo:rerun-if-changed={}", sketch_path.display());
    println!("cargo:rerun-if-changed={}", include_dir.join("Arduino.h").display());
    println!("cargo:rerun-if-env-changed=SKETCH_PATH");
}
