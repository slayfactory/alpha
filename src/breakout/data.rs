//! Binance minute bars → a compact cache `<SYM>.b42` (once) and loading into memory.
//!
//! Prices — `i64` in units of 1e-8 (the exchange's decimal string is parsed exactly, without `f64`); turnover in the quote
//! currency — `i64` in units of 1e-5. A minute without a row (a hole) — `open == 0`; zero volume is an ordinary minute bar.
//! The grid — minutes from 2026-09-01 00:00 UTC (`T0_MS`) to 2026-11-19 23:59 (`N_MIN` minutes). Before v19 the grid ended on 13.11 (74 days);
//! v20 (TK-592, §13.18) extended it by the deferred days — days without minute-bar or trade files stay empty (`open == 0`).

use super::par_map;
use super::tick::mul_div;
use anyhow::{bail, Context, Result};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const T0_MS: i64 = 1_788_220_800_000;
const T0_DATE: (i32, u32, u32) = (2026, 9, 1);
pub const MIN_MS: i64 = 60_000;
pub const DAYS_TOTAL: usize = 80;
pub const N_MIN: usize = DAYS_TOTAL * 1440;
/// The first traded day (15.09) — before it the warm-up.
pub const START_DAY: usize = 14;
pub const START_MIN: usize = START_DAY * 1440;
pub const COUNT_DAYS: usize = 60;
pub const HALF_DAYS: usize = 30;
pub const SCALE: i64 = 100_000_000;
pub const NATR_PERIODS: [usize; 3] = [15, 30, 60];
/// TK-676 (`vs`, `vz`): windows of the stop volatility sources, minutes: codes 1–4 — NATR of these periods, 5–8 — the realized volatility of these windows.
pub const VOL_PERIODS: [usize; 4] = [5, 15, 30, 60];
/// TK-790: 120 added at the end (П-42 grid §13.84: tf 30 · 60 · 120 · 240); TK-792: 15 — right after (owner 30.11: «до 30 минут или 15?»).
/// The order of the previous four and their results do not change; a candle must divide the day (`N_MIN / tf` is an integer).
pub const TF_MINUTES: [usize; 5] = [30, 60, 240, 120, 15];
const MAGIC: [u8; 4] = *b"B42\x01";

/// Start of the minute-bar grid: date and ms UTC. Default 2026-09-01 (`T0_MS`); `P42_T0=<YYYY-MM-DD>` (TK-594, §13.20) shifts the grid — for past days
/// (`2026-07-18`: grid day 14 = 01.08). Read once; a wrong date — a stop, not a quiet fallback to the default.
#[allow(clippy::panic)]
fn grid_start() -> (chrono::NaiveDate, i64) {
    static G: std::sync::OnceLock<(chrono::NaiveDate, i64)> = std::sync::OnceLock::new();
    *G.get_or_init(|| {
        let d = match std::env::var("P42_T0") {
            Ok(v) => chrono::NaiveDate::parse_from_str(&v, "%Y-%m-%d")
                .unwrap_or_else(|e| panic!("P42_T0={v}: {e}")),
            Err(_) => {
                chrono::NaiveDate::from_ymd_opt(T0_DATE.0, T0_DATE.1, T0_DATE.2).unwrap_or_default()
            }
        };
        let ms = d
            .and_hms_opt(0, 0, 0)
            .map_or(T0_MS, |t| t.and_utc().timestamp_millis());
        (d, ms)
    })
}

/// Grid start, ms UTC (see `grid_start`).
pub fn t0_ms() -> i64 {
    grid_start().1
}

/// Decimal string → an integer in units of `10^-digits` (extra digits are dropped).
pub fn parse_dec(b: &[u8], digits: usize) -> Option<i64> {
    let (neg, b) = match b.first()? {
        b'-' => (true, &b[1..]),
        _ => (false, b),
    };
    let mut ip: i64 = 0;
    let mut i = 0;
    while i < b.len() && b[i] != b'.' {
        let d = b[i].wrapping_sub(b'0');
        if d > 9 {
            return None;
        }
        ip = ip.checked_mul(10)?.checked_add(i64::from(d))?;
        i += 1;
    }
    let mut frac: i64 = 0;
    let mut nd = 0;
    if i < b.len() {
        i += 1;
        while i < b.len() {
            let d = b[i].wrapping_sub(b'0');
            if d > 9 {
                return None;
            }
            if nd < digits {
                frac = frac * 10 + i64::from(d);
                nd += 1;
            }
            i += 1;
        }
    }
    while nd < digits {
        frac *= 10;
        nd += 1;
    }
    let v = ip
        .checked_mul(10i64.pow(digits as u32))?
        .checked_add(frac)?;
    Some(if neg { -v } else { v })
}

#[derive(Debug, Clone)]
pub struct Cols {
    pub o: Vec<i64>,
    pub h: Vec<i64>,
    pub l: Vec<i64>,
    pub c: Vec<i64>,
    pub qv: Vec<i64>,
}

impl Default for Cols {
    fn default() -> Self {
        Self::new()
    }
}

impl Cols {
    pub fn new() -> Self {
        Cols {
            o: vec![0; N_MIN],
            h: vec![0; N_MIN],
            l: vec![0; N_MIN],
            c: vec![0; N_MIN],
            qv: vec![0; N_MIN],
        }
    }
}

/// TK-907 / TK-913: Binance spot files from 2025-01-01 carry microseconds (16 digits); futures and older spot — milliseconds (13).
/// The unit is switched by value (no date guessing): a time ≥ 10^14 is µs (10^14 ms is year 5138, 10^14 µs is 1973).
pub const US_FROM: i64 = 100_000_000_000_000;

/// Epoch time in ms or µs (by value, `US_FROM`) → ms; µs are floored.
pub fn to_ms(t: i64) -> i64 {
    if t >= US_FROM {
        t.div_euclid(1000)
    } else {
        t
    }
}

