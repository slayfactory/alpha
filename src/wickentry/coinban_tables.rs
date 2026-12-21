//! TK-1125 coin-day liquidity ban, the tables of the four MACD books (`alpha-wickentry retune coin-ban-tables`; owner words in `coinban.rs`, design `docs/research/reviews/tk1125-turbo-critic-2026-12-21-liquidity-coin-ban.md`).
//!
//! Input: the dump of ONE `retune run --dump-fills --marks` pass over the cells of each registered MACD book (`off` cell 0, `stop` 1001, `c2` 26, `c4` 52) without a ban and with every rule of the ban table (`cb` = k); the cell id is
//! `k * 100000 + book cell` with `k` = 0 (no ban) or the place of the rule in the table — and the ban table `ban.tsv` of the same run. Output (`--out`): `books.tsv`, `coins.tsv`, `removed.tsv`, `removed-lists.txt`, `gate.tsv`, `gate-diff.tsv`, `tables.md`.
//!
//! * `books.tsv`: per book and rule the lots, the net $, the drawdown $ (the book's own realised `dd` and the marked `dd_mtm_close_usd` of each month, and the worst month), the lots and the net $ by month, and the change against the book without a ban;
//! * `coins.tsv`: the rows of the coins the owner named (LYNUSDT, AKEUSDT) in every book and rule, by month;
//! * `removed.tsv`, `removed-lists.txt`: the coins that lost a lot under a rule, with the lots lost, the lots of the coin in the unbanned book and the net $ lost;
//! * `gate.tsv`, `gate-diff.tsv`: the gate of the mask mode — the lots of the banned coin-days of the unbanned book (by the day of the fill, the count of the critic) against the lots that are missing in the banned book; every difference is its own row.
//!
//! A lot is identified across the runs by (coin, fill time, rung, side, fill price): the row numbers of a position change when its neighbours go.

use crate::wickentry::coinban::{iso, read_table, BanTable, MAX_RULES};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

const DAY_MS: i64 = 86_400_000;
/// The cell id of rule `k` of a book cell: `k * ID_STEP + cell`.
pub const ID_STEP: u32 = 100_000;
/// The registered books: the cell of the MACD site dump and its name.
pub const BOOKS: [(u32, &str); 4] = [(0, "off"), (1001, "stop"), (26, "c2"), (52, "c4")];
pub(super) const MONTHS: [&str; 3] = ["2026-10", "2026-11", "2026-12"];
pub(super) const FOCUS: [&str; 2] = ["LYNUSDT", "AKEUSDT"];

pub struct TablesArgs {
    pub dir: PathBuf,
    pub ban: PathBuf,
    pub out: PathBuf,
}

struct Lot {
    month: usize,
    coin: String,
    t_in: i64,
    key: String,
    net: f64,
}

/// The lots of (book cell, rule k).
type Lots = BTreeMap<(u32, u32), Vec<Lot>>;

pub(super) fn col(head: &[&str], name: &str, what: &Path) -> Result<usize> {
    head.iter()
        .position(|h| *h == name)
        .ok_or_else(|| anyhow!("{}: no column {name}", what.display()))
}

pub(super) fn month_ix(job: &str) -> Option<usize> {
    MONTHS.iter().position(|m| *m == job)
}

/// The lots of `fills.tsv` by (book cell, rule).
fn read_lots(path: &Path) -> Result<Lots> {
    let text = fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let head: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("{}: empty", path.display()))?
        .split('\t')
        .collect();
    let (ic, ij, io, it, ir, isd, ip, inet) = (
        col(&head, "cell", path)?,
        col(&head, "job", path)?,
        col(&head, "coin", path)?,
        col(&head, "t_in_ms", path)?,
        col(&head, "rung", path)?,
        col(&head, "sd", path)?,
        col(&head, "p_in", path)?,
        col(&head, "net_usd", path)?,
    );
    let mut out: Lots = BTreeMap::new();
    for (n, ln) in lines.enumerate() {
        if ln.is_empty() {
            continue;
        }
        let f: Vec<&str> = ln.split('\t').collect();
        let g = |i: usize| -> Result<&str> {
            f.get(i)
                .copied()
                .ok_or_else(|| anyhow!("{} row {}: a short row", path.display(), n + 2))
        };
        let cell: u32 = g(ic)?.parse()?;
        let (k, book) = (cell / ID_STEP, cell % ID_STEP);
        let month = month_ix(g(ij)?).ok_or_else(|| anyhow!("row {}: block {:?}", n + 2, g(ij)))?;
        let (coin, t_in) = (g(io)?.to_string(), g(it)?.parse::<i64>()?);
        out.entry((book, k)).or_default().push(Lot {
            month,
            key: format!("{coin}|{t_in}|{}|{}|{}", g(ir)?, g(isd)?, g(ip)?),
            coin,
            t_in,
            net: g(inet)?.parse()?,
        });
    }
    Ok(out)
}

