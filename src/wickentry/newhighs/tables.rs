//! `new-highs tables`: the tables of PS-1493 with the edits of PS-1494 and PS-1495. MAIN 2 (E3 on rises after a strong hour or at a new 24 h high): bootstrap by coin-day, Holm over two with the engine's `wx=2` (another
//! executor's), the word by the rule written before the run; MAIN 1 (E2 on rises) and MAIN 3 are rows. Without E2 lots in `trades.tsv` no row of E2 is written. «Why 5» a - c on the list of 2.5 %, d - e on the object. No row but the step test and the bunching tests pools rises and falls.

use super::event::DAY_MS;
use super::events::LATS;
use super::stats::{binomial_tail, bootstrap, holm, p_two_sided, quantile, spearman, Rng, SEED};
use super::tsv::{self, Row};
use crate::wickwalk::num::{f64_from_usize, usize_from_f64};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::PathBuf;

#[derive(clap::Args, Debug)]
pub struct TableArgs {
    /// the object (5 % and more) and its lots
    #[arg(long)]
    pub events: PathBuf,
    #[arg(long)]
    pub trades: PathBuf,
    /// the list of 2.5 % and its E0 lots, for «why 5» a - c
    #[arg(long)]
    pub wide: PathBuf,
    #[arg(long)]
    pub wide_trades: PathBuf,
    /// the exchange's settings by coin (`{sym: [marketTakeBound, ..]}`)
    #[arg(long)]
    pub exinfo: PathBuf,
    /// the directory of the tables (`new-highs-*.tsv`)
    #[arg(long)]
    pub out: PathBuf,
}

/// The class of an approach: `m1` / `h1` signed the blow's way against the borders.
pub fn class_of(m1: Option<f64>, h1: Option<f64>, b_m: f64, b_h: f64) -> &'static str {
    match (m1, h1) {
        (Some(m), Some(h)) => match (m >= b_m, h >= b_h) {
            (false, false) => "ordinary",
            (false, true) => "strong",
            (true, false) => "wild",
            (true, true) => "wild+strong",
        },
        _ => "unknown",
    }
}

/// One lot of one entry.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lot {
    /// R after costs, and at the flat cost; `None` while open
    pub net: Option<f64>,
    pub net33: Option<f64>,
    pub hit2: bool,
    pub hit5: bool,
    pub mfe: f64,
    pub mae: f64,
}

/// The lots of one event at one latency.
#[derive(Clone, Debug, Default)]
pub struct Entries {
    pub e0: Vec<Lot>,
    pub e2: Vec<Lot>,
    pub e3: Vec<Lot>,
}

#[derive(Clone, Debug, Default)]
pub struct Ev {
    pub sym: String,
    pub day: i64,
    pub up: bool,
    pub month: String,
    pub on_list: bool,
    pub site: bool,
    pub m1: Option<f64>,
    pub h1: Option<f64>,
    pub new_high_24h: bool,
    pub wave: i64,
    pub size: f64,
    pub noise: Option<f64>,
    pub giveback: Option<f64>,
    /// the distances of E: 1 s, 60 s, the hour's near and far extreme, the day's open, 24 h
    pub dist: [Option<f64>; 6],
    pub round: f64,
    pub moved: f64,
    pub coarse: bool,
    pub liq_cov: bool,
    pub liq1m: f64,
    pub liq_in: bool,
    pub liq_plc: bool,
    pub bounce: bool,
    pub new: bool,
    pub late_new: bool,
    pub at: [Entries; 2],
}

pub const DIST_NAMES: [&str; 6] = ["1s", "60s", "hour_near", "hour_far", "day_open", "24h"];

/// The columns of the event table behind `DIST_NAMES`.
pub const DIST_COLS: [&str; 6] = [
    "dist_1s",
    "dist_60s",
    "dist_hour_near",
    "dist_hour_far",
    "dist_open",
    "dist_24h",
];

/// Every column `join` reads besides `DIST_COLS`, of the event table and of the trades: a missing one stops the run, it never reads as «no value».
pub const EVENT_COLS: [&str; 23] = [
    "sym",
    "sd",
    "t_blow",
    "month",
    "on_list",
    "site",
    "m1",
    "h1",
    "beyond24h",
    "wave",
    "max1s_pct",
    "noise_pct",
    "giveback30",
    "round_dist",
    "round_moved",
    "coarse",
    "liq_cov",
    "liq1m_usd",
    "liq_in_n",
    "liq_plc_n",
    "t_bounce",
    "t_new",
    "late_new",
];
pub const TRADE_COLS: [&str; 11] = [
    "sym", "sd", "t_blow", "lat", "kind", "net_r", "net33_r", "hit2", "hit5", "mfe_r", "mae_r",
];

impl Ev {
    pub fn class(&self) -> &'static str {
        class_of(self.m1, self.h1, 3.0, 15.0)
    }

    fn side(&self) -> &'static str {
        if self.up {
            "rise"
        } else {
            "fall"
        }
    }
}

/// (size, noise, R) of the events of one coin-day.
type Clusters<'a> = BTreeMap<(&'a str, i64), Vec<(f64, f64, f64)>>;

