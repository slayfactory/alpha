//! `stick-end paths`: one pass over the tick store writes the prints of every stick (from 2 s before its blow to 10 min after its end) to one file a coin; `read` never opens the tape again.
//! Prints of one ms, price and side are one record with their notionals summed. After 61 s past the end only a new high or low since the true end is kept: the way back reads the same.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use super::stick::{stick_of, Blow, Print, Stick};
use crate::wickentry::newhighs::event::{Tape, DAY_MS};
use crate::wickentry::newhighs::events::{load, parallel};
use crate::wickentry::newhighs::tsv;
use crate::wickentry::retune::driver::parse_blocks;
use crate::wickwalk::num::{f64_from_i64, i64_from_f64};
use crate::wickwalk::tape::CoinTape;

/// The list a stick came from.
pub const MAIN: u8 = 1;
pub const WIDE: u8 = 2;
/// The blows of the orders of the cell whose lots are read.
pub const LOTS: u8 = 3;

const FULL_AFTER_MS: i64 = 61_000;
const TAIL_MS: i64 = 600_000;
/// The next day is loaded when a blow stands this close to midnight.
const NEXT_MS: i64 = 3_600_000 + TAIL_MS;

#[derive(clap::Args, Debug)]
pub struct PathArgs {
    /// the tick store
    #[arg(long)]
    pub root: PathBuf,
    /// `events.tsv` of `new-highs` (the blows of 5 %)
    #[arg(long)]
    pub main: PathBuf,
    /// `wide-list.tsv` of `who-blow` (the blows of 2.5 %)
    #[arg(long)]
    pub wide: PathBuf,
    /// `blow-orders.tsv` of cell 1504, one a grid
    #[arg(long, num_args = 1..)]
    pub orders: Vec<PathBuf>,
    /// `key:first-day:last-day,...`; no day after the last is opened
    #[arg(long)]
    pub blocks: String,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long, default_value_t = 8)]
    pub threads: usize,
}

/// One blow to be cut out of the tape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Want {
    pub list: u8,
    pub t_blow: i64,
    /// +1 a rise, -1 a fall
    pub d: i64,
    pub ref_p: i64,
}

impl Want {
    pub fn x(&self) -> f64 {
        if self.list == WIDE {
            0.025
        } else {
            0.05
        }
    }

    pub fn blow(&self) -> Blow {
        Blow {
            d: self.d,
            ref_p: self.ref_p,
            t_blow: self.t_blow,
            x: self.x(),
        }
    }
}

/// The prints of one stick.
pub struct Seg {
    pub want: Want,
    pub prints: Vec<Print>,
}

fn varint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push(u8::try_from(v & 0x7F).unwrap_or(0) | 0x80);
        v >>= 7;
    }
    out.push(u8::try_from(v).unwrap_or(0));
}

fn zigzag(out: &mut Vec<u8>, v: i64) {
    varint(
        out,
        u64::from_ne_bytes(((v << 1) ^ (v >> 63)).to_ne_bytes()),
    );
}

struct Reader<'a> {
    b: &'a [u8],
}

impl Reader<'_> {
    fn u(&mut self) -> Option<u64> {
        let (mut v, mut shift) = (0u64, 0u32);
        loop {
            let (&x, rest) = self.b.split_first()?;
            self.b = rest;
            v |= u64::from(x & 0x7F) << shift;
            if x < 0x80 {
                return Some(v);
            }
            shift += 7;
        }
    }

    fn i(&mut self) -> Option<i64> {
        let v = self.u()?;
        Some(
            i64::from_ne_bytes((v >> 1).to_ne_bytes()) ^ -i64::from_ne_bytes((v & 1).to_ne_bytes()),
        )
    }

    fn f32(&mut self) -> Option<f32> {
        let (head, rest) = self.b.split_at_checked(4)?;
        self.b = rest;
        Some(f32::from_le_bytes(head.try_into().ok()?))
    }
}

