//! 楽器の表。鍵と計算のしかたはエンジンの設定から、名前と DOI は I-073 の表から取る
use crate::Fail;
use keisan_engine::{BANK, live::Way, set::Sound};

const CITED: &str = include_str!("../../../../docs/disclosure/I-073/instruments.csv");

pub struct Row {
    pub folder: String,
    pub title: String,
    pub keys: (u8, u8),
    pub kind: &'static str,
    pub doi: String,
    pub cite: String,
}

pub fn all() -> Result<Vec<Row>, Fail> {
    let mut lines = CITED.lines().map(cells);
    let head = lines.next().ok_or("the DOI table is empty")?;
    let at = |name: &str| {
        let found = head.iter().position(|h| h == name);
        found.ok_or(format!("the DOI table has no column {name}"))
    };
    let (title, doi, source, cite) = (
        at("Instrument")?,
        at("Individual DOI")?,
        at("Source")?,
        at("Citation")?,
    );
    let mut rows = Vec::new();
    for c in lines {
        let path = c[source].split("/instruments/").nth(1);
        let folder = path
            .and_then(|p| p.split('/').next())
            .ok_or("no folder in the DOI table")?;
        let (keys, kind) = if folder == "piano" {
            ((21, 108), "hammer")
        } else {
            let set = BANK
                .iter()
                .find(|b| b.0 == folder)
                .ok_or(format!("no settings for {folder}"))?
                .1;
            let kind = match set.sound {
                Sound::Pluck(_) => "pluck",
                Sound::Strike(_) => "strike",
                Sound::Cycle(_) => "cycle",
                Sound::Koto => "koto",
                Sound::Live(recipe) => match recipe.way() {
                    Way::Pluck => "pluck",
                    Way::Bow => "bow",
                    Way::Strike => "strike",
                },
            };
            (set.keys, kind)
        };
        rows.push(Row {
            folder: folder.into(),
            title: c[title].clone(),
            keys,
            kind,
            doi: c[doi].clone(),
            cite: c[cite].clone(),
        });
    }
    rows.sort_by(|a, b| a.folder.cmp(&b.folder));
    Ok(rows)
}

/// 音の計算のソースがあるフォルダ
pub fn engine(name: &str) -> &'static str {
    let set = BANK.iter().find(|b| b.0 == name).map(|b| &b.1.sound);
    match set {
        Some(Sound::Live(recipe)) => match recipe.way() {
            Way::Pluck => "shared/keisan-pluck/src",
            Way::Bow => "shared/keisan-bow/src",
            Way::Strike => "shared/keisan-strike/src",
        },
        _ => "shared/keisan/src",
    }
}

pub fn find(name: &str) -> Result<Row, Fail> {
    let mut rows = all()?;
    if let Some(i) = rows.iter().position(|r| r.folder == name) {
        return Ok(rows.swap_remove(i));
    }
    let low = name.to_lowercase();
    let near = |r: &&Row| !low.is_empty() && (r.folder.contains(&low) || low.contains(&r.folder));
    let near: Vec<_> = rows
        .iter()
        .filter(near)
        .map(|r| r.folder.as_str())
        .collect();
    let next = match near[..] {
        [] => "See: hljomr list".into(),
        _ => format!("Did you mean: {}", near.join(", ")),
    };
    Err(format!("no instrument named {name}. {next}").into())
}

/// CSV の 1 行。引用符の中のカンマは区切りにしない
fn cells(line: &str) -> Vec<String> {
    let (mut out, mut quoted) = (vec![String::new()], false);
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(String::new()),
            _ => out.last_mut().unwrap().push(c),
        }
    }
    out
}
