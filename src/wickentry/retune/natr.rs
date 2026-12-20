//! TK-1125 NATR cut-off study: the fixed ruler, the bins, the 44 forms, the saving Z, the seeded re-deal null and the read rule (a) - (f)
//! (`docs/research/reviews/tk1125-turbo-critic-2026-12-20-natr-grid.md` § 2 and § 4, registered as an amendment to PS-1432 before any money is read).
//!
//! * [`cmd_cells`]: the engine cells of the forms (`nlo` / `nhi`, `nsrc=3`) from the three no-cut centres' rows;
//! * [`cmd_guard`]: the ruler guard (step 0 iii): the odd against the even minutes of the same 180 candles at every position's decision minute, counts only;
//! * [`cmd_scan`]: bins, forms, Z / Z', the re-deal, leave one month out, the labels, from the `positions.tsv` of the no-cut cells (`retune run --dump-pos`) and the books of the form cells.
//!
//! Choices the spec leaves open (stated in the README): ties on an edge are in neither «>» nor «<» (the engine's strict bounds) and in the lower bin; month drawdown = the realised drawdown of the
//! month's positions in exit order, exits of one second together, the month's start = 0 (the book's rule); the ratio net / drawdown floors the drawdown at 1 $ (0.01 % of D0); the re-deal null of a
//! draw is the largest, over the forms, of the median over the 4 phases of Z, each phase dealt with its own stream.

use crate::wickfit::bars::{read_minutes_into_span, true_range, Minutes};
use crate::wickfit::{DAY0, DM};
use crate::wickwalk::num::f64_from_usize;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

/// The eight fixed edges, % of the price (his four numbers 0.5 / 1 / 1.5 / 2 verbatim, the geometric middle 0.71, ÷ √2 below: 0.35, 0.25, 0.18).
pub const EDGES: [f64; 8] = [0.18, 0.25, 0.35, 0.5, 0.71, 1.0, 1.5, 2.0];
/// The three tune blocks and their calendar days (Dec 1 - 18).
pub const MONTHS: [&str; 3] = ["2026-10", "2026-11", "2026-12"];
pub const MDAYS: [f64; 3] = [31.0, 30.0, 18.0];
/// The floor of the month drawdown in the ratio net / drawdown, $.
/// Never below 1 $ (0.01 % of D0 = 10 000 $); the month drawdown floor of Z' is the worst single position of the whole book of the centre, phase and month, at least this (PS-1434 iii').
pub const DD_FLOOR: f64 = 1.0;
const MS_DAY: i64 = 86_400_000;

fn at<T: Copy>(v: &[T], i: usize, d: T) -> T {
    v.get(i).copied().unwrap_or(d)
}

/// The kind of a form: NATR above an edge, below an edge, or between two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Gt,
    Lt,
    Band,
}

/// One form of the cut: a sum of adjacent bins. `id` is stable on the full eight-edge ladder (Gt 1 - 8, Lt 9 - 16, Band 17 - 44).
#[derive(Clone, Copy, Debug)]
pub struct Form {
    pub id: u32,
    pub kind: Kind,
    /// edge indices into [`EDGES`] (None = open side)
    pub lo: Option<usize>,
    pub hi: Option<usize>,
}

impl Form {
    pub fn lo_val(&self) -> f64 {
        self.lo
            .map_or(f64::NEG_INFINITY, |i| at(&EDGES, i, f64::NAN))
    }
    pub fn hi_val(&self) -> f64 {
        self.hi.map_or(f64::INFINITY, |i| at(&EDGES, i, f64::NAN))
    }
    pub fn keeps(&self, x: f64) -> bool {
        x > self.lo_val() && x < self.hi_val()
    }
    pub fn name(&self) -> String {
        match (self.lo, self.hi) {
            (Some(l), None) => format!(">{}", at(&EDGES, l, f64::NAN)),
            (None, Some(h)) => format!("<{}", at(&EDGES, h, f64::NAN)),
            (Some(l), Some(h)) => {
                format!("{}-{}", at(&EDGES, l, f64::NAN), at(&EDGES, h, f64::NAN))
            }
            (None, None) => "all".to_string(),
        }
    }
    /// the engine cell id of the form on a centre whose no-cut cell is `centre_cell`
    pub fn cell(&self, centre_cell: u32) -> u32 {
        centre_cell + 100 + self.id
    }
    fn none() -> Form {
        Form {
            id: 0,
            kind: Kind::Gt,
            lo: None,
            hi: None,
        }
    }
}

/// The 44 forms of the full ladder (or fewer when the guard dropped edges: `active[i] = false`), in id order.
pub fn forms(active: &[bool; 8]) -> Vec<Form> {
    let on = |i: usize| active.get(i).copied().unwrap_or(false);
    let mut out = Vec::new();
    for i in (0..8).filter(|&i| on(i)) {
        out.push(Form {
            id: u32::try_from(i).unwrap_or(0) + 1,
            kind: Kind::Gt,
            lo: Some(i),
            hi: None,
        });
    }
    for i in (0..8).filter(|&i| on(i)) {
        out.push(Form {
            id: u32::try_from(i).unwrap_or(0) + 9,
            kind: Kind::Lt,
            lo: None,
            hi: Some(i),
        });
    }
    let mut id = 17;
    for i in 0..8 {
        for j in (i + 1)..8 {
            if on(i) && on(j) {
                out.push(Form {
                    id,
                    kind: Kind::Band,
                    lo: Some(i),
                    hi: Some(j),
                });
            }
            id += 1;
        }
    }
    out
}

/// The rank of an edge among the active edges (the ladder step is counted on the active ladder).
fn rank_of(active: &[bool; 8], i: usize) -> usize {
    active.iter().take(i).filter(|&&a| a).count()
}

/// The forms one ladder step away: the same kind, one edge moved to the next active edge.
pub fn neighbours(f: &Form, all: &[Form], active: &[bool; 8]) -> Vec<usize> {
    let rk = |o: Option<usize>| o.map(|i| rank_of(active, i));
    let (fl, fh) = (rk(f.lo), rk(f.hi));
    let near = |a: Option<usize>, b: Option<usize>| match (a, b) {
        (Some(x), Some(y)) => x.abs_diff(y) == 1,
        _ => false,
    };
    all.iter()
        .enumerate()
        .filter(|(_, g)| {
            if g.kind != f.kind || g.id == f.id {
                return false;
            }
            let (gl, gh) = (rk(g.lo), rk(g.hi));
            (near(fl, gl) && fh == gh) || (fl == gl && near(fh, gh))
        })
        .map(|(k, _)| k)
        .collect()
}

