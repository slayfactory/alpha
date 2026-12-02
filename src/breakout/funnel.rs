//! TK-749 (`P42_FUNNEL=<от>:<до>`, ISO dates, UTC days inclusive): the funnel «how many levels (setups) were killed by which rule». Only counters and the file `<сторона>-funnel.csv`;
//! signals, trades and money do not depend on the key (without `P42_FUNNEL` — neither counters nor the file). One variant and one side per run (the counters are shared across the process).
//!
//! The unit is a level (setup: a cluster of pivots with a price): counted by the minutes of the period `[от, до]` of the engine grid. The stages of the level funnel — «best reached»: the level is alive in the period
//! (there is a minute with data, not killed) → the price entered the entry zone → coin filter (NATR) → volatility cap and hour window → hourly turnover → daily turnover → wait after placement
//! (`fw`) → touch → consolidation = candidate. A level none of whose minutes passed the next rule is «cut off» by it. A level that did not reach the zone — by the cause of the end of life.
//! Level formation (events of the period): pivot confirmed → joined a live level / new attempt → fewer than `n` pivots within the tolerance → zakol (a stab through the level) → level born.

use anyhow::{bail, Context, Result};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

// formation (events of the period)
pub const PIV: usize = 0;
pub const JOIN: usize = 1;
pub const TRY: usize = 2;
pub const SMALL: usize = 3;
pub const ZAKOL: usize = 4;
pub const BORN: usize = 5;
// live levels of the period and the causes why the zone was never reached
pub const ALIVE: usize = 6;
pub const NOAPP_PP: usize = 7;
/// Causes of the end of life `Level::why` 1…4 — indices `NOAPP_WHY + why − 1`: 1 — `li` / members < n, 2 — pierce of the main level, 3 — an hourly close beyond the level, 4 — an inner level left.
pub const NOAPP_WHY: usize = 8;
pub const NOAPP_NONE: usize = 12;
/// Reached stages: `REACH + (этап − 1)`, stages 1…8 (`STAGE_*`).
pub const REACH: usize = 13;
pub const N: usize = 21;

/// Bits of the mask of the minute's unpassed rules (`tick::gate_stage`).
pub const G_NATR: u8 = 0;
pub const G_VXHR: u8 = 1;
pub const G_T1H: u8 = 2;
pub const G_T24: u8 = 3;
pub const G_WAIT: u8 = 4;
pub const G_TOUCH: u8 = 5;
pub const G_SHARE: u8 = 6;
pub const G_CLOSE: u8 = 7;

pub const STAGE_ZONE: u8 = 1;
pub const STAGE_NATR: u8 = 2;
pub const STAGE_VXHR: u8 = 3;
pub const STAGE_T1H: u8 = 4;
pub const STAGE_T24: u8 = 5;
/// Then — `5 + вердикт fw` (0 wait, 1 touch, 2 consolidation); 8 — candidate.
pub const STAGE_CAND: u8 = 8;

pub const NAMES: [&str; N] = [
    "pivots",
    "joined",
    "tried",
    "small",
    "zakol",
    "born",
    "alive",
    "noapp_pp",
    "noapp_li",
    "noapp_pierce",
    "noapp_close",
    "noapp_inner",
    "noapp_none",
    "r_zone",
    "r_natr",
    "r_vxhr",
    "r_t1h",
    "r_t24",
    "r_wait",
    "r_touch",
    "r_cons",
];

static ON: AtomicBool = AtomicBool::new(false);
static LO: AtomicUsize = AtomicUsize::new(0);
static HI: AtomicUsize = AtomicUsize::new(0);
static CNT: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];
static ROWS: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// Thresholds of the variant's rules (one set per process): the names — `THR_NAMES`.
static THR: [AtomicI64; 7] = [const { AtomicI64::new(0) }; 7];
const THR_NAMES: [&str; 7] = [
    "thr_natr",
    "thr_t1h",
    "thr_t24",
    "thr_wait",
    "thr_fk",
    "thr_share",
    "thr_fb_pm",
];

/// Thresholds of the variant's rules for the «Funnel» tab: NATR ×1e8, turnover ×1e5 $, wait and window — minutes, share — %, tolerance — per 100 000 of the price.
pub fn set_thr(v: [i64; 7]) {
    for (a, x) in THR.iter().zip(v) {
        a.store(x, Relaxed);
    }
}

