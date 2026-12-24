//! `new-highs before-wall-held-read`: the tables of step 1 of H-537's second page over the lots of `before-wall-held` and the output of `book walk --beyond-after` over the same fills. A lot's exit is the
//! walked book's mended price (`own_px`, the verifier's column); a lot whose book is frozen or missing keeps the tape's price and is counted. $ and R are on the size cut to what printed.

use super::exits::FEES;
use super::held::{CUTS, GATE_250, GATE_95, RUNS};
use super::reading::{
    by_blocks, by_coin_days, deposit, joint, line, mean, wider, Lot, DECEMBER, HEADER, NOVEMBER,
};
use crate::wickentry::newhighs::bound::num;
use crate::wickentry::newhighs::event::DAY_MS;
use crate::wickentry::newhighs::tsv;
use crate::wickwalk::num::{f64_from_i64, f64_from_usize};
use anyhow::{Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::PathBuf;

/// The contracts of the verifier's own cut before a delisting.
const LISTED: [&str; 4] = ["PUMPBTCUSDT", "1000000BOBUSDT", "PROMPTUSDT", "MITOUSDT"];
/// 4 December, days since 1970.
const DEC_4: i64 = 20_791;
const LIMITS: [i64; 2] = [300, 1_200];
/// The share of fills that must stay.
const KEPT_AT_LEAST: f64 = 0.7;

#[derive(clap::Args, Debug)]
pub struct HeldReadArgs {
    /// `h-lots.tsv` of `before-wall-held`
    #[arg(long)]
    pub lots: PathBuf,
    /// the output of `book walk` over `h-walk-in.tsv`
    #[arg(long)]
    pub walk: PathBuf,
    /// the live rule's lots (cell 1504, mended exits)
    #[arg(long)]
    pub live: PathBuf,
    #[arg(long)]
    pub out: PathBuf,
}

struct Row {
    id: i64,
    run: String,
    place: String,
    coin: String,
    sd: i8,
    arm: i64,
    t_in: i64,
    t_out: i64,
    price: f64,
    stop: f64,
    how: String,
    out_px: f64,
    size: f64,
    cut: f64,
    mfe: f64,
    mae: f64,
    beyond: f64,
    fine: bool,
    refused: i64,
    to_delist: Option<f64>,
    rank: i64,
    kept: [bool; 3],
    msgs: [i64; 2],
}

/// The walked price of a lot: (mended, the walk's `real_px`); `None` = frozen or missing book.
type Books = HashMap<i64, Option<(f64, f64)>>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Price {
    Book,
    Tape,
    Real,
}

fn read_rows(path: &std::path::Path) -> Result<Vec<Row>> {
    let table = tsv::read(path)?;
    table.require(&["id", "run", "place_pct", "coin", "cut", "kept", "out_px"])?;
    Ok(table
        .rows()
        .map(|r| Row {
            id: r.i("id"),
            run: r.str("run").to_string(),
            place: r.str("place_pct").to_string(),
            coin: r.str("coin").to_string(),
            sd: if r.i("sd") > 0 { 1 } else { -1 },
            arm: r.i("arm_ms"),
            t_in: r.i("t_in"),
            t_out: r.i("t_out"),
            price: f64_from_i64(r.i("price")) / 1e8,
            stop: f64_from_i64(r.i("stop")) / 1e8,
            how: r.str("how").to_string(),
            out_px: f64_from_i64(r.i("out_px")) / 1e8,
            size: r.f("size").unwrap_or(0.0),
            cut: r.f("cut").unwrap_or(0.0),
            mfe: r.f("mfe_pct").unwrap_or(0.0),
            mae: r.f("mae_pct").unwrap_or(0.0),
            beyond: r.f("beyond_pct").unwrap_or(0.0),
            fine: r.i("fine") > 0,
            refused: r.i("moves_refused"),
            to_delist: r.f("to_delist_min"),
            rank: r.i("rank"),
            kept: [r.i("kept") > 0, r.i("kept60") > 0, r.i("kept_with") > 0],
            msgs: [r.i("msgs10"), r.i("msgs60")],
        })
        .collect())
}

fn read_walk(path: &std::path::Path) -> Result<Books> {
    let table = tsv::read(path)?;
    table.require(&["pos", "status", "own_px", "real_px"])?;
    Ok(table
        .rows()
        .map(|r| {
            let px = (r.str("status") == "walked")
                .then(|| r.f("own_px").zip(r.f("real_px")))
                .flatten();
            (r.i("pos"), px)
        })
        .collect())
}

impl Row {
    /// In the last `minutes` before the settlement of a contract that left that day?
    fn closing(&self, minutes: i64) -> bool {
        self.to_delist
            .is_some_and(|m| m <= f64_from_i64(minutes) && m >= -5.0)
    }
    fn key(&self) -> (&str, i8, i64) {
        (self.coin.as_str(), self.sd, self.t_in)
    }
}

/// The row as a lot of the tables of the first page.
fn lot(r: &Row, books: &Books, price: Price) -> Lot {
    let walked = books.get(&r.id).copied().flatten();
    let px = match (price, walked) {
        (Price::Book, Some(w)) => w.0,
        (Price::Real, Some(w)) => w.1,
        _ => r.out_px,
    };
    let s = f64::from(r.sd);
    let net = s * (px - r.price) / r.price - FEES;
    let risk = (r.price - r.stop).abs() / r.price + FEES;
    Lot {
        coin: r.coin.clone(),
        how: r.how.clone(),
        sd: r.sd,
        arm: r.arm,
        t_in: r.t_in,
        t_out: r.t_out,
        price: r.price,
        r: net / risk,
        size: r.cut,
        usd: r.cut * net,
        mfe: r.mfe,
        mae: r.mae,
        beyond: r.beyond,
        fine: r.fine,
        refused: r.refused,
        ..Lot::default()
    }
}

fn header() -> String {
    format!("{}\tplus_usd\tminus_usd\n", HEADER.trim_end())
}

/// One line of the first page's set with the $ won and lost beside it.
fn put(out: &mut String, set: &str, lots: &[&Lot]) {
    let mut one = String::new();
    line(&mut one, set, lots);
    let plus: f64 = lots.iter().map(|l| l.usd.max(0.0)).sum();
    let minus: f64 = lots.iter().map(|l| l.usd.min(0.0)).sum();
    let _ = writeln!(
        out,
        "{}\t{}\t{}",
        one.trim_end(),
        num(Some(plus)),
        num(Some(minus))
    );
}

/// A set and what one 500 $ deposit at 1x takes of it.
fn put_both(out: &mut String, set: &str, lots: &[Lot]) {
    let all: Vec<&Lot> = lots.iter().collect();
    put(out, set, &all);
    put(out, &format!("{set} | 500 $ 1x"), &deposit(&all, 1.0));
}

/// All but the lots of the `k` coin-days with the largest sum of R.
fn without_events(lots: &[Lot], k: usize) -> Vec<&Lot> {
    let mut sums: BTreeMap<(&str, i64), f64> = BTreeMap::new();
    for l in lots {
        *sums
            .entry((l.coin.as_str(), l.t_in.div_euclid(DAY_MS)))
            .or_insert(0.0) += l.r;
    }
    let mut ranked: Vec<_> = sums.into_iter().collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    let out: HashSet<(&str, i64)> = ranked.into_iter().take(k).map(|x| x.0).collect();
    lots.iter()
        .filter(|l| !out.contains(&(l.coin.as_str(), l.t_in.div_euclid(DAY_MS))))
        .collect()
}

fn main_table(main: &[Lot]) -> String {
    let mut out = header();
    let pick = |f: &dyn Fn(&Lot) -> bool| -> Vec<&Lot> { main.iter().filter(|l| f(l)).collect() };
    let day = |l: &Lot| l.t_in.div_euclid(DAY_MS);
    let months: [(&str, i64, i64); 4] = [
        ("all months", i64::MIN, i64::MAX),
        ("October", i64::MIN, NOVEMBER),
        ("November", NOVEMBER, DECEMBER),
        ("December", DECEMBER, i64::MAX),
    ];
    for (side, sd) in [("all", 0i8), ("falls (we buy)", 1), ("rises (we sell)", -1)] {
        for (month, a, b) in months {
            let set = pick(&|l| (sd == 0 || l.sd == sd) && day(l) >= a && day(l) < b);
            put(&mut out, &format!("{side}, {month}"), &set);
        }
    }
    put(
        &mut out,
        "without the 3 best coin-days",
        &without_events(main, 3),
    );
    put(
        &mut out,
        "without IRYSUSDT",
        &pick(&|l| l.coin != "IRYSUSDT"),
    );
    put(&mut out, "without 4 December", &pick(&|l| day(l) != DEC_4));
    put(&mut out, "price step under 0.01 %", &pick(&|l| l.fine));
    put(&mut out, "price step 0.01 % or more", &pick(&|l| !l.fine));
    let all: Vec<&Lot> = main.iter().collect();
    put(&mut out, "500 $ deposit, 1x", &deposit(&all, 1.0));
    out
}

struct Read<'a> {
    rows: &'a [Row],
    books: &'a Books,
}

