//! The prints around each send are some 140 MB a day: a `sends-DATE.tsv` older than two days is packed to `.gz`, on a thread of
//! its own, one file a call. The plain file goes only after the packed one is read back whole.

use crate::clock::date_of_day;
use libdeflater::{CompressionLvl, Compressor, Decompressor};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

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

/// The plain text a packed file holds; `None` = it does not read back as one.
fn unpacked(file: &Path, most: usize) -> io::Result<Option<Vec<u8>>> {
    let packed = std::fs::read(file)?;
    let mut back = vec![0; most];
    let read = Decompressor::new().gzip_decompress(&packed, &mut back);
    Ok(read.ok().map(|n| {
        back.truncate(n);
        back
    }))
}

/// `sends-DATE.tsv.gz`, else the first `sends-DATE.tsv.N.gz` that is free.
fn free_name(plain: &Path) -> PathBuf {
    let with = |tail: String| {
        let mut to = plain.as_os_str().to_owned();
        to.push(tail);
        PathBuf::from(to)
    };
    let first = with(".gz".into());
    if !first.exists() {
        return first;
    }
    let mut n = 2;
    loop {
        let next = with(format!(".{n}.gz"));
        if !next.exists() {
            return next;
        }
        n += 1;
    }
}

fn pack(plain: &Path) -> io::Result<()> {
    let text = std::fs::read(plain)?;
    let mut first = plain.as_os_str().to_owned();
    first.push(".gz");
    let first = PathBuf::from(first);
    // a program that ended between the rename and the removal left both: the packed one is whole, the plain one goes
    if first.exists() && unpacked(&first, text.len())?.is_some_and(|back| back == text) {
        return std::fs::remove_file(plain);
    }
    // one that holds something else is kept as it is, and this day is packed beside it
    let to = free_name(plain);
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
    match unpacked(&tmp, text.len())? {
        Some(back) if back == text => {}
        _ => return Err(bad("the packed file does not read back")),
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

/// One old day packed on a new thread, unless the one before is still at it.
pub fn in_background(dir: PathBuf, today: i64) {
    static AT_IT: AtomicBool = AtomicBool::new(false);
    if AT_IT.swap(true, Ordering::AcqRel) {
        return;
    }
    let started = std::thread::Builder::new()
        .name("bot-pack".into())
        .spawn(move || {
            match one_old_day(&dir, today) {
                Ok(Some(file)) => eprintln!("packed {}", file.display()),
                Ok(None) => {}
                Err(e) => eprintln!("sends not packed: {e}"),
            }
            AT_IT.store(false, Ordering::Release);
        });
    if let Err(e) = started {
        eprintln!("sends not packed: {e}");
        AT_IT.store(false, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A program that ended between the rename and the removal left both files of a day.
    #[test]
    fn both_files_of_a_day_hold_no_later_day_back() {
        let dir = std::env::temp_dir().join(format!("alpha-pack-two-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let today = 20_000;
        let name = |back: i64| format!("sends-{}.tsv", date_of_day(today - back));
        for back in [5, 4, 3] {
            std::fs::write(dir.join(name(back)), format!("day {back}\n")).unwrap();
        }
        // day 5: the packed file is whole; day 4: something else stands under its name
        pack(&dir.join(name(5))).unwrap();
        std::fs::write(dir.join(name(5)), "day 5\n").unwrap();
        std::fs::write(dir.join(format!("{}.gz", name(4))), "not a gzip").unwrap();
        while one_old_day(&dir, today).unwrap().is_some() {}
        for back in [5, 4, 3] {
            assert!(!dir.join(name(back)).exists(), "{back}");
        }
        let kept = std::fs::read(dir.join(format!("{}.gz", name(4)))).unwrap();
        assert_eq!(kept, b"not a gzip");
        let beside = unpacked(&dir.join(format!("{}.2.gz", name(4))), 64).unwrap();
        assert_eq!(beside.as_deref(), Some(b"day 4\n".as_slice()));
        std::fs::remove_dir_all(&dir).unwrap();
    }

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
