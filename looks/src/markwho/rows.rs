//! What is kept of a row and of a quiet second, and the arithmetic of both questions. Prices are integers x 1e8: a mark or a print that stands
//! exactly on a round price must be read as standing on it.

use alpha::wickwalk::num::{f64_from_i64, f64_from_usize, i64_from_f64, usize_from_f64};
use anyhow::{ensure, Context, Result};
use std::io::Write as _;
use std::path::Path;

/// 10 ms bins of question 1: `[- 400, + 1000)`.
pub const BINS: usize = 140;
pub const BIN_FROM: i64 = -400;
/// Flags of a row.
pub const CLOSING: u32 = 1;
pub const TAPE: u32 = 2;
/// the row stands before the end of the vendor's list
pub const LISTED: u32 = 4;
/// the coin-day holds a row of 1 % and more (the critic's days)
pub const BIG_DAY: u32 = 8;
/// the coin stands in the first store of mark rows (the critic's coins)
pub const STORE: u32 = 16;
/// the critic's kinds none / one / more (`who2.rs`): not late, and shown or (the list alive and nothing hidden)
pub const HIS: u32 = 32;

/// One printed row of the mark that moved 0.3 % and more.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Row {
    pub coin: u32,
    pub day: i64,
    pub t: i64,
    pub moved: f64,
    pub kind: usize,
    pub flags: u32,
    /// the mark of the row before and of this row
    pub p0: i64,
    pub p1: i64,
    /// the last price's nearest point to `p0` in the second before the stamp (the low of a row up, the high of a row down), 0 = no print
    pub last: i64,
    /// high and low of the last hour and of the UTC day, both up to a whole minute at least 60 s before the stamp (0 = no print)
    pub hour: [i64; 2],
    pub utc: [i64; 2],
    /// $ of the forced side: `[0; + 300)`, `[- 400; - 100)`, `[+ 500; + 800)`
    pub w: f64,
    pub wb: f64,
    pub w2: f64,
    /// $ of the last minute, both sides
    pub m60: f64,
    /// $ of the other side in the first two windows
    pub wo: f64,
    pub wob: f64,
    /// moves of the price into the stamp, %: the last second, 250 ms, 10 s; the price against the index; $ of the last second
    pub sp1: f64,
    pub sp250: f64,
    pub mv10: f64,
    pub idx: f64,
    pub usd1: f64,
    /// $ and count of the shown orders of the forced side in the second
    pub known: f64,
    pub shown: u32,
    /// of them with a print of their side in `[T - 100; T + 5]`
    pub found: u32,
}

const COLS: usize = 27;

impl Row {
    fn cols(&self) -> [f64; COLS] {
        let i = f64_from_i64;
        [
            f64::from(self.coin),
            i(self.day),
            i(self.t),
            self.moved,
            f64_from_usize(self.kind),
            f64::from(self.flags),
            i(self.p0),
            i(self.p1),
            i(self.last),
            i(self.hour[0]),
            i(self.hour[1]),
            i(self.utc[0]),
            i(self.utc[1]),
            self.w,
            self.wb,
            self.w2,
            self.m60,
            self.wo,
            self.wob,
            self.sp1,
            self.sp250,
            self.mv10,
            self.idx,
            self.usd1,
            self.known,
            f64::from(self.shown),
            f64::from(self.found),
        ]
    }

    fn from(c: &[f64]) -> Row {
        let i = i64_from_f64;
        let u = |x: f64| u32::try_from(i64_from_f64(x)).unwrap_or(0);
        Row {
            coin: u(c[0]),
            day: i(c[1]),
            t: i(c[2]),
            moved: c[3],
            kind: usize_from_f64(c[4]),
            flags: u(c[5]),
            p0: i(c[6]),
            p1: i(c[7]),
            last: i(c[8]),
            hour: [i(c[9]), i(c[10])],
            utc: [i(c[11]), i(c[12])],
            w: c[13],
            wb: c[14],
            w2: c[15],
            m60: c[16],
            wo: c[17],
            wob: c[18],
            sp1: c[19],
            sp250: c[20],
            mv10: c[21],
            idx: c[22],
            usd1: c[23],
            known: c[24],
            shown: u(c[25]),
            found: u(c[26]),
        }
    }

    pub fn up(&self) -> bool {
        self.moved > 0.0
    }