/// Counters of one pass (the coin's levels / the coin's candidates): accumulated locally, put into the shared ones with a single `flush`.
#[derive(Clone, Debug)]
pub struct FunLocal {
    /// Period — grid minutes `[lo, hi)`.
    pub lo: usize,
    pub hi: usize,
    pub n: [u64; N],
    /// Rows of the period's levels (`ROW_HEADER`).
    pub rows: Vec<String>,
    /// TK-754 (`P42_UNIVERSE`): records of the universe's candidate minutes (`universe::UniRec`); `Some` — universe mode (funnel counters are not kept).
    pub uni: Option<Vec<super::universe::UniRec>>,
}

impl FunLocal {
    pub fn new(lo: usize, hi: usize) -> FunLocal {
        FunLocal {
            lo,
            hi,
            n: [0; N],
            rows: Vec::new(),
            uni: None,
        }
    }

    /// Local universe records (TK-754): period `[lo, hi)` — grid minutes.
    pub fn new_uni(lo: usize, hi: usize) -> FunLocal {
        FunLocal {
            uni: Some(Vec::new()),
            ..FunLocal::new(lo, hi)
        }
    }

    /// Mark mask `mk` in the set of masks seen for the level (256 bits).
    pub fn seen_mask(&self, set: &mut [u64; 4], mk: u8) {
        set[usize::from(mk >> 6)] |= 1u64 << (mk & 63);
    }

    pub fn inside(&self, t: usize) -> bool {
        self.uni.is_none() && t >= self.lo && t < self.hi
    }

    /// TK-754: minute `t` is within the universe period (mode `P42_UNIVERSE`).
    pub fn uni_in(&self, t: usize) -> bool {
        self.uni.is_some() && t >= self.lo && t < self.hi
    }

    /// The level finished the pass: `best` — the best stage (0 — did not reach the zone), `pp` — killed by a minute pierce within the period, `why` — the cause of the end of life if the end is within the period (otherwise 0).
    pub fn level_done(&mut self, best: u8, pp: bool, why: u8) {
        self.n[ALIVE] += 1;
        if best == 0 {
            let k = if pp {
                NOAPP_PP
            } else if (1..=4).contains(&why) {
                NOAPP_WHY + usize::from(why) - 1
            } else {
                NOAPP_NONE
            };
            self.n[k] += 1;
        }
        for s in 1..=best {
            self.n[REACH + usize::from(s) - 1] += 1;
        }
    }
}

/// `+1` to counter `i` if the event at minute `t` falls into the period.
pub fn bump(fun: &mut Option<&mut FunLocal>, t: usize, i: usize) {
    if let Some(f) = fun.as_deref_mut().filter(|f| f.inside(t)) {
        f.n[i] += 1;
    }
}

pub fn on() -> bool {
    ON.load(Relaxed)
}

/// Local counters of the pass, if the funnel is on.
pub fn local() -> Option<FunLocal> {
    on().then(|| FunLocal::new(LO.load(Relaxed), HI.load(Relaxed)))
}

pub fn flush(l: &FunLocal) {
    for (c, v) in CNT.iter().zip(l.n) {
        c.fetch_add(v, Relaxed);
    }
    if !l.rows.is_empty() {
        if let Ok(mut r) = ROWS.lock() {
            r.extend(l.rows.iter().cloned());
        }
    }
}

pub const ROW_HEADER: &str =
    "sym,level,born,end,why,price,first,pp_min,best,shadow,seen,shadow_seen,members,zone_min,zone_mask,zone_vals,segs\n";

