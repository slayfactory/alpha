//! The rows of the page from the per-send results: money and risk by strata, the control of the mark, the blows that turned and
//! went on, the avalanches. A grid = the sum of four / 4.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickwalk::num::f64_from_usize;
use anyhow::Result;

use super::sim::Res;
use super::{Lot, BORDER};

/// 1 October and 18 December 2026.
const FIRST: i64 = 20_727;
const LAST: i64 = 20_805;
/// The days the mark was found on: 1 Oct, 1 Nov, 1 Dec, 8 Dec, 9 Dec.
const FIVE: [i64; 5] = [20_727, 20_758, 20_788, 20_795, 20_796];
/// 2 - 10 November.
const NOV: std::ops::RangeInclusive<i64> = 20_759..=20_767;
/// The evening of 23 October left out in `deeper-limit.md`, ms.
const EVENING: std::ops::Range<i64> = 1_792_785_300_000..1_792_805_400_000;
const DRAWS: usize = 200;
/// Grids in the sum.
const GRIDS: f64 = 4.0;

/// Which of a send's results a row takes.
#[derive(Clone, Copy, PartialEq)]
pub enum Pick {
    /// one column of `got` at every send
    All(usize),
    /// `got[i]` at low-mark sends, live at the others
    Low(usize),
    /// live at low-mark sends, `got[i]` at the others
    High(usize),
    /// a row of H-589 (`Lot::rows`)
    Wait(usize),
}

impl Pick {
    pub fn of(self, l: &Lot) -> Option<&Res> {
        let i = match self {
            Pick::Wait(i) => return l.rows.get(i).and_then(|g| g.res()),
            Pick::All(i) => i,
            Pick::Low(i) if l.low() => i,
            Pick::High(i) if !l.low() => i,
            _ => 0,
        };
        l.got.get(i).and_then(|g| g.res())
    }
}

/// name, size, pick
const LINES: [(&str, &str, Pick); 17] = [
    ("live", "live", Pick::All(0)),
    ("A3", "5 $", Pick::All(1)),
    ("A3", "total", Pick::All(2)),
    ("A5", "5 $", Pick::All(3)),
    ("A5", "total", Pick::All(4)),
    ("B3", "5 $", Pick::All(5)),
    ("B3", "total", Pick::All(6)),
    ("B5", "5 $", Pick::All(7)),
    ("B5", "total", Pick::All(8)),
    ("C3 (named)", "5 $", Pick::Low(1)),
    ("C3", "total", Pick::Low(2)),
    ("C5", "5 $", Pick::Low(3)),
    ("C5", "total", Pick::Low(4)),
    ("D2 ladder at high, 3", "5 $", Pick::High(1)),
    ("D2 ladder at high, 3", "total", Pick::High(2)),
    ("D2 ladder at high, 5", "5 $", Pick::High(3)),
    ("D2 ladder at high, 5", "total", Pick::High(4)),
];

struct Stratum {
    name: &'static str,
    lot: fn(&Lot) -> bool,
    day: fn(i64) -> bool,
}

pub fn any_day(_: i64) -> bool {
    true
}

const STRATA: [Stratum; 10] = [
    Stratum {
        name: "all",
        lot: |l| l.fine,
        day: any_day,
    },
    Stratum {
        name: "long",
        lot: |l| l.fine && l.sd > 0.0,
        day: any_day,
    },
    Stratum {
        name: "short",
        lot: |l| l.fine && l.sd < 0.0,
        day: any_day,
    },
    Stratum {
        name: "Oct",
        lot: |l| l.fine && l.month == "2026-10",
        day: |d| d < 20_758,
    },
    Stratum {
        name: "Nov",
        lot: |l| l.fine && l.month == "2026-11",
        day: |d| (20_758..20_788).contains(&d),
    },
    Stratum {
        name: "Dec",
        lot: |l| l.fine && l.month == "2026-12",
        day: |d| d >= 20_788,
    },
    Stratum {
        name: "five days of the mark",
        lot: |l| l.fine && FIVE.contains(&l.day()),
        day: |d| FIVE.contains(&d),
    },
    Stratum {
        name: "2-10 Nov",
        lot: |l| l.fine && NOV.contains(&l.day()),
        day: |d| NOV.contains(&d),
    },
    Stratum {
        name: "other days",
        lot: |l| l.fine && !FIVE.contains(&l.day()) && !NOV.contains(&l.day()),
        day: |d| !FIVE.contains(&d) && !NOV.contains(&d),
    },
    Stratum {
        name: "coarse step",
        lot: |l| !l.fine,
        day: any_day,
    },
];

