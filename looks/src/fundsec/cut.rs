//! The minutes around the stamps of one coin-day, cut out of the day's public aggTrades file while it streams: kept compact, with
//! what the step rule needs of the whole day (how many prints came before each stamp and their greatest common step).

use super::files;
use super::sim::Tape;
use super::DAY_MS;
use alpha::breakout::xgrid::xcols::date_of_day;
use alpha::wickentry::tape::tick_of;
use alpha::wickwalk::num::{f64_from_i64, i64_from_f64};
use anyhow::{bail, Context, Result};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const MIN_MS: i64 = 60_000;
/// kept around a stamp: from `BEFORE` to `AFTER` it
pub const BEFORE: i64 = 2 * MIN_MS;
pub const AFTER: i64 = 5 * MIN_MS;
/// the two controls, half an hour either side
pub const CONTROLS: [i64; 2] = [-30 * MIN_MS, 30 * MIN_MS];
/// the engine's step is read from at most this many prints
const STEP_PREFIX: usize = 200_000;
const MAGIC: &[u8; 4] = b"FSC2";

/// What one coin-day has to keep.
#[derive(Default, Clone)]
pub struct Want {
    /// half open intervals of ms
    pub spans: Vec<(i64, i64)>,
    /// the stamps of this day
    pub stamps: Vec<i64>,
}

/// coin -> day -> what to keep, from the stamps of each coin. A span that starts before midnight belongs to the day before.
pub fn wanted(stamps: &BTreeMap<String, Vec<i64>>) -> BTreeMap<(String, i64), Want> {
    let mut out: BTreeMap<(String, i64), Want> = BTreeMap::new();
    for (coin, list) in stamps {
        for &t in list {
            out.entry((coin.clone(), t.div_euclid(DAY_MS)))
                .or_default()
                .stamps
                .push(t);
            for shift in [0].into_iter().chain(CONTROLS) {
                let (from, to) = (t + shift - BEFORE, t + shift + AFTER);
                for day in from.div_euclid(DAY_MS)..=(to - 1).div_euclid(DAY_MS) {
                    let span = (from.max(day * DAY_MS), to.min((day + 1) * DAY_MS));
                    out.entry((coin.clone(), day)).or_default().spans.push(span);
                }
            }
        }
    }
    for w in out.values_mut() {
        w.spans.sort_unstable();
        let mut merged: Vec<(i64, i64)> = Vec::new();
        for &(a, b) in &w.spans {
            match merged.last_mut() {
                Some(last) if a <= last.1 => last.1 = last.1.max(b),
                _ => merged.push((a, b)),
            }
        }
        w.spans = merged;
        w.stamps.sort_unstable();
        w.stamps.dedup();
    }
    out
}

/// The kept prints and, per stamp of the day, (prints of the day before it, their step in 1e-8).
#[derive(Default, Clone)]
pub struct Cut {
    pub tape: Tape,
    pub steps: BTreeMap<i64, (u64, i64)>,
}

/// One day while it streams.
#[derive(Default)]
struct Taken {
    prints: Vec<(i64, i64, f64, bool)>,
    /// the first prices of the day, for the step
    head: Vec<(i64, i64)>,
    before: Vec<u64>,
    total: u64,
}

fn take(state: &mut Taken, want: &Want, line: &str) -> Result<()> {
    if !line.starts_with(|c: char| c.is_ascii_digit()) {
        return Ok(());
    }
    let mut col = line.split(',').skip(1);
    let mut next = || col.next().context("short aggTrades line");
    let price = next()?;
    let qty = next()?;
    next()?;
    next()?;
    let t: i64 = next()?.parse().context("time")?;
    let seller = next()?.trim().eq_ignore_ascii_case("true");
    let p = crate::upbitpast::fetch::e8(price)?;
    state.total += 1;
    if state.head.len() < STEP_PREFIX {
        state.head.push((t, p));
    }
    for (slot, &stamp) in state.before.iter_mut().zip(&want.stamps) {
        *slot += u64::from(t < stamp);
    }
    if want.spans.iter().any(|&(a, b)| t >= a && t < b) {
        let qty: f64 = qty.parse().context("quantity")?;
        state
            .prints
            .push((t, p, f64_from_i64(p) / 1e8 * qty, seller));
    }
    Ok(())
}