/// What `parse_day` did with the lines of one daily file. No row is dropped silently: every non-empty line is a row, the header,
/// a bad line (not digit-led and not the header) or out of the grid; callers print `bad` / `out_of_grid` with the file path.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DayStat {
    pub rows: usize,
    pub header: usize,
    pub bad: usize,
    pub out_of_grid: usize,
    /// The first skipped line (bad or out of the grid), for the warning.
    pub first_skipped: Option<String>,
}

impl DayStat {
    pub fn skipped(&self) -> usize {
        self.bad + self.out_of_grid
    }

    /// One warning line on stderr when the file had skipped lines.
    pub fn warn(&self, file: &str) {
        if self.skipped() > 0 {
            eprintln!(
                "warning: {file}: skipped lines: bad {}, out of grid {}; first: {}",
                self.bad,
                self.out_of_grid,
                self.first_skipped.as_deref().unwrap_or("")
            );
        }
    }

    fn skip(&mut self, line: &[u8]) {
        if self.first_skipped.is_none() {
            self.first_skipped = Some(String::from_utf8_lossy(line).into_owned());
        }
    }
}

/// Rows of a daily klines file → columns. `open_time` in ms (futures, spot before 2025) or µs (spot from 2025-01-01) — by value (`to_ms`).
/// A digit-led line that does not parse is an error; the `open_time` header is skipped; any other line is counted in `DayStat`.
pub fn parse_day(buf: &[u8], cols: &mut Cols) -> Result<DayStat> {
    let t0 = t0_ms();
    let mut st = DayStat::default();
    for line in buf.split(|&c| c == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty() {
            continue;
        }
        if !line[0].is_ascii_digit() {
            if line.starts_with(b"open_time,") {
                st.header += 1;
            } else {
                st.bad += 1;
                st.skip(line);
            }
            continue;
        }
        let mut f = line.split(|&c| c == b',');
        let (Some(ot), Some(o), Some(h), Some(l), Some(c), Some(_), Some(_), Some(qv)) = (
            f.next(),
            f.next(),
            f.next(),
            f.next(),
            f.next(),
            f.next(),
            f.next(),
            f.next(),
        ) else {
            bail!("строка не 8 полей: {}", String::from_utf8_lossy(line));
        };
        let ot = to_ms(parse_dec(ot, 0).context("open_time")?);
        let idx = (ot - t0) / MIN_MS;
        if ot < t0 || idx as usize >= N_MIN {
            st.out_of_grid += 1;
            st.skip(line);
            continue;
        }
        let i = idx as usize;
        cols.o[i] = parse_dec(o, 8).context("open")?;
        cols.h[i] = parse_dec(h, 8).context("high")?;
        cols.l[i] = parse_dec(l, 8).context("low")?;
        cols.c[i] = parse_dec(c, 8).context("close")?;
        cols.qv[i] = parse_dec(qv, 5).context("quote_volume")?;
        st.rows += 1;
    }
    Ok(st)
}

#[derive(Debug, Clone, Copy)]
pub struct Fund {
    pub min: u32,
    pub rate_e8: i64,
    pub mark: i64,
}

fn parse_funding(buf: &[u8]) -> Result<Vec<Fund>> {
    let t0 = t0_ms();
    let mut v = Vec::new();
    for line in buf.split(|&c| c == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty() || !line[0].is_ascii_digit() {
            continue;
        }
        let mut f = line.split(|&c| c == b',');
        let (Some(t), Some(r), Some(m)) = (f.next(), f.next(), f.next()) else {
            bail!("funding: мало полей");
        };
        let t = parse_dec(t, 0).context("funding_time")?;
        if t < t0 {
            continue;
        }
        let min = (t - t0) / MIN_MS;
        if min as usize >= N_MIN {
            continue;
        }
        v.push(Fund {
            min: min as u32,
            rate_e8: parse_dec(r, 8).context("funding_rate")?,
            mark: parse_dec(m, 8).context("mark_price")?,
        });
    }
    v.sort_by_key(|f| f.min);
    Ok(v)
}

