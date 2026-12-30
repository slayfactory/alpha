//! Whether a blow is a repeated one (`kb/task/TK-1125/new-days-freeze.md` § 3): what the study readers still take from the look at new days.

use crate::wickentry::book::meta::calm::blew;

/// § 3: a move of 4 % from 600 s to 1.5 s before the blow makes it a repeated one.
const MOVE_4: f64 = 4.0;
const REPEAT_FROM_MS: i64 = 600_000;
const REPEAT_TO_MS: i64 = 1_500;

/// § 3 word 3: whether the blow of `t0` is a repeated one - a move of 4 % from 600 s to 1.5 s before it (`t` ms, `p` e8).
pub fn repeated(t: &[i64], p: &[i64], t0: i64) -> bool {
    blew(t, p, t0 - REPEAT_FROM_MS, t0 - REPEAT_TO_MS, MOVE_4)
}