/// A position of a (cell, phase): its calendar month (of the exit), coin, UTC day of the exit, exit time ms, net $, NATR 3 h and 24 h at the first fill (% of the price).
#[derive(Clone, Copy, Debug)]
pub struct Pos {
    pub coin: usize,
    pub day: i64,
    pub t: i64,
    pub usd: f64,
    pub nat: f64,
    pub nat24: f64,
}

/// The positions of one phase by month (exit order inside a month).
#[derive(Clone, Debug, Default)]
pub struct PhaseIn {
    pub phase: u32,
    pub months: Vec<Vec<Pos>>,
}

fn col(head: &[&str], name: &str) -> Result<usize> {
    head.iter()
        .position(|h| *h == name)
        .ok_or_else(|| anyhow!("no column {name}"))
}

/// Read the positions of one cell from `positions.tsv` (columns `cell phase block coin t_in t_close usd natr3_pct natr24_pct rank`); `coins` interns the symbols.
pub fn read_positions(
    path: &Path,
    cell: u32,
    coins: &mut HashMap<String, usize>,
) -> Result<Vec<PhaseIn>> {
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty());
    let head: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("{}: empty", path.display()))?
        .split('\t')
        .collect();
    let (ic, ip, ib, iy, it, iu, i3, i24) = (
        col(&head, "cell")?,
        col(&head, "phase")?,
        col(&head, "block")?,
        col(&head, "coin")?,
        col(&head, "t_close")?,
        col(&head, "usd")?,
        col(&head, "natr3_pct")?,
        col(&head, "natr24_pct")?,
    );
    let mut by: BTreeMap<u32, Vec<Vec<Pos>>> = BTreeMap::new();
    for l in lines {
        let f: Vec<&str> = l.split('\t').collect();
        if f.get(ic).and_then(|x| x.parse::<u32>().ok()) != Some(cell) {
            continue;
        }
        let Some(m) = f.get(ib).and_then(|b| MONTHS.iter().position(|k| k == b)) else {
            continue;
        };
        let phase: u32 = f
            .get(ip)
            .and_then(|x| x.parse().ok())
            .ok_or_else(|| anyhow!("bad phase"))?;
        let sym = f.get(iy).copied().unwrap_or("?").to_string();
        let n = coins.len();
        let coin = *coins.entry(sym).or_insert(n);
        let t: i64 = f
            .get(it)
            .and_then(|x| x.parse().ok())
            .ok_or_else(|| anyhow!("bad t_close"))?;
        let num = |i: usize| {
            f.get(i)
                .and_then(|x| x.parse::<f64>().ok())
                .unwrap_or(f64::NAN)
        };
        let ms = by.entry(phase).or_insert_with(|| vec![Vec::new(); 3]);
        if let Some(v) = ms.get_mut(m) {
            v.push(Pos {
                coin,
                day: t.div_euclid(MS_DAY),
                t,
                usd: num(iu),
                nat: num(i3),
                nat24: num(i24),
            });
        }
    }
    Ok(by
        .into_iter()
        .map(|(phase, mut months)| {
            for v in &mut months {
                v.sort_by_key(|p| (p.t, p.coin));
            }
            PhaseIn { phase, months }
        })
        .collect())
}

/// splitmix64
pub struct Rng(pub u64);

impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: usize) -> usize {
        let n64 = u64::try_from(n).unwrap_or(1).max(1);
        usize::try_from(self.next_u64() % n64).unwrap_or(0)
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

/// The blocks (coin x UTC day) of one phase and month: positions in key order, the value runs of each block, and the NATR values. PS-1434 (iv'): the re-deal of a draw deals the runs in the order of one
/// random rank per block that every phase of the draw shares.
pub struct DealPlan {
    ord: Vec<usize>,
    groups: Vec<(usize, usize)>,
    block_of: Vec<(usize, i64)>,
    vals: Vec<f64>,
}

impl DealPlan {
    pub fn new(ps: &[Pos]) -> Self {
        let mut ord: Vec<usize> = (0..ps.len()).collect();
        let key = |i: usize| {
            ps.get(i)
                .map_or((0usize, 0i64, 0i64), |p| (p.coin, p.day, p.t))
        };
        ord.sort_by_key(|&i| key(i));
        let bk = |i: usize| {
            let k = key(i);
            (k.0, k.1)
        };
        let mut groups: Vec<(usize, usize)> = Vec::new();
        let mut block_of: Vec<(usize, i64)> = Vec::new();
        let mut s = 0usize;
        for k in 1..=ord.len() {
            if k == ord.len() || bk(at(&ord, k, 0)) != bk(at(&ord, s, 0)) {
                groups.push((s, k));
                block_of.push(bk(at(&ord, s, 0)));
                s = k;
            }
        }
        let vals: Vec<f64> = ord
            .iter()
            .map(|&i| ps.get(i).map_or(f64::NAN, |p| p.nat))
            .collect();
        Self {
            ord,
            groups,
            block_of,
            vals,
        }
    }

    /// The blocks of this phase and month.
    pub fn blocks(&self) -> &[(usize, i64)] {
        &self.block_of
    }

    /// The NATR of each position (in the order of the positions given to `new`) after the runs are put in the order of `rank` (a block missing from the map goes last, in key order) and dealt in sequence.
    pub fn deal(&self, rank: &HashMap<(usize, i64), usize>) -> Vec<f64> {
        let mut perm: Vec<usize> = (0..self.groups.len()).collect();
        perm.sort_by_key(|&g| {
            (
                self.block_of
                    .get(g)
                    .and_then(|b| rank.get(b))
                    .copied()
                    .unwrap_or(usize::MAX),
                g,
            )
        });
        let mut dealt: Vec<f64> = Vec::with_capacity(self.ord.len());
        for g in perm {
            if let Some(&(a, b)) = self.groups.get(g) {
                dealt.extend(self.vals.get(a..b).unwrap_or(&[]).iter().copied());
            }
        }
        let mut out = vec![f64::NAN; self.ord.len()];
        for (k, &i) in self.ord.iter().enumerate() {
            if let Some(o) = out.get_mut(i) {
                *o = at(&dealt, k, f64::NAN);
            }
        }
        out
    }
}

/// One random rank per block of the union of the phases, month by month, from one stream (no phase in the seed): `unions[m]` = the sorted blocks of month `m`.
pub fn shared_ranks(
    unions: &[Vec<(usize, i64)>],
    rng: &mut Rng,
) -> Vec<HashMap<(usize, i64), usize>> {
    unions
        .iter()
        .map(|u| {
            let mut perm: Vec<usize> = (0..u.len()).collect();
            rng.shuffle(&mut perm);
            u.iter()
                .zip(perm)
                .map(|(b, r)| (*b, r))
                .collect::<HashMap<_, _>>()
        })
        .collect()
}

/// (net $ of the thrown positions, net $ of the kept ones, realised drawdown of the kept ones) of one month for a form; `nat` = the NATR of each position (exit order).
fn quick(ps: &[Pos], nat: &[f64], f: &Form) -> (f64, f64, f64) {
    let (lo, hi) = (f.lo_val(), f.hi_val());
    let (mut thr, mut kept, mut eq, mut peak, mut dd) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let mut cur: Option<i64> = None;
    for (p, &x) in ps.iter().zip(nat) {
        if x > lo && x < hi {
            let sec = p.t.div_euclid(1000);
            if cur.is_some_and(|c| c != sec) {
                peak = peak.max(eq);
                dd = dd.max(peak - eq);
            }
            cur = Some(sec);
            eq += p.usd;
            kept += p.usd;
        } else {
            thr += p.usd;
        }
    }
    if cur.is_some() {
        peak = peak.max(eq);
        dd = dd.max(peak - eq);
    }
    (thr, kept, dd)
}

fn ratio(net: f64, dd: f64, floor: f64) -> f64 {
    net / dd.max(floor.max(DD_FLOOR))
}

/// The whole (no-cut) book of one phase, per month: net $, realised drawdown, the floor of the drawdown in Z' (the worst single position, at least 1 $) and the ratio net / max(drawdown, floor).
#[derive(Clone, Copy, Debug)]
pub struct Whole {
    pub net: [f64; 3],
    pub dd: [f64; 3],
    pub floor: [f64; 3],
    pub ratio: [f64; 3],
}

/// S(R, m) and S'(R, m) of every form for one phase (S = - net $ of the positions outside the form x 30 / days: the money the cut saves; S' = net / drawdown of the kept book minus the same of the whole book, both drawdowns floored at the whole book's worst position).
fn eval(
    months: &[Vec<Pos>],
    nats: &[Vec<f64>],
    forms: &[Form],
    whole: &Whole,
) -> Vec<([f64; 3], [f64; 3])> {
    forms
        .iter()
        .map(|f| {
            let (mut s, mut sp) = ([0.0f64; 3], [0.0f64; 3]);
            for m in 0..3 {
                let ps = months.get(m).map_or(&[][..], Vec::as_slice);
                let nat = nats.get(m).map_or(&[][..], Vec::as_slice);
                let (thr, kept, dd) = quick(ps, nat, f);
                if let Some(x) = s.get_mut(m) {
                    *x = -thr * 30.0 / at(&MDAYS, m, 30.0);
                }
                if let Some(x) = sp.get_mut(m) {
                    *x = ratio(kept, dd, at(&whole.floor, m, DD_FLOOR)) - at(&whole.ratio, m, 0.0);
                }
            }
            (s, sp)
        })
        .collect()
}

/// The worst single position of a month as a positive $ (0 if none lost), the floor of the month drawdown in Z' (never below 1 $).
pub fn month_floor(ps: &[Pos]) -> f64 {
    let worst = ps.iter().map(|p| p.usd).fold(0.0f64, f64::min);
    (-worst).max(DD_FLOOR)
}

pub fn whole_of(months: &[Vec<Pos>]) -> Whole {
    let mut w = Whole {
        net: [0.0; 3],
        dd: [0.0; 3],
        floor: [DD_FLOOR; 3],
        ratio: [0.0; 3],
    };
    for m in 0..3 {
        let ps = months.get(m).map_or(&[][..], Vec::as_slice);
        let nat = vec![0.0; ps.len()];
        let (_, kept, dd) = quick(ps, &nat, &Form::none());
        let fl = month_floor(ps);
        if let (Some(a), Some(b), Some(c), Some(d)) = (
            w.net.get_mut(m),
            w.dd.get_mut(m),
            w.floor.get_mut(m),
            w.ratio.get_mut(m),
        ) {
            (*a, *b, *c, *d) = (kept, dd, fl, ratio(kept, dd, fl));
        }
    }
    w
}

fn minf(a: &[f64; 3]) -> f64 {
    a.iter().copied().fold(f64::INFINITY, f64::min)
}

pub fn median(v: &[f64]) -> f64 {
    let mut s: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    s.sort_by(f64::total_cmp);
    let n = s.len();
    if n == 0 {
        return f64::NAN;
    }
    if n % 2 == 1 {
        at(&s, n / 2, f64::NAN)
    } else {
        (at(&s, n / 2 - 1, 0.0) + at(&s, n / 2, 0.0)) / 2.0
    }
}

/// What the scan of one centre on one window set holds.
pub struct CentreRes {
    pub forms: Vec<Form>,
    /// per phase, per form: S(R, m)
    pub s: Vec<Vec<[f64; 3]>>,
    pub sp: Vec<Vec<[f64; 3]>>,
    /// per form: Z over the 4 phases, the median-phase Z, and the same for Z'
    pub z: Vec<Vec<f64>>,
    pub zp: Vec<Vec<f64>>,
    pub zmed: Vec<f64>,
    pub zpmed: Vec<f64>,
    /// per form: the number of re-deals whose largest median-phase Z is below the form's
    pub beat_z: Vec<usize>,
    pub beat_zp: Vec<usize>,
    pub null_z: Vec<f64>,
    pub null_zp: Vec<f64>,
    pub redeals: usize,
}

/// The scan of one centre: the real Z / Z' of every form, then `redeals` seeded re-deals (PS-1434 iv': one permutation per draw, shared by the 4 phases).
pub fn scan(phases: &[PhaseIn], forms: &[Form], redeals: usize, seed: u64) -> CentreRes {
    let wholes: Vec<Whole> = phases.iter().map(|p| whole_of(&p.months)).collect();
    let real: Vec<Vec<([f64; 3], [f64; 3])>> = phases
        .iter()
        .zip(&wholes)
        .map(|(p, w)| {
            let nats: Vec<Vec<f64>> = p
                .months
                .iter()
                .map(|ps| ps.iter().map(|x| x.nat).collect())
                .collect();
            eval(&p.months, &nats, forms, w)
        })
        .collect();
    let s: Vec<Vec<[f64; 3]>> = real
        .iter()
        .map(|v| v.iter().map(|x| x.0).collect())
        .collect();
    let sp: Vec<Vec<[f64; 3]>> = real
        .iter()
        .map(|v| v.iter().map(|x| x.1).collect())
        .collect();
    let per_form = |src: &Vec<Vec<[f64; 3]>>| -> Vec<Vec<f64>> {
        (0..forms.len())
            .map(|k| {
                src.iter()
                    .map(|ph| ph.get(k).map_or(f64::NAN, minf))
                    .collect()
            })
            .collect()
    };
    let z = per_form(&s);
    let zp = per_form(&sp);
    let zmed: Vec<f64> = z.iter().map(|v| median(v)).collect();
    let zpmed: Vec<f64> = zp.iter().map(|v| median(v)).collect();
    // the plans of every phase and month, and the union of the blocks of the 4 phases per month
    let plans: Vec<Vec<DealPlan>> = phases
        .iter()
        .map(|p| p.months.iter().map(|ps| DealPlan::new(ps)).collect())
        .collect();
    let unions: Vec<Vec<(usize, i64)>> = (0..3)
        .map(|m| {
            plans
                .iter()
                .filter_map(|pl| pl.get(m))
                .flat_map(|d| d.blocks().iter().copied())
                .collect::<BTreeSet<(usize, i64)>>()
                .into_iter()
                .collect()
        })
        .collect();
    let (mut null_z, mut null_zp) = (Vec::with_capacity(redeals), Vec::with_capacity(redeals));
    for k in 0..redeals {
        let mut rng = Rng(seed ^ (u64::try_from(k).unwrap_or(0) << 20) ^ 0x5A5A);
        rng.next_u64();
        let ranks = shared_ranks(&unions, &mut rng);
        let (mut dz, mut dzp): (Vec<Vec<f64>>, Vec<Vec<f64>>) =
            (vec![Vec::new(); forms.len()], vec![Vec::new(); forms.len()]);
        for ((p, w), pl) in phases.iter().zip(&wholes).zip(&plans) {
            let nats: Vec<Vec<f64>> = pl
                .iter()
                .enumerate()
                .map(|(m, d)| d.deal(ranks.get(m).unwrap_or(&HashMap::new())))
                .collect();
            for (fi, (a, b)) in eval(&p.months, &nats, forms, w).iter().enumerate() {
                if let Some(v) = dz.get_mut(fi) {
                    v.push(minf(a));
                }
                if let Some(v) = dzp.get_mut(fi) {
                    v.push(minf(b));
                }
            }
        }
        null_z.push(
            dz.iter()
                .map(|v| median(v))
                .fold(f64::NEG_INFINITY, f64::max),
        );
        null_zp.push(
            dzp.iter()
                .map(|v| median(v))
                .fold(f64::NEG_INFINITY, f64::max),
        );
    }
    let beat = |zm: &[f64], nl: &[f64]| -> Vec<usize> {
        zm.iter()
            .map(|&x| nl.iter().filter(|&&n| x > n).count())
            .collect()
    };
    CentreRes {
        forms: forms.to_vec(),
        s,
        sp,
        zmed: zmed.clone(),
        zpmed: zpmed.clone(),
        beat_z: beat(&zmed, &null_z),
        beat_zp: beat(&zpmed, &null_zp),
        z,
        zp,
        null_z,
        null_zp,
        redeals,
    }
}

/// median over phases of S(R, m) for form `k`, per month
fn s_med(src: &[Vec<[f64; 3]>], k: usize) -> [f64; 3] {
    let mut o = [0.0f64; 3];
    for (m, slot) in o.iter_mut().enumerate() {
        let v: Vec<f64> = src
            .iter()
            .map(|ph| ph.get(k).map_or(f64::NAN, |x| at(x, m, f64::NAN)))
            .collect();
        *slot = median(&v);
    }
    o
}

/// Leave one month out: per held-out month the form with the largest Z of the other two months (median-phase S) and its S in the held-out month. Returns (pick index, S out) per fold.
pub fn lomo(src: &[Vec<[f64; 3]>], nforms: usize) -> Vec<(usize, f64)> {
    let sm: Vec<[f64; 3]> = (0..nforms).map(|k| s_med(src, k)).collect();
    (0..3)
        .map(|out| {
            let two = |a: &[f64; 3]| {
                (0..3)
                    .filter(|&m| m != out)
                    .map(|m| at(a, m, f64::NAN))
                    .fold(f64::INFINITY, f64::min)
            };
            let best = (0..nforms)
                .max_by(|&a, &b| two(&at(&sm, a, [0.0; 3])).total_cmp(&two(&at(&sm, b, [0.0; 3]))));
            let pick = best.unwrap_or(0);
            (pick, at(&at(&sm, pick, [f64::NAN; 3]), out, f64::NAN))
        })
        .collect()
}

/// The engine book: net $ and realised drawdown per (cell, phase, month).
pub type Book = HashMap<(u32, u32, usize), (f64, f64, f64)>;

pub fn read_book(path: &Path) -> Result<Book> {
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let mut lines = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty());
    let head: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("{}: empty", path.display()))?
        .split('\t')
        .collect();
    let (ic, ip, ib, inn, inet, idd) = (
        col(&head, "cell")?,
        col(&head, "part")?,
        col(&head, "block")?,
        col(&head, "n_pos")?,
        col(&head, "net")?,
        col(&head, "dd")?,
    );
    let mut out = Book::new();
    for l in lines {
        let f: Vec<&str> = l.split('\t').collect();
        let Some(m) = MONTHS.iter().position(|k| Some(*k) == f.get(ib).copied()) else {
            continue;
        };
        let p = |i: usize| {
            f.get(i)
                .and_then(|x| x.parse::<f64>().ok())
                .unwrap_or(f64::NAN)
        };
        let (cell, phase) = (
            f.get(ic).and_then(|x| x.parse::<u32>().ok()),
            f.get(ip).and_then(|x| x.parse::<u32>().ok()),
        );
        if let (Some(c), Some(ph)) = (cell, phase) {
            out.insert((c, ph, m), (p(inn), p(inet), p(idd)));
        }
    }
    Ok(out)
}

