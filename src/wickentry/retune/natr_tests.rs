//! Tests of the NATR cut-off reducer (`natr.rs`): the ladder, the forms, the bins, the guard's date arithmetic, a planted effect that must be labelled and shuffled NATR that must not.

use super::natr::{
    bin_of, days_from_civil, forms, labels, lomo, neighbours, scan, CentreRes, Kind, PhaseIn, Pos,
    EDGES,
};

const ALL: [bool; 8] = [true; 8];

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(self.0 >> 40).unwrap_or(0)) / 16_777_216.0
    }
}

/// 3 months x 4 phases x 240 positions on 12 coins and 20 days; `nat_of(rng)` and `usd_of(nat, rng)` make the data.
fn data(
    seed: u64,
    nat_of: &dyn Fn(&mut Lcg) -> f64,
    usd_of: &dyn Fn(f64, &mut Lcg) -> f64,
) -> Vec<PhaseIn> {
    let mut rng = Lcg(seed);
    (0..4u32)
        .map(|phase| {
            let months = (0..3i64)
                .map(|m| {
                    (0..240i64)
                        .map(|i| {
                            let nat = nat_of(&mut rng);
                            Pos {
                                coin: usize::try_from(i % 12).unwrap_or(0),
                                day: m * 40 + i / 12,
                                t: (m * 40 + i / 12) * 86_400_000 + (i % 12) * 3_600_000 + i * 1000,
                                usd: usd_of(nat, &mut rng),
                                nat,
                                nat24: nat,
                            }
                        })
                        .collect()
                })
                .collect();
            PhaseIn { phase, months }
        })
        .collect()
}

#[test]
fn the_ladder_has_44_forms_and_20_without_the_three_half_steps() {
    let f = forms(&ALL);
    assert_eq!(f.len(), 44);
    let ids: std::collections::BTreeSet<u32> = f.iter().map(|x| x.id).collect();
    assert_eq!(ids.len(), 44);
    assert_eq!(f.iter().filter(|x| x.kind == Kind::Gt).count(), 8);
    assert_eq!(f.iter().filter(|x| x.kind == Kind::Band).count(), 28);
    let mut a = ALL;
    for i in [0usize, 2, 4] {
        a[i] = false; // 0.18, 0.35, 0.71
    }
    assert_eq!(forms(&a).len(), 20);
    // his four numbers are edges verbatim
    for v in [0.5, 1.0, 1.5, 2.0] {
        assert!(EDGES.iter().any(|&e| (e - v).abs() < 1e-12));
    }
}

#[test]
fn a_value_on_an_edge_is_in_the_lower_bin_and_in_neither_strict_form() {
    assert_eq!(bin_of(0.18, &ALL), 0);
    assert_eq!(bin_of(0.1, &ALL), 0);
    assert_eq!(bin_of(0.19, &ALL), 1);
    assert_eq!(bin_of(2.0, &ALL), 7);
    assert_eq!(bin_of(2.01, &ALL), 8);
    assert_eq!(bin_of(f64::NAN, &ALL), usize::MAX);
    let f = forms(&ALL);
    let gt = f
        .iter()
        .find(|x| x.kind == Kind::Gt && x.lo == Some(3))
        .map(|x| x.keeps(0.5));
    let lt = f
        .iter()
        .find(|x| x.kind == Kind::Lt && x.hi == Some(3))
        .map(|x| x.keeps(0.5));
    assert_eq!((gt, lt), (Some(false), Some(false)));
}

#[test]
fn neighbours_move_one_edge_one_step_on_the_active_ladder() {
    let f = forms(&ALL);
    let band = f
        .iter()
        .find(|x| x.kind == Kind::Band && x.lo == Some(3) && x.hi == Some(5))
        .copied()
        .unwrap_or(f[0]);
    // (0.5, 1.0): lo -> 0.35 / 0.71, hi -> 0.71 / 1.5
    assert_eq!(neighbours(&band, &f, &ALL).len(), 4);
    let gt = f
        .iter()
        .find(|x| x.kind == Kind::Gt && x.lo == Some(0))
        .copied()
        .unwrap_or(f[0]);
    assert_eq!(neighbours(&gt, &f, &ALL).len(), 1);
}

