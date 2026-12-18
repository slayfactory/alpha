//! TK-1125: the coin levers of the stack walker — «стоп торговлю» (a pause after losses), «стоп лист» (a bar for the rest of the walk), «шортлист» (only coins that pass a floor).
//!
//! Owner: «ты тестил стоп торговлю, шортлист, стоп лист, …» · «всё в раст» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости».
//! The levers are flags: a cell has a [`CoinPolicy`] (the `--coin-cells` file, keyed by the cell's name) or none; no policy (or an all-zero one) is the walker as it was, bit for bit. A policy turns into one [`CoinGate`] per
//! cell and coin, carried across the coin's windows in the order the walker walks them. Every rule is CAUSAL: the gate sees a stack's result only from the print time of its last close plus the order delay (a pause cancels the
//! resting orders, so it decides on the print time a fill WOULD happen), and a coin's floors are read at the decision second of the fill from tables that hold only data before that second.
//!
//! Definitions (fixed here, nothing is chosen by the month's result):
//! * a STACK = the open same-side fills of the walker (`kernel`): it opens with the fill that finds the side empty and closes when its last leg closes (or at the end of the window's tape); its net $ = the sum of its fills' net bps
//!   of the 500 $ position x 500 / 10 000 (both fees in, the legs and the cut pieces weighted: the same number as the X column 4 of its fills);
//! * R = `r_pct` % of the coin's capital (default 1 %), in $: `r_pct / 100 x cap`;
//! * (a) trade stop: after `lost_n` lost stacks in a row (net < 0, a stack with net >= 0 resets the count), or after the UTC day's realised stacks sum to <= -`day_r` R, the coin does not trade for `pause_h` hours from the print
//!   time of the closing stack; both counters restart at a trigger;
//! * (b) stop list: once the coin's running realised sum (its stacks from the first window) is <= -`bar_r` R the coin is barred for the rest of the walk;
//! * (c) shortlist: a fill is refused when the coin's trailing 24-h quote volume at the hour boundary before the decision second is below `floor_q24` (A2; NaN = refused, as the rank table does), or when the NATR of the fill
//!   (`natf`, the 180 candles before the decision minute, a fraction of the price) is below `floor_natf` (NaN = refused).
//!
//! A skipped fill is DROPPED like a fill the ladder-off time drops (master's convention, `stack_walk_off`): its X row is `-1, 0, 0, -1, 0, 0, 0, 0` inside the walker and the row is removed from `rows.f64` and from the MTM marks, so a gated cell has fewer rows than its base. `gate.f64` (written only when a cell has a policy) holds one
//! row per cell and coin: cell, coin, skipped by the pause, by the bar, by A2, by the NATR floor, pauses, time the coin was barred (ms, 0 = never), stacks closed, lost stacks, running realised $, firings caused by a stack that the walker
//! closed at the end of a window's tape. `blocks.f64` (same condition) holds the refusal BLOCKS the block null re-places (`blocknull.rs`): cell, coin, kind (1 pause, 2 bar, 3 refused coin-hour), start (ms), length (ms; a bar has 0: it runs to the
//! end of the month).

use super::num::{f64_from_i64, f64_from_usize, i64_from_f64, usize_from_f64};
use super::tape::{DAY0, DAY1};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::Path;

pub const HOUR_MS: i64 = 3_600_000;
pub const DAY_MS: i64 = 86_400_000;
/// The start of the first seen day, ms (`levers.T0_MS`): hour 0 of the quote-volume table.
pub const T0_MS: i64 = DAY0 * DAY_MS;
/// Hours of the stored window (`levers.NH`).
pub const NH: usize = 8_088;
const _: () = assert!((DAY1 - DAY0 + 1) * 24 == 8_088);

/// The reason codes of a refused fill.
pub const BY_PAUSE: u8 = 1;
pub const BY_BAR: u8 = 2;
pub const BY_Q24: u8 = 3;
pub const BY_NATF: u8 = 4;

/// The levers of one cell (all zero = off).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CoinPolicy {
    /// (a) pause after this many lost stacks in a row (0 = off).
    pub lost_n: usize,
    /// (a) pause after the UTC day's realised sum <= -`day_r` R (0 = off).
    pub day_r: f64,
    /// (a) the pause length, hours.
    pub pause_h: f64,
    /// (b) bar the coin once its running realised sum <= -`bar_r` R (0 = off).
    pub bar_r: f64,
    /// R, % of the coin's capital.
    pub r_pct: f64,
    /// (c) A2: the least trailing 24-h quote volume, $ (0 = off).
    pub floor_q24: f64,
    /// (c) the least NATR of the fill, a fraction of the price (0 = off).
    pub floor_natf: f64,
}