/// The labels of one form on one centre (the read rule (a) - (f)); `others` = the other centres' results of the same window set (rule (d)).
pub struct Label {
    pub a: bool,
    pub b: bool,
    pub c: bool,
    pub d: bool,
    pub e: bool,
    /// None = no engine book for the form's cell
    pub f: Option<bool>,
    pub word: &'static str,
}

fn near_forms(f: &Form, all: &[Form], active: &[bool; 8]) -> Vec<usize> {
    let mut v = neighbours(f, all, active);
    v.extend(
        all.iter()
            .enumerate()
            .filter(|(_, g)| g.id == f.id)
            .map(|(k, _)| k),
    );
    v
}

/// The labels of every form of `res` (centre `ci` of `all_res`); `eng_ok[k]` = (a rule (f) result) for each form (net rule or ratio rule per `ratio_rule`).
pub fn labels(
    all_res: &[&CentreRes],
    ci: usize,
    active: &[bool; 8],
    prime: bool,
    eng_ok: &[Option<bool>],
    redeal_bar: usize,
) -> Vec<Label> {
    let Some(res) = all_res.get(ci) else {
        return Vec::new();
    };
    let (z, zmed, beat, src) = if prime {
        (&res.zp, &res.zpmed, &res.beat_zp, &res.sp)
    } else {
        (&res.z, &res.zmed, &res.beat_z, &res.s)
    };
    let folds = lomo(src, res.forms.len());
    let e_ok = folds.iter().all(|(_, s)| *s > 0.0);
    let ab = |r: &CentreRes, k: usize| -> bool {
        let (zz, bb, bt) = if prime {
            (&r.zp, &r.beat_zp, r.redeals)
        } else {
            (&r.z, &r.beat_z, r.redeals)
        };
        let a = zz
            .get(k)
            .is_some_and(|v| !v.is_empty() && v.iter().all(|&x| x > 0.0));
        let b = bt > 0 && at(bb, k, 0) * 1000 >= redeal_bar * bt;
        a && b
    };
    (0..res.forms.len())
        .map(|k| {
            let f = at(&res.forms, k, Form::none());
            let a = z
                .get(k)
                .is_some_and(|v| !v.is_empty() && v.iter().all(|&x| x > 0.0));
            let b = res.redeals > 0 && at(beat, k, 0) * 1000 >= redeal_bar * res.redeals;
            let c = neighbours(&f, &res.forms, active)
                .iter()
                .all(|&n| at(zmed, n, f64::NAN) > 0.0);
            let d = all_res
                .iter()
                .filter(|r| {
                    r.forms.len() == res.forms.len()
                        && near_forms(&f, &r.forms, active)
                            .iter()
                            .any(|&q| ab(r, q) && f.kind == at(&r.forms, q, Form::none()).kind)
                })
                .count()
                >= 2;
            let fr = eng_ok.get(k).copied().flatten();
            let core = a && b && c && d && e_ok;
            let word = match (core, fr) {
                (true, Some(true)) => {
                    if prime {
                        "cuts drawdown"
                    } else {
                        "cuts a loss"
                    }
                }
                (true, Some(false)) => "slot-driven",
                (true, None) => "engine cell missing",
                _ => "not distinguishable at this step",
            };
            Label {
                a,
                b,
                c,
                d,
                e: e_ok,
                f: fr,
                word,
            }
        })
        .collect()
}

