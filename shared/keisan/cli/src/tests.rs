use crate::{bank, plugins, render, score};
use std::{fs, path::Path};

#[test]
fn every_instrument_is_listed_and_cited() {
    let rows = bank::all().unwrap();
    assert_eq!(rows.len(), 100);
    assert_eq!(keisan_engine::BANK.len() + 1, rows.len());
    assert!(
        rows.iter()
            .all(|r| r.doi.starts_with("10.5281/zenodo.") && r.cite.ends_with(&r.doi))
    );
    assert!(
        bank::find("kotoo")
            .err()
            .unwrap()
            .to_string()
            .ends_with("Did you mean: koto")
    );
}

#[test]
fn scores() {
    use score::What::*;
    let a = score::notes("60 64+67", 1.0, 90.0).unwrap();
    let b = "0 on 60 90\n0.95 off 60\n1 on 64 90\n1 on 67 90\n1.95 off 64\n1.95 off 67\n3.5 end\n";
    assert_eq!(a, score::read(b).unwrap());
    assert_eq!(
        score::read("1 end\n\n0 bend -2").unwrap(),
        [(0.0, Bend(-2.0)), (1.0, End)]
    );
    for bad in [
        "0 on 60",
        "0 on 60 0",
        "0 on 200 90\n1 end",
        "x end",
        "-1 end",
        "nan end",
        "0 on 60 90",
    ] {
        assert!(score::read(bad).is_err(), "{bad}");
    }
    assert!(score::notes(" ", 1.0, 90.0).is_err());
    let koto = bank::find("koto").unwrap();
    assert!(score::check(&[(0.0, On(20, 90.0))], &koto).is_err());
    assert!(score::check(&[(0.0, Pedal(127.0))], &koto).is_err());
}

#[test]
fn both_engines_sound_and_end_on_time() {
    for name in ["koto", "piano"] {
        let sound = render::play(name, &score::notes("60", 0.5, 90.0).unwrap()).unwrap();
        assert_eq!(sound.len(), 2 * 96_000);
        let peak = sound.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(peak > 0.01 && peak < 1.0, "{name} {peak}");
        let wav = render::wav(&sound);
        assert_eq!(wav.len(), 44 + 4 * sound.len());
        assert_eq!(wav[40..44], (4 * sound.len() as u32).to_le_bytes());
    }
}

/// 土台に書いたパスが、本当にそのファイルを指す
#[test]
fn projects_point_at_real_files() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/projects");
    assert_eq!(plugins::write(&root, &out, &[]).unwrap(), 99);
    let mut links = 0;
    for (folder, _) in keisan_engine::BANK {
        for (file, base) in [("Cargo.toml", ""), ("src/lib.rs", "src")] {
            let text = fs::read_to_string(out.join(folder).join(file)).unwrap();
            for path in text.split('"').filter(|t| t.starts_with("../")) {
                assert!(
                    !path.contains('\\') && out.join(folder).join(base).join(path).exists(),
                    "{path}"
                );
                links += 1;
            }
        }
    }
    assert_eq!(links, 99 * 5);
    assert!(plugins::write(&root, &out, &["piano"]).is_err());
}
