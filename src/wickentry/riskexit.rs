//! TK-1125 exits whose profit is tied to the risk (keys `rt` / `rx`, `rs`, `rq`; card `kb/task/TK-1125/risk-reward-keys.md`). Owner: «нет выход может быть любой какой придумаешь но соответствующий риску профит должен быть тогжа. если 5 стоп,
//! тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2 или даже 1к3». No clock anywhere: «таймер мне совсем не нравится».
//!
//! The risk `R` of a position is the distance (a fraction of the price) from the average entry to its stop; every level below is in units of `R` around that average, and is walked again when a new lot moves the average.

use std::fmt::Write as _;

use anyhow::{anyhow, bail, Result};

use super::engine::{excursion, Params};
use super::filter::tick_round;
use super::macd::{BarSignal, BarSignals, MacdMemo, Shape, HOW_MACD, KIND_COLD};
use super::scan::{sec_of, Scan};
use super::walk::{exit_side_ok, stop_edge, taker_fill_at_bm, Exit, TakerFill, HOW_STOP, MK, TK};
use crate::wickwalk::num::f64_from_i64;

/// The resting target filled (maker).
pub const HOW_RR_TGT: u8 = HOW_MACD + 4;
/// The target was already through when its order reached the book (taker).
pub const HOW_RR_THRU: u8 = HOW_MACD + 5;
/// The MACD break with the position in minus.
pub const HOW_RR_MIN: u8 = HOW_MACD + 6;
/// The MACD break after the price touched the profit level.
pub const HOW_RR_AFTER: u8 = HOW_MACD + 7;
/// The `rn3`-th weaker MACD bar in a row against a position in minus.
pub const HOW_RR_WEAK: u8 = HOW_MACD + 8;
/// A stop that had been moved from its first place (breakeven of `r` / `h`, a step of `s`); a stop, not a take: it re-arms nothing.
pub const HOW_RR_MOVED: u8 = HOW_MACD + 9;
/// The end of the tape (`walk`'s code).
pub const HOW_RR_END: u8 = 3;