impl Read<'_> {
    fn of<'s>(&'s self, run: usize, place: &str) -> impl Iterator<Item = &'s Row> + 's {
        let name = RUNS.get(run).map_or("", |r| r.name);
        let place = place.to_string();
        self.rows
            .iter()
            .filter(move |r| r.run == name && r.place == place)
    }
    fn lots<'s>(&self, rows: impl Iterator<Item = &'s Row>, price: Price) -> Vec<Lot> {
        rows.map(|r| lot(r, self.books, price)).collect()
    }
    fn walked(&self, r: &Row) -> bool {
        self.books.get(&r.id).copied().flatten().is_some()
    }
}

fn rows_table(x: &Read<'_>) -> String {
    let mut out = header();
    let kept = |run: usize, place: &'static str| x.of(run, place).filter(|r| r.kept[0]);
    put_both(
        &mut out,
        "main: 1.5 %, 250 ms, armed 8 %, 5x, book",
        &x.lots(kept(0, "1.5"), Price::Book),
    );
    put_both(
        &mut out,
        "row, no verdict: main, the tape's price",
        &x.lots(kept(0, "1.5"), Price::Tape),
    );
    put_both(
        &mut out,
        "row, no verdict: main, the walk's real_px",
        &x.lots(kept(0, "1.5"), Price::Real),
    );
    put_both(
        &mut out,
        "row, no verdict: main without frozen or missing books",
        &x.lots(kept(0, "1.5").filter(|r| x.walked(r)), Price::Book),
    );
    for (k, run) in RUNS.iter().enumerate().take(GATE_95).skip(1) {
        put_both(
            &mut out,
            &format!("row, no verdict: {}", run.name),
            &x.lots(kept(k, "1.5"), Price::Book),
        );
    }
    put_both(
        &mut out,
        "row, no verdict: place 0.5 %",
        &x.lots(kept(0, "0.5"), Price::Book),
    );
    put_both(
        &mut out,
        "row, no verdict: at most 5 orders at rest",
        &x.lots(kept(0, "1.5").filter(|r| r.rank <= 5), Price::Book),
    );
    put_both(
        &mut out,
        "row, no verdict: with the last half hour before a delisting",
        &x.lots(x.of(0, "1.5").filter(|r| r.kept[2]), Price::Book),
    );
    put_both(
        &mut out,
        "row, no verdict: without the last 60 min",
        &x.lots(x.of(0, "1.5").filter(|r| r.kept[1]), Price::Book),
    );
    put_both(
        &mut out,
        "row, no verdict: main before the budget",
        &x.lots(x.of(0, "1.5").filter(|r| !r.closing(CUTS[0])), Price::Book),
    );
    put_both(
        &mut out,
        "gate: 95 ms as the first page, cut and book (verifier: 421, +0.63, 1 163 $)",
        &x.lots(x.of(GATE_95, "1.5"), Price::Book),
    );
    put_both(
        &mut out,
        "gate: 250 ms strict (verifier: 387, +0.47, 774 $)",
        &x.lots(
            x.of(GATE_250, "1.5").filter(|r| !r.closing(CUTS[0])),
            Price::Book,
        ),
    );
    put_both(
        &mut out,
        "gate: 250 ms strict, the verifier's four contracts only",
        &x.lots(
            x.of(GATE_250, "1.5")
                .filter(|r| !(r.closing(CUTS[0]) && LISTED.contains(&r.coin.as_str()))),
            Price::Book,
        ),
    );
    out
}