impl CoinPolicy {
    /// No lever is on: the walker runs without a gate.
    pub fn is_off(&self) -> bool {
        self.lost_n == 0
            && self.day_r <= 0.0
            && self.bar_r <= 0.0
            && self.floor_q24 <= 0.0
            && self.floor_natf <= 0.0
    }

    fn check(&self, name: &str) -> Result<()> {
        for (v, what) in [
            (self.day_r, "day_r"),
            (self.pause_h, "pause_h"),
            (self.bar_r, "bar_r"),
            (self.r_pct, "r_pct"),
            (self.floor_q24, "floor_q24"),
            (self.floor_natf, "floor_natf"),
        ] {
            if !v.is_finite() || v < 0.0 {
                bail!("coin cell {name}: {what} = {v} must be a finite number >= 0");
            }
        }
        let pausing = self.lost_n > 0 || self.day_r > 0.0;
        if pausing && self.pause_h <= 0.0 {
            bail!("coin cell {name}: a pause needs pause_h > 0");
        }
        if (self.day_r > 0.0 || self.bar_r > 0.0) && self.r_pct <= 0.0 {
            bail!("coin cell {name}: day_r / bar_r need r_pct > 0");
        }
        Ok(())
    }
}

/// The counters a gate keeps for the report (`gate.f64`).
#[derive(Clone, Copy, Debug, Default)]
pub struct GateStat {
    pub skip_pause: usize,
    pub skip_bar: usize,
    pub skip_q24: usize,
    pub skip_natf: usize,
    pub pauses: usize,
    /// The print time (ms) at which the coin was barred, 0 = never.
    pub barred_at: i64,
    pub stacks: usize,
    pub lost_stacks: usize,
    /// The running realised sum of the closed stacks, $.
    pub cum_usd: f64,
    /// Firings (a pause or the bar) caused by a stack that the walker closed at the end of the window's tape (no trader would have booked it then).
    pub eot_fires: usize,
}

/// One cell's gate for one coin, carried across the coin's windows.
pub struct CoinGate<'a> {
    pol: CoinPolicy,
    r_usd: f64,
    /// The coin's trailing 24-h quote volume at the `NH` hour boundaries (None: no table).
    q24: Option<&'a [f64]>,
    lost_run: usize,
    day: i64,
    day_pnl: f64,
    pause_until: i64,
    barred: bool,
    /// Closed stacks not yet seen by a decision: (print time of the last close, net $, closed at the end of the window's tape), sorted by time.
    pending: VecDeque<(i64, f64, bool)>,
    /// The refusal blocks: (kind, start ms, length ms), see `blocks`.
    blocks: Vec<(u8, i64, i64)>,
    /// The fills of the open stack of each side.
    members: [Vec<usize>; 2],
    pub stat: GateStat,
}