/// One number per (cell, block) of a tab file with `#` comment lines: `book.tsv` (`dd`) or `marks.tsv` (`dd_mtm_close_usd`).
pub(super) fn read_by_block(
    path: &Path,
    cell: &str,
    block: &str,
    value: &str,
) -> Result<HashMap<(u32, usize), f64>> {
    let text = fs::read_to_string(path).with_context(|| path.display().to_string())?;
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let head: Vec<&str> = lines
        .next()
        .ok_or_else(|| anyhow!("{}: empty", path.display()))?
        .split('\t')
        .collect();
    let (ic, ib, iv) = (
        col(&head, cell, path)?,
        col(&head, block, path)?,
        col(&head, value, path)?,
    );
    let mut m = HashMap::new();
    for ln in lines.filter(|l| !l.is_empty()) {
        let f: Vec<&str> = ln.split('\t').collect();
        let (Some(c), Some(b), Some(v)) = (f.get(ic), f.get(ib), f.get(iv)) else {
            bail!("{}: a short row", path.display());
        };
        if let Some(mi) = month_ix(b) {
            m.insert((c.parse::<u32>()?, mi), v.parse::<f64>()?);
        }
    }
    Ok(m)
}

pub(super) fn fmt(x: f64) -> String {
    format!("{x:.2}")
}

struct BookRow {
    book: &'static str,
    rule: String,
    lots: usize,
    net: f64,
    m_lots: [usize; 3],
    m_net: [f64; 3],
    dd_real: [f64; 3],
    dd_mtm: [f64; 3],
}

pub(super) fn worst(v: &[f64; 3]) -> f64 {
    v.iter().copied().fold(f64::NEG_INFINITY, f64::max)
}