    pub fn has(&self, flag: u32) -> bool {
        self.flags & flag != 0
    }

    /// The bin of the row's size: 0.3 - 1, 1 - 1.5, 1.5 - 2, 2 - 2.9, the cap.
    pub fn size(&self) -> usize {
        size_bin(self.moved)
    }

    /// The far end of the way: the nearer to the row before of this row and the last price's nearest point.
    pub fn end(&self) -> Option<i64> {
        way_end(self.up(), self.p0, self.p1, self.last)
    }

    /// The smoothing of the logs: 0.2 % of the $ of the last minute and 10 $.
    pub fn u(&self) -> f64 {
        0.002 * self.m60 + 10.0
    }
}

pub fn size_bin(moved: f64) -> usize {
    match moved.abs() {
        a if a < 1.0 => 0,
        a if a < 1.5 => 1,
        a if a < 2.0 => 2,
        a if a < 2.9 => 3,
        _ => 4,
    }
}

/// `log((w + u) / (before + u))`.
pub fn y(w: f64, before: f64, u: f64) -> f64 {
    ((w + u) / (before + u)).ln()
}

/// The step of the round prices: 10^k / 10 for a price in `[10^k; 10^(k+1))`, in units of 1e-8.
pub fn step(price: i64) -> i64 {
    let mut ten = 1i64;
    while ten <= price / 100 {
        ten *= 10;
    }
    ten
}

/// The end of the way from `p0`; `None` = no way (the last price or the row is not beyond the row before).
pub fn way_end(up: bool, p0: i64, p1: i64, last: i64) -> Option<i64> {
    if last <= 0 {
        return None;
    }
    let end = if up { p1.min(last) } else { p1.max(last) };
    let beyond = if up { end > p0 } else { end < p0 };
    beyond.then_some(end)
}

/// Does a price of the grid `n * step + shift` lie inside the way of length `way` that ends at `end`: `(end - way, end]` for a row up,
/// `[end, end + way)` for a row down (the row before is where the way starts and is not in it).
pub fn on_grid(up: bool, end: i64, way: i64, step: i64, shift: i64) -> bool {
    let from_level = if up { end - shift } else { shift - end };
    from_level.rem_euclid(step) < way
}

/// Does `level` lie inside the same way.
pub fn on_level(up: bool, end: i64, way: i64, level: i64) -> bool {
    let back = if up { end - level } else { level - end };
    (0..way).contains(&back)
}

/// One quiet second of the pool of twins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quiet {
    pub coin: u32,
    pub t: i64,
    /// `- sp1, - sp250, mv10, idx, ln(usd1 + 100)`: the features of a row that went up
    pub f: [f32; 5],
    /// $ of the buyers and of the sellers in `[0; + 300)` and in `[- 400; - 100)`
    pub w: [f32; 2],
    pub wb: [f32; 2],
    pub m60: f32,
}

const QCOLS: usize = 12;

pub fn features(sp1: f64, sp250: f64, mv10: f64, idx: f64, usd1: f64) -> [f64; 5] {
    [-sp1, -sp250, mv10, idx, (usd1 + 100.0).ln()]
}

/// Append the records of one file as little-endian f64.
pub fn put(out: &mut impl std::io::Write, cols: &[f64]) -> Result<()> {
    for x in cols {
        out.write_all(&x.to_le_bytes())?;
    }
    Ok(())
}

fn floats(path: &Path, width: usize) -> Result<Vec<f64>> {
    let raw = std::fs::read(path).with_context(|| path.display().to_string())?;
    ensure!(raw.len() % (8 * width) == 0, "{}: cut", path.display());
    Ok(raw
        .chunks_exact(8)
        .map(|c| f64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]))
        .collect())
}

/// What one coin gave.
#[derive(Default)]
pub struct Part {
    pub rows: Vec<Row>,
    /// (place in `rows`, $ by 10 ms) of the rows of question 1
    pub bins: Vec<(usize, Vec<f32>)>,
    pub pool: Vec<Quiet>,
    pub outs: Outs,
}

/// What was lost on the way.
#[derive(Default, Clone, Copy)]
pub struct Outs {
    /// rows of 0.3 % and more after a silence of the mark
    pub silence: usize,
    /// the same, reset by the mark 15 % off the index
    pub far: usize,
    /// coin-days with rows and no tape
    pub no_tape: usize,
    pub coin_days: usize,
}

