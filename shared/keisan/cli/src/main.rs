//! 楽器を探し、WAV に鳴らし、ソースの場所を示し、プラグインの土台を作るコマンド
#![forbid(unsafe_code)]
mod bank;
mod plugins;
mod render;
mod score;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::{env, fs, process::Command};

const HELP: &str = "\
Find, hear and build the HLJOMR instrument models.

  hljomr list [WORD]                         instruments, their keys, method and DOI
  hljomr play NAME OUT.wav --notes \"60 64+67\" [--seconds 1.0] [--force 90]
  hljomr play NAME OUT.wav --score FILE      one event per line, in seconds:
                                             0 on 60 100 | 1.5 off 60 | 3 end
  hljomr source NAME                         files to read, commit and citation
  hljomr plugins [NAME ...] [--out FOLDER]   one VOLUND project per instrument

Keys are MIDI numbers and force is 1 to 127. Scores may also have `bend SEMITONES`,
and for the piano `pedal 0-127`. plugins uses the checkout you are in, else HLJOMR_HOME,
else a clone in ~/.cache/hljomr. The other commands need no checkout.";

const URL: &str = "https://github.com/kajisho5/hljomr";
const COMMIT: &str = env!("HLJOMR_COMMIT"); // 作ったときのコミット（build.rs）
const MARK: &str = "shared/keisan/cli/Cargo.toml";

type Fail = Box<dyn std::error::Error>;

fn main() {
    if let Err(e) = run(env::args().skip(1).collect()) {
        eprintln!("hljomr: {e}");
        std::process::exit(1);
    }
}

fn run(args: Vec<String>) -> Result<(), Fail> {
    let (mut plain, mut named) = (Vec::new(), Vec::new());
    let mut rest = args.into_iter();
    while let Some(a) = rest.next() {
        match a.as_str() {
            "-h" | "--help" => {
                println!("{HELP}");
                return Ok(());
            }
            "--notes" | "--score" | "--seconds" | "--force" | "--out" => {
                let value = rest.next().ok_or(format!("{a} needs a value"))?;
                named.push((a, value));
            }
            _ if a.starts_with("--") => return Err(format!("unknown option {a}\n\n{HELP}").into()),
            _ => plain.push(a),
        }
    }
    let plain: Vec<&str> = plain.iter().map(String::as_str).collect();
    let allow = |known: &[&str]| match named.iter().find(|(k, _)| !known.contains(&k.as_str())) {
        Some((k, _)) => Err(format!("{k} does not belong to {}", plain[0])),
        None => Ok(()),
    };
    let get = |name: &str| {
        named
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    };
    match plain[..] {
        ["list"] | ["list", _] => {
            allow(&[])?;
            let word = plain.get(1).unwrap_or(&"").to_lowercase();
            for r in bank::all()? {
                if format!("{} {}", r.folder, r.title.to_lowercase()).contains(&word) {
                    println!(
                        "{}\tkeys {}-{}\t{}\tdoi:{}",
                        r.folder, r.keys.0, r.keys.1, r.kind, r.doi
                    );
                }
            }
        }
        ["play", name, out] => {
            allow(&["--notes", "--score", "--seconds", "--force"])?;
            let row = bank::find(name)?;
            let events = match (get("--notes"), get("--score")) {
                (Some(notes), None) => {
                    let seconds =
                        score::number(get("--seconds").unwrap_or("1"), "--seconds", 0.01, 3600.0)?;
                    let force =
                        score::number(get("--force").unwrap_or("90"), "--force", 1.0, 127.0)?;
                    score::notes(notes, seconds, force as f32)?
                }
                (None, Some(file)) => {
                    score::read(&fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?)?
                }
                _ => return Err("play needs either --notes or --score".into()),
            };
            score::check(&events, &row)?;
            fs::write(out, render::wav(&render::play(name, &events)?))
                .map_err(|e| format!("{out}: {e}"))?;
            println!("{}", fs::canonicalize(out)?.display());
        }
        ["source", name] => {
            allow(&[])?;
            let row = bank::find(name)?;
            let own = format!("instruments/{name}/keisan.rs");
            let (model, engine) = match name {
                "piano" => (
                    "instruments/piano/keisan-grand/engine/src/grand.rs",
                    "instruments/piano/keisan-grand/engine/src",
                ),
                "koto" => (own.as_str(), "instruments/koto/keisan-koto/engine/src"),
                _ => (own.as_str(), "shared/keisan/src"),
            };
            let commit = match COMMIT {
                "" => return Err(format!("this command was not built from a Git copy, so its commit is unknown. Files: {model}, {engine}").into()),
                c => c,
            };
            println!("model\t{URL}/blob/{commit}/{model}");
            println!("engine\t{URL}/tree/{commit}/{engine}");
            println!("design\t{URL}/tree/{commit}/instruments/{name}");
            println!("commit\t{commit}\ncite this code by the commit above");
            println!("archived earlier model of this instrument\t{}", row.cite);
        }
        ["plugins", ref names @ ..] => {
            allow(&["--out"])?;
            let root = home()?;
            let out = match get("--out") {
                Some(out) => std::path::absolute(out)?,
                None => root.join("plugins/keisan"),
            };
            // 組み込んだ設定と、そのリポジトリの設定は違うことがある。そのリポジトリから作り直したコマンドに任せる
            let built = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
            if fs::canonicalize(built).ok() != Some(fs::canonicalize(&root)?) {
                let done = Command::new("cargo")
                    .args(["run", "--quiet", "--release", "--locked", "--manifest-path"])
                    .arg(root.join("shared/keisan/cli/Cargo.toml"))
                    .args(["--", "plugins", "--out"])
                    .arg(&out)
                    .args(names)
                    .current_dir(&root)
                    .status()
                    .map_err(|e| format!("cargo: {e}"))?;
                return if done.success() {
                    Ok(())
                } else {
                    Err("could not write the projects".into())
                };
            }
            let count = plugins::write(&root, &out, names)?;
            println!("{count} projects in {}", out.display());
        }
        _ => return Err(format!("no such command\n\n{HELP}").into()),
    }
    Ok(())
}

