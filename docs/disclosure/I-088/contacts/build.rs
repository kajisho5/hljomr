//! Adds a reader for the felt compression, a private value, to the published hammer source.
use std::{env, fs, path::Path};

fn main() {
    let source = "../../../../instruments/piano/keisan-grand-strike/engine/src/hammer.rs";
    println!("cargo:rerun-if-changed={source}");
    let text = fs::read_to_string(source).expect("the published hammer source");
    // An included file cannot start with a module comment.
    let text = text.replace("//!", "//")
        + "\npub fn compression(blow: &Blow) -> f64 {\n    blow.deep\n}\n";
    let out = env::var("OUT_DIR").expect("OUT_DIR");
    fs::write(Path::new(&out).join("hammer.rs"), text).expect("write the copy");
}
