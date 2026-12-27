//! The tables: the books on one 500 $ deposit a grid, the step against the coin, the coins that left.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

use alpha::wickentry::book::read::drawdown_of;
use alpha::wickentry::book::{grant, Lot};
use alpha::wickentry::tape::DAY_MS;
use anyhow::{Context, Result};

use super::stats::{count, of_sum, Sides};
use super::steps::{fine, price, Change};
use super::{date, month, Item, Range, GMT4};

const GRIDS: [u32; 4] = [0, 500, 250, 750];
/// the planned stop, $: R = $ / 5
const R_USD: f64 = 5.0;

type Book<'r, 'a> = Vec<&'r Item<'a>>;

/// The lots of a rule that fit the 500 $ of their grid; the BABYUSDT lot is in none.
fn book<'r, 'a>(r: &'r Range<'a>, rule: impl Fn(&Item) -> bool) -> Book<'r, 'a> {
    let kept: Vec<&Item> = r.items.iter().filter(|x| !x.baby && rule(x)).collect();
    let at: HashMap<*const Lot, &Item> =
        kept.iter().map(|&x| (std::ptr::from_ref(x.l), x)).collect();
    let lots: Vec<&Lot> = kept.iter().map(|x| x.l).collect();
    grant(&lots)
        .into_iter()
        .filter_map(|l| at.get(&std::ptr::from_ref(l)).copied())
        .collect()
}

fn usd(v: &[&Item]) -> f64 {
    v.iter().map(|x| x.usd).sum::<f64>() / 4.0
}

fn lots(v: &[&Item]) -> f64 {
    count(v.len()) / 4.0
}

/// A grid's largest fall of closed $, the mean of the four.
fn fall(v: &[&Item]) -> f64 {
    let grid = |g: u32| {
        let mut exits: Vec<(i64, f64)> = v
            .iter()
            .filter(|x| x.l.phase == g)
            .map(|x| (x.l.t_out, x.usd))
            .collect();
        drawdown_of(&mut exits).0
    };
    GRIDS.into_iter().map(grid).sum::<f64>() / 4.0
}

/// `$, fall, minuses, trades, won %, worst lot` of a book.
fn stats(v: &[&Item]) -> String {
    let minus = v.iter().map(|x| x.usd.min(0.0)).sum::<f64>() / 4.0;
    let won = count(v.iter().filter(|x| x.usd > 0.0).count()) / count(v.len()).max(1.0);
    let worst = v.iter().map(|x| x.usd).fold(0.0, f64::min);
    format!(
        "{:.2}\t{:.2}\t{minus:.2}\t{:.2}\t{:.1}\t{worst:.1}",
        usd(v),
        fall(v),
        lots(v),
        100.0 * won
    )
}

