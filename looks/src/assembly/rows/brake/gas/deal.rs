//! One grid's 500 $ deposit dealt with a size that depends on the fall of its closed $, at any multiple of version 4's order.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::sync::OnceLock;

use sitecount::brake::{Brake, Form};
use sitecount::count::{alone, count, Lot as Book};

use crate::assembly::rows::{Prep, CAP};
use crate::exit_ahead::orders::DEPOSIT;
use crate::riskset::money::taking;

/// Sizes are priced on this step of the multiple.
pub const STEP: f64 = 0.01;
/// The largest multiple priced.
const TOP: f64 = 4.0;
/// The take's and the limit at the stop's share of each print (`size-plan.md`).
const SLICE: f64 = 0.10;
/// The share of the $ printed beyond our price an order may take.
const SHARE: f64 = 0.10;

/// Closed pieces: (ms, $ freed, $ result).
pub type Pieces = Vec<(i64, f64, f64)>;

/// An order priced at one multiple: its $ as filled and its pieces.
pub struct Priced {
    pub size: f64,
    pub pieces: Pieces,
}

/// One lot of the book: what it takes to price it at any size.
pub struct Item<'a> {
    pub prep: &'a Prep,
    /// the counter's view of it: the book at the exit, the prints; none = sold at the stored price at any size
    pub book: Option<Book>,
    pub send: i64,
    pub t_in: i64,
    pub long: bool,
    /// the coin and side of a lot of a mixed deposit; 0 = nothing is held apart
    pub key: u32,
    pub stick: bool,
    /// version 4's order, $
    pub base: f64,
    /// what the size by stop + slip makes of it, a multiple
    pub slip: f64,
    /// the multiples already priced
    pub at: Vec<OnceLock<Box<Priced>>>,
}

fn level(g: f64) -> usize {
    let n = (g / STEP).round().clamp(0.0, TOP / STEP);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let n = n as usize;
    n
}

/// The multiple of `level`.
fn multiple(n: usize) -> f64 {
    count(n) * STEP
}

impl<'a> Item<'a> {
    pub fn new(prep: &'a Prep, book: Option<Book>, key: u32, stick: bool) -> Self {
        let mut at = Vec::new();
        at.resize_with(level(TOP) + 1, OnceLock::new);
        Item {
            prep,
            book,
            send: prep.lot.send(),
            t_in: prep.lot.t_in,
            long: prep.lot.sd > 0,
            key,
            stick,
            base: prep.size.min(CAP),
            slip: 1.0,
            at,
        }
    }

    /// The stored run's pieces of an order of `size` $.
    fn stored(&self, size: f64) -> Pieces {
        let p = self.prep;
        let t = match &p.take {
            Some((price, share, quals)) => {
                taking(&p.lot, size, *price, *share, quals.iter().copied())
            }
            None => taking(&p.lot, size, p.lot.p_in, 0.0, std::iter::empty()),
        };
        t.pieces.iter().map(|x| (x.t, x.freed, x.pnl)).collect()
    }

    /// $ result per $ of an order of `size` $ by the counter's walk of the book.
    fn per_usd(&self, book: &Book, size: f64) -> f64 {
        let Some(body) = &book.body else { return 0.0 };
        let others = body.others * size / self.base;
        let half = self.prep.take.as_ref().map_or(0.0, |t| t.1);
        alone(book, size, others, half, SLICE)
            .iter()
            .map(|p| p.2)
            .sum::<f64>()
            / size
    }

    /// $ of the order asked at `g` times version 4's that the tape could have filled.
    fn filled(&self, g: f64) -> f64 {
        let asked = g * self.base;
        if g <= 1.0 {
            return asked;
        }
        let cap = self.book.as_ref().map_or(self.base, |b| {
            let scale = b.body.as_ref().map_or(1.0, |x| x.scale);
            (b.usd * scale).min(SHARE * b.past)
        });
        asked.min(cap).max(self.base)
    }

