//! TK-754 (`P42_UNIVERSE=<от>:<до>`, ISO dates, UTC days inclusive): the universe of candidates for the interactive «Funnel» (:8090). The engine computes once for each setup (level) every minute
//! in the entry zone with relaxed threshold rules and for each one an independent trade outcome (without `busy`, without portfolio limits, without a coin pause); the browser chooses the entry minute and computes the result for any set of thresholds
//! on the grid without running the engine. Without `P42_UNIVERSE` the engine does not change by a byte (all hooks — only when the mode is on).
//!
//! Model (critic `crit-754.md`, decisions 1–2):
//! - threshold rules are one-sided («the value is not less than the threshold»), the entry minute of a setup — the first minute of the zone where all are passed; the rule values at a minute are quantized to the grid (`q[ось]` — how many steps are passed);
//! - the entry zone is not a minute rule but a band rule: the signal is the first trade of the minute with the distance to the level ≤ the zone (`tick::first_signal`), so both the entry tick and the outcome depend on the zone.
//!   The zone — its own jobs (grid steps `ZONES`), each with its own signal; a universe row — one signal (setup, minute, tick) with the set of zone steps `zmask` where it is the first;
//! - the «entry minute» is chosen only by a row with an outcome (a signal exists, the entry is accepted, the exit NATR series exists): a minute without an outcome does not pass the threshold and does not close the next ones;
//! - Pareto frontier: a row is dropped at zone step `k` if an earlier row of the setup at the same step passes no less on all axes (it enters earlier at any thresholds); `kmask` — the steps where the row is needed.
//!
//! Modules (TK-809, audit D9): the root — axis grids, phase-1 hooks (`on`, `quant`, `note`) and the entry `run`; `jobs` — jobs (zone steps);
//! `coin` — the coin computation (outcomes, Pareto, rows); `io` — writing (`flush`, `local`), the page port.

mod coin;
mod io;
mod jobs;

pub(super) use coin::*;
pub use io::*;
pub(super) use jobs::*;

use super::data::Sym;
use super::funnel::FunLocal;
use super::levels::Level;
use super::params::{pm, Params, SigCfg};
use super::tick::{mul_div, squeeze_of, TickResult, TradeSrc};
use super::{funnel, par_map, Side};
use anyhow::{bail, Result};
use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Mutex;

/// Entry zone steps, % of the level (key `e`): one job per step; the limit — `track` (2 %).
pub const ZONES: [&str; 12] = [
    "0.05", "0.1", "0.15", "0.2", "0.25", "0.3", "0.4", "0.5", "0.75", "1", "1.5", "2",
];
/// Steps of the coin filter NATR, % (key `natr_min`).
pub const NATR: [&str; 20] = [
    "0.05", "0.1", "0.15", "0.2", "0.25", "0.3", "0.35", "0.4", "0.45", "0.5", "0.55", "0.6",
    "0.65", "0.7", "0.75", "0.8", "0.85", "0.9", "0.95", "1",
];
/// Steps of hourly turnover, M $ (key `t1h`).
pub const T1H: [&str; 7] = ["0.1", "0.2", "0.3", "0.5", "0.75", "1", "2"];
/// Steps of daily turnover, M $ (key `t24`).
pub const T24: [&str; 5] = ["3", "6", "12", "24", "48"];
/// Steps of the wait after placement, minutes (key `fw`); in the universe `fw = 1`, a wait of 1 minute — «off».
pub const WAIT: [usize; 6] = [5, 10, 15, 30, 60, 120];
/// Steps of the consolidation share, % (key `fm`); window `fk = 30` minutes, tolerance `fb = 1 %`.
pub const SHARE: [usize; 3] = [10, 25, 50];
/// Window of consolidation, touches and closes at the universe's level (keys `fk`, `fb`).
pub const FK: usize = 30;
pub const FB: &str = "1";
/// TK-756: steps of NATR squeeze `R ×1000` (rule `r ≤ R`) — from soft to hard (1.0 … 0.5): a minute passes step `j` if `r ≤ RS[j]`, so the passed steps are a prefix (as for the «not less» axes).
pub const RS: [i64; 6] = [1000, 900, 800, 700, 600, 500];
/// Vector axes: NATR, hourly turnover, daily turnover, wait, share, touch within `FK` minutes (`ft=1`), no close at the level or beyond it within `FK` minutes (`fc=1`);
/// TK-756: NATR squeeze to the base of the day `r24`, of three days `r72` and to the level's placement `rlife` (the «not more» rule: steps `RS`).
pub const NAX: usize = 10;
pub const AX_NAMES: [&str; NAX] = [
    "natr", "t1h", "t24", "wait", "share", "touch", "close", "r24", "r72", "rlife",
];

