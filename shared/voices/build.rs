// Compile the instrument-local specifications into a read-only registry.
use std::{env, fmt::Write, fs, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../instruments");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut paths: Vec<_> = fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().path().join("voice.rs"))
        .filter(|p| p.is_file())
        .collect();
    paths.sort();
    let mut code = String::from("pub static BANK: &[Instrument] = &[\n");
    for path in paths {
        let name = path
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_str()
            .unwrap();
        writeln!(
            code,
            "Instrument {{ name: {name:?}, setup: include!({path:?}) }},"
        )
        .unwrap();
    }
    code.push_str("];\n");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("bank.rs"),
        code,
    )
    .unwrap();
}
