//! The log of the bot's programs: stderr. A line that cannot be written is dropped and counted - never a panic, as `eprintln!` would
//! be on a full disk.

use std::fmt::Arguments;
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};

static LOST: AtomicU64 = AtomicU64::new(0);

/// Lines this process could not write; the next line that goes through names the count.
pub fn lost() -> u64 {
    LOST.load(Ordering::Relaxed)
}

/// One line; [`crate::say!`] is its short form.
pub fn line(what: Arguments<'_>) {
    let mut to = std::io::stderr().lock();
    let written = match lost() {
        0 => writeln!(to, "{what}"),
        n => writeln!(to, "{what} [{n} lines lost before]"),
    };
    if written.is_err() {
        LOST.fetch_add(1, Ordering::Relaxed);
    }
}

/// `eprintln!` that cannot panic.
#[macro_export]
macro_rules! say {
    ($($t:tt)*) => {
        $crate::say::line(format_args!($($t)*))
    };
}
