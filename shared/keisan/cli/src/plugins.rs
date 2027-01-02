//! instruments/*/keisan.rs から、楽器ごとの VOLUND プラグインの土台を作る。同じ設定からは、いつも同じ内容になる
use crate::Fail;
use keisan_engine::{
    BANK,
    live::Way,
    set::{Instrument, Sound},
};
use std::fs;
use std::path::Path;

// 画面の図を動かすために、窓へ送るもの（shared/keisan/window）
const SEEN: &str = r#"
[[readout]]
id   = "sound"
name = "Sound"
kind = "output"

[[readout]]
id   = "played"
name = "Played"
kind = "value"
min  = 0
max  = 2097152
"#;

/// names が空なら全部。作った数を返す
pub fn write(root: &Path, out: &Path, names: &[&str]) -> Result<usize, Fail> {
    if let Some(name) = names.iter().find(|n| !BANK.iter().any(|b| b.0 == **n)) {
        let why = if *name == "piano" {
            "the piano has its own project, instruments/piano/keisan-grand".into()
        } else {
            format!("no instrument named {name}. See: hljomr list")
        };
        return Err(why.into());
    }
    let chosen: Vec<_> = BANK
        .iter()
        .filter(|b| names.is_empty() || names.contains(&b.0))
        .collect();
    let code = fs::read_to_string(root.join("shared/keisan/plugin.rs"))?;
    for (folder, set) in &chosen {
        let here = out.join(folder);
        fs::create_dir_all(here.join("src"))?;
        let extra = if set.held() { "vibrato" } else { "ring" };
        keep(&here.join("volund.toml"), &settings(folder, set))?;
        keep(&here.join("Cargo.toml"), &cargo(folder, root, &here)?)?;
        let src = here.join("src");
        let setting = link(
            &root.join("instruments").join(folder).join("keisan.rs"),
            &src,
        )?;
        let picture = root.join(format!("shared/keisan/window/pictures/{folder}.svg"));
        let text = code
            .replace("SETTING", &setting)
            .replace("PICTURE", &link(&picture, &src)?)
            .replace("EXTRA", extra);
        keep(&src.join("lib.rs"), &text)?;
    }
    Ok(chosen.len())
}

/// 変わったときだけ書く。時刻が変わると、ビルドがやり直しになるため
fn keep(path: &Path, text: &str) -> Result<(), Fail> {
    if !fs::read_to_string(path).is_ok_and(|old| old == text) {
        fs::write(path, text)?;
    }
    Ok(())
}

/// start から見た path。Cargo.toml と Rust の文字列に書くので、Windows でも区切りは /
fn link(path: &Path, start: &Path) -> Result<String, Fail> {
    let full = |p: &Path| fs::canonicalize(p).map_err(|e| format!("{}: {e}", p.display()));
    let (path, start) = (full(path)?, full(start)?);
    let (a, b): (Vec<_>, Vec<_>) = (path.components().collect(), start.components().collect());
    let same = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    if same == 0 {
        return Err("the projects must be on the same drive as the repository".into());
    }
    let mut out = vec!["..".to_string(); b.len() - same];
    out.extend(
        a[same..]
            .iter()
            .map(|c| c.as_os_str().to_string_lossy().into_owned()),
    );
    Ok(out.join("/"))
}

fn knob(name: &str, title: &str, text: &str, range: (f32, f32), start: f32) -> String {
    format!(
        r#"
[[param]]
id      = "{name}"
name    = "{title}"
help    = "{text}"
unit    = "%"
min     = {:.1}
max     = {:.1}
default = {start:.1}
"#,
        range.0, range.1
    )
}

fn settings(folder: &str, set: &Instrument) -> String {
    let way = match set.sound {
        Sound::Pluck(_) | Sound::Koto => "弦を弾いて",
        Sound::Strike(_) => "打って",
        Sound::Cycle(_) => "弓・息・ふいごで",
        Sound::Live(recipe) => match recipe.way() {
            Way::Pluck => "弦を弾いて",
            Way::Bow => "弓で",
            Way::Strike => "打って",
        },
    };
    let (name, usual) = (set.name, 100.0 * set.usual());
    let short = name.strip_prefix("Keisan ").unwrap_or(name);
    let mut out = format!(
        r#"[plugin]
id       = "com.kajisho5.keisan-{folder}"
name     = "{name}"
version  = "0.1.0"
summary  = "録音を使わず、{way}鳴る仕組みの計算だけで鳴らす {short}"
features = ["synthesizer"]

[maker]
name = "kajisho5"
code = "Kjsh"

[formats]
build = ["clap", "vst3", "au"]

[audio]
layouts = ["stereo"]

[frame]
output = true
"#
    );
    out += &knob(
        "touch",
        "Touch",
        "強弱の付き方。下げると軽く弾いても強い音が出て、上げると弱い音を出しやすい",
        (-100.0, 100.0),
        0.0,
    );
    out += &if set.held() {
        let help = "音の高さのゆれの深さ。0 でゆれなくなる。モジュレーションホイールでも足せる";
        knob("vibrato", "Vibrato", help, (0.0, 200.0), usual)
    } else {
        let help = "余韻の長さ。下げると早く止まり、上げると長く残る";
        knob("ring", "Ring", help, (10.0, 200.0), usual)
    };
    let help = "部屋の響きの量。0 で楽器だけの音になる";
    out + &knob("room", "Room", help, (0.0, 200.0), 60.0) + SEEN
}

fn cargo(folder: &str, root: &Path, here: &Path) -> Result<String, Fail> {
    let up = |path: &str| link(&root.join(path), here);
    Ok(format!(
        r#"[package]
name = "keisan-{folder}"
edition = "2024"
license = "Apache-2.0"
publish = false

[lib]
crate-type = ["cdylib"]

[dependencies]
keisan-engine = {{ path = "{}" }}
keisan-window = {{ path = "{}" }}
volund = {{ path = "{}" }}

[profile.release]
codegen-units = 1
strip = "symbols"

[workspace]
"#,
        up("shared/keisan")?,
        up("shared/keisan/window")?,
        up("instruments/piano/private-core")?
    ))
}
