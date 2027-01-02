//! TK-1129 `kb/task/TK-1129/stop-limit.md`: the forms of the send-ahead joined from lot tables already written, and an order
//! made larger to the same fall. No tape is read; `alpha-rows` deals the joined lots.
//!
//! `xstop join OUT MOMENTS ORD4 ORD11 AHEAD4 AHEAD11 D` - OUT/<form>/ for the forms of [`FORMS`], one table a ground. ORD* are
//! the ordinary order's arms sent 4 | 11 ms, AHEAD* the send-ahead's arms with the same fallbacks; a level lot is one of
//! AHEAD11 that arrived D ms after its send. The ordinary order is sent 11 ms where the coin had over 294 prints at its send,
//! else 4 (`MOMENTS` = `xcrowd`'s `moments.tsv`).
//!
//! `xstop ratio CURVE ROWS OUT` - each row of ROWS beside the ordinary order of CURVE (the same order at sizes x k) made larger
//! or smaller to the row's fall.

use super::*;

/// The prints of 10 ms up to which the ordinary order waits 4 ms and over which form B sends levels.
const CUT: usize = 294;
/// A moment is looked for this far from a send.
const WIN: i64 = 2_000;
const CAP: f64 = 500.0;

/// The joined forms: the ordinary order by the crowd at its size and larger; the send-ahead of the page (its levels and its own
/// fallback sends); A = the ordinary order and every level; B = levels only where the crowd at the 4 % print was over the cut;
/// A15 = the ordinary order x1.5 and the levels; f11-A = A with every wait 11 ms.
pub(crate) const FORMS: [&str; 10] = [
    "ord", "ord125", "ord15", "ord2", "ord4", "s2", "A", "B", "A15", "f11-A",
];

/// A coin's moments, by (time, prints of the 10 ms before): and whether the moment is a fall's 4 % print.
#[derive(Default)]
pub(crate) struct Moments(HashMap<String, Vec<(i64, usize, bool)>>);

impl Moments {
    pub(crate) fn parse(text: &str) -> Result<Self> {
        let mut lines = text.lines();
        let head: Vec<&str> = lines
            .next()
            .context("moments: no head")?
            .split('\t')
            .collect();
        let at = |name: &str| {
            head.iter()
                .position(|&h| h == name)
                .with_context(|| format!("moments: no column {name}"))
        };
        let (coin, t, fall, read, n10) =
            (at("coin")?, at("t")?, at("fall")?, at("read")?, at("n10")?);
        let mut by: HashMap<String, Vec<(i64, usize, bool)>> = HashMap::new();
        for line in lines.filter(|l| !l.is_empty()) {
            let f: Vec<&str> = line.split('\t').collect();
            let get = |i: usize| f.get(i).copied().context("moments: a short line");
            if get(read)? != "1" {
                continue;
            }
            by.entry(get(coin)?.to_owned()).or_default().push((
                get(t)?.parse()?,
                get(n10)?.parse()?,
                get(fall)? == "1",
            ));
        }
        for v in by.values_mut() {
            v.sort_unstable();
        }
        Ok(Self(by))
    }

    /// The prints at the moment nearest to `send`, at most `win` ms from it; of two as near, the earlier.
    fn nearest(&self, coin: &str, send: i64, win: i64) -> Option<usize> {
        let v = self.0.get(coin)?;
        let from = v.partition_point(|m| m.0 < send - win);
        v.iter()
            .skip(from)
            .take_while(|m| m.0 <= send + win)
            .min_by_key(|m| (m.0 - send).abs())
            .map(|m| m.1)
    }

    /// The prints at the ordinary order's own send.
    fn at_send(&self, coin: &str, send: i64) -> usize {
        self.nearest(coin, send, 5)
            .or_else(|| self.nearest(coin, send, WIN))
            .unwrap_or(0)
    }

    /// The prints the robot knows at the 4 % print of this fall: the last one at or before the send, else the nearest moment.
    fn at_fall(&self, coin: &str, send: i64) -> usize {
        self.0
            .get(coin)
            .and_then(|v| {
                let to = v.partition_point(|m| m.0 <= send);
                v.iter().take(to).rev().find(|m| m.2)
            })
            .filter(|m| send - m.0 <= WIN)
            .map(|m| m.1)
            .or_else(|| self.nearest(coin, send, WIN))
            .unwrap_or(0)
    }

    fn slow(&self, l: &Lot) -> bool {
        self.at_send(&l.coin, l.send) > CUT
    }

    fn busy(&self, l: &Lot) -> bool {
        self.at_fall(&l.coin, l.send) > CUT
    }
}