/// The groups every class table is printed by: the four classes and `wave`.
const GROUPS: [&str; 9] = [
    "any",
    "ordinary",
    "strong",
    "wild",
    "wild+strong",
    "unknown",
    "wave 0",
    "wave 1",
    "wave 2+",
];

fn in_group(e: &Ev, group: &str) -> bool {
    match group {
        "any" => true,
        "wave 0" => e.wave == 0,
        "wave 1" => e.wave == 1,
        "wave 2+" => e.wave >= 2,
        class => e.class() == class,
    }
}

fn event_of(r: Row) -> Ev {
    Ev {
        sym: r.str("sym").to_string(),
        day: r.i("t_blow") / DAY_MS,
        up: r.i("sd") < 0,
        month: r.str("month").to_string(),
        on_list: r.str("on_list") == "1",
        site: r.str("site") == "1",
        m1: r.f("m1"),
        h1: r.f("h1"),
        new_high_24h: r.str("beyond24h") == "1",
        wave: r.i("wave"),
        size: r.f("max1s_pct").unwrap_or(0.0),
        noise: r.f("noise_pct"),
        giveback: r.f("giveback30"),
        dist: DIST_COLS.map(|n| r.f(n)),
        round: r.f("round_dist").unwrap_or(0.5),
        moved: r.f("round_moved").unwrap_or(0.5),
        coarse: r.str("coarse") == "1",
        liq_cov: r.str("liq_cov") == "1",
        liq1m: r.f("liq1m_usd").unwrap_or(0.0),
        liq_in: r.i("liq_in_n") > 0,
        liq_plc: r.i("liq_plc_n") > 0,
        bounce: r.i("t_bounce") > 0,
        new: r.i("t_new") > 0,
        late_new: r.str("late_new") == "1",
        at: Default::default(),
    }
}

/// The events of `events` with their lots of `trades`.
pub fn join(events: &tsv::Table, trades: &tsv::Table) -> Result<Vec<Ev>> {
    events.require(&EVENT_COLS)?;
    events.require(&DIST_COLS)?;
    trades.require(&TRADE_COLS)?;
    let key = |r: &Row| format!("{}\t{}\t{}", r.str("sym"), r.str("sd"), r.str("t_blow"));
    let mut index = BTreeMap::new();
    let mut out = Vec::new();
    for r in events.rows() {
        index.insert(key(&r), out.len());
        out.push(event_of(r));
    }
    for r in trades.rows() {
        let Some(ev) = index.get(&key(&r)).and_then(|&k| out.get_mut(k)) else {
            continue;
        };
        let lat = usize::from(r.i("lat") != LATS[0]);
        let lot = Lot {
            net: r.f("net_r"),
            net33: r.f("net33_r"),
            hit2: r.str("hit2") == "1",
            hit5: r.str("hit5") == "1",
            mfe: r.f("mfe_r").unwrap_or(0.0),
            mae: r.f("mae_r").unwrap_or(0.0),
        };
        let Some(e) = ev.at.get_mut(lat) else {
            continue;
        };
        match r.str("kind") {
            "E0" => e.e0.push(lot),
            "E2" => e.e2.push(lot),
            _ => e.e3.push(lot),
        }
    }
    Ok(out)
}

/// A test's statistic: its lots (or events) with `(value, group)`; the statistic is the mean of group 0, less the mean of group 1 when `diff`.
#[derive(Default)]
struct Test<'a> {
    name: String,
    rows: Vec<(&'a Ev, f64, usize)>,
    diff: bool,
    /// lots of the population that are still open: counted apart
    open: usize,
    /// events of the population that gave no lot
    no_lot: usize,
}

fn stat_of(diff: bool, t: &[f64; 4]) -> Option<f64> {
    let [s0, n0, s1, n1] = *t;
    if n0 <= 0.0 || (diff && n1 <= 0.0) {
        return None;
    }
    Some(if diff { s0 / n0 - s1 / n1 } else { s0 / n0 })
}

fn add(t: &mut [f64; 4], value: f64, group: usize) {
    if let Some(s) = t.get_mut(2 * group) {
        *s += value;
    }
    if let Some(n) = t.get_mut(2 * group + 1) {
        *n += 1.0;
    }
}

fn totals<'a>(rows: impl Iterator<Item = &'a (&'a Ev, f64, usize)>) -> [f64; 4] {
    let mut t = [0.0; 4];
    for &(_, v, g) in rows {
        add(&mut t, v, g);
    }
    t
}

struct Measured {
    n: [usize; 2],
    events: usize,
    coins: usize,
    coin_days: usize,
    stat: Option<f64>,
    se28: Option<f64>,
    lo: Option<f64>,
    hi: Option<f64>,
    p: f64,
    oct: Option<f64>,
    rest: Option<f64>,
    /// without the coin that carries the most of the statistic
    loo: Option<f64>,
    best_coin: String,
    no_site: Option<f64>,
}

