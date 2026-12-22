//! `book store` and `book quotes`: the listed (coin, moment) pairs, their hours kept in the book store.

use anyhow::{bail, Context, Result};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

use super::pipeline::{self, Job, Opts, Pass};
use super::{Answer, BANDS_PCT, HOUR_MS};

/// The list `coin <tab> ms` (a header line is skipped) as jobs.
pub fn read_list(path: &Path) -> Result<Vec<Job>> {
    let f = std::fs::File::open(path).with_context(|| format!("open {}", path.display()))?;
    let mut all = Vec::new();
    for (n, line) in BufReader::new(f).lines().enumerate() {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        let parsed = line
            .split_once('\t')
            .and_then(|(c, t)| t.trim().parse::<i64>().ok().map(|t| (c, t)));
        let Some((coin, t)) = parsed else {
            if n == 0 {
                continue;
            }
            bail!("{}: line {}: «{line}»", path.display(), n + 1);
        };
        all.push((coin.to_string(), t.div_euclid(HOUR_MS), t));
    }
    Ok(pipeline::jobs(all.into_iter()))
}

fn megabytes(bytes: u64) -> f64 {
    f64::from(u32::try_from(bytes / 1000).unwrap_or(u32::MAX)) / 1000.0
}

fn report(jobs: &[Job], p: &Pass) {
    let count = |s: &str| p.hours.iter().filter(|h| h.status == s).count();
    eprintln!(
        "book: {} moments, {} coin-hours ({} fetched): ok {}, no snapshot {}, missing {}, errors {}, with chain breaks {}; vendor {:.0} MB, store {:.0} MB; {:.2} s wall (fetched files: {:.1} s in threads, {:.1} s on the wire, 429 {}, 5xx {})",
        jobs.iter().map(|j| j.queries.len()).sum::<usize>(),
        jobs.len(),
        p.fetched,
        count("ok"),
        count("no snapshot"),
        count("missing"),
        p.hours.iter().filter(|h| h.failed()).count(),
        p.hours.iter().filter(|h| h.breaks > 0).count(),
        megabytes(p.hours.iter().map(|h| h.bytes).sum()),
        megabytes(p.hours.iter().map(|h| h.stored).sum()),
        p.seconds,
        p.encode_seconds,
        p.download_seconds,
        p.throttled,
        p.server_errors
    );
}

/// `book store`: the hours of the list into the store.
pub fn fill(list: &Path, opts: &Opts) -> Result<()> {
    let jobs = read_list(list)?;
    let opts = Opts {
        answer: false,
        stored_only: false,
        discard: false,
        ..opts.clone()
    };
    let pass = pipeline::pass(&jobs, &opts)?;
    report(&jobs, &pass);
    pass.check()
}

pub fn run(list: &Path, out: &Path, info: Option<&Path>, opts: &Opts) -> Result<()> {
    let jobs = read_list(list)?;
    let info = info.map_or_else(
        || {
            let mut s = out.as_os_str().to_owned();
            s.push(".info");
            PathBuf::from(s)
        },
        Path::to_path_buf,
    );
    let pass = pipeline::pass(&jobs, opts)?;
    let create = |p: &Path| {
        std::fs::File::create(p)
            .map(BufWriter::new)
            .with_context(|| format!("create {}", p.display()))
    };
    let mut o = create(out)?;
    let mut n = create(&info)?;
    writeln!(o, "{}", head())?;
    writeln!(n, "coin\th\tst\tgaps\tbytes")?;
    for (j, h) in jobs.iter().zip(&pass.hours) {
        writeln!(
            n,
            "{}\t{}\t{}\t{}\t{}",
            j.coin, j.hour, h.status, h.breaks, h.bytes
        )?;
        for a in &h.answers {
            writeln!(o, "{}", line(a, &j.coin))?;
        }
    }
    o.flush()?;
    n.flush()?;
    report(&jobs, &pass);
    pass.check()
}

/// The header of an answer file.
pub fn head() -> String {
    let mut h = String::from("T\tbid\task\tage\tsgap");
    for side in ["b", "a"] {
        for x in BANDS_PCT {
            h.push_str(&format!("\t{side}{x}"));
        }
    }
    h.push_str("\tcoin");
    h
}

pub fn line(a: &Answer, coin: &str) -> String {
    let mut s = a.t.to_string();
    match &a.book {
        Some(k) => {
            s.push_str(&format!("\t{}\t{}\t{}\t{}", k.bid, k.ask, k.age, k.sgap));
            for v in k.b.iter().chain(&k.a) {
                s.push_str(&format!("\t{v}"));
            }
        }
        None => s.push_str(&"\tNaN".repeat(4 + 2 * BANDS_PCT.len())),
    }
    s.push('\t');
    s.push_str(coin);
    s
}