// ---- tables --------------------------------------------------------------------------------------------------------------------------------------------

/// The bin of a NATR value on the active edges: (lo, hi]; the last bin is open; `usize::MAX` = unknown.
pub fn bin_of(x: f64, active: &[bool; 8]) -> usize {
    if x.is_nan() {
        return usize::MAX;
    }
    let es: Vec<f64> = EDGES
        .iter()
        .zip(active)
        .filter(|(_, &a)| a)
        .map(|(&e, _)| e)
        .collect();
    es.iter().position(|&e| x <= e).unwrap_or(es.len())
}

fn bin_name(b: usize, active: &[bool; 8]) -> String {
    let es: Vec<f64> = EDGES
        .iter()
        .zip(active)
        .filter(|(_, &a)| a)
        .map(|(&e, _)| e)
        .collect();
    if b == usize::MAX {
        return "unknown".to_string();
    }
    match (b.checked_sub(1).and_then(|i| es.get(i)), es.get(b)) {
        (None, Some(h)) => format!("(0, {h}]"),
        (Some(l), Some(h)) => format!("({l}, {h}]"),
        (Some(l), None) => format!("> {l}"),
        (None, None) => "all".to_string(),
    }
}

#[derive(Default, Clone)]
struct Part {
    n: usize,
    net: f64,
    wins: usize,
    worst: f64,
    dd: f64,
    cd: usize,
    coins: usize,
    best_share: f64,
}

fn part_of<'a>(it: impl Iterator<Item = &'a Pos>) -> Part {
    let v: Vec<&Pos> = it.collect();
    let mut cd: BTreeSet<(usize, i64)> = BTreeSet::new();
    let mut by: BTreeMap<usize, f64> = BTreeMap::new();
    let (mut net, mut wins, mut worst) = (0.0f64, 0usize, f64::INFINITY);
    let (mut eq, mut peak, mut dd) = (0.0f64, 0.0f64, 0.0f64);
    for (i, p) in v.iter().enumerate() {
        cd.insert((p.coin, p.day));
        *by.entry(p.coin).or_insert(0.0) += p.usd;
        net += p.usd;
        wins += usize::from(p.usd > 0.0);
        worst = worst.min(p.usd);
        eq += p.usd;
        if !v
            .get(i + 1)
            .is_some_and(|q| q.t.div_euclid(1000) == p.t.div_euclid(1000))
        {
            peak = peak.max(eq);
            dd = dd.max(peak - eq);
        }
    }
    let best = by.values().copied().fold(f64::NEG_INFINITY, f64::max);
    Part {
        n: v.len(),
        net,
        wins,
        worst: if v.is_empty() { f64::NAN } else { worst },
        dd,
        cd: cd.len(),
        coins: by.len(),
        best_share: if net > 0.0 { best / net } else { f64::NAN },
    }
}

fn wr(p: &Part) -> f64 {
    if p.n == 0 {
        f64::NAN
    } else {
        100.0 * f64_from_usize(p.wins) / f64_from_usize(p.n)
    }
}

fn f2(x: f64) -> String {
    if x.is_nan() {
        String::new()
    } else {
        format!("{x:.2}")
    }
}