fn measure(t: &Test) -> Measured {
    let mut clusters: BTreeMap<(&str, i64), [f64; 4]> = BTreeMap::new();
    let mut coins: BTreeMap<&str, [f64; 4]> = BTreeMap::new();
    let mut events: BTreeSet<*const Ev> = BTreeSet::new();
    for &(e, v, g) in &t.rows {
        add(clusters.entry((&e.sym, e.day)).or_default(), v, g);
        add(coins.entry(&e.sym).or_default(), v, g);
        events.insert(std::ptr::from_ref(e));
    }
    let list: Vec<[f64; 4]> = clusters.values().copied().collect();
    let draws = bootstrap(&list, |x| stat_of(t.diff, x));
    let all = totals(t.rows.iter());
    let stat = stat_of(t.diff, &all);
    let sign = if stat.unwrap_or(0.0) < 0.0 { -1.0 } else { 1.0 };
    // the best coin: the one whose removal takes the most off the statistic's own direction
    let without = coins
        .iter()
        .filter_map(|(&c, x)| {
            let mut rest = all;
            for (a, b) in rest.iter_mut().zip(x) {
                *a -= b;
            }
            stat_of(t.diff, &rest).map(|s| (s * sign, s, c))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let part =
        |keep: &dyn Fn(&Ev) -> bool| stat_of(t.diff, &totals(t.rows.iter().filter(|x| keep(x.0))));
    let n = f64_from_usize(draws.len());
    let se28 = (draws.len() > 1).then(|| {
        let m = draws.iter().sum::<f64>() / n;
        2.8 * (draws.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (n - 1.0)).sqrt()
    });
    Measured {
        n: [usize_from_f64(all[1]), usize_from_f64(all[3])],
        events: events.len(),
        coins: coins.len(),
        coin_days: list.len(),
        stat,
        se28,
        lo: quantile(&draws, 0.025),
        hi: quantile(&draws, 0.975),
        p: if draws.is_empty() {
            1.0
        } else {
            p_two_sided(&draws)
        },
        oct: part(&|e| e.month.ends_with("-10")),
        rest: part(&|e| !e.month.ends_with("-10")),
        loo: without.map(|x| x.1),
        best_coin: without.map_or(String::new(), |x| x.2.to_string()),
        no_site: part(&|e| !e.site),
    }
}

/// «seen»: Holm p < 0.05, above zero, the same sign in October and in November - December, without the best coin and without the site book's entries; else «not decidable» where 2.8 SE is above 0.4 R, else «not seen».
fn word(r: &Measured, p_holm: f64) -> &'static str {
    let above = |x: Option<f64>| x.is_some_and(|x| x > 0.0);
    if p_holm < 0.05
        && above(r.stat)
        && above(r.oct)
        && above(r.rest)
        && above(r.loo)
        && above(r.no_site)
    {
        "seen"
    } else if r.se28.is_none_or(|x| x > 0.4) {
        "not decidable"
    } else {
        "not seen"
    }
}

fn num(x: Option<f64>) -> String {
    x.map_or(String::new(), |v| format!("{v:.4}"))
}

/// The lots of one kind as a test: the closed ones are the rows, the open ones and the events without one are counted.
fn lots_test<'a>(
    name: String,
    set: impl Iterator<Item = &'a Ev>,
    pick: impl Fn(&'a Ev) -> Vec<Option<f64>>,
) -> Test<'a> {
    let mut t = Test {
        name,
        ..Test::default()
    };
    for e in set {
        let lots = pick(e);
        t.no_lot += usize::from(lots.is_empty());
        for x in lots {
            match x {
                Some(v) => t.rows.push((e, v, 0)),
                None => t.open += 1,
            }
        }
    }
    t
}

fn lots<'a>(e: &'a Ev, lat: usize, kind: &str) -> &'a [Lot] {
    let Some(a) = e.at.get(lat) else {
        return &[];
    };
    match kind {
        "E0" => &a.e0,
        "E2" => &a.e2,
        _ => &a.e3,
    }
}

fn nets(e: &Ev, lat: usize, kind: &str) -> Vec<Option<f64>> {
    lots(e, lat, kind).iter().map(|x| x.net).collect()
}

fn flats(e: &Ev, lat: usize, kind: &str) -> Vec<Option<f64>> {
    lots(e, lat, kind).iter().map(|x| x.net33).collect()
}

/// MAIN 2's class: an hour of `b_h` % and more, or a new 24 h high.
fn after_hour(e: &Ev, b_h: f64) -> bool {
    e.h1.is_some_and(|h| h >= b_h) || e.new_high_24h
}

fn main_1(evs: &[Ev], lat: usize) -> Test<'_> {
    lots_test(
        "MAIN 1: E2, rises".into(),
        evs.iter().filter(|e| e.up),
        |e| nets(e, lat, "E2"),
    )
}

fn main_2(evs: &[Ev], lat: usize, b_h: f64) -> Test<'_> {
    lots_test(
        format!("MAIN 2: E3, rises after an hour of +{b_h} % or at a new 24 h high"),
        evs.iter().filter(|e| e.up && after_hour(e, b_h)),
        |e| nets(e, lat, "E3"),
    )
}

/// MAIN 3, a row: ordinary less wild for E0 on rises.
fn main_3(evs: &[Ev], (b_m, b_h): (f64, f64)) -> Test<'_> {
    let mut t = Test {
        name: format!("MAIN 3 (row): ordinary - wild, E0, rises, borders {b_m} / {b_h}"),
        diff: true,
        ..Test::default()
    };
    for e in evs.iter().filter(|e| e.up) {
        let group = match class_of(e.m1, e.h1, b_m, b_h) {
            "ordinary" => 0,
            "wild" => 1,
            _ => continue,
        };
        for x in lots(e, 0, "E0") {
            match x.net {
                Some(v) => t.rows.push((e, v, group)),
                None => t.open += 1,
            }
        }
    }
    t
}