impl Outs {
    pub fn add(&mut self, o: Outs) {
        self.silence += o.silence;
        self.far += o.far;
        self.no_tape += o.no_tape;
        self.coin_days += o.coin_days;
    }
}

/// The dump of `walk` as `read` takes it.
pub struct Data {
    pub coins: Vec<String>,
    pub rows: Vec<Row>,
    /// by the place of the row in `rows`
    pub bins: Vec<(usize, Vec<f32>)>,
    pub pool: Vec<Quiet>,
    pub outs: Outs,
}

pub fn save(dir: &Path, coins: &[String], parts: &[Part]) -> Result<()> {
    let file = |n: &str| -> Result<_> {
        let p = dir.join(n);
        Ok(std::io::BufWriter::new(
            std::fs::File::create(&p).with_context(|| p.display().to_string())?,
        ))
    };
    let (mut rows, mut bins, mut pool) = (file("rows.bin")?, file("bins.bin")?, file("pool.bin")?);
    let (mut base, mut outs) = (0, Outs::default());
    for part in parts {
        for r in &part.rows {
            put(&mut rows, &r.cols())?;
        }
        for (i, v) in &part.bins {
            put(&mut bins, &[f64_from_usize(base + i)])?;
            put(
                &mut bins,
                &v.iter().map(|&x| f64::from(x)).collect::<Vec<_>>(),
            )?;
        }
        for q in &part.pool {
            let mut c = [0.0; QCOLS];
            c[0] = f64::from(q.coin);
            c[1] = f64_from_i64(q.t);
            for (to, from) in c[2..].iter_mut().zip(q.f.iter().chain(&q.w).chain(&q.wb)) {
                *to = f64::from(*from);
            }
            c[11] = f64::from(q.m60);
            put(&mut pool, &c)?;
        }
        base += part.rows.len();
        outs.add(part.outs);
    }
    rows.flush()?;
    bins.flush()?;
    pool.flush()?;
    std::fs::write(dir.join("coins.txt"), coins.join("\n"))?;
    std::fs::write(
        dir.join("outs.txt"),
        format!(
            "{} {} {} {}",
            outs.silence, outs.far, outs.no_tape, outs.coin_days
        ),
    )?;
    Ok(())
}

impl Data {
    pub fn load(dir: &Path) -> Result<Data> {
        let rows = floats(&dir.join("rows.bin"), COLS)?
            .chunks_exact(COLS)
            .map(Row::from)
            .collect();
        let bins = floats(&dir.join("bins.bin"), BINS + 1)?
            .chunks_exact(BINS + 1)
            .map(|c| {
                (
                    usize_from_f64(c[0]),
                    c[1..]
                        .iter()
                        .map(|&x| alpha::wickwalk::num::f32_from_f64(x))
                        .collect(),
                )
            })
            .collect();
        let f = alpha::wickwalk::num::f32_from_f64;
        let pool = floats(&dir.join("pool.bin"), QCOLS)?
            .chunks_exact(QCOLS)
            .map(|c| Quiet {
                coin: u32::try_from(i64_from_f64(c[0])).unwrap_or(0),
                t: i64_from_f64(c[1]),
                f: [f(c[2]), f(c[3]), f(c[4]), f(c[5]), f(c[6])],
                w: [f(c[7]), f(c[8])],
                wb: [f(c[9]), f(c[10])],
                m60: f(c[11]),
            })
            .collect();
        let coins = std::fs::read_to_string(dir.join("coins.txt"))?
            .lines()
            .map(String::from)
            .collect();
        let text = std::fs::read_to_string(dir.join("outs.txt"))?;
        let mut n = text.split_whitespace().map(str::parse::<usize>);
        let mut next = || n.next().context("outs")?.context("outs");
        let outs = Outs {
            silence: next()?,
            far: next()?,
            no_tape: next()?,
            coin_days: next()?,
        };
        Ok(Data {
            coins,
            rows,
            bins,
            pool,
            outs,
        })
    }

    pub fn name(&self, coin: u32) -> &str {
        usize::try_from(coin)
            .ok()
            .and_then(|i| self.coins.get(i))
            .map_or("?", String::as_str)
    }
}