impl<'a> CoinGate<'a> {
    pub fn new(pol: CoinPolicy, cap_usd: f64, q24: Option<&'a [f64]>) -> CoinGate<'a> {
        CoinGate {
            pol,
            r_usd: pol.r_pct / 100.0 * cap_usd,
            q24,
            lost_run: 0,
            day: i64::MIN,
            day_pnl: 0.0,
            pause_until: i64::MIN,
            barred: false,
            pending: VecDeque::new(),
            blocks: Vec::new(),
            members: [Vec::new(), Vec::new()],
            stat: GateStat::default(),
        }
    }

    /// The trailing 24-h quote volume at the hour boundary at or before `ms` (NaN: no table, or outside it).
    fn q24_at(&self, ms: i64) -> f64 {
        let h = (ms - T0_MS).div_euclid(HOUR_MS);
        usize::try_from(h)
            .ok()
            .and_then(|h| self.q24.and_then(|q| q.get(h)))
            .copied()
            .unwrap_or(f64::NAN)
    }

    /// Fold the closed stacks whose close is known at `upto` (a close at `ms` is known from `ms` + the order delay).
    fn apply(&mut self, upto: i64) {
        while let Some(&(ms, net, eot)) = self.pending.front() {
            if ms > upto {
                break;
            }
            self.pending.pop_front();
            self.fold(ms, net, eot);
        }
    }

    fn fold(&mut self, ms: i64, net: f64, eot: bool) {
        self.stat.stacks += 1;
        self.stat.cum_usd += net;
        if net < 0.0 {
            self.stat.lost_stacks += 1;
            self.lost_run += 1;
        } else {
            self.lost_run = 0;
        }
        let day = ms.div_euclid(DAY_MS);
        if day != self.day {
            self.day = day;
            self.day_pnl = 0.0;
        }
        self.day_pnl += net;
        let mut trig = false;
        if self.pol.lost_n > 0 && self.lost_run >= self.pol.lost_n {
            trig = true;
        }
        if self.pol.day_r > 0.0 && self.day_pnl <= -self.pol.day_r * self.r_usd {
            trig = true;
        }
        if trig {
            let len = i64_from_f64(self.pol.pause_h * f64_from_i64(HOUR_MS));
            let until = ms.saturating_add(len);
            self.pause_until = self.pause_until.max(until);
            self.lost_run = 0;
            self.day_pnl = 0.0;
            self.stat.pauses += 1;
            self.blocks.push((1, ms, len));
            if eot {
                self.stat.eot_fires += 1;
            }
        }
        if self.pol.bar_r > 0.0 && !self.barred && self.stat.cum_usd <= -self.pol.bar_r * self.r_usd
        {
            self.barred = true;
            self.stat.barred_at = ms;
            self.blocks.push((2, ms, 0));
            if eot {
                self.stat.eot_fires += 1;
            }
        }
    }

    /// Does the gate admit a fill that happens at the print time `t_ms` (the order was placed at the decision second `dec_ms`; `lat` = the order delay; `natf` = the fill's NATR fraction)? 0 = yes, else the reason code.
    pub fn verdict(&mut self, t_ms: i64, lat: i64, dec_ms: i64, natf: f64) -> u8 {
        self.apply(t_ms - lat);
        if self.pol.floor_q24 > 0.0 {
            let q = self.q24_at(dec_ms);
            if q.is_nan() || q < self.pol.floor_q24 {
                self.stat.skip_q24 += 1;
                self.floor_hour(dec_ms);
                return BY_Q24;
            }
        }
        if self.pol.floor_natf > 0.0 && (natf.is_nan() || natf < self.pol.floor_natf) {
            self.stat.skip_natf += 1;
            self.floor_hour(dec_ms);
            return BY_NATF;
        }
        if self.barred {
            self.stat.skip_bar += 1;
            return BY_BAR;
        }
        if t_ms < self.pause_until {
            self.stat.skip_pause += 1;
            return BY_PAUSE;
        }
        0
    }

    /// A floor refused a fill decided at `dec_ms`: the coin-hour joins the blocks (once per hour, the report drops the repeats of windows that overlap).
    fn floor_hour(&mut self, dec_ms: i64) {
        let start = T0_MS + (dec_ms - T0_MS).div_euclid(HOUR_MS) * HOUR_MS;
        if self.blocks.last() != Some(&(3, start, HOUR_MS)) {
            self.blocks.push((3, start, HOUR_MS));
        }
    }

    /// The fill `fill` was admitted on `side` (0 long, 1 short); `new_stack`: the side was empty, so it opens a stack.
    pub fn admit(&mut self, side: usize, fill: usize, new_stack: bool) {
        if let Some(m) = self.members.get_mut(side) {
            if new_stack {
                m.clear();
            }
            m.push(fill);
        }
    }

    /// The fills of the open stack of `side`.
    pub fn members(&self, side: usize) -> &[usize] {
        self.members.get(side).map(Vec::as_slice).unwrap_or(&[])
    }

    /// The stack of `side` closed at the print time `ms` with the net `net_usd`: it joins the pending list in time order.
    pub fn stack_closed(&mut self, side: usize, ms: i64, net_usd: f64, eot: bool) {
        let Some(m) = self.members.get_mut(side) else {
            return;
        };
        if m.is_empty() {
            return;
        }
        m.clear();
        let at = self.pending.partition_point(|&(t, _, _)| t <= ms);
        self.pending.insert(at, (ms, net_usd, eot));
    }

    /// The refusal blocks, (kind, start ms, length ms) sorted by (start, kind), the repeated ones dropped: 1 a pause, 2 the bar (length 0 = to the end of the month), 3 a coin-hour a floor refused a fill in.
    pub fn blocks(&self) -> Vec<(u8, i64, i64)> {
        let mut b = self.blocks.clone();
        b.sort_by_key(|&(k, s, l)| (s, k, l));
        b.dedup();
        b
    }

    /// The report row of this gate: skipped by the pause / bar / A2 / NATR, pauses, barred time, stacks, lost stacks, running $ (after folding every stack closed so far).
    pub fn report(&mut self, cell: usize, coin: u32) -> Vec<f64> {
        self.apply(i64::MAX);
        let s = self.stat;
        vec![
            f64_from_usize(cell),
            f64::from(coin),
            f64_from_usize(s.skip_pause),
            f64_from_usize(s.skip_bar),
            f64_from_usize(s.skip_q24),
            f64_from_usize(s.skip_natf),
            f64_from_usize(s.pauses),
            f64_from_i64(s.barred_at),
            f64_from_usize(s.stacks),
            f64_from_usize(s.lost_stacks),
            s.cum_usd,
            f64_from_usize(s.eot_fires),
        ]
    }
}

fn pf(s: &str, what: &str) -> Result<f64> {
    s.trim()
        .parse::<f64>()
        .with_context(|| format!("coin cells: {what} {s:?}"))
}

/// The coin-cells file: one line per gated cell, TAB-separated `name lost_n day_r pause_h bar_r r_pct floor_q24 floor_natf`, `#` lines and empty lines skipped. An all-zero line is a cell with no gate.
pub fn read_coin_cells(path: &Path) -> Result<HashMap<String, CoinPolicy>> {
    let text = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut out = HashMap::new();
    for ln in text.lines() {
        let ln = ln.trim_end_matches('\r');
        if ln.is_empty() || ln.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = ln.split('\t').collect();
        let [name, lost_n, day_r, pause_h, bar_r, r_pct, q24, natf] = f.as_slice() else {
            bail!(
                "coin cells row {:?} has {} fields, expected 8 (name lost_n day_r pause_h bar_r r_pct floor_q24 floor_natf)",
                f.first(),
                f.len()
            );
        };
        let pol = CoinPolicy {
            lost_n: usize_from_f64(pf(lost_n, "lost_n")?),
            day_r: pf(day_r, "day_r")?,
            pause_h: pf(pause_h, "pause_h")?,
            bar_r: pf(bar_r, "bar_r")?,
            r_pct: pf(r_pct, "r_pct")?,
            floor_q24: pf(q24, "floor_q24")?,
            floor_natf: pf(natf, "floor_natf")?,
        };
        pol.check(name)?;
        if out.insert((*name).to_string(), pol).is_some() {
            bail!("coin cells: {name} is listed twice");
        }
    }
    Ok(out)
}

/// The trailing 24-h quote volume rows of the wanted coins from a `alpha-wickfit watch` directory: `syms.txt` (one symbol a line) and `q24.f64` (little-endian `f64`, `NH` hours x coins, hour-major).
pub fn read_watch_q24(dir: &Path, wanted: &[String]) -> Result<HashMap<String, Vec<f64>>> {
    let syms: Vec<String> = fs::read_to_string(dir.join("syms.txt"))
        .with_context(|| format!("read {}/syms.txt", dir.display()))?
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    let nc = syms.len();
    let bytes =
        fs::read(dir.join("q24.f64")).with_context(|| format!("read {}/q24.f64", dir.display()))?;
    if nc == 0 || bytes.len() != NH * nc * 8 {
        bail!(
            "q24.f64 has {} bytes, expected {NH} hours x {nc} coins x 8",
            bytes.len()
        );
    }
    let mut all = Vec::with_capacity(NH * nc);
    for ch in bytes.chunks_exact(8) {
        let a = <[u8; 8]>::try_from(ch).map_err(|_| anyhow!("q24.f64: a short chunk"))?;
        all.push(f64::from_le_bytes(a));
    }
    let mut out = HashMap::new();
    for (j, s) in syms.iter().enumerate() {
        if wanted.iter().any(|w| w == s) {
            out.insert(s.clone(), all.iter().skip(j).step_by(nc).copied().collect());
        }
    }
    Ok(out)
}