pub fn day_string(d: usize) -> String {
    grid_start()
        .0
        .checked_add_days(chrono::Days::new(d as u64))
        .map(|x| x.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

#[derive(Debug, Default, Clone)]
pub struct ConvertStat {
    pub name: String,
    pub rows: usize,
    pub holes_a: usize,
    pub holes_b: usize,
    pub holes_warm: usize,
    pub funding_rows: usize,
    /// TK-913: lines skipped by `parse_day` (bad + out of the grid), summed over days.
    pub skipped: usize,
}

fn write_cache(path: &Path, cols: &Cols, fund: &[Fund]) -> Result<()> {
    let mut out = Vec::with_capacity(8 + 5 * 8 * N_MIN + 4 + fund.len() * 24);
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&(N_MIN as u32).to_le_bytes());
    for col in [&cols.o, &cols.h, &cols.l, &cols.c, &cols.qv] {
        for v in col.iter() {
            out.extend_from_slice(&v.to_le_bytes());
        }
    }
    out.extend_from_slice(&(fund.len() as u32).to_le_bytes());
    for f in fund {
        out.extend_from_slice(&i64::from(f.min).to_le_bytes());
        out.extend_from_slice(&f.rate_e8.to_le_bytes());
        out.extend_from_slice(&f.mark.to_le_bytes());
    }
    fs::write(path, out).with_context(|| format!("запись {}", path.display()))
}

/// TK-899 (В-258): a daily klines file `<day>.csv`; `None` — no such file. A link whose target is gone (the historical kline sets were deleted,
/// the window caches are their kept form) is an error, not an absent day: a convert over such a tree must not write a `.b42` without those days.
fn read_day_file(p: &Path) -> Result<Option<Vec<u8>>> {
    match fs::read(p) {
        Ok(buf) => Ok(Some(buf)),
        Err(e) if fs::symlink_metadata(p).is_ok() => Err(e).with_context(|| {
            format!(
                "{}: the link's file is gone (В-258: re-download the day)",
                p.display()
            )
        }),
        Err(_) => Ok(None),
    }
}

fn convert_one(src: &Path, out: &Path, name: &str) -> Result<ConvertStat> {
    let dir = src.join(name);
    let mut cols = Cols::new();
    let mut rows = 0;
    let mut skipped = 0;
    for d in 0..DAYS_TOTAL {
        let p = dir.join(format!("{}.csv", day_string(d)));
        if let Some(buf) = read_day_file(&p)? {
            let ds = parse_day(&buf, &mut cols).with_context(|| p.display().to_string())?;
            ds.warn(&p.display().to_string());
            rows += ds.rows;
            skipped += ds.skipped();
        }
    }
    let fund = match fs::read(dir.join("funding.csv")) {
        Ok(b) => parse_funding(&b)?,
        Err(_) => Vec::new(),
    };
    write_cache(&out.join(format!("{name}.b42")), &cols, &fund)?;
    // holes — only inside the listing (between the coin's first and last minute bar), by window parts
    let first = cols.o.iter().position(|&x| x != 0);
    let last = cols.o.iter().rposition(|&x| x != 0);
    let mut st = ConvertStat {
        name: name.to_string(),
        rows,
        funding_rows: fund.len(),
        skipped,
        ..Default::default()
    };
    if let (Some(a), Some(b)) = (first, last) {
        for m in a..=b {
            if cols.o[m] == 0 {
                match m / 1440 {
                    d if d < START_DAY => st.holes_warm += 1,
                    d if d < START_DAY + HALF_DAYS => st.holes_a += 1,
                    _ => st.holes_b += 1,
                }
            }
        }
    }
    Ok(st)
}

/// Directory `<src>/<SYM>/<день>.csv` + `funding.csv` → `<out>/<SYM>.b42`.
pub fn convert(src: &Path, out: &Path, threads: usize) -> Result<Vec<ConvertStat>> {
    fs::create_dir_all(out)?;
    let mut names: Vec<String> = Vec::new();
    for e in fs::read_dir(src)? {
        let e = e?;
        if e.file_type()?.is_dir() {
            if let Some(n) = e.file_name().to_str() {
                names.push(n.to_string());
            }
        }
    }
    names.sort();
    // a coin is included if it has at least one daily file in the traded window (15.09–13.11): listings after 01.10 too
    names.retain(|n| {
        (START_DAY..DAYS_TOTAL).any(|d| {
            fs::symlink_metadata(src.join(n).join(format!("{}.csv", day_string(d)))).is_ok()
        })
    });
    let res = par_map(&names, threads, |n| convert_one(src, out, n));
    res.into_iter().collect()
}

pub struct Bars {
    pub o: Vec<i64>,
    pub h: Vec<i64>,
    pub l: Vec<i64>,
    pub c: Vec<i64>,
    pub ok: Vec<bool>,
}

pub fn build_bars(cols: &Cols, tfm: usize) -> Bars {
    bars_of(&cols.o, &cols.h, &cols.l, &cols.c, tfm)
}

/// Bars of timeframe `tfm` minutes from the minute-bar series (`Sym` keeps the series itself and builds the bars lazily).
fn bars_of(co: &[i64], ch: &[i64], cl: &[i64], cc: &[i64], tfm: usize) -> Bars {
    let nb = N_MIN / tfm;
    let mut b = Bars {
        o: vec![0; nb],
        h: vec![0; nb],
        l: vec![0; nb],
        c: vec![0; nb],
        ok: vec![false; nb],
    };
    for i in 0..nb {
        let mut first = true;
        for m in i * tfm..(i + 1) * tfm {
            if co[m] == 0 {
                continue;
            }
            if first {
                b.o[i] = co[m];
                b.h[i] = ch[m];
                b.l[i] = cl[m];
                first = false;
            } else {
                b.h[i] = b.h[i].max(ch[m]);
                b.l[i] = b.l[i].min(cl[m]);
            }
            b.c[i] = cc[m];
            b.ok[i] = true;
        }
    }
    b
}

/// NATR (ATR/close ×1e8) over the `p` last minutes of the grid; a simple mean of true ranges, the closed minute
/// included. `-1` — no value (too little history, a hole).
pub fn natr_series(cols: &Cols, p: usize) -> Vec<i32> {
    natr_of(&cols.o, &cols.h, &cols.l, &cols.c, p)
}

/// Prefix sums of the true ranges of the grid minutes and of the counts of minute bars with data: `trp[t + 1] − trp[a]` — the sum of TR of minutes `[a, t]`. TR of the first minute bar after a gap is computed from
/// the last known close (`prevc`). Shared by the NATR series (`natr_of`) and the NATR squeeze (TK-756, `Sym::squeeze`).
fn tr_prefix(co: &[i64], ch: &[i64], cl: &[i64], cc: &[i64]) -> (Vec<i64>, Vec<u32>) {
    let n = N_MIN;
    let mut trp = vec![0i64; n + 1];
    let mut cnt = vec![0u32; n + 1];
    let mut prevc = 0i64;
    for t in 0..n {
        let mut tr = 0;
        let mut c = 0;
        if co[t] != 0 {
            tr = ch[t] - cl[t];
            if prevc != 0 {
                tr = tr.max((ch[t] - prevc).abs()).max((cl[t] - prevc).abs());
            }
            prevc = cc[t];
            c = 1;
        }
        trp[t + 1] = trp[t] + tr;
        cnt[t + 1] = cnt[t] + c;
    }
    (trp, cnt)
}

fn natr_of(co: &[i64], ch: &[i64], cl: &[i64], cc: &[i64], p: usize) -> Vec<i32> {
    let n = N_MIN;
    let (trp, cnt) = tr_prefix(co, ch, cl, cc);
    let mut out = vec![-1i32; n];
    for t in p - 1..n {
        if co[t] == 0 {
            continue;
        }
        let k = cnt[t + 1] - cnt[t + 1 - p];
        if (k as usize) * 2 < p {
            continue;
        }
        let sum = trp[t + 1] - trp[t + 1 - p];
        let v = match i64::from(k).checked_mul(cc[t]) {
            Some(d) => mul_div(sum, SCALE, d),
            None => i128::from(sum) * i128::from(SCALE) / (i128::from(k) * i128::from(cc[t])),
        };
        out[t] = v.min(i128::from(i32::MAX)) as i32;
    }
    out
}

/// TK-676 (§13.74): realized volatility `RV_p[t] = √Σ r²` over the `p` last closed minute bars `t−p+1 … t`, `r = (c_j − c_{j−1}) / c_{j−1}` —
/// a fraction of the price ×`SCALE`, integer (truncation toward zero); needs minute bar `t` and ≥ ⌈p/2⌉ returns with both minute bars (otherwise −1, as for NATR).
fn rv_of(co: &[i64], cc: &[i64], p: usize) -> Vec<i32> {
    let n = N_MIN;
    let mut sq = vec![0u128; n + 1];
    let mut cnt = vec![0u32; n + 1];
    for t in 0..n {
        let mut r2 = 0u128;
        let mut c = 0;
        if t > 0 && co[t] != 0 && co[t - 1] != 0 {
            let r = i128::from(cc[t] - cc[t - 1]) * i128::from(SCALE) / i128::from(cc[t - 1]);
            r2 = (r * r) as u128;
            c = 1;
        }
        sq[t + 1] = sq[t] + r2;
        cnt[t + 1] = cnt[t] + c;
    }
    let mut out = vec![-1i32; n];
    for t in p..n {
        if co[t] == 0 {
            continue;
        }
        let k = cnt[t + 1] - cnt[t + 1 - p];
        if (k as usize) * 2 < p {
            continue;
        }
        out[t] = (sq[t + 1] - sq[t + 1 - p]).isqrt().min(i32::MAX as u128) as i32;
    }
    out
}

/// TK-776 V1 (arch-776v3 §4.1): the `vol` series source (distance unit, a fraction of the price ×`SCALE`, −1 — no value). `Natr`/`Rv` — the earlier series
/// (`natr_for`, `vol_for`), the rest are built on first access (`Sym::col`). Text — `natr30`, `rv60`, `atrw30`, `bbw20k2`, `rng60`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ColSpec {
    Natr(u16),
    Rv(u16),
    AtrW(u16),
    /// Bollinger width: window `n` minutes, `k_m` — multiplier ×1000.
    BbW {
        n: u16,
        k_m: u32,
    },
    Range(u16),
}

