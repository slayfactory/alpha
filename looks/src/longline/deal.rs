//! A rule's lots in one 500 $ deposit a grid (or one a side).

use super::Info;
use crate::riskset::lots::Lot;

/// Which lots outside the list the long takes too.
#[derive(Clone, Copy, PartialEq)]
pub enum Extra {
    None,
    /// the minute closes of a window before the stick (its place in `still::WINDOWS`) within this
    Still(usize, f64),
}

/// K: a coin the exchange coarsened keeps its old step, read at the blow or by the days before alone; `Carried` adds the coarsenings of
/// the earlier range.
#[derive(Clone, Copy, PartialEq)]
pub enum Memory {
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
    /// coins no lot is taken on
    pub banned: Vec<String>,
    /// fills inside these spans of ms are out of every lot
    pub out: Vec<(i64, i64)>,
    /// the lots outside the list alone
    pub alone: bool,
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
        banned: Vec::new(),
        out: Vec::new(),
        alone: false,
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
            let [.., eve_old] = i.k;
            match m {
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
}
