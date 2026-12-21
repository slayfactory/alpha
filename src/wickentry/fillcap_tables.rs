//! TK-1125 per-lot fill cap, the tables of the four MACD books (`alpha-wickentry retune fill-cap-tables`; owner words «щас делай» and «пусть супер критик перепридумает порог по ликвидности чтобы у нас не было такой ебанутой статистики и невозможной как по аке и лин»;
//! design `docs/research/reviews/tk1125-turbo-critic-2026-12-21-liquidity-bar.md` § 5 Drop basis: a partial fill, not a drop; the coin-ban row is a label).
//!
//! Input: the dump of ONE `retune run --dump-fills --marks` pass over the cells of each registered MACD book in five rows — cell id = `k * 100000 + book cell`, `k` = 0 none, 1 `fs=1` (the side rules, no cap), 2 `fc=100` (cap = 100 % of the traded $), 3 `fc=25`, 4 `fc=100;cb=1`
//! (the cap and the coin ban P, a label) — `fills.tsv` (its `net_usd` is the lot's weighted $), `fills-cap.tsv` (the share `w` of the lot the entry was granted, the matching $ of its fill, the pieces of its maker exit), `book.tsv`, `marks.tsv`.
//! Output (`--out`): `books.tsv`, `coins.tsv` (LYNUSDT, AKEUSDT), `cut.tsv` (every coin that lost net $ against the none row), `tables.md` (top 10 coins by net $ cut per row).

use crate::wickentry::coinban_tables::{
    col, fmt, month_ix, read_by_block, worst, BOOKS, FOCUS, ID_STEP,
};
use crate::wickentry::retune::book::LOT_USD;
use anyhow::{anyhow, bail, Context, Result};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// The rows of the pass: the place `k` in the cell id and its label.
pub const ROWS: [(u32, &str); 5] = [
    (0, "none"),
    (1, "fs"),
    (2, "cap100"),
    (3, "cap25"),
    (4, "cap100+P"),
];

pub struct TablesArgs {
    pub dir: PathBuf,
    pub out: PathBuf,
}

struct Lot {
    month: usize,
    coin: String,
    net: f64,
    /// the share of the lot the entry was granted (1.0 without a cap)
    w: f64,
    /// the pieces of the maker exit (0 or 1 = one piece)
    parts: u32,
}

/// The lots of (book cell, row k).
type Lots = BTreeMap<(u32, u32), Vec<Lot>>;

fn head_of<'a>(lines: &mut impl Iterator<Item = &'a str>, path: &Path) -> Result<Vec<&'a str>> {
    Ok(lines
        .next()
        .ok_or_else(|| anyhow!("{}: empty", path.display()))?
        .split('\t')
        .collect())
}