/// Live's lots and $ a grid on the fine step (the gate).
pub fn live(lots: &[Lot]) -> (f64, f64) {
    let got: Vec<&Res> = lots
        .iter()
        .filter(|l| l.fine)
        .filter_map(|l| Pick::All(0).of(l))
        .collect();
    (
        f64_from_usize(got.len()) / GRIDS,
        got.iter().map(|r| r.pnl).sum::<f64>() / GRIDS,
    )
}

/// The paired difference to live by coin-days: the sum and its 95 % band (`deeper-limit.md`).
pub fn band<'a>(lots: impl Iterator<Item = &'a Lot>, pick: Pick) -> (f64, f64, f64) {
    let mut cd: BTreeMap<(&str, i64), f64> = BTreeMap::new();
    for l in lots {
        let diff = pick.of(l).map_or(0.0, |r| r.pnl) - Pick::All(0).of(l).map_or(0.0, |r| r.pnl);
        *cd.entry((l.coin.as_str(), l.day())).or_default() += diff / GRIDS;
    }
    let sum: f64 = cd.values().sum();
    let se = 1.96 * cd.values().map(|x| x * x).sum::<f64>().sqrt();
    (sum, sum - se, sum + se)
}

#[derive(Default)]
pub struct Figures {
    pub sends: f64,
    pub lots: f64,
    by_parts: [f64; 5],
    pub usd: f64,
    minus: f64,
    won: f64,
    plus_minus: f64,
    worst: f64,
    fall: f64,
    sharpe: f64,
    stop100: f64,
    stop1s: f64,
    pub per_risk: f64,
    best3: f64,
    no_evening: f64,
}

pub fn figures(lots: &[&Lot], pick: Pick, day: fn(i64) -> bool) -> Figures {
    let mut f = Figures {
        sends: f64_from_usize(lots.len()) / GRIDS,
        ..Figures::default()
    };
    let (mut wins, mut n_win, mut losses, mut n_loss, mut risk) = (0.0, 0.0, 0.0, 0.0, 0.0);
    let mut coins: BTreeMap<&str, f64> = BTreeMap::new();
    let mut days: BTreeMap<i64, f64> = (FIRST..=LAST)
        .filter(|&d| day(d))
        .map(|d| (d, 0.0))
        .collect();
    let mut equity = [(0.0_f64, 0.0_f64, 0.0_f64); 4];
    for l in lots {
        let Some(r) = pick.of(l) else {
            continue;
        };
        f.lots += 1.0 / GRIDS;
        if let Some(x) = f
            .by_parts
            .get_mut(usize::from(r.parts.saturating_sub(1)).min(4))
        {
            *x += 1.0 / GRIDS;
        }
        f.usd += r.pnl / GRIDS;
        risk += r.risk / GRIDS;
        if r.pnl < 0.0 {
            losses += r.pnl;
            n_loss += 1.0;
        } else {
            wins += r.pnl;
            n_win += 1.0;
        }
        f.worst = f.worst.min(r.pnl);
        if let Some(ms) = r.stop_ms {
            if ms <= 100 {
                f.stop100 += 1.0 / GRIDS;
            }
            if ms <= 1_000 {
                f.stop1s += 1.0 / GRIDS;
            }
        }
        *coins.entry(l.coin.as_str()).or_default() += r.pnl / GRIDS;
        *days.entry(l.day()).or_default() += r.pnl / GRIDS;
        if !EVENING.contains(&l.ts) {
            f.no_evening += r.pnl / GRIDS;
        }
        if let Some((now, peak, down)) = equity.get_mut(usize::from(l.grid)) {
            *now += r.pnl;
            *peak = peak.max(*now);
            *down = down.max(*peak - *now);
        }
    }
    f.minus = losses / GRIDS;
    f.won = 100.0 * n_win / (n_win + n_loss);
    f.plus_minus = (wins / n_win) / (-losses / n_loss);
    f.fall = equity.iter().map(|e| e.2).sum::<f64>() / GRIDS;
    let n = f64_from_usize(days.len());
    let mean = days.values().sum::<f64>() / n;
    let var = days.values().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1.0);
    f.sharpe = mean / var.sqrt() * 365.0_f64.sqrt();
    f.per_risk = f.usd / risk;
    let mut by_coin: Vec<f64> = coins.values().copied().collect();
    by_coin.sort_by(|a, b| b.total_cmp(a));
    f.best3 = f.usd - by_coin.iter().take(3).sum::<f64>();
    f
}