/// The rows printed beside the MAINs, without a word.
fn beside(evs: &[Ev]) -> Vec<(i64, Test<'_>)> {
    let rises = || evs.iter().filter(|e| e.up);
    let mut out: Vec<(i64, Test)> =
        vec![(LATS[1], main_1(evs, 1)), (LATS[1], main_2(evs, 1, 15.0))];
    let mut push = |t| out.push((LATS[0], t));
    push(lots_test("MAIN 1 at 0.33 % a trade".into(), rises(), |e| {
        flats(e, 0, "E2")
    }));
    push(lots_test(
        "MAIN 1, the first step alone".into(),
        rises(),
        |e| nets(e, 0, "E2").into_iter().take(1).collect(),
    ));
    for group in GROUPS.into_iter().skip(1) {
        push(lots_test(
            format!("E2, rises, {group}"),
            rises().filter(|e| in_group(e, group)),
            |e| nets(e, 0, "E2"),
        ));
    }
    let mut less = Test {
        name: "E2 less E0 per event, rises (no lot = 0 R); no_lot = events E2 did not trade".into(),
        ..Test::default()
    };
    for e in rises() {
        let sum = |k| nets(e, 0, k).into_iter().flatten().sum::<f64>();
        less.no_lot += usize::from(lots(e, 0, "E2").is_empty());
        less.rows.push((e, sum("E2") - sum("E0"), 0));
    }
    push(less);
    push(lots_test("E0, rises".into(), rises(), |e| nets(e, 0, "E0")));
    push(lots_test(
        "E2, falls".into(),
        evs.iter().filter(|e| !e.up),
        |e| nets(e, 0, "E2"),
    ));
    push(lots_test(
        "E0, falls".into(),
        evs.iter().filter(|e| !e.up),
        |e| nets(e, 0, "E0"),
    ));
    push(lots_test(
        "MAIN 2 at 0.33 % a trade".into(),
        rises().filter(|e| after_hour(e, 15.0)),
        |e| flats(e, 0, "E3"),
    ));
    push(lots_test(
        "MAIN 2, the half: an hour of +15 %".into(),
        rises().filter(|e| e.h1.is_some_and(|h| h >= 15.0)),
        |e| nets(e, 0, "E3"),
    ));
    push(lots_test(
        "MAIN 2, the half: a new 24 h high".into(),
        rises().filter(|e| e.new_high_24h),
        |e| nets(e, 0, "E3"),
    ));
    push(lots_test(
        "E3, rises after a wild minute".into(),
        rises().filter(|e| e.m1.is_some_and(|m| m >= 3.0)),
        |e| nets(e, 0, "E3"),
    ));
    push(lots_test("E3, all rises".into(), rises(), |e| {
        nets(e, 0, "E3")
    }));
    push(main_2(evs, 0, 10.0));
    push(main_2(evs, 0, 20.0));
    for borders in [
        (3.0, 15.0),
        (2.0, 15.0),
        (4.0, 15.0),
        (5.0, 15.0),
        (3.0, 10.0),
        (3.0, 20.0),
    ] {
        push(main_3(evs, borders));
    }
    out
}

fn main_table(evs: &[Ev]) -> String {
    let mut s = String::from(
        "test\tlat_ms\tlots\tlots_other\topen\tno_lot\tevents\tcoins\tcoin_days\tse28_r\tmean_r\tlo95\thi95\tp\tp_holm_other_larger\tp_holm_other_smaller\toct\tnov_dec\twithout_best_coin\tbest_coin\twithout_site\tword\n",
    );
    let e2 = evs.iter().any(|e| !lots(e, 0, "E2").is_empty());
    let mains = [main_2(evs, 0, 15.0)];
    let results: Vec<Measured> = mains.iter().map(measure).collect();
    // Holm over two with the engine's test, which is another executor's: the two bounds of its p
    let with = |other: f64| {
        let mut p: Vec<f64> = results.iter().map(|r| r.p).collect();
        p.push(other);
        holm(&p)
    };
    let (worst, best) = (with(1.0), with(0.0));
    let mut line = |t: &Test, r: &Measured, lat: i64, ph: [Option<f64>; 2], w: &str| {
        let [n0, n1] = r.n;
        let _ = writeln!(
            s,
            "{}\t{lat}\t{n0}\t{n1}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{w}",
            t.name,
            t.open,
            t.no_lot,
            r.events,
            r.coins,
            r.coin_days,
            num(r.se28),
            num(r.stat),
            num(r.lo),
            num(r.hi),
            r.p,
            num(ph[0]),
            num(ph[1]),
            num(r.oct),
            num(r.rest),
            num(r.loo),
            r.best_coin,
            num(r.no_site),
        );
    };
    // a word for E3 must also stand at the flat cost
    let flat_2 = measure(&lots_test(
        String::new(),
        evs.iter().filter(|e| e.up && after_hour(e, 15.0)),
        |e| flats(e, 0, "E3"),
    ));
    for (k, (t, r)) in mains.iter().zip(&results).enumerate() {
        let (w, b) = (
            worst.get(k).copied().unwrap_or(1.0),
            best.get(k).copied().unwrap_or(1.0),
        );
        let mut said = word(r, w);
        if said == "seen" && !flat_2.stat.is_some_and(|x| x > 0.0) {
            said = "not seen";
        }
        line(t, r, LATS[0], [Some(w), Some(b)], said);
    }
    let mut rows = vec![(LATS[0], main_1(evs, 0))];
    rows.extend(beside(evs));
    for (lat, t) in rows {
        if !e2 && (t.name.contains("E2") || t.name.starts_with("MAIN 1")) {
            continue;
        }
        line(&t, &measure(&t), lat, [None, None], "row");
    }
    s
}