/// The lots of `fills.tsv` joined row by row to `fills-cap.tsv` (the dump writes both in one loop; every key column is compared).
fn read_lots(dir: &Path) -> Result<Lots> {
    let fp = dir.join("fills.tsv");
    let cp = dir.join("fills-cap.tsv");
    let ftext = fs::read_to_string(&fp).with_context(|| fp.display().to_string())?;
    let ctext = fs::read_to_string(&cp).with_context(|| cp.display().to_string())?;
    let mut fl = ftext.lines().filter(|l| !l.starts_with('#'));
    let mut cl = ctext.lines().filter(|l| !l.starts_with('#'));
    let fh = head_of(&mut fl, &fp)?;
    let ch = head_of(&mut cl, &cp)?;
    let keys = ["cell", "phase", "job", "ep", "coin", "pos", "lot"];
    let fk: Vec<usize> = keys
        .iter()
        .map(|n| col(&fh, n, &fp))
        .collect::<Result<_>>()?;
    let ck: Vec<usize> = keys
        .iter()
        .map(|n| col(&ch, n, &cp))
        .collect::<Result<_>>()?;
    let (icell, ijob, icoin) = (
        col(&fh, "cell", &fp)?,
        col(&fh, "job", &fp)?,
        col(&fh, "coin", &fp)?,
    );
    let inet = col(&fh, "net_usd", &fp)?;
    let (iw, ip) = (col(&ch, "w", &cp)?, col(&ch, "parts", &cp)?);
    let mut out: Lots = BTreeMap::new();
    let mut n = 1usize;
    loop {
        let (f, c) = (fl.next(), cl.next());
        let (f, c) = match (f, c) {
            (None, None) => break,
            (Some(f), Some(c)) => (f, c),
            _ => bail!("fills.tsv and fills-cap.tsv hold different numbers of rows"),
        };
        n += 1;
        if f.is_empty() && c.is_empty() {
            continue;
        }
        let ff: Vec<&str> = f.split('\t').collect();
        let cf: Vec<&str> = c.split('\t').collect();
        for (a, b) in fk.iter().zip(&ck) {
            if ff.get(*a) != cf.get(*b) {
                bail!("row {n}: fills.tsv and fills-cap.tsv disagree on a key column");
            }
        }
        let at = |v: &[&str], i: usize| -> Result<String> {
            v.get(i)
                .map(ToString::to_string)
                .ok_or_else(|| anyhow!("row {n}: a short row"))
        };
        let cell: u32 = at(&ff, icell)?.parse()?;
        let (k, book) = (cell / ID_STEP, cell % ID_STEP);
        let job = at(&ff, ijob)?;
        let month = month_ix(&job).ok_or_else(|| anyhow!("row {n}: block {job:?}"))?;
        out.entry((book, k)).or_default().push(Lot {
            month,
            coin: at(&ff, icoin)?,
            net: at(&ff, inet)?.parse()?,
            w: at(&cf, iw)?.parse()?,
            parts: at(&cf, ip)?.parse()?,
        });
    }
    Ok(out)
}

/// One (book, row) of `cut.tsv`: its coins, the biggest cut first, and the total cut.
struct CutRow {
    book: &'static str,
    label: &'static str,
    per: Vec<(String, Sum, Sum)>,
    total: f64,
}

#[derive(Default, Clone)]
struct Sum {
    lots: usize,
    part: usize,
    split: usize,
    filled: f64,
    net: f64,
    m_lots: [usize; 3],
    m_net: [f64; 3],
    m_filled: [f64; 3],
}

fn sum_of<'a>(ls: impl Iterator<Item = &'a Lot>) -> Sum {
    let mut s = Sum::default();
    for l in ls {
        s.lots += 1;
        if l.w < 1.0 {
            s.part += 1;
        }
        if l.parts > 1 {
            s.split += 1;
        }
        let f = l.w * LOT_USD;
        s.filled += f;
        s.net += l.net;
        if let (Some(a), Some(b), Some(c)) = (
            s.m_lots.get_mut(l.month),
            s.m_net.get_mut(l.month),
            s.m_filled.get_mut(l.month),
        ) {
            *a += 1;
            *b += l.net;
            *c += f;
        }
    }
    s
}

fn join<T>(v: &[T], f: impl Fn(&T) -> String, sep: &str) -> String {
    v.iter().map(f).collect::<Vec<_>>().join(sep)
}

fn row_of(lots: &Lots, cell: u32, k: u32) -> &[Lot] {
    lots.get(&(cell, k)).map_or(&[][..], Vec::as_slice)
}

