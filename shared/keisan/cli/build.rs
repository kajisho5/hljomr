//! どのコミットから作ったかを、コマンドに組み込む。source が、音を作ったコードそのものを示せるように
use std::process::Command;
fn main() {
    let git = |args: &[&str]| {
        let done = Command::new("git").args(args).output().ok()?;
        let text = String::from_utf8(done.stdout).ok()?;
        done.status.success().then(|| text.trim().to_string())
    };
    println!("cargo::rerun-if-changed=build.rs");
    // コミットや切り替えのたびに、この記録が変わる
    if let Some(log) =
        git(&["rev-parse", "--git-path", "logs/HEAD"]).filter(|p| std::path::Path::new(p).exists())
    {
        println!("cargo::rerun-if-changed={log}");
    }
    // cargo install --git は git コマンドがなくても動くので、ないときは .git を直接読む
    let commit = git(&["rev-parse", "HEAD"]).or_else(read);
    if commit.is_none() {
        println!("cargo::warning=no Git commit found. `hljomr source` will not work");
    }
    let commit = commit.unwrap_or_default();
    println!("cargo::rustc-env=HLJOMR_COMMIT={commit}");
}

/// .git の HEAD が指すコミット
fn read() -> Option<String> {
    let here = std::env::current_dir().ok()?;
    let git = here
        .ancestors()
        .map(|p| p.join(".git"))
        .find(|p| p.is_dir())?;
    let text = |name: &str| std::fs::read_to_string(git.join(name)).ok();
    let head = text("HEAD")?;
    let Some(name) = head.trim().strip_prefix("ref: ") else {
        return Some(head.trim().into());
    };
    if let Some(id) = text(name) {
        return Some(id.trim().into());
    }
    let all = text("packed-refs")?;
    let row = all.lines().find(|l| l.ends_with(&format!(" {name}")))?;
    Some(row.split(' ').next()?.into())
}