fn sides<'r, 'a>(v: &[&'r Item<'a>]) -> [(&'static str, Book<'r, 'a>); 3] {
    let of = |keep: fn(i8) -> bool| v.iter().copied().filter(|x| keep(x.l.sd)).collect();
    [
        ("all", v.to_vec()),
        ("long", of(|sd| sd > 0)),
        ("short", of(|sd| sd < 0)),
    ]
}

/// What `a` holds and `b` does not.
fn only<'r, 'a>(a: &[&'r Item<'a>], b: &[&Item]) -> Book<'r, 'a> {
    let has: HashSet<*const Lot> = b.iter().map(|x| std::ptr::from_ref(x.l)).collect();
    a.iter()
        .copied()
        .filter(|x| !has.contains(&std::ptr::from_ref(x.l)))
        .collect()
}

/// (`a` less `b`)'s $ and its 95 % bands by 3-day blocks and by coins.
fn less(r: &Range, a: &[&Item], b: &[&Item]) -> String {
    let mut blocks: BTreeMap<i64, f64> = BTreeMap::new();
    let mut coins: BTreeMap<&str, f64> = BTreeMap::new();
    for (v, sign) in [(a, 0.25), (b, -0.25)] {
        for x in v {
            let block = ((x.l.t_in + GMT4).div_euclid(DAY_MS) - r.first).div_euclid(3);
            *blocks.entry(block).or_default() += sign * x.usd;
            *coins.entry(&x.l.coin).or_default() += sign * x.usd;
        }
    }
    let (b_lo, b_hi) = of_sum(&blocks);
    let (c_lo, c_hi) = of_sum(&coins);
    format!(
        "{:.2}\t{b_lo:.1}\t{b_hi:.1}\t{c_lo:.1}\t{c_hi:.1}",
        usd(a) - usd(b)
    )
}

fn books(r: &Range, out: &Path) -> Result<()> {
    let stored = book(r, |x| x.stored);
    let now = book(r, |x| x.in_force);
    let k = book(r, |x| x.kept);
    let mut added: BTreeMap<&str, f64> = BTreeMap::new();
    for x in only(&k, &now) {
        *added.entry(&x.l.coin).or_default() += x.usd / 4.0;
    }
    let top = added
        .iter()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map_or("-", |x| x.0);
    let rest = book(r, |x| x.in_force || (x.kept && x.l.coin != top));
    let every = book(r, |_| true);
    let all = [
        ("live, as stored", &stored),
        ("live, step in force", &now),
        ("K", &k),
        ("K less its top coin", &rest),
        ("every contract", &every),
    ];
    let mut t = String::from("book\tside\tusd\tfall\tminuses\ttrades\twon\tworst\n");
    let mut m = String::from("book\tmonth\tside\tusd\ttrades\n");
    for (name, v) in all {
        for (side, s) in sides(v) {
            let _ = writeln!(t, "{name}\t{side}\t{}", stats(&s));
            let mut months: BTreeMap<String, Book> = BTreeMap::new();
            for x in s {
                months.entry(month(x.l.t_out)).or_default().push(x);
            }
            for (label, v) in months {
                let _ = writeln!(
                    m,
                    "{name}\t{label}\t{side}\t{:.1}\t{:.2}",
                    usd(&v),
                    lots(&v)
                );
            }
        }
    }
    std::fs::write(out.join("books.tsv"), t)?;
    std::fs::write(out.join("months.tsv"), m)?;

    let mut t = String::from("row\tvalue\tblock_lo\tblock_hi\tcoin_lo\tcoin_hi\n");
    for (name, base) in [("stored", &stored), ("in force", &now)] {
        for (row, v) in [("K", &k), ("K less its top coin", &rest)] {
            let _ = writeln!(t, "{row} less live {name}, $\t{}", less(r, v, base));
        }
        let scaled = usd(base) * fall(&k) / fall(base);
        let _ = writeln!(t, "live {name} at K's fall, $\t{scaled:.2}");
    }
    let _ = writeln!(
        t,
        "live in force less live stored, $\t{}",
        less(r, &now, &stored)
    );
    let _ = writeln!(
        t,
        "K's top coin: {top}, $ added\t{:.2}",
        added.get(top).copied().unwrap_or(0.0)
    );
    let _ = writeln!(t, "coins K adds lots of\t{}", added.len());
    let _ = writeln!(
        t,
        "coins of them in plus\t{}",
        added.values().filter(|&&x| x > 0.0).count()
    );
    std::fs::write(out.join("compare.tsv"), t)?;

    let plus = only(&k, &now);
    let mut s = Sides::default();
    for x in &plus {
        s.put(&x.l.coin, "", true, x.usd / R_USD);
    }
    for x in &now {
        s.put(&x.l.coin, "", false, x.usd / R_USD);
    }
    let g = s.gap();
    let mut t = String::from("row\tlots\tusd\n");
    let mut row = |name: &str, v: &[&Item]| {
        let _ = writeln!(t, "{name}\t{:.2}\t{:.2}", lots(v), usd(v));
    };
    row("K takes, live in force does not", &plus);
    row(
        "live in force takes, K does not (the 500 $ were busy)",
        &only(&now, &k),
    );
    row(
        "live as stored took by a step not in force",
        &stored
            .iter()
            .copied()
            .filter(|x| !x.in_force)
            .collect::<Vec<_>>(),
    );
    row(
        "left out by a step not in force",
        &now.iter()
            .copied()
            .filter(|x| !x.stored)
            .collect::<Vec<_>>(),
    );
    for (name, v) in [
        ("live as stored", &stored),
        ("live in force", &now),
        ("K", &k),
    ] {
        row(
            &format!("on a coin's listing day, {name}"),
            &v.iter()
                .copied()
                .filter(|x| x.listing_day)
                .collect::<Vec<_>>(),
        );
    }
    let baby: Vec<&Item> = r.items.iter().filter(|x| x.baby).collect();
    row("the BABYUSDT lot, apart", &baby);
    let takes = |f: fn(&Item) -> bool| {
        if baby.iter().any(|x| f(x)) {
            "takes it"
        } else {
            "leaves it"
        }
    };
    let _ = writeln!(
        t,
        "BABYUSDT: live stored {}, in force {}, K {}\t-\t-",
        takes(|x| x.stored),
        takes(|x| x.in_force),
        takes(|x| x.kept)
    );
    let _ = writeln!(
        t,
        "R of the lots K adds less R of live's: {:.3} less {:.3} = {:.3} [{:.3} .. {:.3}]\t-\t-",
        g.a, g.b, g.diff, g.lo, g.hi
    );
    std::fs::write(out.join("moved.tsv"), t)?;
    Ok(())
}

/// Thirds of the lots' day volume and day range, of the day before the blow.
struct Thirds {
    vol: [f64; 2],
    range: [f64; 2],
}

impl Thirds {
    fn new(items: &[&Item]) -> Self {
        let cut = |mut v: Vec<f64>| {
            v.sort_by(f64::total_cmp);
            [1, 2].map(|k| v.get(v.len() * k / 3).copied().unwrap_or(0.0))
        };
        Thirds {
            vol: cut(items.iter().filter_map(|x| x.l.vol).collect()),
            range: cut(items.iter().filter_map(|x| x.range).collect()),
        }
    }
    fn of(&self, x: &Item) -> Option<String> {
        let band = |cuts: &[f64; 2], v: f64| cuts.iter().filter(|&&c| v >= c).count();
        Some(format!(
            "{}{}",
            band(&self.vol, x.l.vol?),
            band(&self.range, x.range?)
        ))
    }
}

/// The first change of a coin that carried it across 0.01 %.
fn crossing<'r>(r: &'r Range, coin: &str) -> Option<&'r Change> {
    r.lines
        .get(coin)?
        .changes
        .iter()
        .copied()
        .find(|c| c.crossed().is_some())
}

