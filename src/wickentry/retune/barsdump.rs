//! TK-1125 site (the MACD combo trades): `--dump-bars` of `retune run --dump-fills`. The 0.25-s series the MACD exit reads (`macd.rs`: the close of a bar = its last print, a silent bar repeats the close, EMA `e += 2 / (n + 1) (x - e)` from the first close of the warm-up)
//! around the lots of a book: per (position, window run) ONE stretch from `PRE_MS` before the position's first entry to `POST_MS` after its last exit, with the numbers of every bar: close, macd, signal, hist. The page draws the histogram under the price of a lot;
//! the lot's own slice is a cut of the stretch (the lots of one position share the series: the same tape, the same periods, the EMAs differ by less than e^-70 after the warm-up, `warm_start_equals_the_full_tape`).
//! Nothing is computed by the page: the numbers are the engine's own `MacdState`, the cell's own periods and bucket offset (a cell without a signal exit carries the default 2 / 39 / 15 on the epoch grid).

use std::fmt::Write as _;

use crate::wickentry::engine::Fill;
use crate::wickentry::macd::{bar_end, bar_of, each_bar, warm_start, MacdCfg, MacdState};
use crate::wickentry::run::TapeWin;

/// The stretch starts this long before the first entry and ends this long after the last exit, ms.
pub(super) const PRE_MS: i64 = 60_000;
pub(super) const POST_MS: i64 = 60_000;

/// One bar: the close and the three numbers of the MACD.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct BarRow {
    pub(super) close: f64,
    pub(super) macd: f64,
    pub(super) signal: f64,
    pub(super) hist: f64,
}

/// The series of one position inside one window run, keyed like the lots (`job`, `coin`, `pos`, `win_d`); `bar0_ms` = the start of the first bar, the bars are contiguous, `BUCKET_MS` apart.
#[derive(Clone, Debug)]
pub(super) struct BarsPart {
    pub(super) job: usize,
    pub(super) coin: u16,
    pub(super) pos: u32,
    pub(super) win_d: i64,
    pub(super) bar0_ms: i64,
    pub(super) fast: u32,
    pub(super) slow: u32,
    pub(super) sig: u32,
    pub(super) off_ms: i64,
    /// the stop's grace window of the cell, ms (0 = the cell has none)
    pub(super) grace_ms: i64,
    pub(super) rows: Vec<BarRow>,
}

/// The bars of the tape (`t`, `p`) from the one holding `lo_ms` to the one holding `hi_ms`, with the MACD of `cfg` warmed up from `cfg.warm_buckets()` bars before the first of them. `None` when the tape holds no bar of the stretch.
/// A bar is in only once a later print proves it over (the engine's rule), so the tail of the tape's last bar is never emitted. Returns `(start of the first bar, rows)`.
pub(super) fn series(
    t: &[i64],
    p: &[f64],
    cfg: &MacdCfg,
    lo_ms: i64,
    hi_ms: i64,
) -> Option<(i64, Vec<BarRow>)> {
    let off = cfg.off_ms;
    let (b_lo, b_hi) = (
        bar_of(lo_ms, off, cfg.bar_ms),
        bar_of(hi_ms, off, cfg.bar_ms),
    );
    let k0 = warm_start(t, b_lo, cfg);
    let k_end = t
        .partition_point(|&v| v < bar_end(b_hi, off, cfg.bar_ms))
        .min(t.len().checked_sub(1)?);
    let mut st = MacdState::new(cfg.fast, cfg.slow, cfg.sig);
    let mut rows: Vec<BarRow> = Vec::new();
    let mut first: Option<i64> = None;
    each_bar(
        t,
        p,
        off,
        cfg.bar_ms,
        k0,
        k_end,
        |gb, close, _k, _silent| {
            let (macd, signal, hist) = st.push_full(close);
            if gb > b_hi {
                return true;
            }
            if gb >= b_lo {
                first.get_or_insert(gb);
                rows.push(BarRow {
                    close,
                    macd,
                    signal,
                    hist,
                });
            }
            false
        },
    );
    let g0 = first?;
    Some((g0 * cfg.bar_ms + off, rows))
}

/// The stretches of one (cell, window run): the lots with the number of the position each belongs to -> one `BarsPart` per position, from `PRE_MS` before its first entry to `POST_MS` after its last exit. `key` = (job, coin, window start).
pub(super) fn bars_parts<'a>(
    lots: impl Iterator<Item = (&'a Fill, &'a u32)>,
    tw: &TapeWin,
    cfg: &MacdCfg,
    key: (usize, u16, i64),
) -> Vec<BarsPart> {
    let mut span: Vec<(u32, i64, i64)> = Vec::new();
    for (f, &pos) in lots {
        match span.iter_mut().find(|b| b.0 == pos) {
            Some(b) => {
                b.1 = b.1.min(f.t_in);
                b.2 = b.2.max(f.t_out);
            }
            None => span.push((pos, f.t_in, f.t_out)),
        }
    }
    span.into_iter()
        .filter_map(|(pos, lo, hi)| {
            let (bar0_ms, rows) = series(&tw.t, &tw.p, cfg, lo - PRE_MS, hi + POST_MS)?;
            Some(BarsPart {
                job: key.0,
                coin: key.1,
                pos,
                win_d: key.2,
                bar0_ms,
                fast: cfg.fast,
                slow: cfg.slow,
                sig: cfg.sig,
                off_ms: cfg.off_ms,
                grace_ms: cfg.stop.grace_ms,
                rows,
            })
        })
        .collect()
}

/// The head of `bars.tsv`: one line per (position, window run); the four series are comma lists of `n` numbers (the close as the engine prints it, macd / signal / hist rounded to 7 significant digits); bar `k` starts at `bar0_ms + k * 250`.
pub(super) const BARS_HEAD: &str = "cell\tphase\tjob\tep\tcoin\tpos\twin_d_ms\tbar0_ms\tn\tfast\tslow\tsig\toff_ms\tgrace_ms\tclose\tmacd\tsignal\thist\n";

/// One line of `bars.tsv` (`prefix` = `cell\tphase\tjob\tep\tcoin\tpos`, written by the caller).
pub(super) fn line(prefix: &str, b: &BarsPart, out: &mut String) {
    let _ = write!(
        out,
        "{prefix}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t",
        b.win_d,
        b.bar0_ms,
        b.rows.len(),
        b.fast,
        b.slow,
        b.sig,
        b.off_ms,
        b.grace_ms
    );
    let col = |out: &mut String, f: &dyn Fn(&BarRow) -> String| {
        for (i, r) in b.rows.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&f(r));
        }
    };
    col(out, &|r| format!("{}", r.close));
    out.push('\t');
    col(out, &|r| format!("{:.6e}", r.macd));
    out.push('\t');
    col(out, &|r| format!("{:.6e}", r.signal));
    out.push('\t');
    col(out, &|r| format!("{:.6e}", r.hist));
    out.push('\n');
}
