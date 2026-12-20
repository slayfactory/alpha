//! The refusal counters of the wick strategy (TK-1125; the inventory is `docs/research/reviews/tk1125-turbo-critic-2026-12-20-code-drop-audit.md` § 3, the row ids F3, F4, G1 – G5, H2, H5, H6, R4, R5 are its rows).
//!
//! Owner: «Нужно прям доебаться я не хочу опять напороться на синтетическое говно без обоснований которое выкидывает сделки».
//! Every place of the entry path where a candidate trade silently disappears gets one plain integer counter, added on the branch that already exists (no allocation, no map, no float): the arming of the seconds
//! (`retune::driver::run_cell`), the rung scan (`scan::Scan::next_entry_cnt`), the fill chain (`engine::gen_core`). The counters change no decision: a run with and without them books the same lots bit by bit (test
//! `counters_do_not_change_the_fills`). The retune driver adds them per (cell, phase, block of the window's context) and writes them to the book after the money columns (`book-schema.md`, v3).
//!
//! Units. A *call* is one window run through one cell and phase. A *second* is one second of the window's 1-s grid. A *rung-second* is one visit of a rung scan to an armed second that holds at least one print (the scan
//! never looks at a second without a print); a rung scan that restarts inside a second (after an exit in the same second) visits it again. The counters of `Scan::next_entry_cnt` are filled on the plain scan the retune
//! uses, not on the candidate-list scan of `run.rs`.

/// Defines `Drops`, its column names (`d_<field>`), `add` and `push_strings` from one field list, so that the struct, the book header and the book row cannot disagree.
macro_rules! drops {
    ($($(#[$m:meta])* $f:ident),* $(,)?) => {
        /// One set of refusal counters; all `u64`, all additive.
        #[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
        pub struct Drops {
            $($(#[$m])* pub $f: u64,)*
        }

        /// The book columns of the counters, in the order `push_strings` writes them.
        pub const DROP_COLUMNS: &[&str] = &[$(concat!("d_", stringify!($f))),*];

        impl Drops {
            pub fn add(&mut self, o: &Drops) {
                $(self.$f += o.$f;)*
            }

            /// The values in the order of `DROP_COLUMNS`, as the book writes them.
            pub fn push_strings(&self, v: &mut Vec<String>) {
                $(v.push(self.$f.to_string());)*
            }
        }
    };
}

drops! {
    // ---- the cell on a window and phase (`retune::driver::run_cell`)
    /// calls: windows run through the cell and phase
    calls,
    /// status 5 (no armed second) split by the reason: the selector arms no second of the grid ...
    st5_sel,
    /// ... the 1-s range gate (F3) leaves none of the selector's seconds ...
    st5_rg,
    /// ... the R2 approach-share mask (F4) leaves none
    st5_sh,
    /// status 6 (R4): the per-second arrays disagree, or a table the cell needs is missing
    st6,
    /// seconds of the grid the cell's selector arms (before the range gate)
    sel_s,
    /// of them refused by the 1-s range gate `range >= k sigma`, or sigma unknown (F3)
    rg_s,
    /// of the rest refused by the R2 approach-share mask `R_short / R_long >= th`, or a zero long range (F4; R3 has no mask, so 0)
    sh_s,
    /// seconds left armed
    arm_s,
    // ---- the rung scan (`scan::Scan::next_entry_cnt`): rung-seconds refused
    /// no unit / base / sigma (thin tape: no 1-s range above 0 in the last W s) (G1)
    rs_unit,
    /// the rung is shallower than the coin's floor from the live centre (G2)
    rs_floor,
    /// the rung is farther than dmax units from the centre (G3)
    rs_depth,
    /// the last print before the second is already at or through the level (G4)
    rs_thru,
    /// the second touches the level within half a tick but no print is through it (G5)
    rs_touch,
    /// no print of the second reaches the level (the rest of the not-through seconds)
    rs_far,
    // ---- the fill chain (`engine::gen_core`)
    /// fill attempts: entry prints the scans returned
    att,
    /// refused by the target guard (the level at or beyond the centre), re-armed (H1)
    rej_target,
    /// refused by the approach-share gate at the fill (R3 only), the rung dropped (H2)
    rej_gate,
    /// refused by the one-order-per-price rule, re-armed (H3)
    rej_price,
    /// refused by the same-side cap (H4)
    rej_cap,
    /// the fill could not be walked to an exit: the rung is closed (H6)
    noexit,
    /// accepted fills (booked by the exit's block in the money columns, counted here by the window's block)
    acc,
    /// rungs dead after a gate refusal: not re-armed until the window piece ends (H2)
    dead_gate,
    /// rungs dead after a cap refusal with cap mode 0 (H4)
    dead_cap,
    /// grid seconds from a gate / cap refusal to the end of the window that the dead rungs stay closed
    dead_s,
    /// filled rungs not re-armed: re-entry off, or the exit was not at the centre (H5)
    spent,
    // ---- appended after the first v3 books (the first 26 columns keep their places): the seconds that HOLD a print, and the rung visits that find no entry
    /// of the `sel_s` seconds, those that hold at least one print: the only seconds in which an entry could have happened (a second with no print is armed or refused without any consequence for a fill)
    sel_pr,
    /// of the `rg_s` seconds refused by the range gate (F3), those that hold a print
    rg_pr,
    /// of the `sh_s` seconds refused by the R2 approach-share mask (F4), those that hold a print
    sh_pr,
    /// of the `arm_s` seconds left armed, those that hold a print
    arm_pr,
    /// rung visits that pass every gate and find no print through the level: a rung restarted inside a second by an exit in that second, or a scan started inside it, whose through print was already consumed
    rs_none,
}

/// The number of `true` in a mask, as a counter.
#[inline]
pub fn count_true(x: &[bool]) -> u64 {
    u64::try_from(x.iter().filter(|&&b| b).count()).unwrap_or(u64::MAX)
}

/// The number of `true` in a mask at the seconds that hold at least one print: `smin` is `grid::second_arrays`' lowest price per second, `+inf` for a second with no print.
#[inline]
pub fn count_true_with_print(mask: &[bool], smin: &[f64]) -> u64 {
    u64::try_from(
        mask.iter()
            .zip(smin)
            .filter(|&(&m, lo)| m && lo.is_finite())
            .count(),
    )
    .unwrap_or(u64::MAX)
}
