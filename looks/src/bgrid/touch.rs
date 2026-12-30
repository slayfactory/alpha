//! The touch test (`bounce-grid.md`): live's orders the strict rule left unfilled although the price stood exactly at them after their
//! arrival; the takers' $ at that price, the $ resting there ahead of us in the stored book, and live's row under three rules.
//! A touch fill takes its exit from the near limit's lot on the same blow (no engine runs): the entry moves to live's price.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::store::{self, LevelAsk, Stored};
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{anyhow, Context, Result};

use super::load::{self, day_of, fine, ticks, Book, Cell, Part, DAY_MS};
use super::near::{month, orders, Order};
use super::rows::{band, coin_days, deal, lot_of, stats, Dealt};
use super::Args;
use crate::riskset::lots::Lot;

#[cfg(test)]
mod tests;

pub(super) type Lots<'a> = HashMap<(u32, &'a str, i8, i64), &'a Part>;