impl std::fmt::Display for ColSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            ColSpec::Natr(p) => write!(f, "natr{p}"),
            ColSpec::Rv(p) => write!(f, "rv{p}"),
            ColSpec::AtrW(p) => write!(f, "atrw{p}"),
            ColSpec::BbW { n, k_m } => {
                write!(f, "bbw{n}k{}", k_m / 1000)?;
                let r = k_m % 1000;
                if r != 0 {
                    let s = format!("{r:03}");
                    write!(f, ".{}", s.trim_end_matches('0'))?;
                }
                Ok(())
            }
            ColSpec::Range(n) => write!(f, "rng{n}"),
        }
    }
}

impl ColSpec {
    /// The engine's earlier series (`natr_for` / `vol_for`): takes no column of its own on the coin.
    pub fn native(self) -> bool {
        matches!(self, ColSpec::Natr(_) | ColSpec::Rv(_))
    }

    /// Code of the earlier keys `nf`/`ev`/`vs`/`vz`: 1…4 — NATR 5/15/30/60, 5…8 — realized 5/15/30/60; another source — `None`.
    pub fn vol_code(self) -> Option<u8> {
        let at = |p: u16| VOL_PERIODS.iter().position(|&x| x == usize::from(p));
        match self {
            ColSpec::Natr(p) => at(p).map(|i| 1 + i as u8),
            ColSpec::Rv(p) => at(p).map(|i| 5 + i as u8),
            _ => None,
        }
    }
}

/// TK-776 V3: the `ev`/`vs`/`vz` code «the source is not from codes 1…8» (the source itself is in the adjacent `*c` field, `Sym::vol_src`).
pub const VOL_COL: u8 = 9;

/// TK-776 V1: columns of new sources per coin in one run (`ColTable`).
pub const MAX_COLS: usize = 8;

/// TK-776 V1: the run's source table — the union of `ug`/`ue` of all jobs without repeats (the earlier `Natr`/`Rv` series are not counted);
/// more than `MAX_COLS` distinct — an error before the data is loaded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ColTable {
    pub specs: [Option<ColSpec>; MAX_COLS],
}

impl ColTable {
    pub fn build(specs: impl IntoIterator<Item = ColSpec>) -> Result<ColTable> {
        let mut t = ColTable::default();
        let mut n = 0;
        for s in specs {
            if s.native() || t.specs[..n].contains(&Some(s)) {
                continue;
            }
            if n == MAX_COLS {
                bail!("источников единицы (ug, ue, u*, uvx, upr, ulsl, ev/vs/vz) в прогоне больше {MAX_COLS}");
            }
            t.specs[n] = Some(s);
            n += 1;
        }
        Ok(t)
    }