    /// What a larger order than version 4's meets, for `alpha-rows`' table: the most $ the tape could fill, and the walk of
    /// the book ($ per $) at `sizes` up to there and one size over. None = sold at the stored price at any size.
    pub fn walk(&self, sizes: &[f64]) -> Option<(f64, Vec<(f64, f64)>)> {
        let book = self.book.as_ref()?;
        let scale = book.body.as_ref().map_or(1.0, |x| x.scale);
        let cap = (book.usd * scale).min(SHARE * book.past);
        if book.body.is_none() {
            return Some((cap, Vec::new()));
        }
        let top = cap.max(self.base);
        let mut at: Vec<f64> = sizes
            .iter()
            .copied()
            .filter(|&s| s <= top + 250.0)
            .collect();
        at.extend([self.base, top]);
        at.sort_by(f64::total_cmp);
        at.dedup();
        Some((
            cap,
            at.into_iter().map(|s| (s, self.per_usd(book, s))).collect(),
        ))
    }

    /// The order at `g` times version 4's, at most `cap` $.
    pub fn priced_under(&self, g: f64, cap: f64) -> Option<&Priced> {
        let p = self.priced(level(g))?;
        if p.size <= cap + 1e-9 {
            return Some(p);
        }
        // the step below the ceiling, so that the order is never over it
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let under = (cap / self.base / STEP).floor().max(0.0) as usize;
        self.priced(under.min(level(g)))
    }

    /// The order at the multiple of step `n`.
    fn priced(&self, n: usize) -> Option<&Priced> {
        let slot = self.at.get(n)?;
        Some(&**slot.get_or_init(|| {
            let size = self.filled(multiple(n));
            let mut pieces = self.stored(size);
            // the larger order walks the book further: what the counter charges it above version 4's size
            if size > self.base + 1e-9 {
                if let Some(book) = &self.book {
                    let worse = self.per_usd(book, size) - self.per_usd(book, self.base);
                    if let Some(last) = pieces.iter_mut().max_by_key(|p| p.0) {
                        last.2 += size * worse;
                    }
                }
            }
            Box::new(Priced { size, pieces })
        }))
    }
}

/// What the deposit does with its next order.
#[derive(Clone, Copy, Debug)]
pub struct Rule<'a> {
    pub form: Form,
    /// the multiple while the fall is under `under`
    pub k: f64,
    /// a share of the deposit; infinite = everywhere the brake is off
    pub under: f64,
    /// all profit back until the deposit is twice the start, then fixed; a loss under the start shrinks it
    pub compound: bool,
    /// the random control: the lots enlarged, by place, in place of the state
    pub chosen: Option<&'a [bool]>,
    /// the most an order of the sticks and of version 4 may be, $
    pub cap_stick: f64,
    pub cap_own: f64,
    /// each order sized by its stop + the mean slip
    pub by_slip: bool,
}

/// A side's $ and largest fall of the closed path.
#[derive(Clone, Copy, Default)]
pub struct Path {
    pub usd: f64,
    top: f64,
    pub fall: f64,
    /// the fall as a share of the start + the peak it fell from, the largest
    pub of_top: f64,
}

impl Path {
    fn add(&mut self, pnl: f64) {
        self.usd += pnl;
        self.top = self.top.max(self.usd);
        self.fall = self.fall.max(self.top - self.usd);
        self.of_top = self
            .of_top
            .max((self.top - self.usd) / (DEPOSIT + self.top));
    }
}

/// One lot as the deposit took it.
#[derive(Clone, Copy)]
pub struct Took {
    pub at: usize,
    /// the multiple asked
    pub g: f64,
    /// the multiple of the compounding alone
    pub grown: f64,
    pub size: f64,
    pub pnl: f64,
    /// when its last piece closed
    pub out: i64,
}

#[derive(Default)]
pub struct Dealt {
    /// all, long, short
    pub sides: [Path; 3],
    pub took: Vec<Took>,
    /// the most $ out at once
    pub most_out: f64,
}

#[derive(PartialEq)]
struct At {
    t: i64,
    pnl: f64,
    work: f64,
    long: bool,
}

impl Eq for At {}

impl PartialOrd for At {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for At {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.t.cmp(&o.t).then_with(|| self.pnl.total_cmp(&o.pnl))
    }
}

