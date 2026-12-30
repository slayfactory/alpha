//! H-621 (`kb/task/TK-1125/post-only.md`): the four versions of the stick strategy on one 500 $ deposit, what changed by lots against the
//! stored rule, and the lots now filled in the flight.
//! Owner: «меня интересует всегда просадка и риск ревард» · «либо не входили с лимитками там, где палка ещё летит».

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{Context, Result};

use super::super::read::Cell;
use super::super::Args;
use super::{Row, Take, LIVE};
use crate::bgrid::quote::pictures;
use crate::riskset::lots::{Lot, DAY_MS, HOUR_MS};
use crate::riskset::money::Trade;

pub(super) fn versions() -> [Row; 6] {
    let near = Row {
        name: "2 near limit",
        near: true,
        ..LIVE
    };
    let still = Row {
        name: "3 + still long",
        still: true,
        ..near
    };
    let set = Row {
        name: "4 + risk set, stop limit, take none",
        take: Take::Risk,
        part: 0.0,
        risk: true,
        size: true,
        stop: true,
        ..still
    };
    [
        Row {
            name: "1 base",
            ..LIVE
        },
        near,
        still,
        set,
        Row {
            name: "4 + take a third",
            part: 1.0 / 3.0,
            ..set
        },
        Row {
            name: "4 + take half",
            part: 0.5,
            ..set
        },
    ]
}

/// Version 4 with a third off, the base of the second orders' rows.
pub(super) fn third() -> Row {
    versions()[4]
}