const HEAD: &str = "stratum\trow\tsize\tsends\tlots\tparts1\tparts2\tparts3\tparts4\tparts5\tusd\tpct_deposit\tminuses\twon_pct\tplus_minus\tworst\tfall\tsharpe\tstop_100ms\tstop_1s\tper_risk_usd\twithout_3_coins\twithout_23oct_evening\tdiff_to_live\tlo\thi\n";

pub fn rows(lots: &[Lot], lines: &[(&str, &str, Pick)]) -> Result<String> {
    let mut t = HEAD.to_string();
    for s in &STRATA {
        let chosen: Vec<&Lot> = lots.iter().filter(|l| (s.lot)(l)).collect();
        for &(name, size, pick) in lines {
            let f = figures(&chosen, pick, s.day);
            let (diff, lo, hi) = band(chosen.iter().copied(), pick);
            write!(
                t,
                "{}\t{name}\t{size}\t{:.1}\t{:.1}",
                s.name, f.sends, f.lots
            )?;
            for p in f.by_parts {
                write!(t, "\t{p:.1}")?;
            }
            writeln!(
                t,
                "\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{:.1}\t{:.1}\t{:.2}\t{:.1}\t{:.1}\t{:.3}\t{:.1}\t{:.1}\t{diff:.1}\t{lo:.1}\t{hi:.1}",
                f.usd,
                f.usd / 5.0,
                f.minus,
                f.won,
                f.plus_minus,
                f.worst,
                f.fall,
                f.sharpe,
                f.stop100,
                f.stop1s,
                f.per_risk,
                f.best3,
                f.no_evening,
            )?;
        }
    }
    Ok(t)
}

/// A small generator for the draws of the control (xorshift64), fixed seed.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0)
    }
}

/// D1: as C, but the same number of sends of each coin-day (per grid) picked at random.
fn draws(lots: &[Lot]) -> Result<String> {
    let mut groups: BTreeMap<(u8, &str, i64), Vec<&Lot>> = BTreeMap::new();
    for l in lots.iter().filter(|l| l.fine) {
        groups
            .entry((l.grid, l.coin.as_str(), l.day()))
            .or_default()
            .push(l);
    }
    let mixed = groups
        .values()
        .filter(|g| g.iter().any(|l| l.low()) && g.iter().any(|l| !l.low()))
        .count();
    let mut t = format!(
        "# D1: the ladder at random sends of the coin-day, as many as the mark picks ({DRAWS} draws)\n\nCoin-days (per grid) with sends on both sides: {mixed} of {}.\n\n| row | size | C by the mark, $ | draws: mean | 2.5 % | 97.5 % | draws at or above C |\n|---|---|---|---|---|---|---|\n",
        groups.len()
    );
    for (name, size, i) in [
        ("C3", "5 $", 1),
        ("C3", "total", 2),
        ("C5", "5 $", 3),
        ("C5", "total", 4),
    ] {
        let by_mark: f64 = lots
            .iter()
            .filter(|l| l.fine)
            .filter_map(|l| Pick::Low(i).of(l))
            .map(|r| r.pnl)
            .sum::<f64>()
            / GRIDS;
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        let mut got: Vec<f64> = (0..DRAWS)
            .map(|_| {
                let mut usd = 0.0;
                for g in groups.values() {
                    let mut left = g.iter().filter(|l| l.low()).count();
                    for (k, l) in g.iter().enumerate() {
                        let take = rng.below(g.len() - k) < left;
                        left -= usize::from(take);
                        let pick = Pick::All(if take { i } else { 0 });
                        usd += pick.of(l).map_or(0.0, |r| r.pnl);
                    }
                }
                usd / GRIDS
            })
            .collect();
        got.sort_by(f64::total_cmp);
        let at = |k: usize| got.get(k).copied().unwrap_or(f64::NAN);
        writeln!(
            t,
            "| {name} | {size} | {by_mark:.0} | {:.0} | {:.0} | {:.0} | {} |",
            got.iter().sum::<f64>() / f64_from_usize(DRAWS),
            at(DRAWS / 40),
            at(DRAWS - DRAWS / 40 - 1),
            got.iter().filter(|&&x| x >= by_mark).count()
        )?;
    }
    Ok(t)
}

