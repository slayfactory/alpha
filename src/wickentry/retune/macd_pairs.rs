//! TK-1125 MACD exit, stage B: the paired same-entries table (the turbo-critic's one-off Python count of 21.12 made a pipeline number, В-339).
//!
//! `retune macd-tables` calls [`pairs_tsv`] on the lots it has already read (one read of `fills.tsv` per pass). For every cell and every pass (phase) the cell's lots are paired with the OFF row's lots of the same pass by the
//! lot key (coin, side, entry print, rung: the same entry), and `pairs-<host>.tsv` holds, per (cell, phase) and the median over the phases (`med`):
//! * the lots paired, their share of OFF's lots, the cell's $ and OFF's $ on them, the difference, the lots on which the cell is above OFF, the ceiling «the better of the two per lot» (an oracle, not a rule);
//! * the same split by OFF's outcome on the lot: OFF's winners (net ≥ 0) and OFF's losers (net < 0) — their count, OFF's $, the cell's $ on them and the difference (the loss the early exit cuts, the win it gives up);
//! * the hold of the cell's lots on the paired ones (mean, median, the 90th percentile, seconds);
//! * OFF's whole book of the pass: winners and losers over ALL of its lots (paired or not), counts and $;
//! * the cell's whole book (the sum of all of its lots' $, paired or not) and its difference from OFF's book of the same pass.
//!
//! Nothing here reads a rule or a verdict: counts and sums only; the text is the formatter's and the critic's.

use super::macd_tables::{Key, Lot};
use super::volcut::{fmt_f, median};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

/// The columns after `id` and `phase` of `pairs-<host>.tsv`.
pub const PAIR_HEAD: &str = "id\tphase\tlots\tpaired_n\tpaired_pct_of_off\tcell_net\toff_net\tdiff\tbetter_n\tbest_of_two_net\twin_n\twin_off\twin_cell\twin_diff\tlos_n\tlos_off\tlos_cell\tlos_diff\thold_mean_s\thold_med_s\thold_p90_s\toff_win_n_all\toff_win_net_all\toff_los_n_all\toff_los_net_all\tbook_net\tbook_diff";
/// The number of value columns.
const NP: usize = 25;
/// Decimals of each value column (counts 1, $ 2, seconds 2, percent 2).
const DEC: [usize; NP] = [
    1, 1, 2, 2, 2, 2, 1, 2, 1, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 1, 2, 1, 2, 2, 2,
];

/// OFF's lots of one pass: the map by key, and the winners / losers of the whole book.
#[derive(Clone, Debug, Default)]
pub struct OffBook {
    /// key -> net $ (a key that occurs twice in OFF's lots is left out of the pairing and counted in `dup`)
    map: HashMap<Key, f64>,
    pub n: f64,
    pub win_n: f64,
    pub win_net: f64,
    pub los_n: f64,
    pub los_net: f64,
    pub dup: f64,
    /// the sum of every OFF lot's $ (the OFF book of the pass)
    pub book_net: f64,
}

impl OffBook {
    /// The OFF row's lots of a pass.
    #[must_use]
    pub fn new(lots: &[Lot]) -> Self {
        let mut b = Self::default();
        let mut dups: HashSet<Key> = HashSet::new();
        for l in lots {
            b.n += 1.0;
            b.book_net += l.net;
            if l.net < 0.0 {
                b.los_n += 1.0;
                b.los_net += l.net;
            } else {
                b.win_n += 1.0;
                b.win_net += l.net;
            }
            if b.map.insert(l.key, l.net).is_some() {
                dups.insert(l.key);
            }
        }
        b.dup = dups.iter().fold(0.0, |a, _| a + 1.0);
        for k in &dups {
            b.map.remove(k);
        }
        b
    }
}

/// One cell at one pass against OFF's lots of the same pass.
#[derive(Clone, Debug, Default)]
pub struct PairStats {
    pub lots: f64,
    /// the sum of every lot's $ of the cell (its whole book, paired or not)
    pub book_net: f64,
    pub paired_n: f64,
    pub cell_net: f64,
    pub off_net: f64,
    pub better_n: f64,
    pub best_of_two: f64,
    pub win_n: f64,
    pub win_off: f64,
    pub win_cell: f64,
    pub los_n: f64,
    pub los_off: f64,
    pub los_cell: f64,
    /// the cell's holds on the paired lots, seconds
    pub holds: Vec<f64>,
}

