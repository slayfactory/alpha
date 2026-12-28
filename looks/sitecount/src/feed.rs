//! A book's feed as text: a line `sitefeed 3`, then a lot a line, tab-separated. A lot the row does not take has the first eleven
//! fields alone. A print is `dt:coins`, `dt` from the fill. The prints are cut where no order of the book can reach them: an order
//! is at most the $ that traded against it (`usd`) x the size rule, and an exit's limit has at least a tenth of a print.

use std::collections::HashMap;
use std::fmt::Write as _;

use crate::count::{Body, Lot, Prints, Quote, Stop, Take};

/// 2: the prints of the limit at the stop are kept to ten orders. 3: a lot whose exit took at once at the engine's size carries
/// them too, its time marked `*`. A feed before would be counted short or past the limit, so it is refused.
const HEAD: &str = "sitefeed 3";
/// before the time of a limit at the stop: at the engine's size the exit took at once
const AT_ONCE: char = '*';

/// A book: its lots in the order (grid, fill time, coin) and the coins' names.
#[derive(Debug, Default, PartialEq)]
pub struct Feed {
    pub coins: Vec<String>,
    pub lots: Vec<Lot>,
}

fn opt(out: &mut String, v: Option<f64>) {
    if let Some(v) = v {
        let _ = write!(out, "{v}");
    }
}

fn side(out: &mut String, d: &[f64; 14]) {
    for (i, v) in d.iter().enumerate() {
        let _ = write!(out, "{}{v}", if i == 0 { "" } else { "," });
    }
}

fn quote(out: &mut String, q: Option<&Quote>) {
    let Some(q) = q else { return };
    let _ = write!(out, "{};", q.top);
    side(out, &q.depth);
    out.push(';');
    opt(out, q.cap);
    out.push(';');
    opt(out, q.own);
    out.push(';');
    if let Some((top, depth)) = &q.after {
        let _ = write!(out, "{top};");
        side(out, depth);
    } else {
        out.push(';');
    }
}

/// The prints up to the one that completes `need` coins, with a hundredth to spare.
fn prints(out: &mut String, list: &Prints, t_in: i64, need: f64) {
    let mut got = 0.0;
    for (i, &(at, c)) in list.iter().enumerate() {
        let _ = write!(out, "{}{}:{c}", if i == 0 { "" } else { "," }, at - t_in);
        got += c;
        if got > need * 1.01 {
            break;
        }
    }
}

/// How far the prints of the limit at the stop and of the take are kept, in orders: enough for a share of each print of 1 over
/// that many.
#[derive(Clone, Copy)]
pub struct Reach {
    pub stop: f64,
    pub take: f64,
}

/// The page's: an exit's limit has at least a tenth of a print.
pub const PAGE: Reach = Reach {
    stop: 10.0,
    take: 10.0,
};

/// The text of the lots of one grid.
#[must_use]
pub fn write(coins: &[String], lots: &[Lot], grid: u32) -> String {
    write_to(coins, lots, grid, PAGE)
}

/// `write` with its own reach of the prints.
#[must_use]
pub fn write_to(coins: &[String], lots: &[Lot], grid: u32, far: Reach) -> String {
    let mut out = format!("{HEAD}\n");
    for l in lots.iter().filter(|l| l.grid == grid) {
        let name = usize::try_from(l.coin)
            .ok()
            .and_then(|i| coins.get(i))
            .map_or("", String::as_str);
        let _ = write!(
            out,
            "{}\t{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            l.grid, l.sd, l.t_in, l.t_out, l.p_in, l.stop_px, l.net, l.size, l.usd, l.past
        );
        if let Some(b) = &l.body {
            let _ = write!(
                out,
                "\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t",
                b.month,
                u8::from(b.ruled),
                u8::from(b.listed),
                u8::from(b.how4),
                b.scale,
                b.others,
                b.mfe,
                b.mae,
                b.tape
            );
            quote(&mut out, b.exit.as_ref());
            out.push('\t');
            quote(&mut out, b.early.as_ref());
            out.push('\t');
            quote(&mut out, b.late.as_ref().map(|x| &x.1));
            out.push('\t');
            if let Some((at, _)) = b.late {
                let _ = write!(out, "{at}");
            }
            out.push('\t');
            let reach = l.usd.max(0.0) * b.scale / l.p_in;
            if let Some(s) = &b.stop {
                if s.at_once {
                    out.push(AT_ONCE);
                }
                let _ = write!(out, "{}\t{}\t", s.t, s.net);
                prints(&mut out, &s.may, l.t_in, reach * far.stop);
            } else {
                out.push_str("\t\t");
            }
            out.push('\t');
            if let Some(t) = &b.take {
                let _ = write!(out, "{}\t", t.price);
                opt(&mut out, t.share);
                out.push('\t');
                prints(&mut out, &t.quals, l.t_in, reach * far.take);
            } else {
                out.push_str("\t\t");
            }
        }
        out.push('\n');
    }
    out
}

