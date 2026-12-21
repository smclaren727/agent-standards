use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

pub const SLOTS: &str = if cfg!(target_os = "macos") {
    "home/Library/Caches/agstd/slots"
} else {
    "home/.cache/agstd/slots"
};

pub fn cached(path: &Path, kind: fs::FileType) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    if path.parent() != Some(Path::new(SLOTS)) {
        return kind.is_file()
            && hex(name, 16)
            && path.parent() == Some(Path::new(SLOTS).with_file_name("facts").as_path());
    }
    let key = if kind.is_dir() {
        name.strip_suffix(".stamps").unwrap_or(name)
    } else if kind.is_file()
        && let Some(key) = name.strip_suffix(".lock")
    {
        key
    } else {
        return false;
    };
    hex(key, 16)
}

fn hex(name: &str, len: usize) -> bool {
    name.len() == len && name.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

pub fn objects(common: &Path) -> std::io::Result<BTreeSet<PathBuf>> {
    let mut names = BTreeSet::new();
    for dir in fs::read_dir(common.join("objects"))? {
        let dir = dir?;
        let prefix = dir.file_name();
        let packed = prefix == "pack";
        if !(packed || hex(&prefix.to_string_lossy(), 2)) || !dir.file_type()?.is_dir() {
            continue;
        }
        for file in fs::read_dir(dir.path())? {
            let file = file?;
            let name = file.file_name();
            let s = name.to_string_lossy();
            let object = if packed {
                s.ends_with(".pack") || s.ends_with(".idx")
            } else {
                hex(&s, 38) || hex(&s, 62)
            };
            if object && file.file_type()?.is_file() {
                names.insert(Path::new(&prefix).join(name));
            }
        }
    }
    Ok(names)
}