pub fn encode(out: &mut Vec<u8>, w: &Want, prints: &[Print]) {
    out.push(w.list);
    zigzag(out, w.t_blow);
    zigzag(out, w.d);
    zigzag(out, w.ref_p);
    varint(out, u64::try_from(prints.len()).unwrap_or(0));
    let (mut t, mut p) = (w.t_blow, w.ref_p);
    for q in prints {
        zigzag(out, q.t - t);
        zigzag(out, q.p - p);
        out.push(u8::from(q.bm));
        out.extend(crate::wickwalk::num::f32_from_f64(q.usd).to_le_bytes());
        (t, p) = (q.t, q.p);
    }
}

pub fn decode(raw: &[u8]) -> Option<Vec<Seg>> {
    let mut r = Reader { b: raw };
    let mut out = Vec::new();
    while let Some((&list, rest)) = r.b.split_first() {
        r.b = rest;
        let want = Want {
            list,
            t_blow: r.i()?,
            d: r.i()?,
            ref_p: r.i()?,
        };
        let n = usize::try_from(r.u()?).ok()?;
        let mut prints = Vec::with_capacity(n);
        let (mut t, mut p) = (want.t_blow, want.ref_p);
        for _ in 0..n {
            t += r.i()?;
            p += r.i()?;
            let (&bm, rest) = r.b.split_first()?;
            r.b = rest;
            prints.push(Print {
                t,
                p,
                bm: bm == 1,
                usd: f64::from(r.f32()?),
            });
        }
        out.push(Seg { want, prints });
    }
    Some(out)
}

pub fn read_coin(path: &Path) -> Result<Vec<Seg>> {
    let z = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let raw = zstd::stream::decode_all(z.as_slice())?;
    decode(&raw).with_context(|| format!("a broken path file {}", path.display()))
}

/// The prints of `tape` with `from <= t <= to`, those of one ms, price and side together.
pub fn prints_of(tape: &Tape, from: i64, to: i64) -> Vec<Print> {
    let mut out: Vec<Print> = Vec::new();
    for k in tape.at_or_after(from)..tape.len() {
        let t = tape.time(k);
        if t > to {
            break;
        }
        let (p, bm) = (tape.price(k), tape.bm.get(k).copied().unwrap_or(false));
        let usd = tape.v.get(k).copied().unwrap_or(0.0);
        match out.last_mut() {
            Some(q) if q.t == t && q.p == p && q.bm == bm => q.usd += usd,
            _ => out.push(Print { t, p, bm, usd }),
        }
    }
    out
}

/// The segment kept of a stick: the full prints to 61 s past its end, then only new highs and lows since its true end.
pub fn thin(mut prints: Vec<Print>, s: &Stick) -> Vec<Print> {
    let full = s.t_end + FULL_AFTER_MS;
    let (mut lo, mut hi) = (i64::MAX, i64::MIN);
    prints.retain(|q| {
        if q.t < s.t_far {
            return true;
        }
        let record = q.p < lo || q.p > hi;
        lo = lo.min(q.p);
        hi = hi.max(q.p);
        q.t <= full || record
    });
    prints
}

/// The blows of one list file, by coin; LYNUSDT is out.
fn listed(
    path: &Path,
    list: u8,
    cols: [&str; 4],
    ref_of: impl Fn(&tsv::Row) -> i64,
    out: &mut BTreeMap<String, BTreeSet<Want>>,
) -> Result<()> {
    let t = tsv::read(path)?;
    t.require(&cols)?;
    let [coin, sd, t_blow, _] = cols;
    for r in t.rows() {
        let sym = r.str(coin);
        if sym == "LYNUSDT" {
            continue;
        }
        out.entry(sym.to_string()).or_default().insert(Want {
            list,
            t_blow: r.i(t_blow),
            // the table's side is the order's: against the blow
            d: -r.i(sd),
            ref_p: ref_of(&r),
        });
    }
    Ok(())
}

