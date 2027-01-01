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
    let commit = git(&["rev-parse", "HEAD"]).unwrap_or_default();
    println!("cargo::rustc-env=HLJOMR_COMMIT={commit}");
}
