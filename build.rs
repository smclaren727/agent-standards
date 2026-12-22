use std::{env, process::Command};

fn git(args: &[&str]) -> Option<String> {
    let mut cmd = Command::new("git");
    for (key, _) in env::vars_os() {
        if key.as_encoded_bytes().starts_with(b"GIT_") {
            cmd.env_remove(key);
        }
    }
    let output = cmd.arg("--no-optional-locks").args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}
fn build_id() -> Option<String> {
    if git(&["rev-parse", "--is-inside-work-tree", "--show-prefix"])? != "true\n\n" {
        return None;
    }
    let head = git(&["rev-parse", "--verify", "HEAD"])?;
    let mut id = head.get(..12)?.to_owned();
    if !git(&[
        "status",
        "--porcelain",
        "--untracked-files=no",
        "--ignore-submodules=untracked",
        "--no-renames",
    ])?
    .is_empty()
    {
        id.push_str("-modified");
    }
    Some(id)
}
fn main() {
    println!(
        "cargo:rerun-if-changed={}/always-check-git",
        env::var("OUT_DIR").unwrap()
    );
    println!(
        "cargo:rustc-env=AGSTD_BUILD={}",
        build_id().as_deref().unwrap_or("unknown")
    );
}