fn mean(it: impl Iterator<Item = f64>) -> Option<f64> {
    let (mut s, mut n) = (0.0, 0usize);
    for x in it {
        s += x;
        n += 1;
    }
    (n > 0).then(|| s / f64_from_usize(n))
}

/// Events, lots and results by group (class, `wave`), side and slice (all, the months, on / off the list).
fn rows_table(evs: &[Ev]) -> String {
    let mut s = String::from(
        "group\tside\tslice\tentry\tlat_ms\tevents\tcoins\tcoin_days\tbounces\tnew_extremes\tnew_after_life\tlots\topen\tmean_r\tsum_r\tmean_r_at_033\twon_share\thit2_share\thit5_share\tmean_mfe_r\tmean_mae_r\n",
    );
    let e2 = evs.iter().any(|e| !lots(e, 0, "E2").is_empty());
    let months: BTreeSet<&str> = evs.iter().map(|e| e.month.as_str()).collect();
    let mut slices = vec!["all", "on_list", "off_list"];
    slices.extend(months);
    for group in GROUPS {
        for side in ["rise", "fall"] {
            for slice in &slices {
                let set: Vec<&Ev> = evs
                    .iter()
                    .filter(|e| e.side() == side && in_group(e, group))
                    .filter(|e| match *slice {
                        "all" => true,
                        "on_list" => e.on_list,
                        "off_list" => !e.on_list,
                        m => e.month == m,
                    })
                    .collect();
                if set.is_empty() {
                    continue;
                }
                let coins: BTreeSet<&str> = set.iter().map(|e| e.sym.as_str()).collect();
                let days: BTreeSet<(&str, i64)> =
                    set.iter().map(|e| (e.sym.as_str(), e.day)).collect();
                for (lat, kind) in [
                    (0, "E0"),
                    (0, "E2"),
                    (0, "E3"),
                    (1, "E0"),
                    (1, "E2"),
                    (1, "E3"),
                ] {
                    if kind == "E2" && !e2 {
                        continue;
                    }
                    let l: Vec<&Lot> = set.iter().flat_map(|e| lots(e, lat, kind)).collect();
                    let closed: Vec<(f64, &Lot)> =
                        l.iter().filter_map(|&x| x.net.map(|n| (n, x))).collect();
                    let share = |f: &dyn Fn(&Lot) -> bool| {
                        mean(l.iter().map(|x| if f(x) { 1.0 } else { 0.0 }))
                    };
                    let _ = writeln!(
                        s,
                        "{group}\t{side}\t{slice}\t{kind}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{}\t{}\t{}\t{}\t{}\t{}",
                        LATS.get(lat).copied().unwrap_or(0),
                        set.len(),
                        coins.len(),
                        days.len(),
                        set.iter().filter(|e| e.bounce).count(),
                        set.iter().filter(|e| e.new).count(),
                        set.iter().filter(|e| e.late_new).count(),
                        l.len(),
                        l.len() - closed.len(),
                        num(mean(closed.iter().map(|x| x.0))),
                        closed.iter().map(|x| x.0).sum::<f64>(),
                        num(mean(l.iter().filter_map(|x| x.net33))),
                        num(mean(closed.iter().map(|x| if x.0 > 0.0 { 1.0 } else { 0.0 }))),
                        num(share(&|x| x.hit2)),
                        num(share(&|x| x.hit5)),
                        num(mean(l.iter().map(|x| x.mfe))),
                        num(mean(l.iter().map(|x| x.mae))),
                    );
                }
            }
        }
    }
    s
}

/// The closed E0 lot of an event at 4 ms.
fn e0_net(e: &Ev) -> Option<f64> {
    e.at[0].e0.first().and_then(|x| x.net)
}