/// A resting order (the target, the half) and a moved stop are live this long after the print or the fill that placed them.
pub const BOOK_MS: i64 = 50;
/// The most steps of `rw`.
pub const STEPS: usize = 6;
/// The levels in `R` whose first touch `walk` records (`Shape::touch`, ms, 0 = never before the exit). `0` = the first return to the average after the price had been `AWAY_R` or more from it, on either side.
pub const TOUCH_R: [f64; TOUCHES] = [-1.0, -0.5, 0.0, 0.5, 1.0, 2.0, 3.0];
pub const TOUCHES: usize = 7;
const T_ZERO: usize = 2;
pub const AWAY_R: f64 = 0.25;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RrForm {
    #[default]
    Off,
    /// stop or target
    Target,
    /// `t` plus: the MACD break of a position in minus
    Minus,
    /// no resting target: after `+K R` the stop goes to breakeven and the next break leaves
    Run,
    /// half at `K R`, the rest as `r`
    Half,
    /// the led position: a stepped stop (`rw`), no profit cap
    Led,
    /// the base every form is measured against: the stop and the MACD break, in plus and in minus, nothing else
    Base,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RrCfg {
    pub form: RrForm,
    /// `rt`: the target in `R`
    pub k: f64,
    /// `rs`: `R` = this share of the move that made the entry (0 = `ihs`), inside `rsl` .. `rsh` percent
    pub rs: f64,
    pub rsl: f64,
    pub rsh: f64,
    /// `rq`: percent of the deposit `rd` lost at the stop (0 = the stored size)
    pub rq: f64,
    pub rd: f64,
    /// `rw`: (best move in `R`, stop in `R`), ascending by the first
    pub steps: [(f64, f64); STEPS],
    pub n_steps: u8,
    /// `rn3`: weaker bars in a row in minus (0 = the break alone)
    pub weak: u32,
    /// `rp`: the share that leaves at `+1 R`
    pub part: f64,
}

impl RrCfg {
    pub const OFF: RrCfg = RrCfg {
        form: RrForm::Off,
        k: 0.0,
        rs: 0.0,
        rsl: 0.3,
        rsh: 5.0,
        rq: 0.0,
        rd: 500.0,
        steps: [
            (0.5, -0.5),
            (1.0, 0.0),
            (2.0, 1.0),
            (3.0, 2.0),
            (0.0, 0.0),
            (0.0, 0.0),
        ],
        n_steps: 4,
        weak: 0,
        part: 0.0,
    };

    #[must_use]
    pub fn on(&self) -> bool {
        self.form != RrForm::Off
    }

    /// One extras key; `false` = the key is not this module's.
    pub fn set(&mut self, k: &str, v: &str) -> Result<bool> {
        let num = |lo: f64, hi: f64| -> Result<f64> {
            v.parse::<f64>()
                .ok()
                .filter(|x| x.is_finite() && (lo..=hi).contains(x))
                .ok_or_else(|| anyhow!("extras {k}: a number in {lo} .. {hi}, not {v:?}"))
        };
        match k {
            "rt" => self.k = num(0.0, 1000.0)?,
            "rx" => {
                self.form = match v {
                    "t" => RrForm::Target,
                    "m" => RrForm::Minus,
                    "r" => RrForm::Run,
                    "h" => RrForm::Half,
                    "s" => RrForm::Led,
                    "b" => RrForm::Base,
                    _ => bail!("extras rx: t, m, r, h, s or b"),
                }
            }
            "rs" => self.rs = num(0.0, 100.0)?,
            "rsl" => self.rsl = num(0.01, 50.0)?,
            "rsh" => self.rsh = num(0.01, 50.0)?,
            "rq" => self.rq = num(0.0, 100.0)?,
            "rd" => self.rd = num(1.0, 1e9)?,
            "rn3" => {
                self.weak = v
                    .parse()
                    .map_err(|_| anyhow!("extras rn3: weaker bars in a row, 0 = off"))?;
            }
            "rp" => self.part = num(0.0, 1.0)?,
            "rw" => self.set_steps(v)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn set_steps(&mut self, v: &str) -> Result<()> {
        let bad =
            || anyhow!("extras rw: a:b,a:b,… (at most {STEPS}), a > 0 ascending, b < a; not {v:?}");
        let mut steps = [(0.0, 0.0); STEPS];
        let mut n = 0usize;
        let mut last = 0.0f64;
        for part in v.split(',') {
            let (a, b) = part.split_once(':').ok_or_else(bad)?;
            let (a, b) = (
                a.parse::<f64>().map_err(|_| bad())?,
                b.parse::<f64>().map_err(|_| bad())?,
            );
            if !(a.is_finite() && b.is_finite() && a > last && b < a && b > -1.0) {
                return Err(bad());
            }
            *steps.get_mut(n).ok_or_else(bad)? = (a, b);
            (n, last) = (n + 1, a);
        }
        self.steps = steps;
        self.n_steps = u8::try_from(n).map_err(|_| bad())?;
        Ok(())
    }

    /// The keys as the extras print them (the canonical cell text).
    pub fn suffix(&self, s: &mut String) {
        if !self.on() {
            return;
        }
        let d = RrCfg::OFF;
        let form = match self.form {
            RrForm::Target => "t",
            RrForm::Minus => "m",
            RrForm::Run => "r",
            RrForm::Half => "h",
            RrForm::Led => "s",
            RrForm::Base => "b",
            RrForm::Off => return,
        };
        let _ = write!(s, ";rx={form}");
        for (k, v, dv) in [
            ("rt", self.k, d.k),
            ("rs", self.rs, d.rs),
            ("rsl", self.rsl, d.rsl),
            ("rsh", self.rsh, d.rsh),
            ("rq", self.rq, d.rq),
            ("rd", self.rd, d.rd),
            ("rp", self.part, d.part),
        ] {
            if v.to_bits() != dv.to_bits() {
                let _ = write!(s, ";{k}={v}");
            }
        }
        if self.weak != 0 {
            let _ = write!(s, ";rn3={}", self.weak);
        }
        let n = usize::from(self.n_steps).min(STEPS);
        if self.n_steps != d.n_steps || self.steps != d.steps {
            for (i, (a, b)) in self.steps.iter().take(n).enumerate() {
                let _ = write!(s, "{}{a}:{b}", if i == 0 { ";rw=" } else { "," });
            }
        }
    }

    /// The keys against each other and against the rest of the cell. `ihs` = the stop distance in percent, `from_average` = `sr=a`.
    pub fn check(&self, ihs: f64, from_average: bool, sg: f64) -> Result<()> {
        let any = self.k > 0.0 || self.rs > 0.0 || self.rq > 0.0 || self.on();
        if !any {
            return Ok(());
        }
        if !self.on() {
            bail!("extras rt / rs / rq: they need an exit form, rx=t|m|r|h|s|b");
        }
        if matches!(self.form, RrForm::Led | RrForm::Base) != (self.k <= 0.0) {
            bail!("extras rt: the target in R, needed by rx=t|m|r|h and refused by rx=s|b (no profit cap)");
        }
        let by_move = self.rs > 0.0;
        if by_move == (ihs > 0.0) || (!by_move && !from_average) || sg != 0.0 {
            bail!("extras rx: the stop is one of ihs=S;sr=a;sg=0 and rs=F (without ihs)");
        }
        if self.rsl > self.rsh {
            bail!("extras rsl above rsh");
        }
        if self.form != RrForm::Led && (self.weak != 0 || self.part > 0.0) {
            bail!("extras rn3 / rp: rx=s only");
        }
        Ok(())
    }

    /// `R` of a lot, a fraction of the price: `ihs` (already a fraction) or `rs` x the entry's move, inside `rsl` .. `rsh`.
    #[must_use]
    pub fn risk_of(&self, ihs_frac: f64, move_frac: f64) -> f64 {
        if self.rs > 0.0 {
            let pct = self.rs * move_frac * 100.0;
            pct.max(self.rsl).min(self.rsh) / 100.0
        } else {
            ihs_frac
        }
    }

    /// The $ of one lot of a position planned as `n` lots whose stop is `r` away: `min(D, D x Q / (R + both fees)) / n`; `None` = the stored size.
    #[must_use]
    pub fn lot_usd(&self, r: f64, n: f64) -> Option<f64> {
        (self.rq > 0.0 && r > 0.0)
            .then(|| (self.rd * self.rq / 100.0 / (r + (MK + TK) / 1e4)).min(self.rd) / n)
    }

    /// The level of the profit event in `R`: the target / half of `t m h`, the arming of `r`, `+1 R` of `s`.
    fn take_r(&self) -> f64 {
        if self.form == RrForm::Led {
            1.0
        } else {
            self.k
        }
    }

    /// The share that leaves by a resting limit at the take level (`t` / `m`: all of it).
    fn take_share(&self) -> f64 {
        match self.form {
            RrForm::Target | RrForm::Minus => 1.0,
            RrForm::Half => 0.5,
            RrForm::Led => self.part,
            RrForm::Run | RrForm::Base | RrForm::Off => 0.0,
        }
    }
}

/// The average entry of the position and its levels, read back from the stop it was walked with.
#[derive(Clone, Copy)]
struct Levels {
    sd: f64,
    r: f64,
    avg: f64,
}

impl Levels {
    fn new(sd: f64, r: f64, stop: f64) -> Levels {
        Levels {
            sd,
            r,
            avg: stop / (1.0 - sd * r),
        }
    }
    /// The price `x R` from the average on the winning side.
    fn at(&self, x: f64) -> f64 {
        self.avg * (1.0 + self.sd * x * self.r)
    }
    /// The price of a resting order at `x R`: on a tick, away from the average.
    fn order(&self, x: f64, tick: f64) -> f64 {
        tick_round(self.at(x), self.sd, tick)
    }
}

/// The first print of `from .. end` at or beyond one of two levels, both in `sd x price`: at or below `lo` (the stop side) or at or above `hi`. Whole seconds that cannot hold either are crossed at once.
fn first_hit(sc: &Scan, from: usize, end: usize, sd: f64, lo: f64, hi: f64) -> Option<usize> {
    let end = end.min(sc.t.len()).min(sc.p.len());
    let ns = i64::try_from(sc.gc.len()).unwrap_or(i64::MAX);
    let grid = sc.lens_match();
    let mut k = from;
    while k < end {
        let (tk, pk) = (*sc.t.get(k)?, *sc.p.get(k)?);
        let s = sec_of(tk, sc.lat, sc.w0);
        if grid && s >= 1 && s < ns {
            let su = usize::try_from(s).ok()?;
            if sc.send.get(su - 1) == Some(&k) {
                let (mn, mx, e) = (*sc.smin.get(su)?, *sc.smax.get(su)?, *sc.send.get(su)?);
                let (worst, best) = if sd > 0.0 { (mn, mx) } else { (-mx, -mn) };
                if e > k && e <= end && worst > lo && best < hi {
                    k = e;
                    continue;
                }
            }
        }
        let u = sd * pk;
        if u <= lo || u >= hi {
            return Some(k);
        }
        k += 1;
    }
    None
}

/// A walk that left in two: the share `w` at the take level and the rest, each with its own print and price; a `net` is bps of its part with both fees.
#[derive(Clone, Copy, Debug)]
pub struct Halves {
    pub w: f64,
    /// the take part's print, price and code
    pub k: usize,
    pub px: f64,
    pub how: u8,
    pub net: f64,
    /// the rest (its print and code are the exit's)
    pub rest_px: f64,
    pub rest_net: f64,
}

/// What the walk under an earlier average already did before a new lot moved it at `t_new`: the take level was touched, and the price and the print of the part that left there.
#[derive(Clone, Copy, Default)]
pub struct Carried {
    pub touched: bool,
    pub part: Option<(f64, usize)>,
    /// first touches before the new average (`Shape::touch`)
    pub touch: [i64; TOUCHES],
}

/// The first print of `from ..= to` at each level of `TOUCH_R` not yet in `seen`, around the position's average. One forward read of the lot's own life, whole seconds that hold no level crossed at once.
fn touches(
    sc: &Scan,
    lv: &Levels,
    from: usize,
    to: usize,
    mut seen: [i64; TOUCHES],
) -> [i64; TOUCHES] {
    let sd = lv.sd;
    let eps = lv.avg.abs() * 1e-9;
    let (avg, up, down) = (sd * lv.avg, sd * lv.at(AWAY_R), sd * lv.at(-AWAY_R));
    // the side the price went away to: +1 above the average, -1 below, 0 not yet
    let mut away = 0i8;
    let mut k = from;
    loop {
        let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
        for (i, (&x, &t)) in TOUCH_R.iter().zip(&seen).enumerate() {
            if t != 0 || i == T_ZERO {
                continue;
            }
            if x < 0.0 {
                lo = lo.max(sd * lv.at(x) + eps);
            } else {
                hi = hi.min(sd * lv.at(x) - eps);
            }
        }
        if seen.get(T_ZERO) == Some(&0) {
            match away {
                1 => lo = lo.max(avg + eps),
                -1 => hi = hi.min(avg - eps),
                _ => (lo, hi) = (lo.max(down + eps), hi.min(up - eps)),
            }
        }
        if lo == f64::NEG_INFINITY && hi == f64::INFINITY {
            break;
        }
        let Some(j) = first_hit(sc, k, to.saturating_add(1), sd, lo, hi) else {
            break;
        };
        let (Some(&tj), Some(&pj)) = (sc.t.get(j), sc.p.get(j)) else {
            break;
        };
        let u = sd * pj;
        for (i, (&x, t)) in TOUCH_R.iter().zip(seen.iter_mut()).enumerate() {
            let level = sd * lv.at(x);
            let hit = if i == T_ZERO {
                (away == 1 && u <= avg + eps) || (away == -1 && u >= avg - eps)
            } else if x < 0.0 {
                u <= level + eps
            } else {
                u >= level - eps
            };
            if hit && *t == 0 {
                *t = tj;
            }
        }
        if away == 0 && u >= up - eps {
            away = 1;
        } else if away == 0 && u <= down + eps {
            away = -1;
        }
        k = j + 1;
    }
    seen
}

/// `Carried` of a lot filled at print `ie` whose position stood at `stop` until `t_new`; `seen` = the first touches its walk under that stop found.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn carried(
    sc: &Scan,
    cfg: &RrCfg,
    ie: usize,
    sd: f64,
    r: f64,
    stop: f64,
    t_new: i64,
    seen: [i64; TOUCHES],
) -> Carried {
    let touch = seen.map(|t| if t < t_new { t } else { 0 });
    if !matches!(cfg.form, RrForm::Run | RrForm::Half | RrForm::Led) {
        return Carried {
            touch,
            ..Carried::default()
        };
    }
    let lv = Levels::new(sd, r, stop);
    let level = lv.order(cfg.take_r(), sc.tick);
    let end = sc.t.partition_point(|&x| x < t_new.saturating_add(BOOK_MS));
    let part = (cfg.take_share() > 0.0)
        .then(|| {
            first_hit(
                sc,
                ie,
                end,
                sd,
                f64::NEG_INFINITY,
                strict(sd, level, sc.tick),
            )
        })
        .flatten()
        .map(|j| (level, j));
    let touched = match cfg.form {
        RrForm::Half => part.is_some(),
        _ => first_hit(sc, ie, end, sd, f64::NEG_INFINITY, sd * level).is_some(),
    };
    Carried {
        touched,
        part,
        touch,
    }
}

/// The `sd x price` a print must reach to be beyond a resting limit at `level`.
fn strict(sd: f64, level: f64, tick: f64) -> f64 {
    sd * level + 0.501 * tick
}

/// One lot to walk.
#[derive(Clone, Copy)]
pub struct RrLot {
    /// the position's `R`
    pub r: f64,
    pub carried: Carried,
}

/// How the walk ends: the print that filled the exit, its price, the fee, the code, the print that sent a stop and the time of a signal's decision.
struct End {
    kx: usize,
    kt: usize,
    xp: f64,
    fee: f64,
    how: u8,
    t_sig: i64,
}

/// The exit of one lot of a position whose stop is `stop`, levels live from `since` (the last fill of the position); `start` = the walk of the rest of a part-filled maker target. `None` when the fill print is outside the tape.
#[allow(clippy::too_many_arguments)]
pub fn walk(
    sc: &Scan,
    prm: &Params,
    memo: Option<&mut MacdMemo>,
    lot: &RrLot,
    ie: usize,
    entry_p: f64,
    sd: f64,
    stop: f64,
    since: i64,
    start: Option<usize>,
) -> Option<(Exit, Shape)> {
    let cfg = &prm.macd.rr;
    let te = *sc.t.get(ie)?;
    let last = sc.t.len().min(sc.p.len()).checked_sub(1)?;
    let lv = Levels::new(sd, lot.r, stop);
    let tf = TakerFill::new(prm.macd.lat_ms, prm.macd.slip, sc.tick);
    // the stop's order: `sl` ms later than every other taker of the walk
    let stf = tf.delayed(prm.macd.stop_lat_ms);
    let bm = sc.fill.map(|f| f.bm);
    let lat_x = if prm.macd.lat_ms >= 0 {
        prm.macd.lat_ms
    } else {
        sc.lat
    } + prm.macd.sig_delay_ms;
    let mut own = MacdMemo::default();
    let memo = memo.unwrap_or(&mut own);
    let mut bars = match cfg.form {
        RrForm::Target => None,
        _ => BarSignals::new(sc.t, sc.p, ie, sd, &prm.macd, memo),
    };
    let cold = prm.macd.ev.on() && bars.is_none();
    let mut bar = bars.as_mut().and_then(|b| b.next(sc.t, sc.p));

    let mut from = match start {
        Some(j) => j,
        None if since <= te => ie,
        None => sc.t.partition_point(|&x| x < since),
    };
    let take = lv.order(cfg.take_r(), sc.tick);
    let share = cfg.take_share();
    // the part that left at the take level: (price, fee, print, code)
    let mut part: Option<(f64, f64, usize, u8)> =
        lot.carried.part.map(|(x, j)| (x, MK, j, HOW_RR_TGT));
    let mut touched = lot.carried.touched;
    // the resting order: live at `book_t`; already beyond it then = a taker at the first print of the book's time
    let book_t = since.saturating_add(BOOK_MS);
    let mut thru: Option<usize> = None;
    if share > 0.0 && part.is_none() {
        let ja = sc.t.partition_point(|&x| x < book_t).max(from);
        let before = ja.checked_sub(1).and_then(|k| sc.p.get(k));
        if start.is_none() && before.is_some_and(|&x| sd * x >= strict(sd, take, sc.tick)) {
            thru = Some(ja);
        }
    }
    // the stop in force, whether it left its first place, and a move on its way: (live from, level)
    let mut cur = stop;
    let mut moved = false;
    let mut pending: Option<(i64, f64)> = None;
    let mut step = 0usize;
    let n_steps = usize::from(cfg.n_steps).min(STEPS);
    let breakeven =
        lv.avg * (1.0 + sd * (MK + TK) * 1e-4) + sd * f64::from(prm.macd.slip) * sc.tick;
    if touched && matches!(cfg.form, RrForm::Run | RrForm::Half) {
        (cur, moved) = (breakeven, true);
    }

    let taker = |k: usize, how: u8, t_sig: i64| -> End {
        let f = if matches!(how, HOW_STOP | HOW_RR_MOVED) {
            &stf
        } else {
            &tf
        };
        match taker_fill_at_bm(sc.t, sc.p, k, sd, f, bm) {
            Some((m, xp)) => End {
                kx: m,
                kt: k,
                xp,
                fee: TK,
                how,
                t_sig,
            },
            None => End {
                kx: last,
                kt: last,
                xp: sc.p.get(last).copied().unwrap_or(entry_p),
                fee: TK,
                how: HOW_RR_END,
                t_sig: 0,
            },
        }
    };
    // a decision's market order: its fill print, and the exit it gives
    let signal_at = |b: &BarSignal| {
        let mut m =
            sc.t.partition_point(|&x| x < b.t.saturating_add(lat_x))
                .max(b.kc);
        while m <= last && !exit_side_ok(bm, m, sd) {
            m += 1;
        }
        m
    };
    let signal = |m: usize, how: u8, t_sig: i64| End {
        kx: m,
        kt: m,
        xp: sc.p.get(m).copied().unwrap_or(f64::NAN) - sd * f64::from(prm.macd.slip) * sc.tick,
        fee: TK,
        how,
        t_sig,
    };
    // the walk of the rest of a part-filled target reads only the decisions after the print it starts at
    let after = start
        .and_then(|j| sc.t.get(j))
        .copied()
        .unwrap_or(since)
        .max(since);
    // `sl`: the stop's order left and a break decided after it took the lot (`Shape::stop_sent`)
    let mut stop_sent = 0i64;
    let end = loop {
        let bar_t = bar.map_or(i64::MAX, |b| b.t);
        let move_t = pending.map_or(i64::MAX, |m| m.0);
        let stop_at = bar_t.min(move_t);
        let upto = if stop_at == i64::MAX {
            last + 1
        } else {
            sc.t.partition_point(|&x| x < stop_at)
        };
        // the nearest level above that changes something
        let mut hi = f64::INFINITY;
        if share > 0.0 && part.is_none() {
            // before the book's time the order cannot fill: its level is watched from there on
            hi = hi.min(strict(sd, take, sc.tick));
        }
        if !touched && matches!(cfg.form, RrForm::Run | RrForm::Led) {
            hi = hi.min(sd * take);
        }
        if cfg.form == RrForm::Led && step < n_steps {
            hi = hi.min(
                cfg.steps
                    .get(step)
                    .map_or(f64::INFINITY, |s| sd * lv.at(s.0)),
            );
        }
        let lo = stop_edge(sd, cur);
        // prints before the resting order is live only move the stop side and the touches
        let hit = first_hit(sc, from, upto, sd, lo, hi);
        if let Some(j) = thru.filter(|&j| hit.is_none_or(|k| j <= k) && j < upto) {
            if share >= 1.0 {
                let mut e = taker(j, HOW_RR_THRU, 0);
                e.kt = e.kx;
                break e;
            }
            part = sc.p.get(j).map(|&x| (tf.price(x, sd), TK, j, HOW_RR_THRU));
            touched = true;
            if cfg.form == RrForm::Half {
                (cur, moved) = (breakeven, true);
            }
            thru = None;
            from = from.max(j);
            continue;
        }
        let Some(k) = hit else {
            from = from.max(upto);
            if let Some((mt, level)) = pending.filter(|m| m.0 <= bar_t) {
                if mt != i64::MAX {
                    (cur, moved, pending) = (level, true, None);
                    if from > last {
                        break taker(last + 1, HOW_RR_END, 0);
                    }
                    continue;
                }
            }
            let Some(b) = bar else {
                break taker(last + 1, HOW_RR_END, 0);
            };
            // a decision at the bar's end: the close against the average
            let close = sc.p.get(b.kc.wrapping_sub(1)).copied().unwrap_or(f64::NAN);
            let minus = sd * (close - lv.avg) < 0.0;
            let how = if cfg.form == RrForm::Base {
                b.broke.then_some(if minus { HOW_RR_MIN } else { HOW_MACD })
            } else if b.broke
                && touched
                && matches!(cfg.form, RrForm::Run | RrForm::Half | RrForm::Led)
            {
                Some(HOW_RR_AFTER)
            } else if b.broke && minus {
                Some(HOW_RR_MIN)
            } else if minus && !touched && cfg.weak > 0 && b.weak >= cfg.weak {
                Some(HOW_RR_WEAK)
            } else {
                None
            };
            // an order already sent is not taken back by a new average
            if let Some(how) = how.filter(|_| b.t > after) {
                let m = signal_at(&b);
                // a resting order crossed before the market order arrives fills first; so does a stop whose own order fills no later than it (the engine's rule without `rx`), the moved one from the time it is live
                let reaches = |start: usize, level: f64| {
                    first_hit(
                        sc,
                        start,
                        m.saturating_add(1),
                        sd,
                        stop_edge(sd, level),
                        f64::INFINITY,
                    )
                    .filter(|&k| {
                        taker_fill_at_bm(sc.t, sc.p, k, sd, &stf, bm).is_some_and(|f| f.0 <= m)
                    })
                };
                let first = reaches(from, cur).map(|k| (k, moved));
                let later = pending.and_then(|(mt, level)| {
                    let live = sc.t.partition_point(|&x| x < mt).max(from);
                    reaches(live, level).map(|k| (k, true))
                });
                let stopped = first.into_iter().chain(later).min_by_key(|s| s.0);
                if share > 0.0 && part.is_none() {
                    let live = sc.t.partition_point(|&x| x < book_t).max(from);
                    let crossed = first_hit(
                        sc,
                        live,
                        stopped.map_or(m, |s| s.0),
                        sd,
                        f64::NEG_INFINITY,
                        strict(sd, take, sc.tick),
                    );
                    if let Some(k) = crossed {
                        if share >= 1.0 {
                            break End {
                                kx: k,
                                kt: k,
                                xp: take,
                                fee: MK,
                                how: HOW_RR_TGT,
                                t_sig: 0,
                            };
                        }
                        part = Some((take, MK, k, HOW_RR_TGT));
                    }
                }
                if let Some((k, was_moved)) = stopped {
                    break taker(k, if was_moved { HOW_RR_MOVED } else { HOW_STOP }, 0);
                }
                if m <= last {
                    break signal(m, how, b.t);
                }
                break taker(last + 1, HOW_RR_END, 0);
            }
            bar = bars.as_mut().and_then(|x| x.next(sc.t, sc.p));
            continue;
        };
        let (tk, u) = (*sc.t.get(k)?, sd * *sc.p.get(k)?);
        from = k + 1;
        if u <= lo {
            let stopped = taker(k, if moved { HOW_RR_MOVED } else { HOW_STOP }, 0);
            // `sl` (form `b` only, `run.rs`): the stop's order waits, and a break whose market order fills before it wins
            let mut first = None;
            if prm.macd.stop_lat_ms > 0 {
                let filled = stopped.how != HOW_RR_END;
                let until = sc.t.get(stopped.kx).copied().unwrap_or(i64::MAX);
                while let Some(b) = bar.filter(|b| b.t.saturating_add(lat_x) <= until) {
                    let m = signal_at(&b);
                    if b.broke && b.t > after && m <= last && (!filled || m < stopped.kx) {
                        let close = sc.p.get(b.kc.wrapping_sub(1)).copied();
                        let minus = close.is_some_and(|c| sd * (c - lv.avg) < 0.0);
                        let how = if minus { HOW_RR_MIN } else { HOW_MACD };
                        first = Some(signal(m, how, b.t));
                        stop_sent = if tk < b.t { tk } else { 0 };
                        break;
                    }
                    bar = bars.as_mut().and_then(|x| x.next(sc.t, sc.p));
                }
            }
            break first.unwrap_or(stopped);
        }
        if share > 0.0 && part.is_none() && u >= strict(sd, take, sc.tick) && tk >= book_t {
            if share >= 1.0 {
                break End {
                    kx: k,
                    kt: k,
                    xp: take,
                    fee: MK,
                    how: HOW_RR_TGT,
                    t_sig: 0,
                };
            }
            part = Some((take, MK, k, HOW_RR_TGT));
            if cfg.form == RrForm::Half {
                touched = true;
                pending = Some((tk.saturating_add(BOOK_MS), breakeven));
            }
        }
        if !touched && matches!(cfg.form, RrForm::Run | RrForm::Led) && u >= sd * take {
            touched = true;
            if cfg.form == RrForm::Run {
                pending = Some((tk.saturating_add(BOOK_MS), breakeven));
            }
        }
        if cfg.form == RrForm::Led {
            let mut to: Option<f64> = None;
            while let Some(&(a, b)) = cfg.steps.get(step).filter(|_| step < n_steps) {
                if u < sd * lv.at(a) {
                    break;
                }
                to = Some(lv.at(b));
                step += 1;
            }
            // never back: a step behind the stop in force (or on its way) changes nothing
            if let Some(x) = to {
                let held = pending.map_or(cur, |m| m.1);
                if sd * (x - held) > 0.0 {
                    pending = Some((tk.saturating_add(BOOK_MS), x));
                }
            }
        }
    };
    if let Some(b) = bars {
        b.finish(memo);
    }
    let bps = |x: f64| sd * (x - entry_p) / entry_p * 1e4;
    let (mut net, mut xp) = (bps(end.xp) - MK - end.fee, end.xp);
    let mut halves = None;
    if let Some((px, fee, k, how)) = part {
        let w = cfg.take_share();
        let part_net = bps(px) - MK - fee;
        halves = Some(Halves {
            w,
            k,
            px,
            how,
            net: part_net,
            rest_px: end.xp,
            rest_net: net,
        });
        net = w * part_net + (1.0 - w) * net;
        xp = w * px + (1.0 - w) * xp;
    }
    // from the lot's own fill print on: the earlier prints of its millisecond are not its own (the slices make `ie` the first print)
    let (mfe, mae) = excursion(
        sc.t.get(ie..)?,
        sc.p.get(ie..)?,
        0,
        0,
        sd,
        entry_p,
        end.kx.checked_sub(ie)?,
        None,
    );
    let mut sh = Shape::NONE;
    if prm.macd.ev.on() {
        sh.ev = memo.event_state();
        if cold {
            sh.kind = KIND_COLD;
        }
    }
    sh.t_sig = end.t_sig;
    sh.stop_sent = stop_sent;
    sh.halves = halves;
    let lived = if since <= te {
        ie
    } else {
        sc.t.partition_point(|&x| x < since)
    };
    sh.touch = touches(sc, &lv, lived, end.kx, lot.carried.touch);
    if matches!(end.how, HOW_STOP | HOW_RR_MOVED) {
        sh.stop_gap_ms = f64_from_i64(sc.t.get(end.kx)? - sc.t.get(end.kt)?);
    }
    Some((
        Exit {
            standing: None,
            kx: end.kx,
            kt: end.kt,
            xp,
            how: end.how,
            net,
            mfe,
            mae,
        },
        sh,
    ))
}
