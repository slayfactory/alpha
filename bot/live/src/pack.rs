//! The prints around each send are some 140 MB a day: a `sends-DATE.tsv` older than two days is packed to `.gz`, by the slow
//! thread, one file a call. The plain file goes only after the packed one is read back whole.

use crate::clock::date_of_day;
use libdeflater::{CompressionLvl, Compressor, Decompressor};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The day's file and the one before it stay plain.
const PLAIN_DAYS: i64 = 2;

fn old(dir: &Path, today: i64) -> io::Result<Option<PathBuf>> {
    let first_plain = format!("sends-{}.tsv", date_of_day(today - PLAIN_DAYS));
    let mut found: Option<String> = None;
    for entry in std::fs::read_dir(dir)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        let sends = name.starts_with("sends-") && name.ends_with(".tsv");
        if sends && name < first_plain && found.as_ref().is_none_or(|f| name < *f) {
            found = Some(name);
        }
    }
    Ok(found.map(|name| dir.join(name)))
}

fn bad(what: &str) -> io::Error {
    io::Error::other(what.to_string())
}

fn pack(plain: &Path) -> io::Result<()> {
    let text = std::fs::read(plain)?;
    let mut to = plain.as_os_str().to_owned();
    to.push(".gz");
    let to = PathBuf::from(to);
    if to.exists() {
        return Err(bad("a packed file of that day is there already"));
    }
    let mut packer = Compressor::new(CompressionLvl::default());
    let mut packed = vec![0; packer.gzip_compress_bound(text.len())];
    let n = packer
        .gzip_compress(&text, &mut packed)
        .map_err(|_| bad("gzip"))?;
    packed.truncate(n);
    let tmp = plain.with_extension("gz.tmp");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(&packed)?;
    f.sync_all()?;
    let mut back = vec![0; text.len()];
    let read = Decompressor::new()
        .gzip_decompress(&std::fs::read(&tmp)?, &mut back)
        .map_err(|_| bad("the packed file does not read back"))?;
    if read != text.len() || back != text {
        return Err(bad("the packed file differs"));
    }
    std::fs::rename(&tmp, &to)?;
    std::fs::remove_file(plain)
}

/// Packs the oldest plain file of sends that is due, if any. `today` = the UTC day's number.
pub fn one_old_day(dir: &Path, today: i64) -> io::Result<Option<PathBuf>> {
    let Some(plain) = old(dir, today)? else {
        return Ok(None);
    };
    pack(&plain)?;
    Ok(Some(plain))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sends_older_than_two_days_are_packed_and_read_back() {
        let dir = std::env::temp_dir().join(format!("alpha-pack-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let today = 20_000;
        let name = |back: i64| format!("sends-{}.tsv", date_of_day(today - back));
        let text = "kind\tcoin\nsend\tBTCUSDT\n".repeat(1_000);
        for back in 0..5 {
            std::fs::write(dir.join(name(back)), &text).unwrap();
        }
        std::fs::write(dir.join("rows-2000-01-01.tsv"), "x").unwrap();
        let mut done = 0;
        while one_old_day(&dir, today).unwrap().is_some() {
            done += 1;
        }
        assert_eq!(done, 2);
        for back in 0..5 {
            assert_eq!(dir.join(name(back)).exists(), back <= PLAIN_DAYS, "{back}");
        }
        let packed = std::fs::read(dir.join(format!("{}.gz", name(4)))).unwrap();
        let mut back = vec![0; text.len()];
        Decompressor::new()
            .gzip_decompress(&packed, &mut back)
            .unwrap();
        assert_eq!(back, text.as_bytes());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
