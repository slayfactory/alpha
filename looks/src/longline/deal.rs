//! A rule's lots in one 500 $ deposit a grid (or one a side).

use std::collections::HashSet;

use super::{Info, Study};
use crate::riskset::lots::Lot;
use crate::riskset::money::{granted_capped, trade, Trade};

/// The border of «quiet» as planned: the day before's range under 20 %.
pub const QUIET: f64 = 0.20;

/// Which lots outside the list the long takes too.
#[derive(Clone, Copy, PartialEq)]
pub enum Extra {
    None,
    /// the day before's range under this
    Range(f64),
    /// the day before's $ under this
    Vol(f64),
    All,
    /// the minute closes of a window before the stick (its place in `still::WINDOWS`) within this
    Still(usize, f64),
}

/// K: a coin the exchange coarsened keeps its old step, read at the blow or by the days before alone; `Carried` adds the coarsenings of
/// the earlier range.
#[derive(Clone, Copy, PartialEq)]
pub enum Memory {
    Blow,
    Evening,
    BlowCarried,
    EveningCarried,
}

#[derive(Clone)]
pub struct Rule {
    /// the list is K's, not the live step's
    pub kept: Option<Memory>,
    pub long: bool,
    pub short: bool,
    pub extra: Extra,
    /// outside the list, short, range under this (beside, for the why)
    pub quiet_short: Option<f64>,
    pub z: bool,
    pub take: bool,
    /// lots outside the list open at once
    pub cap: usize,
    /// $ a lot outside the list at most
    pub size: Option<f64>,
    /// a lot outside the list pays its exit's cost twice
    pub twice: bool,
    /// coins no lot is taken on
    pub banned: Vec<String>,
    /// fills inside these spans of ms are out of every lot
    pub out: Vec<(i64, i64)>,
    /// the lots outside the list alone
    pub alone: bool,
    /// the take of half on the list's lots alone
    pub half_list: bool,
    /// a list lot's size x min(1, this over its 4-hour range); `long_only` = a long's alone
    pub shrink: Option<f64>,
    pub long_only: bool,
    /// the still line without the coins that have no minute bar
    pub bars_only: bool,
}

impl Rule {
    pub const LIVE: Rule = Rule {
        kept: None,
        long: true,
        short: true,
        extra: Extra::None,
        quiet_short: None,
        z: false,
        take: false,
        cap: usize::MAX,
        size: None,
        twice: false,
        banned: Vec::new(),
        out: Vec::new(),
        alone: false,
        half_list: false,
        shrink: None,
        long_only: false,
        bars_only: false,
    };

    /// `Some(true)` = a lot outside the list, `Some(false)` = a lot of the list, `None` = not this rule's.
    pub fn class(&self, l: &Lot, i: &Info) -> Option<bool> {
        let z = !self.z || i.delay <= 10 || i.wait <= 10;
        let gone = self.banned.contains(&l.coin)
            || self.out.iter().any(|&(a, b)| (a..b).contains(&l.t_in));
        if i.broken || !z || gone {
            return None;
        }
        let listed = self.kept.map_or(l.fine, |m| {
            let [blow, eve, blow_old, eve_old] = i.k;
            match m {
                Memory::Blow => blow,
                Memory::Evening => eve,
                Memory::BlowCarried => blow_old,
                Memory::EveningCarried => eve_old,
            }
        });
        let side = if l.sd > 0 { self.long } else { self.short };
        if listed {
            return (side && !self.alone).then_some(false);
        }
        let taken = if l.sd > 0 {
            self.long
                && match self.extra {
                    Extra::None => false,
                    Extra::Range(b) => i.range.is_some_and(|r| r < b),
                    Extra::Vol(b) => i.vol.is_some_and(|v| v < b),
                    Extra::All => true,
                    Extra::Still(w, b) => {
                        !(self.bars_only && i.ticked)
                            && i.still.get(w).copied().flatten().is_some_and(|r| r < b)
                    }
                }
        } else {
            self.quiet_short
                .is_some_and(|b| i.range.is_some_and(|r| r < b))
        };
        taken.then_some(true)
    }

    /// The lots this rule changes, in a copy: the size and the cost of those outside the list.
    pub fn lots(&self, s: &Study) -> Option<Vec<Lot>> {
        if self.size.is_none() && !self.twice && self.shrink.is_none() {
            return None;
        }
        let mut out = s.cases.lots.clone();
        for (l, i) in out.iter_mut().zip(&s.info) {
            let class = self.class(l, i);
            let shrunk = class == Some(false) && !(self.long_only && l.sd < 0);
            if let (true, Some(b), Some(r)) =
                (shrunk, self.shrink, i.still.get(2).copied().flatten())
            {
                if r > b {
                    l.size *= b / r;
                }
            }
            if class != Some(true) {
                continue;
            }
            if let Some(x) = self.size {
                l.size = l.size.min(x);
            }
            if self.twice {
                l.net -= i.model - l.net;
            }
        }
        Some(out)
    }
}

pub struct Dealt<'a> {
    pub trade: Trade<'a>,
    pub extra: bool,
    /// the lot's place in the study
    pub at: usize,
}

/// The rule's trades in one deposit a grid over `lots` (the study's, or the rule's copy of them).
pub fn deal<'a>(s: &Study, rule: &Rule, lots: &'a [Lot]) -> Vec<Dealt<'a>> {
    let mut extra = HashSet::new();
    let mut all = Vec::new();
    let mut at = std::collections::HashMap::new();
    // the class is the study's lot's: a copy changes the size and the net alone
    for (k, (lot, (own, info))) in lots
        .iter()
        .zip(s.cases.lots.iter().zip(&s.info))
        .enumerate()
    {
        let Some(outside) = rule.class(own, info) else {
            continue;
        };
        let Some(t) = trade(lot, false, rule.take, 0) else {
            continue;
        };
        at.insert(std::ptr::from_ref(lot), k);
        if outside {
            extra.insert(std::ptr::from_ref(lot));
        }
        all.push(t);
    }
    let counted = |l: &Lot| extra.contains(&std::ptr::from_ref(l));
    granted_capped(all, &counted, rule.cap)
        .into_iter()
        .filter_map(|t| {
            let key = std::ptr::from_ref(t.l);
            Some(Dealt {
                at: *at.get(&key)?,
                extra: extra.contains(&key),
                trade: t,
            })
        })
        .collect()
}

/// Long and short each in a deposit of its own.
pub fn apart<'a>(s: &Study, rule: &Rule, lots: &'a [Lot]) -> Vec<Dealt<'a>> {
    let long = Rule {
        short: false,
        quiet_short: None,
        ..rule.clone()
    };
    let short = Rule {
        long: false,
        ..rule.clone()
    };
    let mut out = deal(s, &long, lots);
    out.extend(deal(s, &short, lots));
    out
}
