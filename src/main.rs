#![deny(unsafe_code)]

mod changelog;
mod check;
mod config;
mod docs;
mod git;
mod hook;
mod loosening;
mod message;
mod slot;
mod verify;
mod write;

use config::Config;
use git::View;
use std::{env, fs};
type Result<T> = std::result::Result<T, String>;
const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
const PIN: &str = ".agstd-version";
const RULES: &str = "docs/agstd.md";
const CONFIG: &str = "agstd.toml";

macro_rules! pattern {
    ($s:literal) => {{
        static RE: std::sync::LazyLock<regex::Regex> =
            std::sync::LazyLock::new(|| regex::Regex::new($s).unwrap());
        &*RE
    }};
}
pub(crate) use pattern;

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let code = args
        .iter()
        .map(|a| {
            a.to_str()
                .ok_or_else(|| "invalid command or arguments; run agstd --help".to_owned())
        })
        .collect::<Result<Vec<_>>>()
        .and_then(|args| run(&args))
        .unwrap_or_else(|e| {
            eprintln!("agstd: error: {}", e.replace(['\n', '\r'], " "));
            2
        });
    std::process::exit(code)
}

fn run(args: &[&str]) -> Result<i32> {
    match args {
        ["--help" | "-h" | "help"]
        | [
            "init" | "check" | "hook" | "verify" | "loosening" | "changelog" | "docs" | "upgrade",
            "--help" | "-h",
        ] => {
            print!("{}", include_str!("help.txt"));
            return Ok(0);
        }
        ["--version"] => {
            println!("agstd {VERSION} ({})", env!("AGSTD_BUILD"));
            return Ok(0);
        }
        ["docs", rest @ ..] => return docs::run(rest),
        ["verify", rest @ ..] => return verify::run(rest),
        _ => {}
    }
    let top = git::path(&["rev-parse", "--show-toplevel"]).map_err(|_| "not a Git repository")?;
    let root = top.as_path();
    if args == ["hook", "pre-commit"] {
        return hook::run(root);
    }
    let index = View::index(root, matches!(args, ["check"]))?;
    match args {
        ["init"] | ["init", "--no-activate"] => write::init(root, args.len() == 1),
        ["upgrade"] | ["upgrade", "--sync-rules"] => {
            write::upgrade(index.with_disk_reads(), args.len() == 2)
        }
        ["check"] | ["check", "--staged"] => {
            index.pin(true)?;
            Ok(i32::from(
                check::failures(&index, &Config::read(&index)?)? != 0,
            ))
        }
        ["hook", "commit-msg", file] if !file.starts_with('-') => {
            index.pin(true)?;
            let data = fs::read(file).map_err(|_| format!("cannot read {file}"))?;
            message::hook(
                std::str::from_utf8(&data).map_err(|_| format!("{file} is not valid UTF-8"))?,
            )
        }
        ["loosening" | "changelog", rest @ ..] => {
            let id = git::resolve("HEAD").map_err(|_| "HEAD has no commits")?;
            let head = View::tree(root, &id)?;
            head.pin(true)?;
            let cfg = Config::read(&head)?;
            if args[0] == "loosening" {
                loosening::run(rest, &id, &head, &cfg)
            } else {
                changelog::run(rest, root, &cfg)
            }
        }
        _ => Err("invalid command or arguments; run agstd --help".into()),
    }
}
