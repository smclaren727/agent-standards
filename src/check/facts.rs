use crate::{View, slot::tree};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Facts {
    pub lines: i64,
    pub nul: bool,
}

impl Facts {
    pub fn from_bytes(data: &[u8]) -> Self {
        Self {
            lines: data.iter().filter(|&&b| b == b'\n').count() as i64
                + i64::from(!data.is_empty() && !data.ends_with(b"\n")),
            nul: data.contains(&0),
        }
    }
}

#[derive(Default)]
pub(super) struct Cache<'a> {
    path: Option<PathBuf>,
    format: &'static str,
    old: HashMap<String, Facts>,
    current: HashMap<&'a str, Facts>,
    dirty: bool,
}

impl<'a> Cache<'a> {
    pub fn open(view: &View) -> Self {
        if !view.staged {
            return Self::default();
        }
        let Some(id) = view.files.values().find_map(|e| e.oid.as_deref()) else {
            return Self::default();
        };
        let format = match id.len() {
            40 => "agstd-facts/v2 sha1",
            64 => "agstd-facts/v2 sha256",
            _ => return Self::default(),
        };
        let Ok(base) = tree::cache() else {
            return Self::default();
        };
        let path = base.join("agstd/facts").join(tree::key(view.root));
        let old = load(&path, format, id.len()).unwrap_or_default();
        Self {
            path: Some(path),
            format,
            old,
            ..Self::default()
        }
    }

    pub fn get(&self, id: Option<&str>) -> Option<Facts> {
        let id = id?;
        self.current.get(id).or_else(|| self.old.get(id)).copied()
    }

    pub fn record(&mut self, id: Option<&'a str>, facts: Facts) {
        if let Some(id) = id
            && self.path.is_some()
        {
            self.dirty |= self.old.get(id) != Some(&facts);
            self.current.insert(id, facts);
        }
    }

    pub fn save(self) {
        if self.dirty
            && let Some(path) = self.path
        {
            let _ = (|| -> std::io::Result<()> {
                let dir = path.parent().unwrap();
                match dir.symlink_metadata() {
                    Ok(meta) if meta.is_dir() => {}
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => fs::create_dir_all(dir)?,
                    _ => return Ok(()),
                }
                match path.symlink_metadata() {
                    Ok(meta) if meta.is_file() => {}
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    _ => return Ok(()),
                }
                let mut file = tempfile::NamedTempFile::new_in(dir)?;
                let bytes = serde_json::to_vec(&self.current)?;
                writeln!(file, "{} {:x}", self.format, Sha256::digest(&bytes))?;
                file.write_all(&bytes)?;
                file.persist(path)?;
                Ok(())
            })();
        }
    }
}

fn load(path: &Path, format: &str, width: usize) -> Option<HashMap<String, Facts>> {
    if !path.parent()?.symlink_metadata().ok()?.is_dir() || !path.symlink_metadata().ok()?.is_file()
    {
        return None;
    }
    let data = fs::read_to_string(path).ok()?;
    let (header, body) = data.split_once('\n')?;
    if header != format!("{format} {:x}", Sha256::digest(body.as_bytes())) {
        return None;
    }
    let facts: HashMap<String, Facts> = serde_json::from_str(body).ok()?;
    facts
        .iter()
        .all(|(id, f)| {
            f.lines >= 0 && id.len() == width && id.bytes().all(|b| b.is_ascii_hexdigit())
        })
        .then_some(facts)
}