/// Rises and falls apart.
fn sides(evs: &[Ev]) -> [(&'static str, Vec<&Ev>); 2] {
    [
        ("rise", evs.iter().filter(|e| e.up).collect()),
        ("fall", evs.iter().filter(|e| !e.up).collect()),
    ]
}

/// Both sides together (the step test and the bunching tests are registered so), then apart.
fn all_and_sides(evs: &[Ev]) -> [(&'static str, Vec<&Ev>); 3] {
    let [rise, fall] = sides(evs);
    [("both", evs.iter().collect()), rise, fall]
}

/// a. E0 in R and the share given back by size in half-percent bins.
fn curve(evs: &[Ev]) -> String {
    let mut s =
        String::from("side\tsize_from\tsize_to\tevents\te0_lots\te0_mean_r\tgiveback30_mean\n");
    for (side, set) in sides(evs) {
        for k in 0..19u32 {
            let lo = 2.5 + 0.5 * f64::from(k);
            let bin: Vec<&&Ev> = set
                .iter()
                .filter(|e| e.size >= lo && e.size < lo + 0.5)
                .collect();
            let _ = writeln!(
                s,
                "{side}\t{lo}\t{}\t{}\t{}\t{}\t{}",
                lo + 0.5,
                bin.len(),
                bin.iter().filter(|e| e0_net(e).is_some()).count(),
                num(mean(bin.iter().filter_map(|e| e0_net(e)))),
                num(mean(bin.iter().filter_map(|e| e.giveback)))
            );
        }
    }
    s
}

/// The jump of the mean at `c` (the mean of `[c, c + 1)` less the mean of `[c - 1, c)`) and the same divided by its own error; `x` = `(size, value)`.
pub fn jump(x: &[(f64, f64)], c: f64) -> Option<(f64, f64)> {
    let side = |a: f64, b: f64| {
        let (mut n, mut s, mut q) = (0.0f64, 0.0f64, 0.0f64);
        for &(z, v) in x {
            if z >= a && z < b {
                n += 1.0;
                s += v;
                q += v * v;
            }
        }
        (n > 1.0).then(|| (s / n, ((q - s * s / n) / (n - 1.0)).max(0.0) / n))
    };
    let (hi, lo) = (side(c, c + 1.0)?, side(c - 1.0, c)?);
    let se = (hi.1 + lo.1).sqrt();
    let d = hi.0 - lo.0;
    (se > 0.0).then(|| (d, d / se))
}

const SHUFFLES: usize = 2_000;

/// a. The step test: the jump at 5, over its error, among those at every quarter percent from 3 to 9, and against shuffles of the size inside the coin.
fn step_test(evs: &[Ev]) -> String {
    let mut s = String::from(
        "side\tvalue\tjump_at_5\tjump_over_se\trank_of_25\tshuffle_p95\tword\tjumps_over_se_3_to_9\n",
    );
    type Value = fn(&Ev) -> Option<f64>;
    let values: [(&str, Value); 2] = [("e0_r", e0_net), ("giveback30", |e| e.giveback)];
    for (side, set) in all_and_sides(evs) {
        for (name, value) in values {
            // grouped by coin, so a shuffle stays inside it
            let mut by_coin: BTreeMap<&str, Vec<(f64, f64)>> = BTreeMap::new();
            for e in &set {
                if let Some(v) = value(e) {
                    by_coin.entry(&e.sym).or_default().push((e.size, v));
                }
            }
            let all: Vec<(f64, f64)> = by_coin.values().flatten().copied().collect();
            let jumps: Vec<Option<f64>> = (0..25u32)
                .map(|k| jump(&all, 3.0 + 0.25 * f64::from(k)).map(|j| j.1))
                .collect();
            let at5 = jump(&all, 5.0);
            let rank = at5.map(|x| {
                1 + jumps
                    .iter()
                    .flatten()
                    .filter(|y| y.abs() > x.1.abs())
                    .count()
            });
            let mut rng = Rng(SEED);
            let mut shuffled = all.clone();
            let mut draws = Vec::with_capacity(SHUFFLES);
            for _ in 0..SHUFFLES {
                let mut start = 0;
                for v in by_coin.values() {
                    let n = v.len();
                    if let Some(part) = shuffled.get_mut(start..start + n) {
                        let mut sizes: Vec<f64> = v.iter().map(|p| p.0).collect();
                        rng.shuffle(&mut sizes);
                        for (p, z) in part.iter_mut().zip(sizes) {
                            p.0 = z;
                        }
                    }
                    start += n;
                }
                draws.extend(jump(&shuffled, 5.0).map(|j| j.1.abs()));
            }
            draws.sort_by(f64::total_cmp);
            let p95 = quantile(&draws, 0.95);
            let magic = rank == Some(1) && at5.zip(p95).is_some_and(|(x, p)| x.1.abs() > p);
            let said = if magic {
                "magic"
            } else if name == "e0_r" {
                "no step of 0.5 R or more seen at 5; smaller ones are not excluded (chance to see 0.3 R 59 %, 0.5 R 87 %: the critic's)"
            } else {
                "no step seen at 5"
            };
            let list: Vec<String> = jumps.iter().map(|&j| num(j)).collect();
            let _ = writeln!(
                s,
                "{side}\t{name}\t{}\t{}\t{}\t{}\t{said}\t{}",
                num(at5.map(|x| x.0)),
                num(at5.map(|x| x.1)),
                rank.map_or(String::new(), |r| r.to_string()),
                num(p95),
                list.join(",")
            );
        }
    }
    s
}

/// b. The curve in units of the coin's noise, and which of the two sizes orders E0 better (rank correlation).
fn noise(evs: &[Ev]) -> String {
    let mut s = String::from("side\trow\tfrom\tto\tlots\tvalue\tlo95\thi95\n");
    for (side, set) in sides(evs) {
        let x: Vec<(&Ev, f64, f64)> = set
            .iter()
            .filter_map(|&e| {
                let z = e.size / e.noise.filter(|&n| n > 0.0)?;
                Some((e, z, e0_net(e)?))
            })
            .collect();
        let mut sorted: Vec<(f64, f64)> = x.iter().map(|r| (r.1, r.2)).collect();
        sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
        for k in 0..10 {
            let part = sorted
                .get(sorted.len() * k / 10..sorted.len() * (k + 1) / 10)
                .unwrap_or(&[]);
            let _ = writeln!(
                s,
                "{side}\tdecile_{}\t{}\t{}\t{}\t{}\t\t",
                k + 1,
                num(part.first().map(|p| p.0)),
                num(part.last().map(|p| p.0)),
                part.len(),
                num(mean(part.iter().map(|p| p.1)))
            );
        }
        let r: Vec<f64> = x.iter().map(|r| r.2).collect();
        let by_size = spearman(&x.iter().map(|r| r.0.size).collect::<Vec<_>>(), &r);
        let by_noise = spearman(&x.iter().map(|r| r.1).collect::<Vec<_>>(), &r);
        // the difference of the two, resampled by coin-day
        let mut clusters: Clusters<'_> = BTreeMap::new();
        for &(e, z, v) in &x {
            clusters
                .entry((&e.sym, e.day))
                .or_default()
                .push((e.size, z, v));
        }
        let list: Vec<_> = clusters.values().collect();
        let mut rng = Rng(SEED);
        let mut draws = Vec::new();
        for _ in 0..if list.is_empty() {
            0
        } else {
            super::stats::DRAWS
        } {
            let (mut a, mut b, mut v) = (Vec::new(), Vec::new(), Vec::new());
            for _ in 0..list.len() {
                for &(size, z, r) in list
                    .get(rng.below(list.len()))
                    .into_iter()
                    .copied()
                    .flatten()
                {
                    a.push(size);
                    b.push(z);
                    v.push(r);
                }
            }
            draws.extend(spearman(&b, &v).zip(spearman(&a, &v)).map(|(n, s)| n - s));
        }
        draws.sort_by(f64::total_cmp);
        for (row, value) in [
            ("spearman_size", by_size),
            ("spearman_noise_units", by_noise),
        ] {
            let _ = writeln!(s, "{side}\t{row}\t\t\t{}\t{}\t\t", x.len(), num(value));
        }
        let _ = writeln!(
            s,
            "{side}\tnoise_minus_size\t\t\t{}\t{}\t{}\t{}",
            x.len(),
            num(by_noise.zip(by_size).map(|(n, s)| n - s)),
            num(quantile(&draws, 0.025)),
            num(quantile(&draws, 0.975))
        );
    }
    s
}

/// The count of distances within 0.1 points of `centre` and within the 0.4 points beside it on either side.
fn near_and_beside(d: impl Iterator<Item = (f64, f64)>) -> (usize, usize) {
    let (mut near, mut beside) = (0usize, 0usize);
    for (d, c) in d {
        let off = (d - c).abs();
        if off <= 0.1 {
            near += 1;
        } else if off <= 0.5 {
            beside += 1;
        }
    }
    (near, beside)
}

/// c. Bunching of the distance of E at the round percent. Nine tests (five references at 5 and 10, without «1 s before, 5», which the critic had seen), Holm; the placebo centres, the far extreme of the hour and the sides
/// apart are rows. The last rows: the exchange's own limit of each coin from the price 60 s before.
fn bunching(evs: &[Ev], bounds: &BTreeMap<String, f64>) -> String {
    let mut s = String::from("side\treference\tcentre_pct\tat_centre\tbeside\tratio\tp\tp_holm\n");
    for (side, set) in all_and_sides(evs) {
        let mut rows = Vec::new();
        for (k, name) in DIST_NAMES.into_iter().enumerate() {
            for c in [5.0, 10.0, 4.3, 6.3, 7.7] {
                let (near, beside) = near_and_beside(
                    set.iter()
                        .filter_map(|e| e.dist.get(k).copied().flatten())
                        .map(|d| (d, c)),
                );
                let five = (c - 5.0).abs() < 0.01;
                let tested = side == "both"
                    && name != "hour_far"
                    && (five || (c - 10.0).abs() < 0.01)
                    && !(name == "1s" && five);
                rows.push((name.to_string(), c.to_string(), near, beside, tested));
            }
        }
        let (near, beside) = near_and_beside(set.iter().filter_map(|e| {
            let d = e.dist.get(1).copied().flatten()?;
            Some((d, 100.0 * bounds.get(&e.sym)?))
        }));
        rows.push((
            "60s".into(),
            "coin's market limit".into(),
            near,
            beside,
            false,
        ));
        let p: Vec<f64> = rows
            .iter()
            .map(|r| binomial_tail(r.2, r.2 + r.3, 0.2))
            .collect();
        let adj = holm(
            &rows
                .iter()
                .zip(&p)
                .filter(|(r, _)| r.4)
                .map(|(_, &p)| p)
                .collect::<Vec<_>>(),
        );
        let mut adj = adj.into_iter();
        for ((name, c, near, beside, tested), p) in rows.into_iter().zip(p) {
            let ratio = (beside > 0).then(|| 4.0 * f64_from_usize(near) / f64_from_usize(beside));
            let h = if tested { adj.next() } else { None };
            let _ = writeln!(
                s,
                "{side}\t{name}\t{c}\t{near}\t{beside}\t{}\t{p:.5}\t{}",
                num(ratio),
                num(h)
            );
        }
    }
    s
}

/// d. Round prices: E near a price of two significant digits against the moved placebo, and E0 near and far.
fn rounds(evs: &[Ev]) -> String {
    let mut s = String::from("side\trow\tevents\tshare_within_5pct\te0_lots\te0_mean_r\n");
    for (side, set) in sides(evs) {
        let fine: Vec<&&Ev> = set.iter().filter(|e| !e.coarse).collect();
        let share = |f: &dyn Fn(&Ev) -> f64| {
            mean(fine.iter().map(|e| if f(e) <= 0.05 { 1.0 } else { 0.0 }))
        };
        let _ = writeln!(
            s,
            "{side}\tat_e\t{}\t{}\t\t",
            fine.len(),
            num(share(&|e| e.round))
        );
        let _ = writeln!(
            s,
            "{side}\tmoved_0.37\t{}\t{}\t\t",
            fine.len(),
            num(share(&|e| e.moved))
        );
        for (row, near) in [("near", true), ("far", false)] {
            let part: Vec<&&&Ev> = fine.iter().filter(|e| (e.round <= 0.05) == near).collect();
            let _ = writeln!(
                s,
                "{side}\t{row}\t{}\t\t{}\t{}",
                part.len(),
                part.iter().filter(|e| e0_net(e).is_some()).count(),
                num(mean(part.iter().filter_map(|e| e0_net(e))))
            );
        }
        let _ = writeln!(
            s,
            "{side}\tcoarse_step_left_out\t{}\t\t\t",
            set.len() - fine.len()
        );
    }
    s
}

/// e. Liquidations: blows with one of the blow's side inside them by group and size, against ten minutes earlier; E0 by the causal flag and by the inside one.
fn liquidations(evs: &[Ev]) -> String {
    let mut s = String::from(
        "side\tgroup\tsize\tevents_covered\tinside_share\tplacebo_share\tliq1m_share\te0_lots_liq1m_zero\te0_r_liq1m_zero\te0_lots_liq1m_above\te0_r_liq1m_above\te0_lots_no_inside\te0_r_no_inside\te0_lots_inside\te0_r_inside\n",
    );
    for (side, set) in sides(evs) {
        for group in GROUPS {
            for (size, lo, hi) in [
                ("5-6", 0.0, 6.0),
                ("6-7", 6.0, 7.0),
                ("7-10", 7.0, 10.0),
                ("10+", 10.0, f64::MAX),
                ("any", 0.0, f64::MAX),
            ] {
                let part: Vec<&&Ev> = set
                    .iter()
                    .filter(|e| e.liq_cov && e.size >= lo && e.size < hi)
                    .filter(|e| in_group(e, group))
                    .collect();
                if part.is_empty() {
                    continue;
                }
                let share = |f: &dyn Fn(&Ev) -> bool| {
                    num(mean(part.iter().map(|e| if f(e) { 1.0 } else { 0.0 })))
                };
                let e0 = |f: &dyn Fn(&Ev) -> bool| {
                    let v: Vec<f64> = part
                        .iter()
                        .filter(|e| f(e))
                        .filter_map(|e| e0_net(e))
                        .collect();
                    format!("{}\t{}", v.len(), num(mean(v.iter().copied())))
                };
                let _ = writeln!(
                    s,
                    "{side}\t{group}\t{size}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    part.len(),
                    share(&|e| e.liq_in),
                    share(&|e| e.liq_plc),
                    share(&|e| e.liq1m > 0.0),
                    e0(&|e| e.liq1m <= 0.0),
                    e0(&|e| e.liq1m > 0.0),
                    e0(&|e| !e.liq_in),
                    e0(&|e| e.liq_in)
                );
            }
        }
    }
    s
}

/// `{sym: [marketTakeBound, ..]}` of the exchange's settings.
pub(super) fn bounds(path: &std::path::Path) -> Result<BTreeMap<String, f64>> {
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let all: BTreeMap<String, Vec<String>> = serde_json::from_str(&text)?;
    Ok(all
        .into_iter()
        .filter_map(|(sym, v)| Some((sym, v.first()?.parse().ok()?)))
        .collect())
}

pub fn run(a: &TableArgs) -> Result<()> {
    let evs = join(&tsv::read(&a.events)?, &tsv::read(&a.trades)?)?;
    let wide = join(&tsv::read(&a.wide)?, &tsv::read(&a.wide_trades)?)?;
    let bounds = bounds(&a.exinfo)?;
    std::fs::create_dir_all(&a.out)?;
    for (name, text) in [
        ("main", main_table(&evs)),
        ("rows", rows_table(&evs)),
        ("curve", curve(&wide)),
        ("step", step_test(&wide)),
        ("noise", noise(&wide)),
        ("bunching", bunching(&wide, &bounds)),
        ("round", rounds(&evs)),
        ("liq", liquidations(&evs)),
    ] {
        std::fs::write(a.out.join(format!("new-highs-{name}.tsv")), text)?;
    }
    println!(
        "events {} and {} of the list of 2.5 %, tables in {}",
        evs.len(),
        wide.len(),
        a.out.display()
    );
    Ok(())
}
