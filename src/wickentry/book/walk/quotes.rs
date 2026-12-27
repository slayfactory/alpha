//! What a walked price is made of, a row an exit (TK-1125, the site's countings by size): the book at the moment, the tape's cap (the
//! last print) and our own side's, and the first book after the moment for an order past the last band. `through_tape`,
//! `priced_beyond` and `price` of these give the walk's price of an order of any size.

use std::collections::HashMap;
use std::fmt::Write as _;

use anyhow::Result;

use super::{Args, Book, Books, Lot};

/// The first book past each (coin, moment).
type After = HashMap<(String, i64), (i64, Book)>;

pub(super) fn head() -> String {
    let mut out = String::from(
        "kind\tcell\tphase\tjob\tcoin\tpos\tlot\tsd\tt_in_ms\tmoment\tage\ttop\tdepth\tcap\town\tafter_top\tafter_depth\n",
    );
    out.reserve(1 << 20);
    out
}

/// The side an order of `sd` walks: (its best price, its bands), the bands joined by commas.
fn side(book: &Book, sd: i8) -> (f64, String) {
    let (top, depth) = if sd > 0 {
        (book.bid, &book.b)
    } else {
        (book.ask, &book.a)
    };
    let joined: Vec<String> = depth.iter().map(f64::to_string).collect();
    (top, joined.join(","))
}

fn or_empty(x: Option<f64>) -> String {
    x.map_or_else(String::new, |v| v.to_string())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn write(
    out: &mut String,
    kind: &str,
    lots: &[Lot],
    books: &Books,
    caps: &[Option<f64>],
    own: &[Option<f64>],
    after: Option<&After>,
    args: &Args,
) -> Result<()> {
    for (i, l) in lots.iter().enumerate() {
        if l.maker_exit() || l.zero_leg() {
            continue;
        }
        let moment = l.t_out + args.exit_add_ms;
        let Some(book) = books
            .get(&l.coin)
            .and_then(|m| m.get(&moment))
            .and_then(Option::as_ref)
        else {
            continue;
        };
        let (top, depth) = side(book, l.sd);
        let next = after
            .and_then(|a| a.get(&(l.coin.clone(), moment)))
            .map(|(_, b)| side(b, l.sd));
        let (after_top, after_depth) = next.map_or_else(
            || (String::new(), String::new()),
            |(t, d)| (t.to_string(), d),
        );
        writeln!(
            out,
            "{kind}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{moment}\t{}\t{top}\t{depth}\t{}\t{}\t{after_top}\t{after_depth}",
            l.cell,
            l.phase,
            l.job,
            l.coin,
            l.pos,
            l.lot,
            l.sd,
            l.t_in,
            book.age,
            or_empty(caps.get(i).copied().flatten()),
            or_empty(own.get(i).copied().flatten()),
        )?;
    }
    Ok(())
}
