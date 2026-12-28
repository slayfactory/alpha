//! Each sign beside the price: how well it tells the flying lot among open lots, plain and among lots at the same distance beyond.

use std::collections::HashSet;
use std::fmt::Write as _;

use super::super::Prep;
use super::measure::{Measure, DISTANCE, SIGNS};
use super::MARKS;
use crate::riskset::money::Trade;

/// The upper ends of the distance bins, shares of the stick; the first bin is no distance at all.
const BINS: [f64; 6] = [0.0, 0.02, 0.05, 0.10, 0.15, 0.25];

struct Lot {
    flying: bool,
    signs: [f64; SIGNS.len()],
}

struct Set {
    range: String,
    flight: i64,
    w: usize,
    lots: Vec<Lot>,
}

#[derive(Default)]
pub(super) struct Table {
    sets: Vec<Set>,
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// The share of the pairs (flying, not) where the flying lot's value is the larger, a tie for half, and the pairs.
fn auc(lots: &[&Lot], sign: usize) -> (f64, f64) {
    let of = |want: bool| -> Vec<f64> {
        lots.iter()
            .filter(|l| l.flying == want)
            .filter_map(|l| l.signs.get(sign).copied())
            .collect()
    };
    let (a, mut b) = (of(true), of(false));
    b.sort_by(f64::total_cmp);
    let below: f64 = a
        .iter()
        .map(|&x| {
            0.5 * (count(b.partition_point(|&y| y < x)) + count(b.partition_point(|&y| y <= x)))
        })
        .sum();
    let pairs = count(a.len()) * count(b.len());
    (below / pairs.max(1.0), pairs)
}

fn bin(d: f64) -> usize {
    BINS.iter().position(|&end| d <= end).unwrap_or(BINS.len())
}

/// [`auc`] inside bins of the same distance beyond, pooled by their pairs.
fn within(lots: &[&Lot], sign: usize) -> f64 {
    let (mut sum, mut weight) = (0.0, 0.0);
    for b in 0..=BINS.len() {
        let part: Vec<&Lot> = lots
            .iter()
            .copied()
            .filter(|l| l.signs.get(DISTANCE).is_some_and(|&d| bin(d) == b))
            .collect();
        let (v, pairs) = auc(&part, sign);
        sum += v * pairs;
        weight += pairs;
    }
    if weight > 0.0 {
        sum / weight
    } else {
        0.5
    }
}

/// The share of flying lots, %, in the fifth with the largest (`way` 1) or smallest (-1) values; a tie at the border counts by part.
fn fifth(lots: &[&Lot], sign: usize, way: f64) -> f64 {
    let mut v: Vec<(f64, bool)> = lots
        .iter()
        .filter_map(|l| l.signs.get(sign).map(|&x| (way * x, l.flying)))
        .collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    let take = v.len() / 5;
    let Some(&(edge, _)) = v.get(take.saturating_sub(1)) else {
        return f64::NAN;
    };
    let above = v.partition_point(|x| x.0 > edge);
    let upto = v.partition_point(|x| x.0 >= edge);
    let flying =
        |a: usize, b: usize| count(v.get(a..b).map_or(0, |s| s.iter().filter(|x| x.1).count()));
    let part = count(take.saturating_sub(above)) / count((upto - above).max(1));
    100.0 * (flying(0, above) + part * flying(above, upto)) / count(take.max(1))
}

impl Table {
    /// The range's open dealt lots at each mark.
    pub(super) fn add(
        &mut self,
        range: &str,
        flight: i64,
        preps: &[Prep],
        ms: &[Measure],
        dealt: &[Trade<'_>],
    ) {
        let held: HashSet<usize> = dealt
            .iter()
            .map(|t| std::ptr::from_ref(t.l).addr())
            .collect();
        for (w, &mark) in MARKS.iter().enumerate() {
            let lots = preps
                .iter()
                .zip(ms)
                .filter(|(p, _)| held.contains(&std::ptr::from_ref(&p.lot).addr()))
                .filter(|(p, _)| p.lot.t_out > p.lot.t_in + mark + 2 * p.lot.flight)
                .filter_map(|(_, m)| {
                    Some(Lot {
                        flying: m.flying,
                        signs: *m.signs.get(w)?,
                    })
                })
                .collect();
            self.sets.push(Set {
                range: range.to_owned(),
                flight,
                w,
                lots,
            });
        }
    }

    /// `signs.tsv`: every sign at every mark of every range. `picks.tsv`: per range and way, the sign and mark whose
    /// within-distance AUC stands furthest from 0.5 there, read on the other range.
    pub(super) fn tables(&self) -> (String, String) {
        let mut signs = String::from(
            "range\tflight\tw_ms\tsign\topen_lots\tflying_pct\tauc\tauc_within_distance\tflying_pct_top_fifth\tflying_pct_bottom_fifth\n",
        );
        let mut picks = String::from(
            "chosen_on\tread_on\tflight\tw_ms\tsign\tway\twithin_chosen\twithin_read\tauc_read\tfifth_read_pct\tdistance_auc_read\tdistance_fifth_read_pct\tflying_read_pct\n",
        );
        for s in &self.sets {
            let lots: Vec<&Lot> = s.lots.iter().collect();
            let share =
                100.0 * count(lots.iter().filter(|l| l.flying).count()) / count(lots.len().max(1));
            for (k, name) in SIGNS.iter().enumerate() {
                let _ = writeln!(
                    signs,
                    "{}\t{}\t{}\t{name}\t{:.2}\t{share:.1}\t{:.3}\t{:.3}\t{:.1}\t{:.1}",
                    s.range,
                    s.flight,
                    MARKS.get(s.w).copied().unwrap_or(0),
                    count(lots.len()) / 4.0,
                    auc(&lots, k).0,
                    within(&lots, k),
                    fifth(&lots, k, 1.0),
                    fifth(&lots, k, -1.0),
                );
            }
        }
        for train in &self.sets {
            if train.w != 0 {
                continue;
            }
            let (range, flight) = (train.range.as_str(), train.flight);
            let own = self
                .sets
                .iter()
                .filter(|s| s.range == range && s.flight == flight);
            // the three best (sign, mark) of the chosen range
            let mut ranked: Vec<(f64, f64, usize, usize)> = own
                .flat_map(|s| {
                    let lots: Vec<&Lot> = s.lots.iter().collect();
                    (0..SIGNS.len())
                        .filter(|&k| k != DISTANCE)
                        .map(move |k| {
                            let v = within(&lots, k);
                            ((v - 0.5).abs(), v, s.w, k)
                        })
                        .collect::<Vec<_>>()
                })
                .collect();
            ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
            for &(_, chosen, w, k) in ranked.iter().take(3) {
                for test in self
                    .sets
                    .iter()
                    .filter(|s| s.range != range && s.flight == flight && s.w == w)
                {
                    let lots: Vec<&Lot> = test.lots.iter().collect();
                    let way = if chosen >= 0.5 { 1.0 } else { -1.0 };
                    let turned = |v: f64| if way > 0.0 { v } else { 1.0 - v };
                    let share = 100.0 * count(lots.iter().filter(|l| l.flying).count())
                        / count(lots.len().max(1));
                    let _ = writeln!(
                        picks,
                        "{range}\t{}\t{flight}\t{}\t{}\t{way}\t{:.3}\t{:.3}\t{:.3}\t{:.1}\t{:.3}\t{:.1}\t{share:.1}",
                        test.range,
                        MARKS.get(w).copied().unwrap_or(0),
                        SIGNS.get(k).copied().unwrap_or(""),
                        turned(chosen),
                        turned(within(&lots, k)),
                        turned(auc(&lots, k).0),
                        fifth(&lots, k, way),
                        auc(&lots, DISTANCE).0,
                        fifth(&lots, DISTANCE, 1.0),
                    );
                }
            }
        }
        (signs, picks)
    }
}