#[test]
fn the_guard_date_arithmetic_matches_the_epoch_days() {
    assert_eq!(days_from_civil("1970-01-01").unwrap_or(-1), 0);
    assert_eq!(days_from_civil("2025-12-12").unwrap_or(-1), 20_434);
    assert_eq!(days_from_civil("2026-12-18").unwrap_or(-1), 20_805);
}

fn three_centres(
    seed: u64,
    nat_of: &dyn Fn(&mut Lcg) -> f64,
    usd_of: &dyn Fn(f64, &mut Lcg) -> f64,
    redeals: usize,
) -> Vec<CentreRes> {
    let fs = forms(&ALL);
    (0..3u64)
        .map(|c| scan(&data(seed + 17 * c, nat_of, usd_of), &fs, redeals, 1125 + c))
        .collect()
}

fn n_labelled(res: &[CentreRes], eng: bool) -> usize {
    let refs: Vec<&CentreRes> = res.iter().collect();
    let ok: Vec<Option<bool>> = vec![Some(eng); res.first().map_or(0, |r| r.forms.len())];
    (0..3)
        .map(|ci| {
            labels(&refs, ci, &ALL, false, &ok, 950)
                .iter()
                .filter(|l| l.word == "cuts a loss")
                .count()
        })
        .sum()
}

#[test]
fn a_planted_loss_in_the_quiet_bins_is_labelled_and_is_slot_driven_when_the_engine_disagrees() {
    // NATR spread over 0.1 ... 2.5; positions under 0.25 lose 6 $, the rest earn 1 $ (+ noise)
    let nat_of = |r: &mut Lcg| 0.1 + 2.4 * r.next();
    let usd_of = |nat: f64, r: &mut Lcg| {
        if nat < 0.25 {
            -6.0 + r.next()
        } else {
            1.0 + r.next()
        }
    };
    let res = three_centres(7, &nat_of, &usd_of, 200);
    let f = forms(&ALL);
    let k = f
        .iter()
        .position(|x| x.kind == Kind::Gt && x.lo == Some(1))
        .unwrap_or(0); // > 0.25
    let r0 = &res[0];
    assert!(
        r0.z[k].iter().all(|&z| z > 0.0),
        "Z of >0.25 must be positive in every phase: {:?}",
        r0.z[k]
    );
    assert!(
        r0.beat_z[k] * 1000 >= 950 * r0.redeals,
        "the form must beat the re-deal maximum: {} of {}",
        r0.beat_z[k],
        r0.redeals
    );
    let refs: Vec<&CentreRes> = res.iter().collect();
    let ok = vec![Some(true); f.len()];
    assert_eq!(
        labels(&refs, 0, &ALL, false, &ok, 950)[k].word,
        "cuts a loss"
    );
    let no = vec![Some(false); f.len()];
    assert_eq!(
        labels(&refs, 0, &ALL, false, &no, 950)[k].word,
        "slot-driven"
    );
    let (pick, s_out) = lomo(&r0.s, f.len())[0];
    assert!(
        s_out > 0.0,
        "leave-one-month-out pick {} has S {s_out} in the held-out month",
        f[pick].name()
    );
}

#[test]
fn shuffled_nat_is_not_labelled() {
    // the money does not depend on NATR: no form may be labelled in more than 3 of 24 datasets
    let nat_of = |r: &mut Lcg| 0.1 + 2.4 * r.next();
    let usd_of = |_: f64, r: &mut Lcg| 4.0 * r.next() - 2.1;
    let hits = (0..24u64)
        .filter(|&s| n_labelled(&three_centres(1000 + s, &nat_of, &usd_of, 100), true) > 0)
        .count();
    assert!(hits <= 3, "{hits} of 24 null datasets were labelled");
}