/// The shares of fills kept, by run and place; the lower of the three of the main cell is the page's.
fn kept_table(x: &Read<'_>) -> (String, f64) {
    let mut out = String::from("run\tplace_pct\tstrict_fills\tstrict_kept_same_ms\tshare\tstrict_kept_within_1s\tshare_1s\town_fills_before_budget\tkept\tshare_of_own\tkept_new_to_the_first_page\n");
    let mut lowest = 1.0f64;
    for (k, run) in RUNS.iter().enumerate().take(GATE_95) {
        for place in ["1.5", "0.5"] {
            let strict: Vec<&Row> = x
                .of(GATE_250, place)
                .filter(|r| !r.closing(CUTS[0]))
                .collect();
            let first: HashSet<(&str, i8, i64)> = x.of(GATE_95, place).map(Row::key).collect();
            let kept: Vec<&Row> = x.of(k, place).filter(|r| r.kept[0]).collect();
            let keys: HashSet<(&str, i8, i64)> = kept.iter().map(|r| r.key()).collect();
            let mut times: HashMap<(&str, i8), Vec<i64>> = HashMap::new();
            for r in &kept {
                times
                    .entry((r.coin.as_str(), r.sd))
                    .or_default()
                    .push(r.t_in);
            }
            let same = strict.iter().filter(|r| keys.contains(&r.key())).count();
            let near = strict
                .iter()
                .filter(|r| {
                    times
                        .get(&(r.coin.as_str(), r.sd))
                        .is_some_and(|v| v.iter().any(|&t| (t - r.t_in).abs() <= 1_000))
                })
                .count();
            let own = x.of(k, place).filter(|r| !r.closing(CUTS[0])).count();
            let share = |a: usize, b: usize| {
                if b > 0 {
                    f64_from_usize(a) / f64_from_usize(b)
                } else {
                    0.0
                }
            };
            let shares = [
                share(same, strict.len()),
                share(near, strict.len()),
                share(kept.len(), own),
            ];
            if k == 0 && place == "1.5" {
                lowest = shares.into_iter().fold(1.0, f64::min);
            }
            let _ = writeln!(
                out,
                "{}\t{place}\t{}\t{same}\t{}\t{near}\t{}\t{own}\t{}\t{}\t{}",
                run.name,
                strict.len(),
                num(Some(shares[0])),
                num(Some(shares[1])),
                kept.len(),
                num(Some(shares[2])),
                kept.iter().filter(|r| !first.contains(&r.key())).count(),
            );
        }
    }
    (out, lowest)
}