pub struct ScanArgs {
    /// `<label dir>`: `positions.tsv` of the no-cut cells
    pub label_dir: PathBuf,
    /// the book of the form cells (optional): `book.tsv`
    pub forms_book: Option<PathBuf>,
    /// `1000=hbest,2000=hr7,3000=ctrl1`
    pub centres: String,
    pub class: String,
    pub out: PathBuf,
    pub redeals: usize,
    pub seed: u64,
    /// the edges that carry «below ruler resolution» (edge values, comma list; PS-1434 ix': a label, nothing is dropped), empty = none
    pub low_res: String,
    /// the read-rule bar, re-deals out of 1 000 (975 on class i and the open set, PS-1434 W)
    pub bar: usize,
    /// label words are given (class i and the open set only); false = tables 1 - 3 without a word
    pub give_labels: bool,
}

pub fn parse_centres(s: &str) -> Result<Vec<(u32, String)>> {
    s.split(',')
        .filter(|x| !x.is_empty())
        .map(|x| -> Result<(u32, String)> {
            let (a, b) = x
                .split_once('=')
                .ok_or_else(|| anyhow!("centre {x:?}: want <cell>=<name>"))?;
            Ok((a.parse::<u32>()?, b.to_string()))
        })
        .collect()
}

pub fn active_of(drop: &str) -> Result<[bool; 8]> {
    let mut a = [true; 8];
    for x in drop.split(',').filter(|x| !x.is_empty()) {
        let v: f64 = x.parse()?;
        let i = EDGES
            .iter()
            .position(|&e| (e - v).abs() < 1e-9)
            .ok_or_else(|| anyhow!("no edge {x}"))?;
        if let Some(s) = a.get_mut(i) {
            *s = false;
        }
    }
    Ok(a)
}

