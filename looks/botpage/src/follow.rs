//! The new whole lines of a folder's growing files.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

/// How far each file has been read.
#[derive(Default)]
pub struct Follow {
    read: BTreeMap<String, u64>,
}

impl Follow {
    /// A file shorter than what was read of it was written anew: everything must be read again.
    pub fn shrunk(&self, dir: &Path) -> bool {
        self.read
            .iter()
            .any(|(name, &at)| std::fs::metadata(dir.join(name)).map_or(true, |m| m.len() < at))
    }

    /// The whole lines of `name` that have come since the last call.
    ///
    /// # Errors
    /// The file cannot be read.
    pub fn lines(&mut self, dir: &Path, name: &str) -> io::Result<Vec<String>> {
        let at = self.read.entry(name.to_string()).or_insert(0);
        let mut file = File::open(dir.join(name))?;
        file.seek(SeekFrom::Start(*at))?;
        let mut new = Vec::new();
        file.read_to_end(&mut new)?;
        let Some(end) = new.iter().rposition(|&b| b == b'\n') else {
            return Ok(Vec::new());
        };
        let whole = new.get(..=end).unwrap_or_default();
        *at += whole.len() as u64;
        Ok(String::from_utf8_lossy(whole)
            .lines()
            .map(str::to_string)
            .collect())
    }
}

/// The names `<prefix>-DATE.<ext>` of a folder, oldest first.
///
/// # Errors
/// The folder cannot be read.
pub fn dated(dir: &Path, prefix: &str, ext: &str) -> io::Result<Vec<(String, String)>> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let Ok(name) = entry?.file_name().into_string() else {
            continue;
        };
        let date = name
            .strip_prefix(prefix)
            .and_then(|n| n.strip_prefix('-'))
            .and_then(|n| n.strip_suffix(ext));
        if let Some(date) = date.filter(|d| d.len() == 10) {
            let date = date.to_string();
            found.push((date, name));
        }
    }
    found.sort();
    Ok(found)
}
