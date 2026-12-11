//! TK-999 (`sre`): the re-entry bookkeeping of the portfolio `Book` — `srm = 1`: a level left by the stuck-position rule is released once, within 60 min, and never twice;
//! `srm = 0`: the level stays spent and the re-entry signal at the entry line has its own portfolio checks (`reject_re`).

use super::*;
use crate::breakout::params::Params;

const KEY: u64 = (3 << 32) | 7;
const MIN: i64 = 60_000;

/// `srm = 1`: the released-level way.
fn port(sre: u8) -> PortCfg {
    let mut p = Params::base().port;
    p.sre = sre;
    p.srm = 1;
    p
}

/// `srm = 0` (default): the re-entry at the entry line.
fn port_line(sre: u8) -> PortCfg {
    let mut p = Params::base().port;
    p.sre = sre;
    p
}

/// A book with one position of the level `KEY` that exits at `exit_ms` by `kind`; the level is consumed at the entry (`reentry = 0`), `attempts` attempts were made.
fn closed(pc: &PortCfg, kind: ExitKind, attempts: u8, exit_ms: i64) -> Book {
    let mut b = Book::new(1);
    b.consumed.insert(KEY);
    b.attempts.insert(KEY, attempts);
    b.busy[0] = true;
    b.open.push(Open {
        exit_ms,
        sym: 0,
        key: KEY,
        kind,
        hold: false,
    });
    b.close_due(exit_ms, pc);
    b
}

#[test]
fn sre_1_releases_the_level_once_within_sixty_minutes() {
    let pc = port(1);
    let x = 10 * MIN;
    let b = closed(&pc, ExitKind::StuckBusy, 1, x);
    assert!(!b.consumed.contains(&KEY), "released");
    assert_eq!(b.sre_until.get(&KEY), Some(&(x + 60 * MIN)));
    assert!(!b.busy[0], "the coin is free");
    // the cooldown after any exit stays: a signal within `cool_min` is the cooldown rejection, the level is still alive
    assert_eq!(b.reject(0, KEY, x + MIN, &pc), Some(2));
    assert_eq!(
        b.reject(0, KEY, x + 5 * MIN, &pc),
        None,
        "the re-entry is allowed after the cooldown"
    );
    assert_eq!(
        b.reject(0, KEY, x + 60 * MIN, &pc),
        None,
        "the deadline itself is inside"
    );
    assert_eq!(
        b.reject(0, KEY, x + 60 * MIN + 1, &pc),
        Some(0),
        "later than the deadline: level consumed"
    );
}

#[test]
fn the_second_stuck_exit_does_not_release_the_level_again() {
    let pc = port(2);
    let b = closed(&pc, ExitKind::StuckBusy, 2, 10 * MIN);
    assert!(b.consumed.contains(&KEY), "no third entry");
    assert!(b.sre_until.is_empty());
    assert_eq!(b.reject(0, KEY, 20 * MIN, &pc), Some(0));
}

#[test]
fn sre_0_and_other_exit_kinds_leave_the_level_consumed() {
    let b = closed(&port(0), ExitKind::StuckBusy, 1, 10 * MIN);
    assert!(b.consumed.contains(&KEY) && b.sre_until.is_empty());
    for kind in [
        ExitKind::HardStop,
        ExitKind::Takes,
        ExitKind::TimeExit,
        ExitKind::Forced,
    ] {
        let b = closed(&port(1), kind, 1, 10 * MIN);
        assert!(
            b.consumed.contains(&KEY),
            "{kind:?} does not release the level"
        );
        assert!(b.sre_until.is_empty());
    }
}

#[test]
fn a_stuck_exit_is_not_a_hard_stop_for_the_series_and_the_pauses() {
    let pc = port(1);
    let mut b = Book::new(1);
    b.streak[0] = 2;
    b.consumed.insert(KEY);
    b.attempts.insert(KEY, 1);
    b.open.push(Open {
        exit_ms: 10 * MIN,
        sym: 0,
        key: KEY,
        kind: ExitKind::StuckBusy,
        hold: false,
    });
    b.close_due(10 * MIN, &pc);
    assert_eq!(
        b.streak[0], 0,
        "a non-stop exit ends the series of stops, as any other"
    );
    assert!(b.gstops.is_empty());
    assert_eq!((b.cpause_until[0], b.gpause_until), (0, 0));
    assert_eq!(
        b.cool_until[0],
        10 * MIN + 5 * MIN,
        "the cooldown c = 5 min stays"
    );
}

#[test]
fn a_hard_stop_still_counts_as_one() {
    let pc = port(1);
    let b = closed(&pc, ExitKind::HardStop, 1, 10 * MIN);
    assert_eq!(b.streak[0], 1);
    assert_eq!(b.gstops.len(), 1);
}

#[test]
fn srm_0_keeps_the_level_spent_and_the_re_entry_signal_skips_only_the_level_and_the_cooldown() {
    let pc = port_line(1);
    let x = 10 * MIN;
    let mut b = closed(&pc, ExitKind::StuckBusy, 1, x);
    assert!(
        b.consumed.contains(&KEY) && b.sre_until.is_empty(),
        "no release: the level is spent for the engine's own later signals"
    );
    // an ordinary later signal of the level: level spent (not the cooldown)
    assert_eq!(b.reject(0, KEY, x + 10_000, &pc), Some(0));
    // the re-entry signal 10 s after the exit: no cooldown, no «level spent»
    assert_eq!(b.reject_re(0, x + 10_000, &pc), None);
    // the other portfolio checks hold for it
    b.busy[0] = true;
    assert_eq!(b.reject_re(0, x + 10_000, &pc), Some(1), "the coin is busy");
    b.busy[0] = false;
    b.cpause_until[0] = x + MIN;
    assert_eq!(
        b.reject_re(0, x + 10_000, &pc),
        Some(2),
        "the coin pause of a stop series"
    );
    b.cpause_until[0] = 0;
    b.gpause_until = x + MIN;
    assert_eq!(b.reject_re(0, x + 10_000, &pc), Some(3), "the common pause");
    b.gpause_until = 0;
    b.open = (0..pc.p)
        .map(|_| Open {
            exit_ms: x + 2 * MIN,
            sym: 0,
            key: 0,
            kind: ExitKind::Takes,
            hold: false,
        })
        .collect();
    assert_eq!(b.reject_re(0, x + 10_000, &pc), Some(4), "no places");
}