/// `retune natr-scan`: write bins, forms, detail, null, lomo, engine tables for one window set.
pub fn cmd_scan(a: &ScanArgs) -> Result<()> {
    std::fs::create_dir_all(&a.out)?;
    let active = [true; 8];
    let low = active_of(&a.low_res)?; // false = the edge is below the ruler resolution
    let low_edge = |i: Option<usize>| i.is_some_and(|i| !at(&low, i, true));
    let fs = forms(&active);
    let centres = parse_centres(&a.centres)?;
    let mut coins: HashMap<String, usize> = HashMap::new();
    let mut inputs: Vec<Vec<PhaseIn>> = Vec::new();
    for (cell, _) in &centres {
        inputs.push(read_positions(
            &a.label_dir.join("positions.tsv"),
            *cell,
            &mut coins,
        )?);
    }
    let book = match &a.forms_book {
        Some(p) => Some(read_book(p)?),
        None => None,
    };
    let results: Vec<CentreRes> = inputs
        .iter()
        .enumerate()
        .map(|(ci, ph)| {
            scan(
                ph,
                &fs,
                a.redeals,
                a.seed ^ (u64::try_from(ci).unwrap_or(0) << 40),
            )
        })
        .collect();
    let refs: Vec<&CentreRes> = results.iter().collect();
    let mut bins = String::from("centre\tclass\tsrc\tphase\tmonth\tbin\tpositions\tcoin_days\tcoins\tnet_usd\twin_rate_pct\tworst_usd\tdd_usd\tbelow_ruler_resolution\n");
    let mut detail = String::from("centre\tclass\tform\tphase\tmonth\tkept_n\tthrown_n\tkept_coin_days\tthrown_coin_days\tkept_coins\tkept_net\tthrown_net\tkept_wr\tthrown_wr\tkept_worst\tthrown_worst\tdd_whole\tdd_kept\tbest_coin_share_kept\tS_per30d\tSprime\n");
    let mut summ = String::from("centre\tclass\tform\tkind\tz_ph0\tz_ph1\tz_ph2\tz_ph3\tz_med\tzp_med\tbeat_z_of\tbeat_zp_of\ta\tb\tc\td\te\tf\tlabel_loss\ta2\tb2\tc2\td2\te2\tf2\tlabel_dd\tnbr_min_z\tbelow_ruler_resolution\n");
    let mut nulls = String::from("centre\tclass\tdeal\tnull_z\tnull_zp\n");
    let mut lo = String::from("centre\tclass\tkind\tfold_out_month\tpick\tpick_s_out\n");
    let mut eng = String::from("centre\tclass\tform\tmonth\tengine_n\tengine_net\tnocut_net\tkept_n\tkept_net\tengine_minus_kept_n\tengine_minus_kept_net\n");
    let mut floors = String::from("centre\tclass\tphase\tmonth\twhole_net\twhole_dd\tfloor_usd_worst_position\twhole_net_over_dd\n");
    for (ci, ((cell, name), res)) in centres.iter().zip(&results).enumerate() {
        let Some(ph) = inputs.get(ci) else { continue };
        // rule (f): the engine cell's net (ratio for the drawdown label) against the no-cut cell's, in 3 of 3 months, median over phases
        let phases: Vec<u32> = ph.iter().map(|p| p.phase).collect();
        let wholes: Vec<Whole> = ph.iter().map(|p| whole_of(&p.months)).collect();
        for (p, w) in ph.iter().zip(&wholes) {
            for m in 0..3 {
                floors.push_str(&format!(
                    "{name}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{:.2}\t{:.3}\n",
                    a.class,
                    p.phase,
                    at(&MONTHS, m, "?"),
                    at(&w.net, m, f64::NAN),
                    at(&w.dd, m, f64::NAN),
                    at(&w.floor, m, f64::NAN),
                    at(&w.ratio, m, f64::NAN)
                ));
            }
        }
        // the floor of the month drawdown in rule (f) for Z': the median over the phases of the whole book's worst position (PS-1434 iii')
        let floor_m: Vec<f64> = (0..3)
            .map(|m| {
                median(
                    &wholes
                        .iter()
                        .map(|w| at(&w.floor, m, DD_FLOOR))
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        let eng_stat = |c: u32, m: usize| -> (f64, f64, f64) {
            let g = |sel: fn(&(f64, f64, f64)) -> f64| -> f64 {
                let v: Vec<f64> = phases
                    .iter()
                    .filter_map(|&p| book.as_ref().and_then(|b| b.get(&(c, p, m)).map(sel)))
                    .collect();
                median(&v)
            };
            (g(|x| x.0), g(|x| x.1), g(|x| x.2))
        };
        let mut f_net: Vec<Option<bool>> = Vec::new();
        let mut f_rat: Vec<Option<bool>> = Vec::new();
        for f in &fs {
            if book.is_none() {
                f_net.push(None);
                f_rat.push(None);
                continue;
            }
            let (mut okn, mut okr, mut have) = (true, true, true);
            for m in 0..3 {
                let (en, enet, edd) = eng_stat(f.cell(*cell), m);
                let (_, nnet, ndd) = eng_stat(*cell, m);
                if en.is_nan() || nnet.is_nan() {
                    have = false;
                    continue;
                }
                okn &= enet >= nnet;
                let fl = at(&floor_m, m, DD_FLOOR);
                okr &= ratio(enet, edd, fl) >= ratio(nnet, ndd, fl);
                let kept: Vec<(f64, f64)> = ph
                    .iter()
                    .map(|p| {
                        p.months.get(m).map_or((0.0, 0.0), |ps| {
                            ps.iter()
                                .filter(|x| f.keeps(x.nat))
                                .fold((0.0, 0.0), |s, x| (s.0 + 1.0, s.1 + x.usd))
                        })
                    })
                    .collect();
                let kn = median(&kept.iter().map(|x| x.0).collect::<Vec<_>>());
                let knet = median(&kept.iter().map(|x| x.1).collect::<Vec<_>>());
                eng.push_str(&format!(
                    "{name}\t{}\t{}\t{}\t{en}\t{enet:.2}\t{nnet:.2}\t{kn}\t{knet:.2}\t{}\t{:.2}\n",
                    a.class,
                    f.name(),
                    at(&MONTHS, m, "?"),
                    en - kn,
                    enet - knet
                ));
            }
            f_net.push(have.then_some(okn));
            f_rat.push(have.then_some(okr));
        }
        let lab = labels(&refs, ci, &active, false, &f_net, a.bar);
        let labp = labels(&refs, ci, &active, true, &f_rat, a.bar);
        for (k, f) in fs.iter().enumerate() {
            let l = lab.get(k);
            let lp = labp.get(k);
            let zs = res.z.get(k).cloned().unwrap_or_default();
            let nb = neighbours(f, &fs, &active)
                .iter()
                .map(|&n| at(&res.zmed, n, f64::NAN))
                .fold(f64::INFINITY, f64::min);
            let fl = |x: Option<bool>| x.map_or("-".to_string(), |v| v.to_string());
            let give = a.give_labels;
            let flag = if low_edge(f.lo) || low_edge(f.hi) {
                "below ruler resolution"
            } else {
                ""
            };
            let tf = |x: bool| if give { x.to_string() } else { "-".to_string() };
            let word = |x: Option<&Label>| -> &'static str {
                if give {
                    x.map_or("", |l| l.word)
                } else {
                    "no label word on this window set"
                }
            };
            summ.push_str(&format!(
                "{name}\t{}\t{}\t{:?}\t{}\t{:.2}\t{:.4}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{}\n",
                a.class,
                f.name(),
                f.kind,
                (0..4).map(|i| f2(at(&zs, i, f64::NAN))).collect::<Vec<_>>().join("\t"),
                at(&res.zmed, k, f64::NAN),
                at(&res.zpmed, k, f64::NAN),
                at(&res.beat_z, k, 0),
                at(&res.beat_zp, k, 0),
                tf(l.is_some_and(|x| x.a)),
                tf(l.is_some_and(|x| x.b)),
                tf(l.is_some_and(|x| x.c)),
                tf(l.is_some_and(|x| x.d)),
                tf(l.is_some_and(|x| x.e)),
                if give { fl(l.and_then(|x| x.f)) } else { "-".to_string() },
                word(l),
                tf(lp.is_some_and(|x| x.a)),
                tf(lp.is_some_and(|x| x.b)),
                tf(lp.is_some_and(|x| x.c)),
                tf(lp.is_some_and(|x| x.d)),
                tf(lp.is_some_and(|x| x.e)),
                if give { fl(lp.and_then(|x| x.f)) } else { "-".to_string() },
                word(lp),
                nb,
                flag
            ));
        }
        for (kind, src) in [("S", &res.s), ("Sprime", &res.sp)] {
            for (m, (pick, s_out)) in lomo(src, fs.len()).iter().enumerate() {
                lo.push_str(&format!(
                    "{name}\t{}\t{kind}\t{}\t{}\t{:.2}\n",
                    a.class,
                    at(&MONTHS, m, "?"),
                    at(&fs, *pick, Form::none()).name(),
                    s_out
                ));
            }
        }
        for (i, (nz, nzp)) in res.null_z.iter().zip(&res.null_zp).enumerate() {
            nulls.push_str(&format!("{name}\t{}\t{i}\t{nz:.3}\t{nzp:.3}\n", a.class));
        }
        for (pi, p) in ph.iter().enumerate() {
            for (src_name, src) in [("3h", 0usize), ("24h", 1usize)] {
                let nbin = 1 + active.iter().filter(|&&x| x).count();
                for b in (0..nbin).chain(std::iter::once(usize::MAX)) {
                    for m in 0..3 {
                        let ps = p.months.get(m).map_or(&[][..], Vec::as_slice);
                        let pt = part_of(ps.iter().filter(|x| {
                            bin_of(if src == 0 { x.nat } else { x.nat24 }, &active) == b
                        }));
                        let bflag = if b != usize::MAX
                            && (low_edge(b.checked_sub(1))
                                || low_edge(Some(b).filter(|&x| x < EDGES.len())))
                        {
                            "below ruler resolution"
                        } else {
                            ""
                        };
                        bins.push_str(&format!("{name}\t{}\t{src_name}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{}\t{}\t{:.2}\t{bflag}\n", a.class, p.phase, at(&MONTHS, m, "?"), bin_name(b, &active), pt.n, pt.cd, pt.coins, pt.net, f2(wr(&pt)), f2(pt.worst), pt.dd));
                    }
                }
            }
            for (k, f) in fs.iter().enumerate() {
                for m in 0..3 {
                    let ps = p.months.get(m).map_or(&[][..], Vec::as_slice);
                    let kept = part_of(ps.iter().filter(|x| f.keeps(x.nat)));
                    let thr = part_of(ps.iter().filter(|x| !f.keeps(x.nat)));
                    let whole = part_of(ps.iter());
                    let sv = res
                        .s
                        .get(pi)
                        .and_then(|v| v.get(k))
                        .map_or(f64::NAN, |x| at(x, m, f64::NAN));
                    let spv = res
                        .sp
                        .get(pi)
                        .and_then(|v| v.get(k))
                        .map_or(f64::NAN, |x| at(x, m, f64::NAN));
                    detail.push_str(&format!(
                        "{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{}\t{:.3}\t{:.3}\n",
                        a.class, f.name(), p.phase, at(&MONTHS, m, "?"), kept.n, thr.n, kept.cd, thr.cd, kept.coins, kept.net, thr.net, f2(wr(&kept)), f2(wr(&thr)), f2(kept.worst), f2(thr.worst), whole.dd, kept.dd, f2(kept.best_share), sv, spv
                    ));
                }
            }
        }
    }
    for (n, t) in [
        ("bins", bins),
        ("forms-detail", detail),
        ("forms", summ),
        ("null", nulls),
        ("lomo", lo),
        ("engine", eng),
        ("floor", floors),
    ] {
        std::fs::write(a.out.join(format!("{n}-{}.tsv", a.class)), t)?;
    }
    println!(
        "natr-scan class {}: {} forms x {} centres, {} re-deals, bar {} of 1000, label words {}, edges below ruler resolution {:?}",
        a.class,
        fs.len(),
        centres.len(),
        a.redeals,
        a.bar,
        a.give_labels,
        low
    );
    Ok(())
}

/// `retune natr-cells`: the engine cells of the forms from the no-cut centre rows of `cells-label.tsv` (`cell`, `group`, `base`), plus the no-cut rows themselves.
pub fn cmd_cells(label_cells: &Path, out: &Path) -> Result<()> {
    let active = [true; 8]; // PS-1434 (ix'): nothing is dropped, 135 cells a window set
    let text = std::fs::read_to_string(label_cells)?;
    let mut lines = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty());
    let head: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("empty"))?
        .split('\t')
        .collect();
    let (ic, ib) = (col(&head, "cell")?, col(&head, "base")?);
    let mut rows = String::from("cell\tgroup\tbase\n");
    let mut n = 0usize;
    for l in lines {
        let f: Vec<&str> = l.split('\t').collect();
        let cell: u32 = f.get(ic).ok_or_else(|| anyhow!("short row"))?.parse()?;
        let base = f.get(ib).ok_or_else(|| anyhow!("short row"))?;
        rows.push_str(&format!("{cell}\tnatr:{cell}\t{base}\n"));
        n += 1;
        for fm in forms(&active) {
            let mut b = (*base).to_string();
            if let Some(i) = fm.lo {
                b.push_str(&format!(";nlo={}", at(&EDGES, i, f64::NAN)));
            }
            if let Some(i) = fm.hi {
                b.push_str(&format!(";nhi={}", at(&EDGES, i, f64::NAN)));
            }
            b.push_str(";nsrc=3");
            rows.push_str(&format!("{}\tnatr:{cell}\t{b}\n", fm.cell(cell)));
            n += 1;
        }
    }
    std::fs::write(out, rows)?;
    println!("natr-cells: {n} rows");
    Ok(())
}