pub fn run(a: &PathArgs) -> Result<()> {
    let started = std::time::Instant::now();
    let blocks = parse_blocks(&a.blocks)?;
    let (Some(first), Some(last)) = (blocks.first(), blocks.last()) else {
        bail!("no blocks");
    };
    let (lo, hi) = (first.lo, last.hi - 1);
    let e8 = |x: Option<f64>| i64_from_f64((x.unwrap_or(0.0) * 1e8).round());
    let mut wants: BTreeMap<String, BTreeSet<Want>> = BTreeMap::new();
    listed(
        &a.main,
        MAIN,
        ["sym", "sd", "t_blow", "ref_e8"],
        |r| r.i("ref_e8"),
        &mut wants,
    )?;
    listed(
        &a.wide,
        WIDE,
        ["coin", "sd", "t_blow_ms", "ref_price"],
        |r| e8(r.f("ref_price")),
        &mut wants,
    )?;
    for p in &a.orders {
        listed(
            p,
            LOTS,
            ["coin", "sd", "t_blow_ms", "ref_price"],
            |r| e8(r.f("ref_price")),
            &mut wants,
        )?;
    }
    std::fs::create_dir_all(&a.out)?;
    let coins: Vec<(String, BTreeSet<Want>)> = wants.into_iter().collect();
    let done = parallel(coins.len(), a.threads, |k| -> Result<[u64; 5]> {
        let Some((sym, set)) = coins.get(k) else {
            return Ok([0; 5]);
        };
        coin(a, sym, set, (lo, hi))
    })?;
    let mut tot = [0u64; 5];
    for r in done {
        for (a, b) in tot.iter_mut().zip(r?) {
            *a += b;
        }
    }
    println!(
        "coins {}, sticks written {}, no print at the threshold {}, no tape {}, stopped by the end of the tape {}, {:.0} MB, wall {:.0} s",
        coins.len(),
        tot[0],
        tot[1],
        tot[2],
        tot[3],
        f64_from_i64(i64::try_from(tot[4]).unwrap_or(0)) / 1e6,
        started.elapsed().as_secs_f64()
    );
    Ok(())
}

/// One coin: `[written, no threshold, no tape, the tape ran out, bytes]`.
fn coin(a: &PathArgs, sym: &str, set: &BTreeSet<Want>, (lo, hi): (i64, i64)) -> Result<[u64; 5]> {
    let mut tape = CoinTape::with_last_day(&a.root, sym, hi);
    let mut by_day: BTreeMap<i64, Vec<Want>> = BTreeMap::new();
    for &w in set {
        let d = w.t_blow.div_euclid(DAY_MS);
        if d >= lo && d <= hi {
            by_day.entry(d).or_default().push(w);
        }
    }
    let mut out = Vec::new();
    let mut n = [0u64; 5];
    for (d, wants) in by_day {
        let mut days = Vec::with_capacity(3);
        if wants.iter().any(|w| w.t_blow - 2_000 < d * DAY_MS) {
            days.push(d - 1);
        }
        days.push(d);
        if d < hi && wants.iter().any(|w| w.t_blow + NEXT_MS >= (d + 1) * DAY_MS) {
            days.push(d + 1);
        }
        let (win, _) = load(&mut tape, &days);
        for w in wants {
            let all = prints_of(&win, w.t_blow - 2_000, w.t_blow + NEXT_MS);
            let Some(s) = stick_of(&all, &w.blow()) else {
                let slot = usize::from(!all.is_empty());
                if let Some(x) = n.get_mut(2 - slot) {
                    *x += 1;
                }
                continue;
            };
            // a stick longer than an hour is read again from the whole window
            let all = if s.t_end + TAIL_MS > w.t_blow + NEXT_MS {
                prints_of(&win, w.t_blow - 2_000, s.t_end + TAIL_MS)
            } else {
                all
            };
            let Some(s) = stick_of(&all, &w.blow()) else {
                continue;
            };
            n[0] += 1;
            n[3] += u64::from(s.why == super::stick::EndWhy::Tape);
            let cut = all.partition_point(|q| q.t <= s.t_end + TAIL_MS);
            let mut all = all;
            all.truncate(cut);
            encode(&mut out, &w, &thin(all, &s));
        }
    }
    let z = zstd::stream::encode_all(out.as_slice(), 3)?;
    n[4] = u64::try_from(z.len()).unwrap_or(0);
    std::fs::write(a.out.join(format!("{sym}.stk")), &z).context("write a path file")?;
    Ok(n)
}
