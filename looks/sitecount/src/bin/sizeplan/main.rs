//! TK-1125, the size plan's second round (`kb/task/TK-1125/size-weight.md`): the fill share both ways, one weight for every lot
//! (H-628), leverage by the deposit (H-629), over the lots of `alpha-look assembly --site 4 --size`. usage:
//! sizeplan <dir 4 ms> <dir 8 ms> <out dir> <check|all|brake> [threads]
//! sizeplan one <dir> <out dir> <flight ms> <first study day> <day past the last>   (days since 1970; `clean-2025.md`'s P0 / P1)

mod data;
mod measure;
mod rule;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::fmt::Write as _;
use std::process::ExitCode;

use sitecount::count::{count, deal_ruled, How};

use data::{days, load, Data, Range, AS, FJ, OD};
use measure::{counted, Out, DRAWS, SIDES};
use rule::{Lever, Plan, Run, Weight, PAGE};

/// The plans of the owner's table (the critic's, `docs/research/reviews/tk1125-critic-2026-12-28-size-plan.md`).
const fn grown(reinvest: f64, lever: f64, book: f64) -> Plan {
    Plan {
        weight: Weight::Listed,
        ceil: Some(book),
        reinvest: Some(reinvest),
        lever: Lever::Always(lever),
        share: 0.10,
        brake: false,
    }
}

/// H-635: the launch brake inside this counter - all profit back, an order at most 0.5 % of the book, and the fixed 500 $.
fn braked() -> Vec<(String, Plan)> {
    let with = |p: Plan| Plan { brake: true, ..p };
    let back = |lever: f64| grown(1.0, lever, CEILINGS[0]);
    [
        ("0.7x", back(0.7)),
        ("0.7x with the brake", with(back(0.7))),
        ("0.6x", back(0.6)),
        ("1x", back(1.0)),
        ("1x with the brake", with(back(1.0))),
        ("fixed 500 $, 1x", PAGE),
        ("fixed 500 $, 1x with the brake", with(PAGE)),
    ]
    .map(|(what, p)| (what.to_string(), p))
    .to_vec()
}

const TABLE: [(&str, Plan); 6] = [
    ("1: 100 % back, 0.7x, 0.5 %", grown(1.0, 0.7, 0.005)),
    ("2: 100 % back, 0.7x, 1 %", grown(1.0, 0.7, 0.01)),
    ("3: 100 % back, 0.5x, 1 %", grown(1.0, 0.5, 0.01)),
    ("4: 50 % back, 1x, 2 %", grown(0.5, 1.0, 0.02)),
    ("5: 75 % back, 1.5x, 2 %", grown(0.75, 1.5, 0.02)),
    ("page: version 4, 500 $, 1x", PAGE),
];

const SHARES: [f64; 6] = [0.02, 0.05, 0.10, 0.25, 0.50, 1.0];
const BORDERS: [f64; 4] = [1.0, 1.5, 2.0, 3.0];
const CEILINGS: [f64; 2] = [0.005, 0.01];