/// `alpha-wickentry retune coin-ban-tables`; returns the number of gate differences over all books and rules.
pub fn cmd_tables(a: &TablesArgs) -> Result<usize> {
    let lots = read_lots(&a.dir.join("fills.tsv"))?;
    let dd_real = read_by_block(&a.dir.join("book.tsv"), "cell", "block", "dd")?;
    let dd_mtm = read_by_block(
        &a.dir.join("marks.tsv"),
        "cell",
        "block",
        "dd_mtm_close_usd",
    )?;
    let ban: BanTable = read_table(&a.ban)?;
    if ban.rules.len() > MAX_RULES {
        bail!("the table holds {} rules", ban.rules.len());
    }
    // the rows of the tables: the book without a ban, then every rule of the table in its place
    let labels: Vec<String> = std::iter::once("none".to_string())
        .chain(ban.rules.iter().map(|r| r.name.clone()))
        .collect();
    fs::create_dir_all(&a.out)?;

    // ---- books.tsv
    let mut rows: Vec<BookRow> = Vec::new();
    for &(cell, book) in &BOOKS {
        for (k, rule) in labels.iter().enumerate() {
            let k32 = u32::try_from(k)?;
            let id = k32 * ID_STEP + cell;
            let ls = lots.get(&(cell, k32)).map_or(&[][..], Vec::as_slice);
            let mut r = BookRow {
                book,
                rule: rule.clone(),
                lots: ls.len(),
                net: ls.iter().map(|l| l.net).sum(),
                m_lots: [0; 3],
                m_net: [0.0; 3],
                dd_real: [f64::NAN; 3],
                dd_mtm: [f64::NAN; 3],
            };
            for l in ls {
                if let (Some(c), Some(n)) = (r.m_lots.get_mut(l.month), r.m_net.get_mut(l.month)) {
                    *c += 1;
                    *n += l.net;
                }
            }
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
    let base_of = |book: &str| rows.iter().find(|r| r.book == book && r.rule == "none");
    let mut t = String::from("book\trule\tlots\tnet_usd\tdd_real_worst\tdd_mtm_worst\tlots_10\tlots_11\tlots_12\tnet_10\tnet_11\tnet_12\tdd_real_10\tdd_real_11\tdd_real_12\tdd_mtm_10\tdd_mtm_11\tdd_mtm_12\tlots_removed\tnet_removed\tnet_kept_over_none\n");
    for r in &rows {
        let b = base_of(r.book);
        let (rl, rn) = b.map_or((0, 0.0), |b| (b.lots.saturating_sub(r.lots), b.net - r.net));
        let ratio = b.map_or(f64::NAN, |b| r.net / b.net);
        let _ = writeln!(
            t,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}",
            r.book,
            r.rule,
            r.lots,
            fmt(r.net),
            fmt(worst(&r.dd_real)),
            fmt(worst(&r.dd_mtm)),
            r.m_lots
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\t"),
            r.m_net
                .iter()
                .map(|x| fmt(*x))
                .collect::<Vec<_>>()
                .join("\t"),
            r.dd_real
                .iter()
                .map(|x| fmt(*x))
                .collect::<Vec<_>>()
                .join("\t"),
            r.dd_mtm
                .iter()
                .map(|x| fmt(*x))
                .collect::<Vec<_>>()
                .join("\t"),
            rl,
            fmt(rn),
            ratio
        );
    }
    fs::write(a.out.join("books.tsv"), &t)?;

    // ---- coins.tsv: the owner's coins
    let mut c = String::from(
        "book\trule\tcoin\tlots\tnet_usd\tlots_10\tlots_11\tlots_12\tnet_10\tnet_11\tnet_12\n",
    );
    for &(cell, book) in &BOOKS {
        for (k, rule) in labels.iter().enumerate() {
            let ls = lots
                .get(&(cell, u32::try_from(k)?))
                .map_or(&[][..], Vec::as_slice);
            for coin in FOCUS {
                let (mut n, mut net) = ([0usize; 3], [0.0f64; 3]);
                for l in ls.iter().filter(|l| l.coin == coin) {
                    if let (Some(x), Some(y)) = (n.get_mut(l.month), net.get_mut(l.month)) {
                        *x += 1;
                        *y += l.net;
                    }
                }
                let _ = writeln!(
                    c,
                    "{book}\t{rule}\t{coin}\t{}\t{}\t{}\t{}",
                    n.iter().sum::<usize>(),
                    fmt(net.iter().sum()),
                    n.iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join("\t"),
                    net.iter().map(|x| fmt(*x)).collect::<Vec<_>>().join("\t")
                );
            }
        }
    }
    fs::write(a.out.join("coins.tsv"), &c)?;

    // ---- removed.tsv, removed-lists.txt, gate.tsv, gate-diff.tsv
    let mut rem =
        String::from("book\trule\tcoin\tlots_unbanned\tlots_removed\tnet_removed\tall_removed\n");
    let mut lists = String::new();
    let mut gate = String::from("book\trule\tlots_none\tlots_ruled\texpected_removed\texpected_net\tmissing\tmissing_net\tmissing_not_expected\tkept_though_expected\textra_in_ruled\n");
    let mut diff = String::from("book\trule\tkind\tcoin\tt_in_ms\tutc_day\tnet_usd\n");
    let mut n_diff = 0usize;
    for &(cell, book) in &BOOKS {
        let none = lots.get(&(cell, 0)).map_or(&[][..], Vec::as_slice);
        for (ki, rule) in labels.iter().enumerate().skip(1) {
            let k = u32::try_from(ki)?;
            let ruled = lots.get(&(cell, k)).map_or(&[][..], Vec::as_slice);
            let have: HashSet<&str> = ruled.iter().map(|l| l.key.as_str()).collect();
            let none_keys: HashSet<&str> = none.iter().map(|l| l.key.as_str()).collect();
            let cb = u8::try_from(ki)?;
            let expected = |l: &Lot| ban.by_sym.get(&l.coin).is_none_or(|d| d.banned(l.t_in, cb));
            let (mut exp_n, mut exp_net, mut mis_n, mut mis_net) = (0usize, 0.0, 0usize, 0.0);
            let (mut mis_ne, mut kept_e) = (0usize, 0usize);
            let mut per_coin: BTreeMap<&str, (usize, usize, f64)> = BTreeMap::new();
            for l in none {
                let e = expected(l);
                let gone = !have.contains(l.key.as_str());
                let pc = per_coin.entry(l.coin.as_str()).or_default();
                pc.0 += 1;
                if e {
                    exp_n += 1;
                    exp_net += l.net;
                }
                if gone {
                    mis_n += 1;
                    mis_net += l.net;
                    pc.1 += 1;
                    pc.2 += l.net;
                }
                let kind = match (e, gone) {
                    (false, true) => {
                        mis_ne += 1;
                        Some("missing_not_expected")
                    }
                    (true, false) => {
                        kept_e += 1;
                        Some("kept_though_expected")
                    }
                    _ => None,
                };
                if let Some(kind) = kind {
                    n_diff += 1;
                    let _ = writeln!(
                        diff,
                        "{book}\t{rule}\t{kind}\t{}\t{}\t{}\t{}",
                        l.coin,
                        l.t_in,
                        iso(l.t_in.div_euclid(DAY_MS)),
                        fmt(l.net)
                    );
                }
            }
            let mut extra = 0usize;
            for l in ruled.iter().filter(|l| !none_keys.contains(l.key.as_str())) {
                extra += 1;
                n_diff += 1;
                let _ = writeln!(
                    diff,
                    "{book}\t{rule}\textra_in_ruled\t{}\t{}\t{}\t{}",
                    l.coin,
                    l.t_in,
                    iso(l.t_in.div_euclid(DAY_MS)),
                    fmt(l.net)
                );
            }
            let _ = writeln!(
                gate,
                "{book}\t{rule}\t{}\t{}\t{exp_n}\t{}\t{mis_n}\t{}\t{mis_ne}\t{kept_e}\t{extra}",
                none.len(),
                ruled.len(),
                fmt(exp_net),
                fmt(mis_net)
            );
            let mut names: Vec<String> = Vec::new();
            for (coin, &(all, gone, net)) in &per_coin {
                if gone > 0 {
                    let _ = writeln!(
                        rem,
                        "{book}\t{rule}\t{coin}\t{all}\t{gone}\t{}\t{}",
                        fmt(net),
                        u8::from(gone == all)
                    );
                    names.push(format!("{} {gone}/{all}", coin.trim_end_matches("USDT")));
                }
            }
            let _ = writeln!(
                lists,
                "{book} {rule} ({} coins; lots removed / all): {}",
                names.len(),
                names.join(", ")
            );
        }
    }
    fs::write(a.out.join("removed.tsv"), &rem)?;
    fs::write(a.out.join("removed-lists.txt"), &lists)?;
    fs::write(a.out.join("gate.tsv"), &gate)?;
    fs::write(a.out.join("gate-diff.tsv"), &diff)?;

    // ---- tables.md
    let mut md = format!(
        "# Liquidity ban on the four MACD books (TK-1125, В-352)\n\nGenerated by `alpha-wickentry retune coin-ban-tables`; every number is read from the engine dump: each of the 4 books without a ban and with each of the {n} rules of the table = **{n} rows tried** (trials). DD $ = the worst month; `real` = the book's realised `dd`, `mtm` = the marked `dd_mtm_close_usd`.\n\nRules (the place in the table = the cell key `cb`): {}\n\n",
        ban.rules.iter().enumerate().map(|(i, r)| format!("{} {}", i + 1, r.spec())).collect::<Vec<_>>().join("; "),
        n = ban.rules.len()
    );
    md.push_str("| book | rule | lots | net $ | DD real $ | DD mtm $ | lots Oct / Nov / Dec | net $ Oct / Nov / Dec | lots removed | net $ removed | kept net / unbanned net |\n|---|---|---|---|---|---|---|---|---|---|---|\n");
    for r in &rows {
        let b = base_of(r.book);
        let (rl, rn) = b.map_or((0, 0.0), |b| (b.lots.saturating_sub(r.lots), b.net - r.net));
        let ratio = b.map_or(f64::NAN, |b| r.net / b.net);
        let _ = writeln!(
            md,
            "| {} | {} | {} | {} | {} | {} | {} | {} | {rl} | {} | {ratio:.3} |",
            r.book,
            r.rule,
            r.lots,
            fmt(r.net),
            fmt(worst(&r.dd_real)),
            fmt(worst(&r.dd_mtm)),
            r.m_lots
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" / "),
            r.m_net
                .iter()
                .map(|x| fmt(*x))
                .collect::<Vec<_>>()
                .join(" / "),
            fmt(rn)
        );
    }
    md.push_str("\n## LYNUSDT and AKEUSDT\n\n| book | rule | coin | lots | net $ | lots Oct / Nov / Dec | net $ Oct / Nov / Dec |\n|---|---|---|---|---|---|---|\n");
    for ln in c.lines().skip(1) {
        let f: Vec<&str> = ln.split('\t').collect();
        if let [bk, ru, co, n, net, l1, l2, l3, n1, n2, n3] = f.as_slice() {
            let _ = writeln!(
                md,
                "| {bk} | {ru} | {co} | {n} | {net} | {l1} / {l2} / {l3} | {n1} / {n2} / {n3} |"
            );
        }
    }
    md.push_str("\n## Gate of the mask mode\n\n`expected` = the lots of the unbanned book whose fill day is banned in the table (the critic's count); `missing` = the lots of the unbanned book that the banned book does not hold; the two differ by the lots armed on one side of midnight and filled on the other (`gate-diff.tsv`, one row each).\n\n| book | rule | lots none | lots ruled | expected removed | missing | missing, not expected | kept, though expected | extra in ruled |\n|---|---|---|---|---|---|---|---|---|\n");
    for ln in gate.lines().skip(1) {
        let f: Vec<&str> = ln.split('\t').collect();
        if let [bk, ru, ln0, lr, e, _en, m, _mn, mne, ke, ex] = f.as_slice() {
            let _ = writeln!(
                md,
                "| {bk} | {ru} | {ln0} | {lr} | {e} | {m} | {mne} | {ke} | {ex} |"
            );
        }
    }
    fs::write(a.out.join("tables.md"), &md)?;
    Ok(n_diff)
}