/// The ruler guard: for every position of `cell` (0 = every cell of the file; phase 0 only) the NATR over the odd against the even minutes of the same 180 candles before the decision minute.
pub struct Guard {
    pub n: usize,
    pub missing: usize,
    pub rms_rel: f64,
    pub median_abs_rel: f64,
}

/// Days from 1970-01-01 of a `YYYY-MM-DD` date.
pub fn days_from_civil(s: &str) -> Result<i64> {
    let p: Vec<i64> = s
        .split('-')
        .map(|x| x.parse::<i64>())
        .collect::<std::result::Result<_, _>>()?;
    let (y, m, d) = (at(&p, 0, 0), at(&p, 1, 0), at(&p, 2, 0));
    if !(1..=12).contains(&m) {
        bail!("bad date {s}");
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Ok(era * 146_097 + doe - 719_468)
}

pub fn cmd_guard(m42: &Path, day1: &str, positions: &Path, cell: u32) -> Result<Guard> {
    let day1 = days_from_civil(day1)?;
    let text = std::fs::read_to_string(positions)
        .with_context(|| format!("read {}", positions.display()))?;
    let mut lines = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty());
    let head: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("empty"))?
        .split('\t')
        .collect();
    let (ic, ip, iy, it) = (
        col(&head, "cell")?,
        col(&head, "phase")?,
        col(&head, "coin")?,
        col(&head, "t_in")?,
    );
    let mut by: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    for l in lines {
        let f: Vec<&str> = l.split('\t').collect();
        if (cell != 0 && f.get(ic).and_then(|x| x.parse::<u32>().ok()) != Some(cell))
            || f.get(ip).copied() != Some("0")
        {
            continue;
        }
        if let (Some(sym), Some(t)) = (f.get(iy), f.get(it).and_then(|x| x.parse::<i64>().ok())) {
            by.entry((*sym).to_string()).or_default().push(t);
        }
    }
    let npos = usize::try_from((day1 - DAY0 + 2) * i64::try_from(DM)?).unwrap_or(0);
    let mut m = Minutes::with_len(npos);
    let (mut n, mut missing) = (0usize, 0usize);
    let (mut sq, mut abs): (f64, Vec<f64>) = (0.0, Vec::new());
    for (sym, ts) in &by {
        let ok = read_minutes_into_span(&m42.join(format!("{sym}.m42")), &mut m, day1)?;
        let tr = if ok {
            true_range(&m.h, &m.l, &m.c)
        } else {
            Vec::new()
        };
        for &t in ts {
            let idx = (t.div_euclid(60_000) - (DAY0 - 1) * i64::try_from(DM)?).max(0);
            let idx = usize::try_from(idx).unwrap_or(0);
            let win = idx.checked_sub(180).and_then(|lo| tr.get(lo..idx));
            let Some(w) = win.filter(|w| w.len() == 180 && w.iter().all(|x| x.is_finite())) else {
                missing += 1;
                continue;
            };
            let (mut o, mut e) = (0.0f64, 0.0f64);
            for (i, x) in w.iter().enumerate() {
                if i % 2 == 0 {
                    e += x;
                } else {
                    o += x;
                }
            }
            let mean = (o + e) / 2.0;
            if mean > 0.0 {
                let rel = (o - e) / mean;
                sq += rel * rel;
                abs.push(rel.abs());
                n += 1;
            }
        }
    }
    Ok(Guard {
        n,
        missing,
        rms_rel: if n > 0 {
            (sq / f64_from_usize(n)).sqrt()
        } else {
            f64::NAN
        },
        median_abs_rel: median(&abs),
    })
}