static ON: AtomicBool = AtomicBool::new(false);
static ROWS: Mutex<Vec<(String, Vec<UniRec>)>> = Mutex::new(Vec::new());

/// A level's candidate minute in the universe: `mask` — the jobs (zone steps) that gave a candidate at this minute; `q` — the quantized vector of rule values.
#[derive(Clone, Debug)]
pub struct UniRec {
    pub li: u32,
    pub t: u32,
    pub mask: u16,
    pub q: [u8; NAX],
}

pub fn on() -> bool {
    ON.load(Relaxed)
}

fn parse(s: &str) -> f64 {
    s.parse().unwrap_or(0.0)
}

/// Grid thresholds in engine units — by the same parsing as the keys (`Params::set`): NATR ×1e8 (`natr_min_pm × 1000`), turnover — ×1e5 $ (`млн × 1e6 × 1e5`).
pub struct Grids {
    pub natr: Vec<i64>,
    pub t1h: Vec<i64>,
    pub t24: Vec<i64>,
}

impl Grids {
    pub fn new() -> Grids {
        let u = |f: f64| (f * 1e6 * 1e5).round() as i64;
        Grids {
            natr: NATR.iter().map(|s| pm(parse(s)) * 1000).collect(),
            t1h: T1H.iter().map(|s| u(parse(s))).collect(),
            t24: T24.iter().map(|s| u(parse(s))).collect(),
        }
    }
}

impl Default for Grids {
    fn default() -> Self {
        Grids::new()
    }
}

/// Grid thresholds, computed once per process.
pub fn grids() -> &'static Grids {
    static G: std::sync::OnceLock<Grids> = std::sync::OnceLock::new();
    G.get_or_init(Grids::new)
}

/// Quantized vector of rule values of candidate minute `t` of level `lv` (price version `seg`, price in the long frame `lp`, side `s`, NATR of the closed minute `nv` ×1e8, last touch).
/// The values are the same as those computed by `tick::gate_stage`; an axis is the number of grid steps the minute passes (0 — none).
#[allow(clippy::too_many_arguments)]
pub fn quant(
    g: &Grids,
    sym: &Sym,
    cfg: &SigCfg,
    (lv, seg): (&Level, usize),
    (s, t, lp, nv): (i64, usize, i64, i64),
    last_touch: Option<usize>,
) -> [u8; NAX] {
    let n = |th: &[i64], v: i64| th.iter().filter(|&&x| v >= x).count() as u8;
    if lv.src != 0 {
        // levels of a source do not check freshness — all steps are passed
        return [
            NATR.len() as u8,
            T1H.len() as u8,
            T24.len() as u8,
            WAIT.len() as u8,
            SHARE.len() as u8,
            1,
            1,
            RS.len() as u8,
            RS.len() as u8,
            RS.len() as u8,
        ];
    }
    let lim = mul_div(lp.abs(), cfg.fr_b_pm, 100_000) as i64;
    let (mut n_in, mut n_data, mut beyond) = (0usize, 0usize, false);
    for m in t.saturating_sub(cfg.fr_k)..t {
        if sym.o[m] == 0 {
            continue;
        }
        n_data += 1;
        let c = s * sym.c[m];
        if c >= lp {
            beyond = true;
        } else if lp - c <= lim {
            n_in += 1;
        }
    }
    let set = lv.fresh_at(seg);
    // TK-787: window `fw` / `fx` — from the extremum of the last joined pivot; `set` (confirmation) — only for squeeze `nq = 2`
    let wait = t as i64 - lv.ext_at(seg) as i64;
    // TK-756: NATR squeeze — the number of `RS` steps that `r` passes; no value — none
    let rq = |r: i64| {
        if r < 0 {
            0
        } else {
            RS.iter().filter(|&&x| r <= x).count() as u8
        }
    };
    [
        n(&g.natr, nv),
        n(&g.t1h, sym.pq[t] - sym.pq[t - 60]),
        n(&g.t24, sym.pq[t] - sym.pq[t - 1440]),
        WAIT.iter().filter(|&&w| wait >= w as i64).count() as u8,
        SHARE
            .iter()
            .filter(|&&sh| n_data > 0 && n_in * 100 >= n_data * sh)
            .count() as u8,
        u8::from(last_touch.is_some_and(|m| m + cfg.fr_k >= t)),
        u8::from(!beyond),
        rq(squeeze_of(sym, 1, 1440, set, t)),
        rq(squeeze_of(sym, 1, 4320, set, t)),
        rq(squeeze_of(sym, 2, 1440, set, t)),
    ]
}

