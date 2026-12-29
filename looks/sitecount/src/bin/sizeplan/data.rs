//! The lots of one flight's feeds with what was known of each stick at the send, and the days of a range.

use sitecount::count::Lot;
use sitecount::feed;

pub const GRIDS: [u32; 4] = [0, 250, 500, 750];
pub const DAY_MS: i64 = 86_400_000;
const GMT4: i64 = 4 * 3_600_000;

/// A range: its name, the study days (GMT+4, since 1970) and the first ms past it.
#[derive(Clone, Copy)]
pub struct Range {
    pub name: &'static str,
    pub from: i64,
    pub to: i64,
    before: i64,
}

impl Range {
    /// The study days `from .. to`, every lot in them.
    pub const fn between(name: &'static str, from: i64, to: i64) -> Range {
        Range {
            name,
            from,
            to,
            before: i64::MAX,
        }
    }
}

/// 19 December 00:00 UTC.
const LATE_MS: i64 = 1_797_638_400_000;
pub const FJ: Range = Range {
    name: "Feb-Jul",
    from: 20_485,
    to: 20_666,
    before: i64::MAX,
};
pub const OD: Range = Range {
    name: "Oct-18Dec",
    from: 20_727,
    to: 20_806,
    before: LATE_MS,
};
pub const AS: Range = Range {
    name: "Aug-Sep",
    from: 20_666,
    to: 20_727,
    before: i64::MAX,
};

/// What was known of one lot's stick at the send.
pub struct Stick {
    /// the fill after the send, ms
    pub ahead: i64,
    /// the $ behind the stick, a stop past 10 % of the best price included; `None` = no book
    pub behind: Option<f64>,
    /// the part version 4's size rule keeps
    pub scale: f64,
    /// does version 4's size rule hold this lot (the list's own)?
    pub sizes: bool,
}

/// One grid's lots and their sticks.
pub struct Grid {
    pub lots: Vec<Lot>,
    pub sticks: Vec<Stick>,
}

pub type Data = Vec<Grid>;

pub fn load(dir: &str) -> Result<Data, String> {
    let read = |p: String| std::fs::read_to_string(&p).map_err(|e| format!("{p}: {e}"));
    GRIDS
        .iter()
        .map(|g| {
            let book = feed::read(&read(format!("{dir}/feed-{g}.tsv"))?)?;
            let side = read(format!("{dir}/stick-{g}.tsv"))?;
            let mut sticks = Vec::with_capacity(book.lots.len());
            for (line, l) in side.lines().skip(1).zip(&book.lots) {
                let f: Vec<&str> = line.split('\t').collect();
                let [coin, t_in, t_send, behind, scale, sizes, _, _] = f.as_slice() else {
                    return Err(format!("a stick of {} words", f.len()));
                };
                let num = |s: &str| s.parse::<f64>().map_err(|_| format!("not a number: {s}"));
                let ms = |s: &str| s.parse::<i64>().map_err(|_| format!("not a time: {s}"));
                let name = usize::try_from(l.coin).ok().and_then(|i| book.coins.get(i));
                if name.map(String::as_str) != Some(*coin) || ms(t_in)? != l.t_in {
                    return Err(format!("grid {g}: {coin} {t_in} is not the feed's lot"));
                }
                sticks.push(Stick {
                    ahead: l.t_in - ms(t_send)?,
                    behind: (!behind.is_empty()).then(|| num(behind)).transpose()?,
                    scale: num(scale)?,
                    sizes: *sizes == "1",
                });
            }
            if sticks.len() != book.lots.len() {
                return Err(format!(
                    "grid {g}: {} sticks, {} lots",
                    sticks.len(),
                    book.lots.len()
                ));
            }
            Ok(Grid {
                lots: book.lots,
                sticks,
            })
        })
        .collect()
}

/// The lots of a grid inside a range, a list a study day, each in the grid's order.
pub fn days(grid: &Grid, r: Range) -> Vec<Vec<usize>> {
    let mut out = vec![Vec::new(); usize::try_from(r.to - r.from).unwrap_or(0)];
    for (at, l) in grid.lots.iter().enumerate() {
        let day = (l.t_in + GMT4).div_euclid(DAY_MS);
        if day < r.from || l.t_in >= r.before {
            continue;
        }
        if let Some(v) = usize::try_from(day - r.from)
            .ok()
            .and_then(|i| out.get_mut(i))
        {
            v.push(at);
        }
    }
    out
}
