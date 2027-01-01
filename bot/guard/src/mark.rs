//! What the guard keeps on disk: armed or fired, since when, for which run of the bot. Written beside and renamed.

use std::io::{self, Write};
use std::path::Path;

const HEAD: &str = "alpha-bot guard 1";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mark {
    /// The run of the bot it heard last, or the one it fired for.
    pub run: u64,
    pub fired: bool,
    /// The wall clock, ms, when it was armed or when it fired.
    pub since_ms: i64,
}

impl Mark {
    /// `None` = no file. A file that does not read is a fired one: the guard only closes, so to sell is the safe way to be wrong.
    pub fn load(path: &Path) -> io::Result<Option<Mark>> {
        let text = match std::fs::read(path) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        let whole = std::str::from_utf8(&text).ok().and_then(read);
        Ok(Some(whole.unwrap_or(Mark {
            run: 0,
            fired: true,
            since_ms: 0,
        })))
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let new = path.with_extension("new");
        let mut file = std::fs::File::create(&new)?;
        writeln!(
            file,
            "{HEAD}\n{} {} {}\nend",
            self.run,
            u8::from(self.fired),
            self.since_ms
        )?;
        file.sync_all()?;
        std::fs::rename(&new, path)
    }
}

fn read(text: &str) -> Option<Mark> {
    let mut lines = text.lines();
    if lines.next()? != HEAD {
        return None;
    }
    let mut words = lines.next()?.split(' ');
    let run = words.next()?.parse().ok()?;
    let fired = match words.next()? {
        "0" => false,
        "1" => true,
        _ => return None,
    };
    let since_ms = words.next()?.parse().ok()?;
    (lines.next()? == "end").then_some(Mark {
        run,
        fired,
        since_ms,
    })
}