    pub fn len(&self) -> usize {
        self.specs.iter().flatten().count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// TR of minute `t` (`tr_prefix`) and whether it has data.
#[inline]
fn tr_at(trp: &[i64], cnt: &[u32], t: usize) -> (i64, bool) {
    (trp[t + 1] - trp[t], cnt[t + 1] != cnt[t])
}

/// `v·SCALE/d` → `i32`; −1 — `d ≤ 0` or `i32` overflow.
#[inline]
fn norm_i32(v: i128, d: i128) -> i32 {
    if d <= 0 {
        return -1;
    }
    let q = v * i128::from(SCALE) / d;
    if (0..=i128::from(i32::MAX)).contains(&q) {
        q as i32
    } else {
        -1
    }
}

/// TK-776 V1 (§4.2): Wilder's ATR `p` / the close of the same minute ×`SCALE`. TR and gaps — as in `natr_of` (`tr_prefix`). The seed — the sum of TR of the first `p` minutes
/// with data, then on every minute with data `w = w − w/p + TR` (division toward zero); a minute without data leaves `w` unchanged and gives −1; before the seed −1.
pub(super) fn atrw_of(co: &[i64], ch: &[i64], cl: &[i64], cc: &[i64], p: usize) -> Vec<i32> {
    let n = N_MIN;
    let (trp, cnt) = tr_prefix(co, ch, cl, cc);
    let mut out = vec![-1i32; n];
    let pp = p as i128;
    let (mut w, mut seen) = (0i128, 0usize);
    for t in 0..n {
        let (tr, ok) = tr_at(&trp, &cnt, t);
        if !ok || co[t] == 0 {
            continue;
        }
        if seen < p {
            w += i128::from(tr);
            seen += 1;
            if seen < p {
                continue;
            }
        } else {
            w = w - w / pp + i128::from(tr);
        }
        out[t] = norm_i32(w, pp * i128::from(cc[t]));
    }
    out
}

/// TK-776 V1 (§4.2): Bollinger width `2·k·σ / среднее` of the closes of the last `n` minutes `t−n+1 … t` (σ — over the minutes with data, population), ×`SCALE`.
/// Needs minute `t` and ≥ ⌈n/2⌉ minutes with data (the `natr_of` rule), otherwise −1. In integers: `σ·k = isqrt(k·S2 − S1²)`.
pub(super) fn bbw_of(co: &[i64], cc: &[i64], n_w: usize, k_m: u32) -> Vec<i32> {
    let n = N_MIN;
    let mut s1 = vec![0i128; n + 1];
    let mut s2 = vec![0i128; n + 1];
    let mut cnt = vec![0u32; n + 1];
    for t in 0..n {
        let (c, k) = if co[t] != 0 {
            (i128::from(cc[t]), 1)
        } else {
            (0, 0)
        };
        s1[t + 1] = s1[t] + c;
        s2[t + 1] = s2[t] + c * c;
        cnt[t + 1] = cnt[t] + k;
    }
    let mut out = vec![-1i32; n];
    for t in n_w.saturating_sub(1)..n {
        if co[t] == 0 {
            continue;
        }
        let a = t + 1 - n_w;
        let k = cnt[t + 1] - cnt[a];
        if (k as usize) * 2 < n_w {
            continue;
        }
        let (x1, x2) = (s1[t + 1] - s1[a], s2[t + 1] - s2[a]);
        let var_k2 = (i128::from(k) * x2 - x1 * x1).max(0) as u128;
        let sdk = var_k2.isqrt() as i128;
        out[t] = norm_i32(2 * i128::from(k_m) * sdk, 1000 * x1);
    }
    out
}

/// TK-776 V1 (§4.2): range `(max high − min low) / закрытие t` over the minutes with data among the last `n` minutes `t−n+1 … t`, ×`SCALE`;
/// needs minute `t` and ≥ ⌈n/2⌉ minutes with data, otherwise −1. Maximum and minimum — monotonic queues (O(N)).
pub(super) fn rng_of(co: &[i64], ch: &[i64], cl: &[i64], cc: &[i64], n_w: usize) -> Vec<i32> {
    use std::collections::VecDeque;
    let n = N_MIN;
    let mut out = vec![-1i32; n];
    let (mut qh, mut ql) = (VecDeque::<usize>::new(), VecDeque::<usize>::new());
    let mut k = 0usize;
    for t in 0..n {
        if co[t] != 0 {
            while qh.back().is_some_and(|&j| ch[j] <= ch[t]) {
                qh.pop_back();
            }
            qh.push_back(t);
            while ql.back().is_some_and(|&j| cl[j] >= cl[t]) {
                ql.pop_back();
            }
            ql.push_back(t);
            k += 1;
        }
        if t >= n_w && co[t - n_w] != 0 {
            k -= 1;
        }
        while qh.front().is_some_and(|&j| j + n_w <= t) {
            qh.pop_front();
        }
        while ql.front().is_some_and(|&j| j + n_w <= t) {
            ql.pop_front();
        }
        if co[t] == 0 || t + 1 < n_w || k * 2 < n_w {
            continue;
        }
        let (Some(&ih), Some(&il)) = (qh.front(), ql.front()) else {
            continue;
        };
        out[t] = norm_i32(i128::from(ch[ih] - cl[il]), i128::from(cc[t]));
    }
    out
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

pub struct Sym {
    pub name: String,
    pub o: Vec<i64>,
    pub h: Vec<i64>,
    pub l: Vec<i64>,
    pub c: Vec<i64>,
    pub qv: Vec<i64>,
    /// Prefix sums of turnover: turnover of minutes `[a, b)` = `pq[b] - pq[a]`.
    pub pq: Vec<i64>,
    /// L4 (TK-607): NATR and bars are computed on first access (the grids take one period and one timeframe).
    natr: [OnceLock<Vec<i32>>; 3],
    bars: [OnceLock<Bars>; TF_MINUTES.len()],
    /// TK-676: NATR of 5 bars (code 1) and realized volatility of 5 / 15 / 30 / 60 minutes (codes 5–8); computed on first access.
    vol: [OnceLock<Vec<i32>>; 5],
    /// TK-756 (`nq`): prefix sums of TR and counts of minute bars with data (`tr_prefix`); computed on first access.
    trs: OnceLock<(Vec<i64>, Vec<u32>)>,
    /// TK-776 V1 (`ug`, `ue`): columns of the new `vol` sources (`ColSpec`, not `Natr`/`Rv`) — a slot keeps its own source; taken in order on first access.
    cols: [OnceLock<(ColSpec, Vec<i32>)>; MAX_COLS],
    /// TK-747 (`pp`): the coin's price step ×1e8 — the greatest common divisor of all minute-bar prices; computed on first access.
    tick: OnceLock<i64>,
    /// TK-751 (`bt`): the exchange's price step (Binance USD-M) by minute — intervals `(первая минута сетки, шаг ×1e8)` in ascending order; empty — the coin is not in the exchange file.
    ex_ticks: Vec<(u32, i64)>,
    pub fund: Vec<Fund>,
}

/// TK-1049: funding coverage line of the run (stderr): coins without any funding row and coins whose last row is more than `FUND_STALE_MIN` before their last
/// minute bar — a trade held there settles with funding 0 (`settle_tick`), so a non-zero count is a WARNING, not a detail.
pub const FUND_STALE_MIN: u32 = 9 * 60;

pub fn fund_line(syms: &[Sym]) -> String {
    let (mut none, mut stale) = (0usize, 0usize);
    for g in syms.iter().filter_map(Sym::fund_gap_min) {
        match g {
            None => none += 1,
            Some(m) if m > FUND_STALE_MIN => stale += 1,
            Some(_) => {}
        }
    }
    let warn = if none + stale > 0 { "WARNING " } else { "" };
    format!(
        "{warn}funding: coins {}, without any row {none}, last row > 9 h before the last bar {stale} (a trade held past the last row gets funding 0)",
        syms.len()
    )
}

impl Sym {
    pub fn from_cols(name: &str, cols: Cols, fund: Vec<Fund>) -> Sym {
        let mut pq = vec![0i64; N_MIN + 1];
        for t in 0..N_MIN {
            pq[t + 1] = pq[t] + cols.qv[t];
        }
        Sym {
            name: name.to_string(),
            o: cols.o,
            h: cols.h,
            l: cols.l,
            c: cols.c,
            qv: cols.qv,
            pq,
            natr: Default::default(),
            bars: Default::default(),
            vol: Default::default(),
            trs: OnceLock::new(),
            cols: Default::default(),
            tick: OnceLock::new(),
            ex_ticks: Vec::new(),
            fund,
        }
    }

    /// TK-1115 part LS (lean list pass): a coin of the universe whose minute bars were not read — its name and place in the list only (a row of the list never names it; a read of its bars panics, loudly).
    pub fn bare(name: &str) -> Sym {
        Sym {
            name: name.to_string(),
            o: Vec::new(),
            h: Vec::new(),
            l: Vec::new(),
            c: Vec::new(),
            qv: Vec::new(),
            pq: Vec::new(),
            natr: Default::default(),
            bars: Default::default(),
            vol: Default::default(),
            trs: OnceLock::new(),
            cols: Default::default(),
            tick: OnceLock::new(),
            ex_ticks: Vec::new(),
            fund: Vec::new(),
        }
    }

    /// TK-1049: funding coverage of the coin: `None` — no minute bar; `Some(None)` — bars but no funding row at all; `Some(Some(gap))` — minutes between the
    /// last funding row and the last minute bar (a trade held past the last row settles with funding 0, `settle_tick`, without a message).
    pub fn fund_gap_min(&self) -> Option<Option<u32>> {
        let last_bar = self.o.iter().rposition(|&x| x != 0)? as u32;
        Some(self.fund.last().map(|f| last_bar.saturating_sub(f.min)))
    }

    /// TK-751 (`bt`): the exchange's price step by intervals (`ex_ticks`); called before the computation, once on loading.
    pub fn set_ex_ticks(&mut self, v: Vec<(u32, i64)>) {
        self.ex_ticks = v;
    }

    /// TK-778 (`breakout serve`): free the `cols` slots between requests of the resident engine — slots are taken on first access,
    /// and the sources of earlier requests would otherwise take the place of the next request's sources (a coin would silently drop out).
    pub fn clear_cols(&mut self) {
        self.cols = Default::default();
    }

    /// Whether the coin has an exchange step (`bt`).
    pub fn has_ex_ticks(&self) -> bool {
        !self.ex_ticks.is_empty()
    }

    /// TK-751 (`bt`, В-172): the coin's price step ×1e8 at minute `m`. `ex = false` — as before (`tick`, the GCD of minute-bar prices). `ex = true` — the exchange step (Binance USD-M) in force at minute `m`
    /// (a later step is not applied to the past); the coin is not in the exchange file — the GCD of minute-bar prices.
    pub fn tick_at(&self, m: usize, ex: bool) -> i64 {
        if ex && !self.ex_ticks.is_empty() {
            let k = self
                .ex_ticks
                .partition_point(|&(from, _)| from as usize <= m);
            self.ex_ticks[k.saturating_sub(1)].1
        } else {
            self.tick()
        }
    }

    /// TK-751 (`bt`): the smallest step over minutes `[a, b)` — the threshold «the bar is tall enough to contain a pierce» (the exact check — by minutes with `tick_at`).
    pub fn tick_min(&self, a: usize, b: usize, ex: bool) -> i64 {
        if ex && !self.ex_ticks.is_empty() && b > a {
            let k0 = self
                .ex_ticks
                .partition_point(|&(from, _)| from as usize <= a);
            let k1 = self
                .ex_ticks
                .partition_point(|&(from, _)| (from as usize) < b);
            self.ex_ticks[k0.saturating_sub(1)..k1.max(k0)]
                .iter()
                .map(|x| x.1)
                .min()
                .unwrap_or_else(|| self.tick())
        } else {
            self.tick()
        }
    }

    /// TK-747 (`pp`, В-197): the coin's price step ×1e8. There is no exchange data on the instrument in the minute-bar cache, the step is taken from prices: the greatest common divisor of all opens, highs,
    /// lows and closes of minutes with data (exchange prices are multiples of the step; over hundreds of thousands of minutes the divisor converges to the step). No data — 0 (pierce tolerance 0).
    pub fn tick(&self) -> i64 {
        *self.tick.get_or_init(|| {
            let mut g = 0i64;
            for col in [&self.o, &self.h, &self.l, &self.c] {
                for (&v, &o) in col.iter().zip(&self.o) {
                    if o != 0 && v > 0 && (g == 0 || v % g != 0) {
                        g = gcd(g, v);
                    }
                }
            }
            g
        })
    }

    pub fn valid(&self, t: usize) -> bool {
        self.o[t] != 0
    }

    pub fn natr_for(&self, period: usize) -> Option<&[i32]> {
        // TK-681: window 5 — the series `vol_for(1)` (outside `NATR_PERIODS`: the signal cache fingerprint does not change)
        if period == VOL_PERIODS[0] {
            return self.vol_for(1);
        }
        NATR_PERIODS.iter().position(|&p| p == period).map(|i| {
            self.natr[i]
                .get_or_init(|| natr_of(&self.o, &self.h, &self.l, &self.c, NATR_PERIODS[i]))
                .as_slice()
        })
    }

    /// TK-676: the series of the stop volatility source by code `vs` (1–4 NATR 5/15/30/60, 5–8 realized 5/15/30/60), a fraction of the price ×`SCALE`, −1 — no value.
    pub fn vol_for(&self, src: u8) -> Option<&[i32]> {
        match src {
            1 => Some(
                self.vol[0]
                    .get_or_init(|| natr_of(&self.o, &self.h, &self.l, &self.c, VOL_PERIODS[0]))
                    .as_slice(),
            ),
            2..=4 => self.natr_for(VOL_PERIODS[usize::from(src) - 1]),
            5..=8 => {
                let i = usize::from(src) - 5;
                Some(
                    self.vol[i + 1]
                        .get_or_init(|| rv_of(&self.o, &self.c, VOL_PERIODS[i]))
                        .as_slice(),
                )
            }
            _ => None,
        }
    }

    /// TK-776 V3: the series of a source by code `ev`/`vs`/`vz` or, when `c = Some` (code `VOL_COL`), by `ColSpec` (`col`).
    pub fn vol_src(&self, code: u8, c: Option<ColSpec>) -> Option<&[i32]> {
        match c {
            Some(s) => self.col(s),
            None => self.vol_for(code),
        }
    }

    /// TK-776 V1 (§4.1): the series of source `spec` (a fraction of the price ×`SCALE`, −1 — no value). `Natr`/`Rv` — the earlier series (`natr_for`, `vol_for`: the same bytes and memory);
    /// the others are built once on first access into the first free `cols` slot (or taken from the slot with the same source). No series (a period outside the
    /// earlier ones, all `MAX_COLS` slots taken by others) — `None`.
    pub fn col(&self, spec: ColSpec) -> Option<&[i32]> {
        match spec {
            ColSpec::Natr(p) => return self.natr_for(usize::from(p)),
            ColSpec::Rv(p) => {
                let i = VOL_PERIODS.iter().position(|&q| q == usize::from(p))?;
                return self.vol_for(5 + i as u8);
            }
            _ => {}
        }
        for slot in &self.cols {
            let (s, v) = slot.get_or_init(|| (spec, self.build_col(spec)));
            if *s == spec {
                return Some(v.as_slice());
            }
        }
        None
    }

    fn build_col(&self, spec: ColSpec) -> Vec<i32> {
        let (o, h, l, c) = (&self.o, &self.h, &self.l, &self.c);
        match spec {
            ColSpec::AtrW(p) => atrw_of(o, h, l, c, usize::from(p)),
            ColSpec::BbW { n, k_m } => bbw_of(o, c, usize::from(n), k_m),
            ColSpec::Range(n) => rng_of(o, h, l, c, usize::from(n)),
            ColSpec::Natr(_) | ColSpec::Rv(_) => vec![-1; N_MIN],
        }
    }

    /// TK-756 (`nq`, §1 crit-756): NATR squeeze `r ×1000` (rounded down) = ATR of the short window `[t−30, t)` / ATR of the base window `[base_end − base_len, base_end)`; ATR — the mean TR of minutes with data.
    /// Only closed minute bars `< t`: the signal minute and later do not enter the value; the base ends no later than `t − 30` (the windows do not overlap). −1 — no value: the windows go beyond the start of the grid,
    /// the short window has fewer than half of its minutes with data (< 15 of 30), the base has fewer than half (< `base_len / 2`), the base ATR is zero.
    pub fn squeeze(&self, t: usize, base_end: usize, base_len: usize) -> i64 {
        const SHORT: usize = 30;
        if !(SHORT..=N_MIN).contains(&t)
            || base_len == 0
            || base_end < base_len
            || base_end + SHORT > t
        {
            return -1;
        }
        let (trp, cnt) = self
            .trs
            .get_or_init(|| tr_prefix(&self.o, &self.h, &self.l, &self.c));
        let (ks, kb) = (
            u64::from(cnt[t] - cnt[t - SHORT]),
            u64::from(cnt[base_end] - cnt[base_end - base_len]),
        );
        if ks * 2 < SHORT as u64 || kb * 2 < base_len as u64 {
            return -1;
        }
        let (ss, sb) = (
            trp[t] - trp[t - SHORT],
            trp[base_end] - trp[base_end - base_len],
        );
        if sb <= 0 {
            return -1;
        }
        let num = i128::from(ss) * i128::from(kb) * 1000;
        let den = i128::from(ks) * i128::from(sb);
        (num / den).min(i128::from(i64::MAX)) as i64
    }

    pub fn bars_for(&self, tf: usize) -> Option<&Bars> {
        TF_MINUTES.iter().position(|&p| p == tf).map(|i| {
            self.bars[i].get_or_init(|| bars_of(&self.o, &self.h, &self.l, &self.c, TF_MINUTES[i]))
        })
    }
}

/// A `.b42` of the grid (`N_MIN` minutes): a full file or a TK-899 reference into the merged `.m42` store (`bars42`).
fn read_cache(path: &Path) -> Result<(Cols, Vec<Fund>)> {
    let (n, cols, fund) = super::bars42::read_b42(path)?;
    if n != N_MIN {
        bail!("{}: n = {n}, ожидалось {N_MIN}", path.display());
    }
    Ok((cols, fund))
}

/// All `.b42` of the directory → symbols in alphabetical order (the symbol index = the П-42 tie-break order).
pub fn load_all(cache: &Path, threads: usize, only: Option<&[String]>) -> Result<Vec<Sym>> {
    load_files(&cache_files(cache, only)?, threads)
}

/// The job's minute-bar files (coin, path) in ascending name order — `load_files` returns the coins in this order.
pub fn cache_files(cache: &Path, only: Option<&[String]>) -> Result<Vec<(String, PathBuf)>> {
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    for e in fs::read_dir(cache)? {
        let p = e?.path();
        if p.extension().and_then(|x| x.to_str()) == Some("b42") {
            if let Some(n) = p.file_stem().and_then(|x| x.to_str()) {
                if only.is_none_or(|o| o.iter().any(|x| x == n)) {
                    files.push((n.to_string(), p.clone()));
                }
            }
        }
    }
    files.sort();
    Ok(files)
}

/// Name of the exchange price-step file (Binance USD-M) next to `.b42` (TK-751, `tools/p42/tk751_binance_ticks.py`): `symbol,from_ms,tick_e8`, ascending `from_ms` per coin, the coin's first row — `from_ms = 0`.
pub const EX_TICKS_FILE: &str = "tick-sizes.csv";

/// TK-751 (`bt`): parsing the step file → intervals per coin `(первая минута сетки, шаг ×1e8)`; `from_ms` before the grid start — minute 0.
pub fn parse_ex_ticks(text: &str) -> Result<HashMap<String, Vec<(u32, i64)>>> {
    let mut out: HashMap<String, Vec<(u32, i64)>> = HashMap::new();
    for (i, line) in text.lines().enumerate().skip(1) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut it = line.split(',');
        let (Some(sym), Some(from), Some(tick), None) =
            (it.next(), it.next(), it.next(), it.next())
        else {
            bail!(
                "{EX_TICKS_FILE}: строка {}: ожидается symbol,from_ms,tick_e8",
                i + 1
            );
        };
        let from: i64 = from
            .parse()
            .with_context(|| format!("строка {}: from_ms", i + 1))?;
        let tick: i64 = tick
            .parse()
            .with_context(|| format!("строка {}: tick_e8", i + 1))?;
        if tick <= 0 {
            bail!(
                "{EX_TICKS_FILE}: строка {}: шаг {tick} не положителен",
                i + 1
            );
        }
        let min = ((from - t0_ms()).max(0) / MIN_MS) as u32;
        let v = out.entry(sym.to_string()).or_default();
        match v.last() {
            Some(&(m, _)) if m > min => {
                bail!("{EX_TICKS_FILE}: {sym}: интервалы не по возрастанию")
            }
            // two intervals with the same first minute — the later one is in force
            Some(&(m, _)) if m == min => {
                v.pop();
            }
            _ => {}
        }
        v.push((min, tick));
    }
    Ok(out)
}

/// TK-751 (`bt`): attach the exchange steps (Binance USD-M) to the coins. No file — `Ok(0)`; for a coin without a record (not on the exchange) the step stays «GCD of minute-bar prices» (`Sym::tick_at`). Returns the number of coins with an exchange step.
pub fn attach_ex_ticks(syms: &mut [Sym], cache: &Path) -> Result<usize> {
    let path = cache.join(EX_TICKS_FILE);
    if !path.is_file() {
        return Ok(0);
    }
    let text = fs::read_to_string(&path).with_context(|| path.display().to_string())?;
    let mut tab = parse_ex_ticks(&text).with_context(|| path.display().to_string())?;
    let mut n = 0;
    for s in syms.iter_mut() {
        if let Some(v) = tab.remove(&s.name) {
            s.set_ex_ticks(v);
            n += 1;
        }
    }
    Ok(n)
}

/// TK-1115 part LS: `load_files`, but the minute bars are read only for the coins in `keep`; the others stay in their places as `Sym::bare` (the universe, its order and the table's `syms` do not change).
pub fn load_files_keep(
    files: &[(String, PathBuf)],
    keep: &std::collections::HashSet<String>,
    threads: usize,
) -> Result<Vec<Sym>> {
    let res = par_map(files, threads, |(n, p)| -> Result<Sym> {
        if !keep.contains(n) {
            return Ok(Sym::bare(n));
        }
        let (cols, fund) = read_cache(p)?;
        Ok(Sym::from_cols(n, cols, fund))
    });
    res.into_iter().collect()
}

pub fn load_files(files: &[(String, PathBuf)], threads: usize) -> Result<Vec<Sym>> {
    let res = par_map(files, threads, |(n, p)| -> Result<Sym> {
        let (cols, fund) = read_cache(p)?;
        Ok(Sym::from_cols(n, cols, fund))
    });
    res.into_iter().collect()
}