/// One ground's lots of the four arms.
#[derive(Default)]
pub(crate) struct Arms {
    pub ord4: Vec<Lot>,
    pub ord11: Vec<Lot>,
    pub ahead4: Vec<Lot>,
    pub ahead11: Vec<Lot>,
}

/// `l` at `k` times its order, the order not over 500 $ before.
fn sized(l: &Lot, k: f64) -> Lot {
    Lot {
        size: l.size.min(CAP) * k,
        ..l.clone()
    }
}

/// The lots of one form, by (fill, coin, grid).
fn form(name: &str, arms: &Arms, moments: &Moments, d: i64) -> Vec<Lot> {
    let waited = |l: &&Lot, ms: i64| l.arrive - l.send == ms;
    let ordinary = || {
        arms.ord4
            .iter()
            .filter(|l| !moments.slow(l))
            .chain(arms.ord11.iter().filter(|l| moments.slow(l)))
    };
    let levels = || arms.ahead11.iter().filter(move |l| waited(l, d));
    let mut out: Vec<Lot> = match name {
        "s2" => {
            let own4 = arms
                .ahead4
                .iter()
                .filter(|l| waited(l, 4) && !moments.slow(l));
            let own11 = arms
                .ahead11
                .iter()
                .filter(|l| waited(l, 11) && moments.slow(l));
            levels()
                .chain(own4)
                .chain(own11)
                .map(|l| sized(l, 1.0))
                .collect()
        }
        "A" => ordinary().chain(levels()).map(|l| sized(l, 1.0)).collect(),
        "B" => levels()
            .filter(|l| moments.busy(l))
            .chain(ordinary())
            .map(|l| sized(l, 1.0))
            .collect(),
        "A15" => ordinary()
            .map(|l| sized(l, 1.5))
            .chain(levels().map(|l| sized(l, 1.0)))
            .collect(),
        "f11-A" => arms
            .ord11
            .iter()
            .chain(levels())
            .map(|l| sized(l, 1.0))
            .collect(),
        _ => {
            let k = match name {
                "ord125" => 1.25,
                "ord15" => 1.5,
                "ord2" => 2.0,
                "ord4" => 4.0,
                _ => 1.0,
            };
            ordinary().map(|l| sized(l, k)).collect()
        }
    };
    out.sort_by(|a, b| (a.fill, &a.coin, a.grid).cmp(&(b.fill, &b.coin, b.grid)));
    out
}

/// Every form of [`FORMS`] over one ground.
pub(crate) fn forms(arms: &Arms, moments: &Moments, d: i64) -> Vec<(&'static str, Vec<Lot>)> {
    FORMS
        .iter()
        .map(|&n| (n, form(n, arms, moments, d)))
        .collect()
}

pub fn join(a: &[String]) -> Result<()> {
    let [out, moments, ord4, ord11, ahead4, ahead11, d] = a else {
        bail!("usage: xstop join OUT MOMENTS ORD4 ORD11 AHEAD4 AHEAD11 D");
    };
    let d: i64 = d.parse()?;
    if d == 4 || d == 11 {
        bail!("a level that arrived 4 or 11 ms after its send cannot be told from a fallback");
    }
    let moments =
        Moments::parse(&std::fs::read_to_string(moments).with_context(|| moments.clone())?)?;
    // ground -> the ordinary 11 ms table (its head is the joined table's), the four arms' lots
    let mut by: BTreeMap<String, (Table, Arms)> = super::xsplit::tables(ord11)?
        .into_iter()
        .map(|t| {
            let arms = Arms {
                ord11: t.lots.clone(),
                ..Arms::default()
            };
            (t.ground.clone(), (t, arms))
        })
        .collect();
    for (n, dir) in [ord4, ahead4, ahead11].into_iter().enumerate() {
        for t in super::xsplit::tables(dir)? {
            let Some((_, arms)) = by.get_mut(&t.ground) else {
                bail!("{dir}: {} is not in {ord11}", t.ground);
            };
            match n {
                0 => arms.ord4 = t.lots,
                1 => arms.ahead4 = t.lots,
                _ => arms.ahead11 = t.lots,
            }
        }
    }
    for (head, arms) in by.values() {
        for (name, lots) in forms(arms, &moments, d) {
            let t = Table {
                lots,
                ..head.clone()
            };
            save(&t, &Path::new(out).join(name))?;
        }
        println!("join\t{}", head.ground);
    }
    Ok(())
}

/// One size of the ordinary order: x k, its fall %, its $.
#[derive(Clone, Copy)]
pub(crate) struct Point {
    pub k: f64,
    pub fall: f64,
    pub usd: f64,
}