/// The cell's lots paired with OFF's by the lot key.
#[must_use]
pub fn pair_stats(lots: &[Lot], ob: &OffBook) -> PairStats {
    let mut s = PairStats::default();
    for l in lots {
        s.lots += 1.0;
        s.book_net += l.net;
        let Some(&o) = ob.map.get(&l.key) else {
            continue;
        };
        s.paired_n += 1.0;
        s.cell_net += l.net;
        s.off_net += o;
        if l.net > o {
            s.better_n += 1.0;
        }
        s.best_of_two += l.net.max(o);
        if o < 0.0 {
            s.los_n += 1.0;
            s.los_off += o;
            s.los_cell += l.net;
        } else {
            s.win_n += 1.0;
            s.win_off += o;
            s.win_cell += l.net;
        }
        s.holds.push(l.hold_s);
    }
    s
}

impl PairStats {
    /// The value columns of [`PAIR_HEAD`] after `id` and `phase`.
    #[must_use]
    pub fn cols(&self, ob: &OffBook) -> [f64; NP] {
        let mut h = self.holds.clone();
        h.sort_by(f64::total_cmp);
        let mean = h.iter().sum::<f64>() / self.paired_n;
        let p90 = h.get(h.len() * 9 / 10).copied().unwrap_or(f64::NAN);
        [
            self.lots,
            self.paired_n,
            if ob.n > 0.0 {
                100.0 * self.paired_n / ob.n
            } else {
                f64::NAN
            },
            self.cell_net,
            self.off_net,
            self.cell_net - self.off_net,
            self.better_n,
            self.best_of_two,
            self.win_n,
            self.win_off,
            self.win_cell,
            self.win_cell - self.win_off,
            self.los_n,
            self.los_off,
            self.los_cell,
            self.los_cell - self.los_off,
            mean,
            median(&h),
            p90,
            ob.win_n,
            ob.win_net,
            ob.los_n,
            ob.los_net,
            self.book_net,
            self.book_net - ob.book_net,
        ]
    }
}

fn at(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(f64::NAN)
}

/// The median of the values that are known.
fn med_known(v: &[f64]) -> f64 {
    let k: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    median(&k)
}

fn fmt(x: f64, d: usize) -> String {
    if x.is_nan() {
        "nan".to_string()
    } else {
        fmt_f(x, d)
    }
}

fn push_row(out: &mut String, id: u32, phase: &str, c: &[f64; NP]) {
    let _ = write!(out, "{id}\t{phase}");
    for (x, d) in c.iter().zip(DEC) {
        let _ = write!(out, "\t{}", fmt(*x, d));
    }
    out.push('\n');
}

/// `pairs-<host>.tsv` and the gate lines: every cell of `ids` at every pass `(phase, lots by cell)`, then its median over the phases.
#[must_use]
pub fn pairs_tsv(
    ids: &[u32],
    off_id: u32,
    passes: &[(i64, &HashMap<u32, Vec<Lot>>)],
) -> (String, String) {
    let mut t = String::from(PAIR_HEAD);
    t.push('\n');
    let mut g = String::new();
    let books: Vec<OffBook> = passes
        .iter()
        .map(|(ph, f)| {
            let ob = OffBook::new(f.get(&off_id).map_or(&[][..], Vec::as_slice));
            let _ = writeln!(
                g,
                "pairs p{ph}: OFF lots {} (winners {} / {} $, losers {} / {} $), duplicate keys left out of the pairing {}",
                fmt(ob.n, 0),
                fmt(ob.win_n, 0),
                fmt(ob.win_net, 2),
                fmt(ob.los_n, 0),
                fmt(ob.los_net, 2),
                fmt(ob.dup, 0)
            );
            ob
        })
        .collect();
    for &id in ids {
        let mut by_phase: Vec<[f64; NP]> = Vec::new();
        for ((ph, f), ob) in passes.iter().zip(&books) {
            let lots = f.get(&id).map_or(&[][..], Vec::as_slice);
            let c = pair_stats(lots, ob).cols(ob);
            push_row(&mut t, id, &format!("p{ph}"), &c);
            by_phase.push(c);
        }
        let mut m = [f64::NAN; NP];
        for (j, x) in m.iter_mut().enumerate() {
            let col: Vec<f64> = by_phase.iter().map(|c| at(c, j)).collect();
            *x = med_known(&col);
        }
        push_row(&mut t, id, "med", &m);
    }
    (t, g)
}
