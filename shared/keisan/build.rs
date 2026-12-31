//! instruments/*/keisan.rs を 1 つの表にまとめる
use std::{env, fs, path::Path};
fn main() {
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../instruments");
    println!("cargo::rerun-if-changed={}", root.display());
    let mut names: Vec<_> = fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("keisan.rs").is_file())
        .collect();
    names.sort();
    let mut text = String::from("&[\n");
    for path in names {
        let file = path.join("keisan.rs");
        println!("cargo::rerun-if-changed={}", file.display());
        let name = path.file_name().unwrap().to_str().unwrap();
        text += &format!(
            "({name:?}, include!({:?})),\n",
            file.canonicalize().unwrap()
        );
    }
    text += "]";
    fs::write(
        Path::new(&env::var("OUT_DIR").unwrap()).join("bank.rs"),
        text,
    )
    .unwrap();
}
