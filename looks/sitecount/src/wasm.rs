//! What the page calls: a feed's text in (`sc_alloc`, `sc_load`), a counting out (`sc_count`, `sc_len`) as the page's JSON
//! (`count::json`). Plain numbers and pointers, no bindings generator.

use std::cell::RefCell;

use crate::count::{deal, json, How, Money};
use crate::feed::{self, Feed};

thread_local! {
    static FEEDS: RefCell<Vec<Feed>> = const { RefCell::new(Vec::new()) };
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Room for `len` bytes of a feed's text.
#[no_mangle]
pub extern "C" fn sc_alloc(len: usize) -> *mut u8 {
    Box::into_raw(vec![0_u8; len].into_boxed_slice()).cast()
}

/// The number of the book whose text lies at `ptr`; -1 when it is not a feed. The room is freed.
///
/// # Safety
/// `ptr` and `len` must be those of one `sc_alloc(len)` not yet loaded.
#[no_mangle]
pub unsafe extern "C" fn sc_load(ptr: *mut u8, len: usize) -> i32 {
    let bytes = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let Some(book) = std::str::from_utf8(&bytes)
        .ok()
        .and_then(|t| feed::read(t).ok())
    else {
        return -1;
    };
    FEEDS.with_borrow_mut(|f| {
        f.push(book);
        i32::try_from(f.len() - 1).unwrap_or(-1)
    })
}

/// The counting of grid 0 of a loaded book. `money`: 0 fixed, 1 partial compounding with `cap` $, 2 full with `reinvest` (0 ... 1);
/// `market` 0 = the engine's fill cap alone; `half` = the share of the setting's take. Returns the text's place; `sc_len` its bytes.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn sc_count(
    book: usize,
    period: u32,
    lev: f64,
    money: u32,
    cap: f64,
    reinvest: f64,
    start: f64,
    market: f64,
    half: f64,
) -> *const u8 {
    let how = How {
        period,
        lev,
        money: match money {
            0 => Money::Fixed,
            1 => Money::Partial { cap },
            _ => Money::Full { reinvest },
        },
        start,
        half,
        market: (market > 0.0).then_some(market),
    };
    let text = FEEDS.with_borrow(|f| {
        f.get(book).map_or_else(String::new, |b| {
            json(&deal(&b.lots, &how, 0), &b.lots, &b.coins)
        })
    });
    OUT.with_borrow_mut(|o| {
        *o = text;
        o.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn sc_len() -> usize {
    OUT.with_borrow(String::len)
}