/// Deals the lots `(place, shift ms)` in the order given (by fill). An order's size is set by what had closed at its send.
/// `record` keeps the lots taken.
pub fn deal(
    all: &[Item<'_>],
    order: impl Iterator<Item = (usize, i64)>,
    rule: &Rule<'_>,
    record: bool,
) -> Dealt {
    let mut out = Dealt::default();
    let mut brake = Brake::default();
    // the state and the closed $ after each closed piece, in time order
    let mut states: Vec<(i64, Brake, f64)> = Vec::new();
    let mut waiting: BinaryHeap<Reverse<At>> = BinaryHeap::new();
    let mut closed = 0.0;
    // (ms, $ of version 4's size that hold the deposit, $ really out)
    let mut held: Vec<(i64, f64, f64)> = Vec::new();
    // a coin and side: the ends of the open lot of the sticks and of version 4's
    let mut apart: HashMap<u32, (i64, i64)> = HashMap::new();
    let close = |a: At, out: &mut Dealt| {
        let [all, long, short] = &mut out.sides;
        all.add(a.pnl);
        if a.long { long } else { short }.add(a.pnl);
    };
    for (i, shift) in order {
        let Some(l) = all.get(i) else {
            continue;
        };
        let send = l.send + shift;
        while waiting.peek().is_some_and(|a| a.0.t <= send) {
            let Some(Reverse(a)) = waiting.pop() else {
                break;
            };
            brake.closed(&rule.form, a.pnl, a.work);
            closed += a.pnl;
            states.push((a.t, brake, closed));
            close(a, &mut out);
        }
        let at = states.partition_point(|s| s.0 <= send);
        let (state, usd) = at
            .checked_sub(1)
            .and_then(|i| states.get(i))
            .map_or((Brake::default(), 0.0), |s| (s.1, s.2));
        let grown = if rule.compound {
            (DEPOSIT + usd).clamp(0.0, 2.0 * DEPOSIT) / DEPOSIT
        } else {
            1.0
        };
        let braked = state.size();
        let large = match rule.chosen {
            Some(c) => c.get(i).copied().unwrap_or(false),
            None => state.peak - state.sum < rule.under - 1e-9,
        };
        let g = if braked < 1.0 {
            braked
        } else if large {
            rule.k
        } else {
            1.0
        };
        let work = DEPOSIT * grown;
        let slip = if rule.by_slip { l.slip } else { 1.0 };
        let cap = if l.stick {
            rule.cap_stick
        } else {
            rule.cap_own
        };
        let Some(p) = l.priced_under(g * grown * slip, cap) else {
            continue;
        };
        if p.size <= 1e-9 {
            continue;
        }
        let t_in = l.t_in + shift;
        held.retain(|h| h.0 > t_in);
        let ends = apart.get(&l.key).copied();
        if ends.is_some_and(|(stick, own)| stick > t_in || (l.stick && own > t_in)) {
            continue;
        }
        // the deposit admits a lot as the ruler does: by version 4's size (the brake's share of it), the larger part beside; a
        // lot made smaller holds what it is
        let admit = (l.base * g.min(1.0) * grown).min(p.size);
        if held.iter().map(|h| h.1).sum::<f64>() + admit > work + 1e-9 {
            continue;
        }
        let end = p.pieces.iter().map(|x| x.0 + shift).max().unwrap_or(t_in);
        if l.key != 0 {
            let e = apart.entry(l.key).or_insert((i64::MIN, i64::MIN));
            let mine = if l.stick { &mut e.0 } else { &mut e.1 };
            *mine = (*mine).max(end);
        }
        let mut pnl = 0.0;
        for &(t, freed, x) in &p.pieces {
            pnl += x;
            held.push((t + shift, freed * admit / p.size, freed));
            waiting.push(Reverse(At {
                t: t + shift,
                pnl: x,
                work,
                long: l.long,
            }));
        }
        out.most_out = out.most_out.max(held.iter().map(|h| h.2).sum());
        if record {
            out.took.push(Took {
                at: i,
                g,
                grown,
                size: p.size,
                pnl,
                out: end,
            });
        }
    }
    while let Some(Reverse(a)) = waiting.pop() {
        close(a, &mut out);
    }
    out
}