/// `alpha-wickentry retune fill-cap-tables`; returns the number of lots read.
pub fn cmd_tables(a: &TablesArgs) -> Result<usize> {
    let lots = read_lots(&a.dir)?;
    let dd_real = read_by_block(&a.dir.join("book.tsv"), "cell", "block", "dd")?;
    let dd_mtm = read_by_block(
        &a.dir.join("marks.tsv"),
        "cell",
        "block",
        "dd_mtm_close_usd",
    )?;
    fs::create_dir_all(&a.out)?;
    let n_lots: usize = lots.values().map(Vec::len).sum();

    // ---- books.tsv
    struct BookRow {
        book: &'static str,
        row: &'static str,
        s: Sum,
        dd_real: [f64; 3],
        dd_mtm: [f64; 3],
    }
    let mut rows: Vec<BookRow> = Vec::new();
    for &(cell, book) in &BOOKS {
        for &(k, label) in &ROWS {
            let id = k * ID_STEP + cell;
            let mut r = BookRow {
                book,
                row: label,
                s: sum_of(row_of(&lots, cell, k).iter()),
                dd_real: [f64::NAN; 3],
                dd_mtm: [f64::NAN; 3],
            };
            for mi in 0..3 {
                if let (Some(s), Some(&v)) = (r.dd_real.get_mut(mi), dd_real.get(&(id, mi))) {
                    *s = v;
                }
                if let (Some(s), Some(&v)) = (r.dd_mtm.get_mut(mi), dd_mtm.get(&(id, mi))) {
                    *s = v;
                }
            }
            rows.push(r);
        }
    }
    let base_of = |book: &str| rows.iter().find(|r| r.book == book && r.row == "none");
    let mut t = String::from("book\trow\tlots\tlots_part\tlots_split\tfilled_usd\tnet_usd\tdd_real_worst\tdd_mtm_worst\tlots_10\tlots_11\tlots_12\tnet_10\tnet_11\tnet_12\tfilled_10\tfilled_11\tfilled_12\tdd_real_10\tdd_real_11\tdd_real_12\tdd_mtm_10\tdd_mtm_11\tdd_mtm_12\tnet_over_none\tfilled_over_none\n");
    for r in &rows {
        let b = base_of(r.book);
        let (rn, rf) = b.map_or((f64::NAN, f64::NAN), |b| {
            (r.s.net / b.s.net, r.s.filled / b.s.filled)
        });
        let _ = writeln!(
            t,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{:.3}",
            r.book,
            r.row,
            r.s.lots,
            r.s.part,
            r.s.split,
            fmt(r.s.filled),
            fmt(r.s.net),
            fmt(worst(&r.dd_real)),
            fmt(worst(&r.dd_mtm)),
            join(&r.s.m_lots, ToString::to_string, "\t"),
            join(&r.s.m_net, |x| fmt(*x), "\t"),
            join(&r.s.m_filled, |x| fmt(*x), "\t"),
            join(&r.dd_real, |x| fmt(*x), "\t"),
            join(&r.dd_mtm, |x| fmt(*x), "\t"),
            rn,
            rf
        );
    }
    fs::write(a.out.join("books.tsv"), &t)?;

    // ---- coins.tsv: the owner's coins
    let mut c = String::from("book\trow\tcoin\tlots\tfilled_usd\tnet_usd\tlots_10\tlots_11\tlots_12\tnet_10\tnet_11\tnet_12\n");
    for &(cell, book) in &BOOKS {
        for &(k, label) in &ROWS {
            for coin in FOCUS {
                let s = sum_of(row_of(&lots, cell, k).iter().filter(|l| l.coin == coin));
                let _ = writeln!(
                    c,
                    "{book}\t{label}\t{coin}\t{}\t{}\t{}\t{}\t{}",
                    s.lots,
                    fmt(s.filled),
                    fmt(s.net),
                    join(&s.m_lots, ToString::to_string, "\t"),
                    join(&s.m_net, |x| fmt(*x), "\t")
                );
            }
        }
    }
    fs::write(a.out.join("coins.tsv"), &c)?;

    // ---- cut.tsv: per book and row, the coins that lost net $ against the none row (cut = net none - net row)
    let mut cut = String::from("book\trow\tcoin\tlots_none\tlots_row\tfilled_none\tfilled_row\tnet_none\tnet_row\tcut_usd\n");
    let mut top: Vec<CutRow> = Vec::new();
    for &(cell, book) in &BOOKS {
        let none = row_of(&lots, cell, 0);
        for &(k, label) in ROWS.iter().skip(1) {
            let ruled = row_of(&lots, cell, k);
            let mut by: BTreeMap<&str, (Vec<&Lot>, Vec<&Lot>)> = BTreeMap::new();
            for l in none {
                by.entry(l.coin.as_str()).or_default().0.push(l);
            }
            for l in ruled {
                by.entry(l.coin.as_str()).or_default().1.push(l);
            }
            let mut per: Vec<(String, Sum, Sum)> = by
                .into_iter()
                .map(|(coin, (a, b))| {
                    (
                        coin.to_string(),
                        sum_of(a.into_iter()),
                        sum_of(b.into_iter()),
                    )
                })
                .collect();
            per.sort_by(|x, y| (y.1.net - y.2.net).total_cmp(&(x.1.net - x.2.net)));
            let mut total_cut = 0.0;
            for (coin, a, b) in &per {
                let d = a.net - b.net;
                total_cut += d;
                if d.abs() > 0.0 || a.lots != b.lots {
                    let _ = writeln!(
                        cut,
                        "{book}\t{label}\t{coin}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                        a.lots,
                        b.lots,
                        fmt(a.filled),
                        fmt(b.filled),
                        fmt(a.net),
                        fmt(b.net),
                        fmt(d)
                    );
                }
            }
            top.push(CutRow {
                book,
                label,
                per,
                total: total_cut,
            });
        }
    }
    fs::write(a.out.join("cut.tsv"), &cut)?;

    // ---- tables.md
    let mut md = String::from("# Per-lot fill cap on the four MACD books (TK-1125)\n\nGenerated by `alpha-wickentry retune fill-cap-tables`; every number is read from the engine dump of one pass: 4 books x 5 rows = **20 cells tried**. `fs` = the side rules alone (no cap); `cap100` = each resting fill capped at 100 % of the $ traded on our side at our price or better (a partial fill: the unfilled part is not a drop, nothing is re-entered); `cap25` = 25 %; `cap100+P` = the cap and the coin ban P (a label, not a bar). Lots = rows with a granted share; filled $ = sum of share x 500 $; net $ is the weighted $; DD $ = the worst month (`real` = the book's `dd`, `mtm` = the marked `dd_mtm_close_usd`).\n\n");
    md.push_str("| book | row | lots | lots part-filled | lots with a split exit | filled $ | net $ | DD real $ | DD mtm $ | lots Oct / Nov / Dec | net $ Oct / Nov / Dec | net / none | filled / none |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for r in &rows {
        let b = base_of(r.book);
        let (rn, rf) = b.map_or((f64::NAN, f64::NAN), |b| {
            (r.s.net / b.s.net, r.s.filled / b.s.filled)
        });
        let _ = writeln!(
            md,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {rn:.3} | {rf:.3} |",
            r.book,
            r.row,
            r.s.lots,
            r.s.part,
            r.s.split,
            fmt(r.s.filled),
            fmt(r.s.net),
            fmt(worst(&r.dd_real)),
            fmt(worst(&r.dd_mtm)),
            join(&r.s.m_lots, ToString::to_string, " / "),
            join(&r.s.m_net, |x| fmt(*x), " / "),
        );
    }
    md.push_str("\n## LYNUSDT and AKEUSDT\n\n| book | row | coin | lots | filled $ | net $ | lots Oct / Nov / Dec | net $ Oct / Nov / Dec |\n|---|---|---|---|---|---|---|---|\n");
    for ln in c.lines().skip(1) {
        let f: Vec<&str> = ln.split('\t').collect();
        if let [bk, ru, co, n, fl, net, l1, l2, l3, n1, n2, n3] = f.as_slice() {
            let _ = writeln!(
                md,
                "| {bk} | {ru} | {co} | {n} | {fl} | {net} | {l1} / {l2} / {l3} | {n1} / {n2} / {n3} |"
            );
        }
    }
    md.push_str("\n## Top 10 coins by net $ cut against the none row\n\ncut = net $ of the coin without a cap - with it; the total over all coins is the row's cut.\n\n");
    for CutRow {
        book,
        label,
        per,
        total,
    } in &top
    {
        let _ = writeln!(
            md,
            "### {book} / {label}: total cut {} $\n\n| coin | lots none | lots row | filled $ none | filled $ row | net $ none | net $ row | cut $ |\n|---|---|---|---|---|---|---|---|",
            fmt(*total)
        );
        for (coin, x, y) in per.iter().take(10) {
            let _ = writeln!(
                md,
                "| {coin} | {} | {} | {} | {} | {} | {} | {} |",
                x.lots,
                y.lots,
                fmt(x.filled),
                fmt(y.filled),
                fmt(x.net),
                fmt(y.net),
                fmt(x.net - y.net)
            );
        }
        md.push('\n');
    }
    fs::write(a.out.join("tables.md"), &md)?;
    Ok(n_lots)
}
