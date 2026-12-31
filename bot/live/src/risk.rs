//! The brake and the launch rule on disk (spec 16A.14): one line, written whole and then named.

use alpha_bot::size::{Brake, Launch, Risk};
use std::io;
use std::path::Path;

pub const NAME: &str = "risk.tsv";
/// The first word of the file: these are a dry run's paper counts, which must never steer real orders.
const MODE: &str = "dry";

pub fn save(dir: &Path, r: &Risk) -> io::Result<()> {
    let (b, l) = (r.brake, r.launch);
    let line = format!(
        "{MODE}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
        b.sum,
        b.peak,
        u8::from(b.half),
        u8::from(b.quarter),
        l.lots,
        l.small_lots,
        u8::from(l.small),
        u8::from(l.off),
    );
    let tmp = dir.join("risk.tmp");
    let mut f = std::fs::File::create(&tmp)?;
    io::Write::write_all(&mut f, line.as_bytes())?;
    f.sync_all()?;
    std::fs::rename(tmp, dir.join(NAME))
}

/// A fresh state with no file; an unreadable file is an error, never a fresh state.
pub fn load(dir: &Path) -> io::Result<Risk> {
    let text = match std::fs::read_to_string(dir.join(NAME)) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Risk::default()),
        Err(e) => return Err(e),
    };
    // A file without the word is one an earlier dry run wrote.
    let v: Vec<i64> = text
        .strip_prefix(MODE)
        .unwrap_or(&text)
        .split_whitespace()
        .filter_map(|x| x.parse().ok())
        .collect();
    let [sum, peak, half, quarter, lots, small_lots, small, off] = v[..] else {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "risk.tsv"));
    };
    let count = |n: i64| u32::try_from(n).map_err(io::Error::other);
    Ok(Risk {
        brake: Brake {
            sum,
            peak,
            half: half != 0,
            quarter: quarter != 0,
        },
        launch: Launch {
            lots: count(lots)?,
            small_lots: count(small_lots)?,
            small: small != 0,
            off: off != 0,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn written_is_read_back_and_a_broken_file_is_an_error() {
        let dir = std::env::temp_dir().join(format!("alpha-bot-risk-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(load(&dir).unwrap(), Risk::default());
        let mut r = Risk::default();
        (r.brake.sum, r.brake.peak, r.brake.half) = (-5, 7, true);
        (r.launch.lots, r.launch.small_lots, r.launch.off) = (21, 3, true);
        save(&dir, &r).unwrap();
        assert_eq!(load(&dir).unwrap(), r);
        std::fs::write(dir.join(NAME), "1 2 3").unwrap();
        assert!(load(&dir).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