/// A flight and a range.
type At = (i64, &'static str);

/// What tells one plan from another: its columns and whether the brake is on.
fn key(p: Plan) -> String {
    format!("{}{}", p.names(), if p.brake { "\tbrake" } else { "" })
}

/// What has been counted, so that no plan is counted twice.
struct Book {
    four: Data,
    eight: Data,
    threads: usize,
    got: HashMap<(At, String), Out>,
}

impl Book {
    /// Count what of `jobs` is not counted yet.
    fn count(&mut self, jobs: &[(i64, Range, Plan)]) {
        let mut todo: Vec<(i64, Range, Plan)> = Vec::new();
        for &(flight, r, p) in jobs {
            let known = self.got.contains_key(&((flight, r.name), key(p)));
            if !known
                && !todo
                    .iter()
                    .any(|x| x.0 == flight && x.1.name == r.name && x.2 == p)
            {
                todo.push((flight, r, p));
            }
        }
        let (four, eight, todo_ref, threads) = (&self.four, &self.eight, &todo, self.threads);
        let parts: Vec<(usize, Out)> = std::thread::scope(|scope| {
            let running: Vec<_> = (0..threads)
                .map(|w| {
                    scope.spawn(move || {
                        todo_ref
                            .iter()
                            .enumerate()
                            .skip(w)
                            .step_by(threads)
                            .map(|(i, &(flight, r, p))| {
                                let data = if flight == 4 { four } else { eight };
                                (i, counted(data, r, p))
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            running
                .into_iter()
                .filter_map(|j| j.join().ok())
                .flatten()
                .collect()
        });
        for (i, o) in parts {
            if let Some(&(flight, r, p)) = todo.get(i) {
                self.got.insert(((flight, r.name), key(p)), o);
            }
        }
    }

    fn of(&self, flight: i64, r: Range, p: Plan) -> Out {
        self.got
            .get(&((flight, r.name), key(p)))
            .copied()
            .unwrap_or_default()
    }
}

const HEAD: &str = "what\tms\trange\tweight\tceiling\tgrowth\tlev\tshare %\tside\tfall %\twith open %\tbad %\t+-\trr\t$\tgrids dead\n";

/// One row a side: the measures in the owner's order.
fn rows(out: &mut String, what: &str, flight: i64, r: Range, p: Plan, o: &Out) {
    for (name, x) in SIDES.iter().zip(&o.side) {
        let _ = writeln!(
            out,
            "{what}\t{flight}\t{}\t{}\t{name}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{:.0}\t{}",
            r.name,
            p.names(),
            x.fall,
            x.open,
            x.bad,
            x.err,
            x.rr,
            x.usd,
            o.dead,
        );
    }
}

/// A table of plans at both flights on both ranges.
fn table(book: &mut Book, plans: &[(String, Plan)]) -> String {
    let mut jobs = Vec::new();
    for &(_, p) in plans {
        for flight in [4, 8] {
            for r in [FJ, OD] {
                jobs.push((flight, r, p));
            }
        }
    }
    book.count(&jobs);
    let mut out = String::from(HEAD);
    for (what, p) in plans {
        for flight in [4, 8] {
            for r in [FJ, OD] {
                rows(&mut out, what, flight, r, *p, &book.of(flight, r, *p));
            }
        }
    }
    out
}

/// A number as the table prints it, to compare by what is read.
fn at(v: f64, per: f64) -> i64 {
    #[allow(clippy::cast_possible_truncation)]
    let x = (v * per).round() as i64;
    x
}

/// The reading rule of a border: fall, bad case and risk / reward not worse than the base's at 4 ms, the bad case not at 8 ms.
fn passes(book: &Book, r: Range, p: Plan, base: Plan) -> bool {
    let (p4, b4) = (book.of(4, r, p).all(), book.of(4, r, base).all());
    let (p8, b8) = (book.of(8, r, p).all(), book.of(8, r, base).all());
    at(p4.fall, 10.0) <= at(b4.fall, 10.0)
        && at(p4.bad, 10.0) <= at(b4.bad, 10.0)
        && at(p4.rr, 100.0) >= at(b4.rr, 100.0)
        && at(p8.bad, 10.0) <= at(b8.bad, 10.0)
}

/// Among the plans that pass on `r`, the smallest 4 ms bad case (then the most income).
fn chosen(book: &Book, r: Range, plans: &[Plan], base: Plan) -> Option<Plan> {
    plans
        .iter()
        .copied()
        .filter(|&p| passes(book, r, p, base))
        .min_by(|&a, &b| {
            let (a, b) = (book.of(4, r, a).all(), book.of(4, r, b).all());
            a.bad.total_cmp(&b.bad).then(b.usd.total_cmp(&a.usd))
        })
}

/// The best working plan of a range: the most 4 ms income among those whose fall and bad case are not above the page's at 4 ms and
/// whose bad case is not above it at 8 ms.
fn best(book: &Book, r: Range, plans: &[Plan]) -> Option<Plan> {
    let (four, eight) = (book.of(4, r, PAGE).all(), book.of(8, r, PAGE).all());
    plans
        .iter()
        .copied()
        .filter(|&p| {
            let (a, b) = (book.of(4, r, p).all(), book.of(8, r, p).all());
            at(a.fall, 10.0) <= at(four.fall, 10.0)
                && at(a.bad, 10.0) <= at(four.bad, 10.0)
                && at(b.bad, 10.0) <= at(eight.bad, 10.0)
        })
        .max_by(|&a, &b| {
            book.of(4, r, a)
                .all()
                .usd
                .total_cmp(&book.of(4, r, b).all().usd)
        })
}

/// The gate: the page's counting of version 4 (500 $ fixed, 1x, market 100 %, the engine's border).
fn gate(data: &Data) -> String {
    let mut out = String::from("range\tgrid 0 $\tfour grids $\ttrades\n");
    for r in [FJ, OD, AS] {
        let how = How {
            market: None,
            ..PAGE.how()
        };
        let each: Vec<(f64, usize)> = data
            .iter()
            .map(|g| {
                let mut run = Run::new(PAGE, g, false);
                let order: Vec<(usize, i64)> =
                    days(g, r).iter().flatten().map(|&at| (at, 0)).collect();
                let c = deal_ruled(&g.lots, order.into_iter(), &how, &mut run);
                (c.taken.iter().map(|t| t.pnl).sum(), c.taken.len())
            })
            .collect();
        let _ = writeln!(
            out,
            "{}\t{:.2}\t{:.2}\t{:.2}",
            r.name,
            each.first().map_or(0.0, |x| x.0),
            each.iter().map(|x| x.0).sum::<f64>() / 4.0,
            count(each.iter().map(|x| x.1).sum()) / 4.0,
        );
    }
    out
}

fn put(dir: &str, name: &str, text: &str) -> Result<(), String> {
    let path = format!("{dir}/{name}");
    std::fs::write(&path, text).map_err(|e| format!("{path}: {e}"))
}

/// Item 2: the fill share both ways.
fn shares(book: &mut Book) -> String {
    let plans: Vec<(String, Plan)> = TABLE
        .iter()
        .flat_map(|&(what, p)| SHARES.map(|share| (what.to_string(), Plan { share, ..p })))
        .collect();
    table(book, &plans)
}

/// The settings of item 3: the name, the version 4 they are held against, the ceiling and the growth of the candidates.
fn settings() -> Vec<(&'static str, Plan)> {
    let full = |ceil: Option<f64>| Plan {
        ceil,
        ..grown(1.0, 0.7, 0.01)
    };
    let mut out = vec![("500 $, 1x", PAGE), ("100 % back, 0.7x", full(None))];
    out.push(("100 % back, 0.7x, 0.5 %", full(Some(CEILINGS[0]))));
    out.push(("100 % back, 0.7x, 1 %", full(Some(CEILINGS[1]))));
    out
}

/// What item 3 leaves: its table and reading, the border kept under each base (the February - July choice that also passes
/// October - December), and the bases with the kept ones.
struct Weighed {
    table: String,
    read: String,
    kept: Vec<(Plan, Option<Plan>)>,
    live: Vec<Plan>,
}

/// Item 3: the weight's table and the choice of each setting both ways.
fn weight(book: &mut Book) -> Weighed {
    let mut plans = Vec::new();
    for (what, base) in settings() {
        plans.push((format!("{what}: base"), base));
        if base == PAGE {
            let marked = Plan {
                weight: Weight::Listed,
                ..base
            };
            plans.push((format!("{what}: version 4, every mark"), marked));
        }
        for m in BORDERS {
            let p = Plan {
                weight: Weight::Every(m),
                ..base
            };
            plans.push((format!("{what}: one weight"), p));
        }
    }
    let text = table(book, &plans);
    let mut said = String::from("setting\tborder\tpasses Feb-Jul\tpasses Oct-18Dec\tchosen on\n");
    let mut kept = Vec::new();
    let mut live = Vec::new();
    for (what, base) in settings() {
        let cands = BORDERS.map(|m| Plan {
            weight: Weight::Every(m),
            ..base
        });
        let (fj, od) = (
            chosen(book, FJ, &cands, base),
            chosen(book, OD, &cands, base),
        );
        for p in cands {
            let mut on = Vec::new();
            if fj == Some(p) {
                on.push("Feb-Jul");
            }
            if od == Some(p) {
                on.push("Oct-18Dec");
            }
            let _ = writeln!(
                said,
                "{what}\t{}\t{}\t{}\t{}",
                p.names(),
                passes(book, FJ, p, base),
                passes(book, OD, p, base),
                on.join(" + "),
            );
        }
        let held = fj.filter(|&p| passes(book, OD, p, base));
        kept.push((base, held));
        live.push(base);
        live.extend(held);
    }
    Weighed {
        table: text,
        read: said,
        kept,
        live,
    }
}

/// Item 4: leverage by the deposit under each ceiling's weight.
fn lever(book: &mut Book, kept: &[(Plan, Option<Plan>)]) -> (String, Vec<Plan>) {
    let switch = |from: f64, to: f64, times: f64| Lever::Switch { from, to, times };
    let levers = [
        Lever::Always(0.5),
        Lever::Always(0.7),
        Lever::Always(1.0),
        switch(0.5, 1.0, 2.0),
        switch(0.5, 1.0, 3.0),
        switch(0.7, 1.0, 2.0),
    ];
    let mut plans = Vec::new();
    for c in CEILINGS {
        let base = grown(1.0, 0.7, c);
        let under = kept
            .iter()
            .find(|x| x.0 == base)
            .and_then(|x| x.1)
            .unwrap_or(base);
        for l in levers {
            plans.push(("leverage".to_string(), Plan { lever: l, ..under }));
        }
    }
    let text = table(book, &plans);
    (text, plans.into_iter().map(|x| x.1).collect())
}

/// `clean-2025.md`: the launch plans on one range in this counter. P0 = 0.7x without the brake, P1 = 1x with it; P0 with the
/// brake is what stands where P1 does not. All profit back, an order at most 0.5 % of the book.
fn launch_plans() -> [(&'static str, Plan); 3] {
    let back = |lever: f64| grown(1.0, lever, CEILINGS[0]);
    let with = |p: Plan| Plan { brake: true, ..p };
    [
        ("P0", back(0.7)),
        ("P1", with(back(1.0))),
        ("P0 with the brake", with(back(0.7))),
    ]
}

/// P1 stays the launch plan if its $ is larger than P0's and its bad case not larger by more than 1 point of the peak.
fn p1_stays(p0: &measure::Side, p1: &measure::Side) -> bool {
    p1.usd > p0.usd && p1.bad - p0.bad <= 1.0
}

/// The launch plans' table over one range of one flight's feeds, and the line between P0 and P1.
fn one(data: &Data, flight: i64, r: Range) -> String {
    let mut out = String::from(HEAD);
    let mut got = Vec::new();
    for (what, p) in launch_plans() {
        let o = counted(data, r, p);
        rows(&mut out, what, flight, r, p, &o);
        got.push(o.all());
    }
    if let [p0, p1, _] = got.as_slice() {
        let _ = writeln!(
            out,
            "launch\t{}\t$ P1 - P0 {:+.2}\tbad case P1 - P0, points of the peak {:+.3}",
            if p1_stays(p0, p1) {
                "P1 stays"
            } else {
                "P0 with the brake"
            },
            p1.usd - p0.usd,
            p1.bad - p0.bad
        );
    }
    out
}

fn run_one(args: &[String]) -> Result<(), String> {
    let [dir, out, flight, from, to] = args else {
        return Err(
            "usage: sizeplan one <dir> <out dir> <flight ms> <first study day> <day past the last>"
                .to_string(),
        );
    };
    let number = |s: &str| s.parse::<i64>().map_err(|_| format!("not a number: {s}"));
    let r = Range::between("range", number(from)?, number(to)?);
    let text = one(&load(dir)?, number(flight)?, r);
    print!("{text}");
    put(out, "plans-P.tsv", &text)
}

fn run(args: &[String]) -> Result<(), String> {
    if let [first, rest @ ..] = args {
        if first == "one" {
            return run_one(rest);
        }
    }
    let [four, eight, out, stage, rest @ ..] = args else {
        return Err(
            "usage: sizeplan <dir 4 ms> <dir 8 ms> <out dir> <check|all|brake> [threads]"
                .to_string(),
        );
    };
    let threads = rest.first().and_then(|t| t.parse().ok()).unwrap_or(2);
    let mut book = Book {
        four: load(four)?,
        eight: load(eight)?,
        threads,
        got: HashMap::new(),
    };
    put(out, "gate.tsv", &gate(&book.four))?;
    if stage == "brake" {
        return put(out, "brake.tsv", &table(&mut book, &braked()));
    }
    let owner: Vec<(String, Plan)> = TABLE.map(|(what, p)| (what.to_string(), p)).to_vec();
    put(out, "plans.tsv", &table(&mut book, &owner))?;
    if stage == "check" {
        return Ok(());
    }

    put(out, "shares.tsv", &shares(&mut book))?;
    let weighed = weight(&mut book);
    put(out, "weight.tsv", &weighed.table)?;
    put(out, "weight-read.tsv", &weighed.read)?;
    let (text, levers) = lever(&mut book, &weighed.kept);
    put(out, "lever.tsv", &text)?;

    // the best working plan: the owner's table, the bases and kept borders of item 3, the leverages of item 4
    let mut pool: Vec<Plan> = TABLE.iter().map(|x| x.1).collect();
    pool.extend(weighed.live);
    pool.extend(levers);
    let picks = [
        ("best, chosen on Feb-Jul", best(&book, FJ, &pool)),
        ("best, chosen on Oct-18Dec", best(&book, OD, &pool)),
    ];
    let mut chosen: Vec<(String, Plan)> = picks
        .iter()
        .filter_map(|&(what, p)| p.map(|p| (what.to_string(), p)))
        .collect();
    chosen.push((TABLE[0].0.to_string(), TABLE[0].1));
    chosen.push((TABLE[5].0.to_string(), PAGE));
    put(out, "best.tsv", &table(&mut book, &chosen))?;

    // the last table: the plans already chosen, on August - September
    let mut last = String::from(HEAD);
    book.count(&chosen.iter().map(|x| (4, AS, x.1)).collect::<Vec<_>>());
    for (what, p) in &chosen {
        rows(&mut last, what, 4, AS, *p, &book.of(4, AS, *p));
    }
    put(out, "last.tsv", &last)?;

    let mut names: Vec<&String> = book.got.keys().map(|k| &k.1).collect();
    names.sort();
    names.dedup();
    let fewest = book.got.values().map(|o| o.distinct).min().unwrap_or(0);
    let said = format!(
        "plans counted (share of fills included)\t{}\ncounts (plan x flight x range)\t{}\ndraws a count\t{}\nfewest different draws of a count\t{fewest}\n",
        names.len(),
        book.got.len(),
        DRAWS * 4,
    );
    put(out, "count.tsv", &said)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