/// What the whole day said, `None` when the coin has no public file that day. The second number: prints in the file.
pub fn stream(coin: &str, day: i64, want: &Want) -> Result<Option<(Cut, u64)>> {
    let path = format!(
        "{}/daily/aggTrades/{coin}/{coin}-aggTrades-{}.zip",
        files::UM,
        date_of_day(day)
    );
    let mut state = Taken::default();
    let found = files::lines_retried(
        &path,
        &mut state,
        |s| {
            *s = Taken {
                before: vec![0; want.stamps.len()],
                ..Taken::default()
            };
        },
        |s, line| take(s, want, line),
    )?;
    if !found {
        return Ok(None);
    }
    // in time order, prints of one millisecond as the file has them
    state.prints.sort_by_key(|x| x.0);
    state.head.sort_by_key(|x| x.0);
    let head: Vec<i64> = state.head.iter().map(|x| x.1).collect();
    let mut cut = Cut::default();
    for (&stamp, &n) in want.stamps.iter().zip(&state.before) {
        let take = usize::try_from(n).unwrap_or(usize::MAX).min(head.len());
        let tick = tick_of(head.get(..take).unwrap_or(&[]));
        cut.steps
            .insert(stamp, (n, i64_from_f64((tick * 1e8).round()).max(1)));
    }
    for (t, p, v, seller) in state.prints {
        cut.tape.push(t, p, v, seller);
    }
    Ok(Some((cut, state.total)))
}

pub fn path(dir: &Path, coin: &str, day: i64) -> PathBuf {
    dir.join(coin)
        .join(format!("{coin}-{}.cut", date_of_day(day)))
}

/// Written as differences and packed; the bytes written.
pub fn save(to: &Path, cut: &Cut) -> Result<u64> {
    let mut raw = Vec::with_capacity(20 * cut.tape.t.len() + 64);
    let count = |n: usize| u64::try_from(n).unwrap_or(u64::MAX).to_le_bytes();
    raw.extend_from_slice(&count(cut.steps.len()));
    for (&t, &(n, step)) in &cut.steps {
        raw.extend_from_slice(&t.to_le_bytes());
        raw.extend_from_slice(&n.to_le_bytes());
        raw.extend_from_slice(&step.to_le_bytes());
    }
    raw.extend_from_slice(&count(cut.tape.t.len()));
    let diffs = |v: &[i64], raw: &mut Vec<u8>| {
        let mut last = 0;
        for &x in v {
            raw.extend_from_slice(&x.wrapping_sub(last).to_le_bytes());
            last = x;
        }
    };
    diffs(&cut.tape.t, &mut raw);
    diffs(&cut.tape.p, &mut raw);
    for &v in &cut.tape.v {
        raw.extend_from_slice(&v.to_le_bytes());
    }
    raw.extend(cut.tape.seller.iter().map(|&s| u8::from(s)));
    let packed = zstd::bulk::compress(&raw, 6)?;
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut f = std::fs::File::create(to)?;
    f.write_all(MAGIC)?;
    f.write_all(&packed)?;
    Ok(u64::try_from(packed.len() + MAGIC.len()).unwrap_or(u64::MAX))
}

fn word(r: &mut &[u8]) -> Result<[u8; 8]> {
    let mut b = [0_u8; 8];
    r.read_exact(&mut b).context("a cut ends early")?;
    Ok(b)
}

pub fn load(from: &Path) -> Result<Cut> {
    let bytes = std::fs::read(from)?;
    let Some(packed) = bytes.strip_prefix(MAGIC) else {
        bail!("{}: not a cut", from.display());
    };
    let raw = zstd::stream::decode_all(packed)?;
    let mut r = raw.as_slice();
    let mut cut = Cut::default();
    for _ in 0..u64::from_le_bytes(word(&mut r)?) {
        let t = i64::from_le_bytes(word(&mut r)?);
        let n = u64::from_le_bytes(word(&mut r)?);
        let step = i64::from_le_bytes(word(&mut r)?);
        cut.steps.insert(t, (n, step));
    }
    let n = usize::try_from(u64::from_le_bytes(word(&mut r)?))?;
    for column in [&mut cut.tape.t, &mut cut.tape.p] {
        let mut last = 0_i64;
        column.reserve(n);
        for _ in 0..n {
            last = last.wrapping_add(i64::from_le_bytes(word(&mut r)?));
            column.push(last);
        }
    }
    cut.tape.v.reserve(n);
    for _ in 0..n {
        cut.tape.v.push(f64::from_le_bytes(word(&mut r)?));
    }
    anyhow::ensure!(r.len() == n, "a cut ends early");
    cut.tape.seller = r.iter().map(|&b| b == 1).collect();
    Ok(cut)
}
