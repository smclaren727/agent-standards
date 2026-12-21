pub mod process;
mod setup;
mod sweep;
pub mod tree;

use crate::{Config, Result, config::field};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tree::Tree;

pub fn host() -> String {
    let arch = match std::env::consts::ARCH {
        "aarch64" => "arm64",
        other => other,
    };
    format!("{}-{arch}", std::env::consts::OS)
}

pub enum Outcome {
    Pass,
    Fail(i32),
    Timeout,
    Incomplete(String),
}

pub struct Report {
    pub outcome: Outcome,
    pub confinement: Option<&'static str>,
    pub duration_ms: u128,
}

pub struct Slot<'a> {
    tree: &'a Tree,
    config: &'a Config,
    keep: Vec<PathBuf>,
    done: HashMap<String, Result<()>>,
}

impl<'a> Slot<'a> {
    pub fn new(tree: &'a Tree, config: &'a Config) -> Self {
        let keep = config.paths["cache_dirs"]
            .iter()
            .chain(config.setups.values().flat_map(|setup| &setup.outputs))
            .map(PathBuf::from)
            .collect();
        Self {
            tree,
            config,
            keep,
            done: HashMap::new(),
        }
    }

    pub fn check(&mut self, check: &toml::Table, suite_report: Option<&Path>) -> Report {
        let start = Instant::now();
        let outcome = match self.execute(check, suite_report) {
            Ok(Some(0)) => Outcome::Pass,
            Ok(Some(code)) => Outcome::Fail(code),
            Ok(None) => Outcome::Timeout,
            Err(reason) => Outcome::Incomplete(reason),
        };
        Report {
            confinement: (!matches!(outcome, Outcome::Incomplete(_))).then_some("unconfined"),
            outcome,
            duration_ms: start.elapsed().as_millis(),
        }
    }

    fn execute(&mut self, check: &toml::Table, suite_report: Option<&Path>) -> Result<Option<i32>> {
        self.tree.sync(&self.keep)?;
        let strings = |key: &str| {
            check[key]
                .as_array()
                .unwrap()
                .iter()
                .map(|value| value.as_str().unwrap().to_owned())
                .collect::<Vec<_>>()
        };
        let mut env = setup::prepare(
            self.tree,
            self.config,
            &strings("needs"),
            &self.keep,
            &mut self.done,
        )?;
        if let Some(path) = suite_report {
            env.insert(
                "AGSTD_SUITE_REPORT".into(),
                path.to_string_lossy().into_owned(),
            );
        }
        process::run(
            &mut process::Run::new(format!("check {}", field(check, "name")))?,
            &self.tree.root.join(field(check, "dir")),
            &strings("cmd"),
            &env,
            Duration::from_secs(check["timeout_secs"].as_integer().unwrap() as u64),
        )
    }
}