/// Which side a lot stands on in a comparison, `None` = not of it.
type Side<'f> = dyn Fn(&Item) -> Option<bool> + 'f;

fn step_and_coin(r: &Range, out: &Path) -> Result<()> {
    let items: Vec<&Item> = r.items.iter().filter(|x| !x.baby).collect();
    let thirds = Thirds::new(&items);
    // the step in force, judged at one price (the coin's first crossing): the exchange's change alone moves a lot across
    let crossed = |out_of: Option<bool>| {
        move |x: &Item| {
            let c = crossing(r, &x.l.coin)?;
            let fits = out_of.is_none_or(|o| c.crossed() == Some(o));
            fits.then(|| {
                fine(
                    r.lines.get(&x.l.coin).map_or(0, |l| l.at(x.l.t_blow)),
                    c.price,
                )
            })
        }
    };
    let placebo = |x: &Item| {
        let line = r.lines.get(&x.l.coin)?;
        let first = line.changes.first()?;
        crossing(r, &x.l.coin)
            .is_none()
            .then_some(x.l.t_blow >= first.at)
    };
    let own = |x: &Item| Some(x.in_force);
    let gone = |x: &Item| {
        let c = crossing(r, &x.l.coin);
        match c {
            Some(c) if c.crossed() == Some(true) && x.l.t_blow >= c.at && !x.in_force => Some(true),
            None if x.in_force => Some(false),
            _ => None,
        }
    };
    let (out_of, into, both) = (crossed(Some(true)), crossed(Some(false)), crossed(None));
    // (row, side, the same coin only, inside the thirds)
    let rows: [(&str, &Side, bool, bool); 9] = [
        (
            "taken out by the exchange: fine side less coarse, the same coin",
            &out_of,
            true,
            false,
        ),
        (
            "brought in by the exchange: fine side less coarse, the same coin",
            &into,
            true,
            false,
        ),
        (
            "both directions: fine side less coarse, the same coin",
            &both,
            true,
            false,
        ),
        (
            "both directions, the same coin, inside thirds of volume and range",
            &both,
            true,
            true,
        ),
        (
            "placebo, a change that crossed nothing: after less before, the same coin",
            &placebo,
            true,
            false,
        ),
        (
            "every coin with both kinds: fine less coarse, the same coin",
            &own,
            true,
            false,
        ),
        (
            "every coin with both kinds, the same coin, inside thirds",
            &own,
            true,
            true,
        ),
        (
            "all coins: fine less coarse, inside thirds",
            &own,
            false,
            true,
        ),
        (
            "after the coarsening, left out, less fine lots of coins that never crossed",
            &gone,
            false,
            false,
        ),
    ];
    let mut t = String::from("row\tcoins\tlots_a\tlots_b\tr_a\tr_b\tdiff\tlo\thi\n");
    for (name, side, same_coin, inside) in rows {
        let mut s = Sides::default();
        for x in &items {
            let Some(a) = side(x) else { continue };
            let mut stratum = String::new();
            if inside {
                let Some(third) = thirds.of(x) else { continue };
                stratum = if same_coin {
                    format!("{}|{third}", x.l.coin)
                } else {
                    third
                };
            }
            s.put(&x.l.coin, &stratum, a, x.usd / R_USD);
        }
        let s = if same_coin { s.paired() } else { s };
        let g = s.gap();
        let _ = writeln!(
            t,
            "{name}\t{}\t{:.2}\t{:.2}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}",
            s.units(),
            g.n_a / 4.0,
            g.n_b / 4.0,
            g.a,
            g.b,
            g.diff,
            g.lo,
            g.hi
        );
    }
    std::fs::write(out.join("stepcoin.tsv"), t)?;
    picks(&items, out)
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

/// What the list by the step picks: the fine lots beside the coarse ones.
fn picks(items: &[&Item], out: &Path) -> Result<()> {
    let mut t = String::from(
        "lots\tcoins\tlots_a_grid\tmedian_price\tmedian_day_musd\tmedian_day_range_pct\tmedian_blow_pct\tr_a_lot\n",
    );
    for (name, want) in [("fine", true), ("coarse", false)] {
        let v: Vec<&Item> = items
            .iter()
            .copied()
            .filter(|x| x.in_force == want)
            .collect();
        let coins: HashSet<&str> = v.iter().map(|x| x.l.coin.as_str()).collect();
        let _ = writeln!(
            t,
            "{name}\t{}\t{:.2}\t{:.5}\t{:.1}\t{:.1}\t{:.2}\t{:.3}",
            coins.len(),
            lots(&v),
            median(v.iter().map(|x| x.l.p_in).collect()),
            median(v.iter().filter_map(|x| x.l.vol).collect()) / 1e6,
            100.0 * median(v.iter().filter_map(|x| x.range).collect()),
            median(v.iter().map(|x| x.l.blow_pct.abs()).collect()),
            usd(&v) / lots(&v) / R_USD
        );
    }
    std::fs::write(out.join("picks.tsv"), t)?;
    Ok(())
}

/// Every candidate change, and the coins the exchange took out of the list with the day each came back.
fn leavers(r: &Range, out: &Path) -> Result<()> {
    let stamp = |t: i64| {
        chrono::DateTime::from_timestamp_millis(t)
            .map_or_else(String::new, |d| d.format("%Y-%m-%d %H:%M:%S").to_string())
    };
    let mut t = String::from(
        "coin\tlast_old_day\tfirst_new_day\told\tnew\tcrossed\tat_utc\tprice\toff_before\toff_after\trefused\n",
    );
    for c in r.changes {
        let at = if c.at > 0 { stamp(c.at) } else { "-".into() };
        let crossed = match c.crossed().filter(|_| c.refused.is_empty()) {
            Some(true) => "out",
            Some(false) => "in",
            None => "-",
        };
        let _ = writeln!(
            t,
            "{}\t{}\t{}\t{}\t{}\t{crossed}\t{at}\t{}\t{:.3}\t{:.3}\t{}",
            c.coin,
            date(c.day_old),
            date(c.day_new),
            price(c.old),
            price(c.new),
            c.price,
            c.off_before,
            c.off_after,
            c.refused
        );
    }
    std::fs::write(out.join("changes.tsv"), t)?;

    let mut t = String::from(
        "coin\tleft\told\tnew\tprice\tback\thow\tlots_before\tusd_before\tlots_out\tusd_out\n",
    );
    let mut all: Vec<&Change> = r
        .changes
        .iter()
        .filter(|c| c.refused.is_empty() && c.crossed() == Some(true))
        .collect();
    all.sort_by_key(|c| c.at);
    for c in all {
        let Some(line) = r.lines.get(&c.coin) else {
            continue;
        };
        let back = (c.at.div_euclid(DAY_MS) + 1..=r.last).find(|&d| {
            r.bars
                .get(&c.coin)
                .and_then(|b| b.get(&d))
                .is_some_and(|b| fine(line.at((d + 1) * DAY_MS - 1), price(b.close)))
        });
        let how = match back {
            None => "-",
            Some(d)
                if line
                    .changes
                    .iter()
                    .any(|x| x.at > c.at && x.at < (d + 1) * DAY_MS) =>
            {
                "the exchange's next change"
            }
            Some(_) => "the price",
        };
        let end = back.map_or(i64::MAX, |d| d * DAY_MS);
        let mine = |x: &&Item| x.l.coin == c.coin && !x.baby;
        let before: Vec<&Item> = r
            .items
            .iter()
            .filter(mine)
            .filter(|x| x.l.t_blow < c.at && x.in_force)
            .collect();
        let gone: Vec<&Item> = r
            .items
            .iter()
            .filter(mine)
            .filter(|x| x.l.t_blow >= c.at && x.l.t_blow < end && !x.in_force)
            .collect();
        let _ = writeln!(
            t,
            "{}\t{}\t{}\t{}\t{}\t{}\t{how}\t{:.2}\t{:.1}\t{:.2}\t{:.1}",
            c.coin,
            date(c.at.div_euclid(DAY_MS)),
            price(c.old),
            price(c.new),
            c.price,
            back.map_or_else(|| "did not".into(), date),
            lots(&before),
            usd(&before),
            lots(&gone),
            usd(&gone)
        );
    }
    std::fs::write(out.join("leavers.tsv"), t)?;
    Ok(())
}

pub fn write(r: &Range, out: &Path) -> Result<()> {
    books(r, out).context("the books")?;
    step_and_coin(r, out).context("step against coin")?;
    leavers(r, out).context("the changes")?;
    let coins: HashSet<&str> = r.items.iter().map(|x| x.l.coin.as_str()).collect();
    let listed = r.lines.len();
    let real: Vec<&Change> = r.changes.iter().filter(|c| c.refused.is_empty()).collect();
    let changed: HashSet<&str> = real.iter().map(|c| c.coin.as_str()).collect();
    let with = |f: fn(&Change) -> bool| real.iter().filter(|c| f(c)).count();
    let mut refused: BTreeMap<&str, usize> = BTreeMap::new();
    for c in r.changes.iter().filter(|c| !c.refused.is_empty()) {
        *refused.entry(c.refused).or_default() += 1;
    }
    let mut hours = [0usize; 24];
    for c in &real {
        if let Some(h) = usize::try_from(c.at.rem_euclid(DAY_MS) / 3_600_000)
            .ok()
            .and_then(|h| hours.get_mut(h))
        {
            *h += 1;
        }
    }
    let said = format!(
        "coins with a day\t{listed}\ncoins with a lot\t{}\ncoins changed\t{}\nchanges\t{}\nfiner\t{}\ncoarser\t{}\nout of the list\t{}\ninto the list\t{}\nrefused\t{refused:?}\nby UTC hour\t{hours:?}\n",
        coins.len(),
        changed.len(),
        real.len(),
        with(|c| !c.coarser()),
        with(Change::coarser),
        with(|c| c.crossed() == Some(true)),
        with(|c| c.crossed() == Some(false)),
    );
    std::fs::write(out.join("summary.tsv"), &said)?;
    print!("{said}");
    Ok(())
}