/// リポジトリの場所。いまのフォルダから上へ探し、なければ取ってくる
fn home() -> Result<PathBuf, Fail> {
    let here = env::current_dir()?;
    if let Some(root) = here.ancestors().find(|p| p.join(MARK).is_file()) {
        return Ok(root.into());
    }
    if let Some(p) = env::var_os("HLJOMR_HOME") {
        // あとで別のフォルダから使うので、絶対パスにする
        let root = std::path::absolute(p)?;
        if !root.join(MARK).is_file() {
            clone(&root)?;
        }
        return Ok(root);
    }
    let root = env::home_dir()
        .ok_or("no home folder. Set HLJOMR_HOME")?
        .join(".cache/hljomr");
    if !root.join(".git").exists() {
        clone(&root)?;
    } else if let Err(e) = renew(&root) {
        // 通信できないときは、前に取ってきたものを使う
        eprintln!("Using the copy in {} as it is. {e}", root.display());
    }
    if !root.join(MARK).is_file() {
        return Err(format!("{} has no {MARK}", root.display()).into());
    }
    Ok(root)
}

fn clone(root: &Path) -> Result<(), Fail> {
    eprintln!("Cloning {URL} to {}", root.display());
    fs::create_dir_all(root.parent().unwrap_or(Path::new(".")))?;
    let to = root.display().to_string();
    git(&["clone", "--quiet", "--depth", "1", URL, &to])?;
    Ok(())
}

/// 前に取ってきたリポジトリを、最新にする。手を入れたファイルとぶつかるときは、上書きせずに失敗する
fn renew(root: &Path) -> Result<(), Fail> {
    let at = root.display().to_string();
    git(&[
        "-C", &at, "fetch", "--quiet", "--depth", "1", "origin", "HEAD",
    ])?;
    git(&["-C", &at, "checkout", "--quiet", "--detach", "FETCH_HEAD"])?;
    Ok(())
}

fn git(args: &[&str]) -> Result<String, Fail> {
    let done = Command::new("git")
        .args(args)
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !done.status.success() {
        return Err(format!("git: {}", String::from_utf8_lossy(&done.stderr).trim()).into());
    }
    Ok(String::from_utf8(done.stdout)?.trim().into())
}