fn num<T: std::str::FromStr>(s: &str) -> Result<T, String> {
    s.parse().map_err(|_| format!("not a number: `{s}`"))
}

fn maybe(s: &str) -> Result<Option<f64>, String> {
    (!s.is_empty()).then(|| num(s)).transpose()
}

fn bands(s: &str) -> Result<[f64; 14], String> {
    let mut out = [0.0; 14];
    let mut n = 0;
    for (slot, v) in out.iter_mut().zip(s.split(',')) {
        *slot = num(v)?;
        n += 1;
    }
    if n == 14 {
        Ok(out)
    } else {
        Err(format!("a side of {n} bands"))
    }
}

fn read_quote(s: &str) -> Result<Option<Quote>, String> {
    if s.is_empty() {
        return Ok(None);
    }
    let mut f = s.split(';');
    let mut next = || f.next().ok_or_else(|| "a short quote".to_string());
    let top = num(next()?)?;
    let depth = bands(next()?)?;
    let cap = maybe(next()?)?;
    let own = maybe(next()?)?;
    let after = maybe(next()?)?;
    let after = match after {
        Some(t) => Some((t, bands(next()?)?)),
        None => None,
    };
    Ok(Some(Quote {
        top,
        depth,
        cap,
        own,
        after,
    }))
}

fn read_prints(s: &str, t_in: i64) -> Result<Prints, String> {
    s.split(',')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (at, c) = p.split_once(':').ok_or_else(|| format!("a print `{p}`"))?;
            Ok((t_in + num::<i64>(at)?, num(c)?))
        })
        .collect()
}

fn lot(line: &str, ids: &mut HashMap<String, u32>, coins: &mut Vec<String>) -> Result<Lot, String> {
    let mut f = line.split('\t');
    let mut next = || f.next().ok_or_else(|| "a short line".to_string());
    let grid = num(next()?)?;
    let name = next()?;
    let coin = if let Some(&i) = ids.get(name) {
        i
    } else {
        let i = u32::try_from(coins.len()).map_err(|_| "too many coins".to_string())?;
        ids.insert(name.to_string(), i);
        coins.push(name.to_string());
        i
    };
    let mut l = Lot {
        grid,
        coin,
        sd: num(next()?)?,
        t_in: num(next()?)?,
        t_out: num(next()?)?,
        p_in: num(next()?)?,
        stop_px: num(next()?)?,
        net: num(next()?)?,
        size: num(next()?)?,
        usd: num(next()?)?,
        past: num(next()?)?,
        body: None,
    };
    let Ok(month) = next() else { return Ok(l) };
    let month = num(month)?;
    let ruled = next()? == "1";
    let listed = next()? == "1";
    let how4 = next()? == "1";
    let scale = num(next()?)?;
    let others = num(next()?)?;
    let mfe = num(next()?)?;
    let mae = num(next()?)?;
    let tape = num(next()?)?;
    let exit = read_quote(next()?)?;
    let early = read_quote(next()?)?;
    let late = read_quote(next()?)?;
    let at = next()?;
    let late = match late {
        Some(q) => Some((num(at)?, q)),
        None => None,
    };
    let (t, net, may) = (next()?, next()?, next()?);
    let stop = if t.is_empty() {
        None
    } else {
        let (at_once, t) = match t.strip_prefix(AT_ONCE) {
            Some(rest) => (true, rest),
            None => (false, t),
        };
        Some(Stop {
            t: num(t)?,
            net: num(net)?,
            may: read_prints(may, l.t_in)?,
            at_once,
        })
    };
    let (price, share, quals) = (next()?, next()?, next()?);
    let take = if price.is_empty() {
        None
    } else {
        Some(Take {
            price: num(price)?,
            share: maybe(share)?,
            quals: read_prints(quals, l.t_in)?,
        })
    };
    l.body = Some(Box::new(Body {
        month,
        ruled,
        listed,
        how4,
        scale,
        others,
        mfe,
        mae,
        tape,
        exit,
        early,
        late,
        stop,
        take,
    }));
    Ok(l)
}

/// # Errors
/// A text that is not a feed.
pub fn read(text: &str) -> Result<Feed, String> {
    let mut lines = text.lines();
    if lines.next() != Some(HEAD) {
        return Err(format!("not a feed of this version: `{HEAD}` is read"));
    }
    let (mut ids, mut out) = (HashMap::new(), Feed::default());
    for line in lines {
        let l = lot(line, &mut ids, &mut out.coins)?;
        out.lots.push(l);
    }
    Ok(out)
}