/// Counts beside the main cell: cut sizes, frozen books, fills in seconds over the message limits.
fn counts(x: &Read<'_>) -> String {
    let mut out = String::from("place_pct\tlots\tcut\tcut_by_over_half\tusd_cut_off\tfrozen_or_missing_book\tfills_over_300_in_10s\tfills_over_1200_in_60s\n");
    for place in ["1.5", "0.5"] {
        let kept: Vec<&Row> = x.of(0, place).filter(|r| r.kept[0]).collect();
        let _ = writeln!(
            out,
            "{place}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            kept.len(),
            kept.iter().filter(|r| r.cut < r.size).count(),
            kept.iter().filter(|r| r.cut < r.size / 2.0).count(),
            num(Some(kept.iter().map(|r| r.size - r.cut).sum())),
            kept.iter().filter(|r| !x.walked(r)).count(),
            kept.iter().filter(|r| r.msgs[0] > LIMITS[0]).count(),
            kept.iter().filter(|r| r.msgs[1] > LIMITS[1]).count(),
        );
    }
    out
}

/// The page's rule of step 1.
fn words(main: &[Lot], lowest: f64) -> String {
    let all: Vec<&Lot> = main.iter().collect();
    let band = wider(by_blocks(&all), by_coin_days(&all));
    let r = mean(all.iter().map(|l| l.r));
    let held =
        r.is_some_and(|x| x > 0.0) && band.0.is_some_and(|lo| lo > 0.0) && lowest >= KEPT_AT_LEAST;
    format!(
        "lots\t{}\nmean_r\t{}\nwider_band\t{}\t{}\nlowest_share_of_fills_kept\t{}\nword\tthe order can be held\t{}\n",
        all.len(),
        num(r),
        num(band.0),
        num(band.1),
        num(Some(lowest)),
        if held { "yes" } else { "no" },
    )
}

pub fn run(a: &HeldReadArgs) -> Result<()> {
    let rows = read_rows(&a.lots)?;
    let books = read_walk(&a.walk)?;
    let missing = rows.iter().filter(|r| !books.contains_key(&r.id)).count();
    anyhow::ensure!(missing == 0, "{missing} lots are not in the walk's output");
    let x = Read {
        rows: &rows,
        books: &books,
    };
    let main = x.lots(x.of(0, "1.5").filter(|r| r.kept[0]), Price::Book);
    let (kept, lowest) = kept_table(&x);
    let (joint_books, pairs) = joint(&a.live, &main.iter().collect::<Vec<_>>())?;
    std::fs::create_dir_all(&a.out).context("out dir")?;
    for (name, text) in [
        ("main", main_table(&main)),
        ("rows", rows_table(&x)),
        ("kept", kept),
        ("counts", counts(&x)),
        ("joint", joint_books),
        ("pairs", pairs),
        ("words", words(&main, lowest)),
    ] {
        std::fs::write(a.out.join(format!("h-{name}.tsv")), text)?;
    }
    println!("lots\t{}\nmain\t{}", rows.len(), main.len());
    Ok(())
}