/// Record of candidate minute `(li, t)` for the job of zone step `k` (the vector is computed once per minute: it does not depend on the zone).
pub fn note(f: &mut FunLocal, li: u32, t: u32, k: usize, q: impl FnOnce() -> [u8; NAX]) {
    let Some(v) = f.uni.as_mut() else {
        return;
    };
    match v.last_mut() {
        Some(r) if r.li == li && r.t == t => r.mask |= 1 << k,
        _ => v.push(UniRec {
            li,
            t,
            mask: 1 << k,
            q: q(),
        }),
    }
}

/// Universe: by coins in parallel — signals of all zone steps, the Pareto frontier with independent outcomes; files `<out>/<id>/short-universe.csv`, `short-universe-setups.csv`, `short-universe-stat.csv`.
#[allow(clippy::too_many_arguments)]
pub fn run(
    spec: &str,
    syms: &[Sym],
    vs: &[(String, Params)],
    side: Side,
    src: &dyn TradeSrc,
    threads: usize,
    out: &Path,
    stat_only: bool,
) -> Result<()> {
    let t0 = std::time::Instant::now();
    if vs.len() != 1 {
        bail!("P42_UNIVERSE: один вариант");
    }
    let (id, p) = &vs[0];
    let (lo, hi) = funnel::period(spec, "P42_UNIVERSE")?;
    LO.store(lo, Relaxed);
    HI.store(hi, Relaxed);
    ON.store(true, Relaxed);
    let jobs = jobs(&p.sig, side)?;
    let free = free_port(&p.port);
    let idx: Vec<usize> = (0..syms.len()).collect();
    let parts = par_map(&idx, threads, |&i| {
        coin(i, syms, &jobs, p, &free, side, src, stat_only)
    });
    let dir = out.join(id);
    fs::create_dir_all(&dir)?;
    let mut text = String::from(ROW_HEADER);
    let mut stext = String::from(SETUP_HEADER);
    let mut tot = CoinOut::default();
    let mut max_rounds = 0usize;
    for c in &parts {
        text.push_str(&c.text);
        stext.push_str(&c.stext);
        tot.n_cand += c.n_cand;
        tot.n_sigs += c.n_sigs;
        tot.n_setups += c.n_setups;
        tot.n_sim += c.n_sim;
        tot.n_front += c.n_front;
        max_rounds = max_rounds.max(c.n_rounds);
    }
    eprintln!(
        "вселенная: кандидат-минут {}, различных сигналов {}, сетапов {}, смоделировано сделок {} (раундов не больше {max_rounds}), строк на границе Парето {}; {:.1} с",
        tot.n_cand,
        tot.n_sigs,
        tot.n_setups,
        tot.n_sim,
        tot.n_front,
        t0.elapsed().as_secs_f64()
    );
    let stat = format!(
        "key,value\ncand_minutes,{}\nsignals,{}\nsetups,{}\nsimulated,{}\nfront_rows,{}\nmax_rounds,{max_rounds}\ntotal_s,{:.1}\n",
        tot.n_cand,
        tot.n_sigs,
        tot.n_setups,
        tot.n_sim,
        tot.n_front,
        t0.elapsed().as_secs_f64()
    );
    // standard run files (empty): the `tk700_mass.py` harness reads `<сторона>-trades.csv` and `-daily.csv`
    super::tick_cli::write_outputs(&dir, syms, side, &TickResult::empty())?;
    fs::write(dir.join(format!("{}-universe-stat.csv", side.name())), stat)?;
    if !stat_only {
        fs::write(dir.join(format!("{}-universe.csv", side.name())), text)?;
        fs::write(
            dir.join(format!("{}-universe-setups.csv", side.name())),
            stext,
        )?;
    }
    Ok(())
}