/// Level row: `(монета, номер уровня, первая живая минута периода, минута убийства проколом)`, the level, `(лучший этап, лучший этап «тени»)`, `(виденные маски, маски тени)`.
/// Masks — four words of 64 bits (hex via `:`): bit `m` — in the period there was a minute with the set of unpassed rules `m`; mask 0 — a candidate. `zone` — the first minute of the period in the entry zone, the mask on it and the values
/// of the rules at that minute (`tick::zone_vals`). `segs` — the level's price versions `минута:цена` via `;` (in the engine frame).
pub fn row(
    (name, li, first, pp): (&str, usize, usize, Option<usize>),
    lv: &super::levels::Level,
    (best, shadow): (u8, u8),
    (seen, sh): ([u64; 4], [u64; 4]),
    zone: Option<(usize, u8, &str)>,
) -> String {
    let hex = |m: [u64; 4]| format!("{:x}:{:x}:{:x}:{:x}", m[0], m[1], m[2], m[3]);
    let members: Vec<String> = lv.mem.first().map_or_else(Vec::new, |m| {
        m.iter().map(|(b, p)| format!("{b}:{p}")).collect()
    });
    let segs: Vec<String> = lv.segs.iter().map(|(m, p)| format!("{m}:{p}")).collect();
    format!(
        "{name},{li},{},{},{},{},{first},{},{best},{shadow},{},{},{},{},{},{},{}\n",
        lv.born,
        if lv.end == u32::MAX {
            -1
        } else {
            i64::from(lv.end)
        },
        lv.why,
        lv.segs.first().map_or(0, |x| x.1),
        pp.map_or(-1, |m| m as i64),
        hex(seen),
        hex(sh),
        members.join(";"),
        zone.map_or(-1, |z| z.0 as i64),
        zone.map_or(0, |z| z.1),
        zone.map_or("", |z| z.2),
        segs.join(";")
    )
}

/// Level file of the period: header and rows by (coin, number).
pub fn csv_rows() -> String {
    let mut v = ROWS.lock().map(|r| r.clone()).unwrap_or_default();
    v.sort_by_cached_key(|l| {
        let mut it = l.splitn(3, ',');
        (
            it.next().unwrap_or("").to_string(),
            it.next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0),
        )
    });
    let mut t = String::from(ROW_HEADER);
    for l in v {
        t.push_str(&l);
    }
    t
}

/// Funnel period in grid minutes (`on()` — enabled).
pub fn range() -> (usize, usize) {
    (LO.load(Relaxed), HI.load(Relaxed))
}

/// `<от>:<до>` — UTC days `YYYY-MM-DD`, both inclusive; grid minutes — from the start of the grid (`P42_T0`), not earlier than the start of the computation; `name` — the environment key for error messages.
pub fn period(spec: &str, name: &str) -> Result<(usize, usize)> {
    let (a, b) = spec
        .split_once(':')
        .with_context(|| format!("{name}=<от>:<до>"))?;
    let day = |s: &str| {
        chrono::NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d")
            .with_context(|| format!("{name}: дата {s}"))
    };
    let (a, b) = (day(a)?, day(b)?);
    if b < a {
        bail!("{name}: до < от");
    }
    let ms = |d: chrono::NaiveDate| {
        d.and_hms_opt(0, 0, 0)
            .map_or(0, |t| t.and_utc().timestamp_millis())
    };
    let t0 = super::data::t0_ms();
    let minute = |x: i64| ((x - t0).max(0) / 60_000) as usize;
    let lo = minute(ms(a)).max(super::data::START_MIN);
    let hi = minute(ms(b) + 86_400_000).min(super::data::N_MIN);
    if hi <= lo {
        bail!("{name}: период вне сетки окна");
    }
    Ok((lo, hi))
}

/// `P42_FUNNEL=<от>:<до>` — UTC days `YYYY-MM-DD`, both inclusive; grid minutes — from the start of the grid (`P42_T0`), not earlier than the start of the computation.
pub fn init(spec: &str) -> Result<()> {
    let (lo, hi) = period(spec, "P42_FUNNEL")?;
    LO.store(lo, Relaxed);
    HI.store(hi, Relaxed);
    ON.store(true, Relaxed);
    Ok(())
}

/// Rows `ключ,число` of the level counters (shared across the process).
pub fn csv_levels() -> String {
    let (lo, hi) = range();
    let mut t = format!("period_lo_min,{lo}\nperiod_hi_min,{hi}\n");
    for (n, c) in NAMES.iter().zip(&CNT) {
        t.push_str(&format!("{n},{}\n", c.load(Relaxed)));
    }
    for (n, c) in THR_NAMES.iter().zip(&THR) {
        t.push_str(&format!("{n},{}\n", c.load(Relaxed)));
    }
    t
}