/// Item 4 and the thesis: the difference to live by what the blow did and by the mark's side.
fn split(lots: &[Lot]) -> Result<String> {
    let turned = |l: &Lot| match (Pick::All(0).of(l), l.went_on) {
        (None, _) => "no tip",
        (Some(_), true) => "went on",
        (Some(_), false) => "turned",
    };
    let side = |l: &Lot| match l.mark {
        Some(m) if m < BORDER => "low",
        Some(_) => "high",
        None => "no mark",
    };
    let mut t = "# Where the difference to live comes from (fine step, a grid)\n\n".to_string();
    for (title, key) in [
        ("blow", &turned as &dyn Fn(&Lot) -> &'static str),
        ("mark", &side),
        ("mark and blow", &|l: &Lot| match (side(l), turned(l)) {
            ("low", "turned") => "low, turned",
            ("low", "went on") => "low, went on",
            ("low", _) => "low, no tip",
            (_, "turned") => "not low, turned",
            (_, "went on") => "not low, went on",
            _ => "not low, no tip",
        }),
    ] {
        writeln!(t, "## By {title}\n\n| part | row | size | sends | live lots | live $ | row lots | row $ | row less live, $ [95 % by coin-days] | live stopped <= 1 s |\n|---|---|---|---|---|---|---|---|---|---|")?;
        let mut parts: BTreeMap<&str, Vec<&Lot>> = BTreeMap::new();
        for l in lots.iter().filter(|l| l.fine) {
            parts.entry(key(l)).or_default().push(l);
        }
        for (part, set) in &parts {
            let base = figures(set, Pick::All(0), any_day);
            for (name, size, pick) in [
                ("A3", "5 $", Pick::All(1)),
                ("A3", "total", Pick::All(2)),
                ("A5", "5 $", Pick::All(3)),
                ("A5", "total", Pick::All(4)),
                ("C3", "5 $", Pick::Low(1)),
                ("C3", "total", Pick::Low(2)),
                ("C5", "5 $", Pick::Low(3)),
                ("C5", "total", Pick::Low(4)),
            ] {
                let f = figures(set, pick, any_day);
                let (diff, lo, hi) = band(set.iter().copied(), pick);
                writeln!(t, "| {part} | {name} | {size} | {:.1} | {:.1} | {:.0} | {:.1} | {:.0} | {diff:+.0} [{lo:.0} .. {hi:.0}] | {:.1} |", base.sends, base.lots, base.usd, f.lots, f.usd, base.stop1s)?;
            }
        }
        t.push('\n');
    }
    Ok(t)
}

/// All parts filled and stopped within 0.1 s; one coin, one evening; the merged places.
fn attack(lots: &[Lot]) -> Result<String> {
    let fine: Vec<&Lot> = lots.iter().filter(|l| l.fine).collect();
    let mut t = "# Avalanches: all parts filled and stopped within 0.1 s of the first fill (fine step, a grid)\n\n| row | size | positions | $ | live's $ on the same sends | live stopped <= 0.1 s on them |\n|---|---|---|---|---|---|\n".to_string();
    for (name, size, pick) in LINES {
        let hit: Vec<&Lot> = fine
            .iter()
            .copied()
            .filter(|l| {
                pick.of(l)
                    .is_some_and(|r| r.all && r.stop_ms.is_some_and(|ms| ms <= 100))
            })
            .collect();
        let f = figures(&hit, pick, any_day);
        let base = figures(&hit, Pick::All(0), any_day);
        writeln!(
            t,
            "| {name} | {size} | {:.1} | {:.0} | {:.0} | {:.1} |",
            f.lots, f.usd, base.usd, base.stop100
        )?;
    }
    for (name, pick) in [("C3", Pick::Low(1)), ("A3", Pick::All(1))] {
        let mut cd: BTreeMap<(&str, i64), f64> = BTreeMap::new();
        let mut coin: BTreeMap<&str, f64> = BTreeMap::new();
        for l in &fine {
            let diff =
                pick.of(l).map_or(0.0, |r| r.pnl) - Pick::All(0).of(l).map_or(0.0, |r| r.pnl);
            *cd.entry((l.coin.as_str(), l.day())).or_default() += diff / GRIDS;
            *coin.entry(l.coin.as_str()).or_default() += diff / GRIDS;
        }
        let total: f64 = cd.values().sum();
        let mut days: Vec<((&str, i64), f64)> = cd.into_iter().collect();
        days.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        let mut coins: Vec<(&str, f64)> = coin.into_iter().collect();
        coins.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        writeln!(
            t,
            "\n## {name} (5 $) less live: {total:+.0} $; its largest coin-days and coins\n"
        )?;
        for ((c, d), v) in days.iter().take(5) {
            writeln!(t, "- coin-day {c} {d}: {v:+.0} $")?;
        }
        for (c, v) in coins.iter().take(3) {
            writeln!(t, "- coin {c}: {v:+.0} $")?;
        }
    }
    let count = |f: &dyn Fn(&Lot) -> bool, fine: bool| {
        f64_from_usize(lots.iter().filter(|l| l.fine == fine && f(l)).count()) / GRIDS
    };
    writeln!(t, "\n# Places on the price step (a grid)\n\n| step | sends | two parts on one place, N = 3 | N = 5 | sends with a place at or beyond the stop | smallest order of a ladder, $ | sends with an order under 5 $ |\n|---|---|---|---|---|---|---|")?;
    for (name, f) in [("fine", true), ("coarse", false)] {
        let least = lots
            .iter()
            .filter(|l| l.fine == f)
            .map(|l| l.least_usd)
            .fold(f64::MAX, f64::min);
        writeln!(
            t,
            "| {name} | {:.1} | {:.1} | {:.1} | {:.1} | {least:.1} | {:.1} |",
            count(&|_| true, f),
            count(&|l| l.merged[0], f),
            count(&|l| l.merged[1], f),
            count(&|l| l.beyond > 0, f),
            count(&|l| l.least_usd < 5.0, f),
        )?;
    }
    let no_exit = lots
        .iter()
        .flat_map(|l| l.got.iter())
        .filter(|g| matches!(g, super::sim::Got::NoExit))
        .count();
    let marked: BTreeSet<(&str, i64)> = fine
        .iter()
        .filter(|l| l.low())
        .map(|l| (l.coin.as_str(), l.ts / 10_000))
        .collect();
    writeln!(t, "\nMark (fine step, a grid): low {:.1}, not low {:.1}, none {:.1}; low-mark sends come from {} coin-moments 10 s apart. Positions left out for no print to close on (all rows, four grids): {no_exit}.", count(&|l| l.low(), true), count(&|l| l.mark.is_some_and(|m| m >= BORDER), true), count(&|l| l.mark.is_none(), true), marked.len())?;
    writeln!(t, "\nThe same without the five days the mark was found on (H-587's days; its fine step: sends low 406.0, not low 388.2, none 26.0; lots 226.2 / 145.8 / 4.0):\n\n| side | sends | live lots | live stopped <= 1 s |\n|---|---|---|---|")?;
    for (side, keep) in [
        ("low", (|l: &Lot| l.low()) as fn(&Lot) -> bool),
        ("not low", |l| l.mark.is_some_and(|m| m >= BORDER)),
        ("no mark", |l| l.mark.is_none()),
    ] {
        let set: Vec<&Lot> = fine
            .iter()
            .copied()
            .filter(|l| !FIVE.contains(&l.day()) && keep(l))
            .collect();
        let f = figures(&set, Pick::All(0), any_day);
        writeln!(
            t,
            "| {side} | {:.1} | {:.1} | {:.1} |",
            f.sends, f.lots, f.stop1s
        )?;
    }
    Ok(t)
}

pub fn write(lots: &[Lot], out: &Path) -> Result<()> {
    std::fs::write(out.join("rows.tsv"), rows(lots, &LINES)?)?;
    std::fs::write(out.join("draws.md"), draws(lots)?)?;
    std::fs::write(out.join("split.md"), split(lots)?)?;
    std::fs::write(out.join("attack.md"), attack(lots)?)?;
    Ok(())
}