/// The ordinary order's $ at the fall `f`: straight between the nearest fall under it and over it (of sizes with one fall, the
/// smallest order); at or above the largest fall it reaches, its largest $.
pub(crate) fn equal_fall(curve: &[Point], f: f64) -> f64 {
    let most = curve.iter().fold(0.0_f64, |m, p| m.max(p.fall));
    let richest = curve.iter().fold(0.0_f64, |m, p| m.max(p.usd));
    if f >= most {
        return richest;
    }
    let under = curve
        .iter()
        .filter(|p| p.fall <= f)
        .max_by(|a, b| a.fall.total_cmp(&b.fall).then(b.k.total_cmp(&a.k)))
        .map_or((0.0, 0.0), |p| (p.fall, p.usd));
    let over = curve
        .iter()
        .filter(|p| p.fall > f)
        .min_by(|a, b| a.fall.total_cmp(&b.fall).then(a.k.total_cmp(&b.k)));
    over.map_or(richest, |o| {
        under.1 + (o.usd - under.1) * (f - under.0) / (o.fall - under.0)
    })
}

/// The door of an arm's rows: the text before `/`, else the fallback of `r-g-alive-D-fallback-rule`.
fn door(arm: &str) -> Option<&str> {
    if let Some((key, _)) = arm.split_once('/') {
        return Some(key);
    }
    arm.strip_prefix("r-")?;
    arm.split('-').nth(4)
}

/// The mean ratio a (g, rule, door) has over alive 7 | 11 and D 0 - 3: the cells the form is chosen on.
fn cell(arm: &str) -> Option<String> {
    let mut f = arm.strip_prefix("r-")?.split('-');
    let (g, alive, d, door, rule) = (f.next()?, f.next()?, f.next()?, f.next()?, f.next()?);
    let chosen_on = alive != "15" && d.parse::<u8>().is_ok_and(|d| d <= 3);
    chosen_on.then(|| format!("g{g} {rule} fallback {door}"))
}

pub fn ratio(a: &[String]) -> Result<()> {
    let [curve, rows, out] = a else {
        bail!("usage: xstop ratio CURVE ROWS OUT");
    };
    let read = |p: &String| std::fs::read_to_string(p).with_context(|| p.clone());
    let mut curves: HashMap<(String, String), Vec<Point>> = HashMap::new();
    for line in read(curve)?.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let [door, span, k, fall, _, usd, _] = f.as_slice() else {
            bail!("{curve}: {line}");
        };
        curves
            .entry(((*door).to_owned(), (*span).to_owned()))
            .or_default()
            .push(Point {
                k: k.parse()?,
                fall: fall.parse()?,
                usd: usd.parse()?,
            });
    }
    let mut text = String::from(
        "arm\tspan\tlots\tfall\trr\tusd\tordinary_usd\tordinary_equal_fall_usd\tratio\tabove_ordinary_max\n",
    );
    let mut means: BTreeMap<String, (f64, u32)> = BTreeMap::new();
    for line in read(rows)?.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let [arm, span, side, lots, usd, fall, rr] = f.as_slice() else {
            bail!("{rows}: {line}");
        };
        let Some(door) = door(arm).filter(|_| *side == "all") else {
            continue;
        };
        let curve = curves
            .get(&(door.to_owned(), (*span).to_owned()))
            .with_context(|| format!("no curve of {door} {span}"))?;
        let (lots, usd, fall, rr): (u64, f64, f64, f64) =
            (lots.parse()?, usd.parse()?, fall.parse()?, rr.parse()?);
        let equal = equal_fall(curve, fall);
        let one = curve
            .iter()
            .find(|p| (p.k - 1.0).abs() < 1e-9)
            .map_or(0.0, |p| p.usd);
        let above = u8::from(curve.iter().all(|p| fall > p.fall));
        writeln!(
            text,
            "{arm}\t{span}\t{lots}\t{fall:.2}\t{rr:.2}\t{usd:.0}\t{one:.0}\t{equal:.0}\t{:.2}\t{above}",
            usd / equal
        )?;
        if let Some(key) = cell(arm).filter(|_| *span == "feb-jul") {
            let m = means.entry(key).or_default();
            m.0 += usd / equal;
            m.1 += 1;
        }
    }
    std::fs::write(out, text).with_context(|| out.clone())?;
    for (key, (sum, n)) in means {
        println!("mean\t{key}\t{:.3}\t{n}", sum / f64::from(n));
    }
    Ok(())
}

#[cfg(test)]
#[path = "xjoin_tests.rs"]
mod tests;
