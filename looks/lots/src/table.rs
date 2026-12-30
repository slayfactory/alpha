//! The table of one range and one flight: a row per filled order of each stream, with what prices it at any size. Beside it,
//! [`Sends`]: every order sent, filled or not, for the rows that hold the deposit by the orders (`resting=on`).

use std::fmt::Write as _;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{bail, ensure, Context, Result};
use sitecount::MAKER;

/// The most an order of the stored run may be, $.
pub const CAP: f64 = 500.0;
/// The larger order is priced on this step of the multiple, up to [`TOP`].
pub const STEP: f64 = 0.01;
pub const TOP: f64 = 4.0;
/// A take's prints are kept until they can fill the take of an order of this many $.
pub const QUALS_USD: f64 = TOP * CAP;

const MARK: &str = "#alpha-rows\t1";
const SENDS_MARK: &str = "#alpha-sends\t1";
const SENDS_HEAD: &str = "stream\tgrid\tcoin\tsd\tsend\tarrive\tgone\tfilled\tline\tsize";
const HEAD: &str = "stream\tgrid\tcoin\tsd\tsend\tarrive\tfill\tline\tsize\tp_in\tprice\tshare\tt_out\tnet\tt_market\tnet_market\tquals\tcap\tknots";
/// The last column of a table that marks its sends: `0` = the send had no picture of the book.
const HEAD_BOOK: &str = "\tbook";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Stream {
    /// version 4: the list's lots and the still line's (`line`)
    V4,
    /// the 3 - 5 % sticks of the list's coins
    S,
    /// the sticks of still coins outside the list
    C,
}

impl Stream {
    fn name(self) -> &'static str {
        match self {
            Stream::V4 => "v4",
            Stream::S => "s",
            Stream::C => "c",
        }
    }

    fn read(s: &str) -> Result<Self> {
        Ok(match s {
            "v4" => Stream::V4,
            "s" => Stream::S,
            "c" => Stream::C,
            x => bail!("stream {x}"),
        })
    }
}

/// When what the take left goes out, and its result, a share of its $, fees in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exit {
    pub t: i64,
    pub net: f64,
}

/// What a larger order than version 4's meets: the most $ the tape could have filled, and the counter's walk of the exit's book
/// by size, ($ of the order, $ result per $).
#[derive(Clone, Debug, PartialEq)]
pub struct Walk {
    pub cap: f64,
    pub knots: Vec<(f64, f64)>,
}

impl Walk {
    /// The walk's $ per $ at `size`, straight between the knots, flat outside them.
    #[must_use]
    pub fn per_usd(&self, size: f64) -> f64 {
        let k = &self.knots;
        let at = k.partition_point(|x| x.0 < size);
        match (at.checked_sub(1).and_then(|i| k.get(i)), k.get(at)) {
            (Some(a), Some(b)) if b.0 > a.0 => a.1 + (b.1 - a.1) * (size - a.0) / (b.0 - a.0),
            (_, Some(b)) => b.1,
            (Some(a), None) => a.1,
            (None, None) => 0.0,
        }
    }
}

/// Money leaving the market: when, the $ of the order it frees, the result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub t: i64,
    pub freed: f64,
    pub pnl: f64,
}

/// One filled order.
#[derive(Clone, Debug, PartialEq)]
pub struct Lot {
    pub stream: Stream,
    pub grid: u32,
    pub coin: String,
    pub sd: i8,
    /// when the order was sent, arrived and filled, ms
    pub send: i64,
    pub arrive: i64,
    pub fill: i64,
    /// a lot of the still line, outside the list
    pub line: bool,
    /// the order, $, before the ceiling of 500
    pub size: f64,
    pub p_in: f64,
    /// the take: its price and its share of the order
    pub price: f64,
    pub share: f64,
    /// the exit with the limit at the stop as the page has it, and with every stopped lot sold at the market at once
    pub limit: Exit,
    pub market: Exit,
    /// the prints that may fill the take: (ms, coins), in time
    pub quals: Vec<(i64, f64)>,
    pub walk: Option<Walk>,
    /// the send had a picture of the book; true where the table does not say
    pub book: bool,
}

/// The step of the multiple `g` asks for.
#[must_use]
pub fn level(g: f64) -> u32 {
    let n = (g / STEP).round().clamp(0.0, TOP / STEP);
    // a whole number between 0 and 400
    format!("{n:.0}").parse().unwrap_or(0)
}

#[must_use]
pub fn multiple(n: u32) -> f64 {
    f64::from(n) * STEP
}

impl Lot {
    /// The ms from the order's arrival to its fill.
    #[must_use]
    pub fn wait(&self) -> i64 {
        self.fill - self.arrive
    }

    /// Version 4's order as the stored run sent it, $.
    #[must_use]
    pub fn base(&self) -> f64 {
        self.size.min(CAP)
    }

    fn sign(&self) -> f64 {
        f64::from(self.sd)
    }

    /// The pieces of an order of `size` $: the take by its prints, the rest at the exit.
    #[must_use]
    pub fn pieces(&self, size: f64, market: bool) -> Vec<Piece> {
        let exit = if market { self.market } else { self.limit };
        let mut out = Vec::new();
        let mut taken = 0.0;
        let mut left = size * self.share / self.p_in;
        for &(t, coins) in &self.quals {
            if left <= 0.0 {
                break;
            }
            let got = coins.min(left);
            left -= got;
            taken += got;
            out.push(Piece {
                t,
                freed: got * self.p_in,
                pnl: got * self.sign() * (self.price - self.p_in)
                    - got * (self.price + self.p_in) * MAKER,
            });
        }
        let rest = (size - taken * self.p_in).max(0.0);
        out.push(Piece {
            t: exit.t,
            freed: rest,
            pnl: rest * exit.net,
        });
        out
    }

    /// $ of the order asked at `g` times version 4's that the tape could have filled.
    fn filled(&self, g: f64) -> f64 {
        let base = self.base();
        let asked = g * base;
        if g <= 1.0 {
            return asked;
        }
        asked
            .min(self.walk.as_ref().map_or(base, |w| w.cap))
            .max(base)
    }

    fn priced(&self, n: u32, market: bool) -> (f64, Vec<Piece>) {
        let size = self.filled(multiple(n));
        let mut pieces = self.pieces(size, market);
        let base = self.base();
        // the larger order walks the book further: what the counter charges it above version 4's size
        if size > base + 1e-9 {
            if let Some(w) = &self.walk {
                let worse = w.per_usd(size) - w.per_usd(base);
                if let Some(last) = pieces.iter_mut().max_by_key(|p| p.t) {
                    last.pnl += size * worse;
                }
            }
        }
        (size, pieces)
    }

    /// The order at `g` times version 4's, at most `cap` $: ($, pieces).
    #[must_use]
    pub fn larger(&self, g: f64, cap: f64, market: bool) -> (f64, Vec<Piece>) {
        let asked = self.priced(level(g), market);
        if asked.0 <= cap + 1e-9 {
            return asked;
        }
        // the step below the ceiling, so that the order is never over it
        let mut under = level((cap / self.base()).max(0.0));
        while under > 0 && multiple(under) > cap / self.base() + 1e-9 {
            under -= 1;
        }
        self.priced(under.min(level(g)), market)
    }
}

/// The lots of one range at one flight. On disk: [`Table::text`], zstd-compressed, under [`Table::file_name`].
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// the range's name, its first day (days since 1970, GMT+4) and its days
    pub ground: String,
    pub first: i64,
    pub days: usize,
    pub flight: i64,
    pub lots: Vec<Lot>,
    /// the table marks the sends that had no picture of the book
    pub books: bool,
}

fn pairs(v: &[(i64, f64)]) -> String {
    let mut s = String::new();
    for (i, (t, x)) in v.iter().enumerate() {
        let _ = write!(s, "{}{t}:{x}", if i > 0 { "," } else { "" });
    }
    s
}

fn read_pairs<T: std::str::FromStr>(s: &str) -> Result<Vec<(T, f64)>>
where
    T::Err: std::error::Error + Send + Sync + 'static,
{
    s.split(',')
        .filter(|x| !x.is_empty())
        .map(|x| {
            let (a, b) = x.split_once(':').with_context(|| format!("pair {x}"))?;
            Ok((a.parse()?, b.parse()?))
        })
        .collect()
}

impl Table {
    #[must_use]
    pub fn file_name(&self) -> String {
        format!("lots-{}-{}ms.tsv.zst", self.ground, self.flight)
    }

    /// The table as text.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = format!(
            "{MARK}\n#ground\t{}\t{}\t{}\t{}\n{HEAD}{}\n",
            self.ground,
            self.first,
            self.days,
            self.flight,
            if self.books { HEAD_BOOK } else { "" }
        );
        for l in &self.lots {
            let _ = write!(
                out,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t",
                l.stream.name(),
                l.grid,
                l.coin,
                l.sd,
                l.send,
                l.arrive,
                l.fill,
                u8::from(l.line),
                l.size,
                l.p_in,
                l.price,
                l.share,
                l.limit.t,
                l.limit.net,
                l.market.t,
                l.market.net,
                pairs(&l.quals),
            );
            match &l.walk {
                Some(w) => {
                    let knots: Vec<String> =
                        w.knots.iter().map(|k| format!("{}:{}", k.0, k.1)).collect();
                    let _ = write!(out, "{}\t{}", w.cap, knots.join(","));
                }
                None => out.push_str("-\t"),
            }
            if self.books {
                out.push_str(if l.book { "\t1" } else { "\t0" });
            }
            out.push('\n');
        }
        out
    }

    /// Reads a table's text.
    pub fn parse(from: impl BufRead) -> Result<Self> {
        let mut lines = from.lines();
        let mut next = || -> Result<String> { Ok(lines.next().context("a short table")??) };
        ensure!(next()? == MARK, "not a table of version 1");
        let ground = next()?;
        let g: Vec<&str> = ground.split('\t').collect();
        let [_, name, first, days, flight] = g.as_slice() else {
            bail!("the range's line");
        };
        let books = match next()?.strip_prefix(HEAD) {
            Some("") => false,
            Some(HEAD_BOOK) => true,
            _ => bail!("other columns"),
        };
        let mut out = Table {
            ground: (*name).to_owned(),
            first: first.parse()?,
            days: days.parse()?,
            flight: flight.parse()?,
            lots: Vec::new(),
            books,
        };
        for line in lines {
            let line = line?;
            out.lots
                .push(read_lot(&line, books).with_context(|| line.clone())?);
        }
        Ok(out)
    }

    /// Reads a `.zst` table through the system's `zstd` (no C code to build here: a cold build is seconds), any other file as
    /// text.
    pub fn read(path: &Path) -> Result<Self> {
        open(path, |r| Self::parse(r))
    }
}

/// A file read by `parse`: a `.zst` one through the system's `zstd`.
fn open<T>(path: &Path, parse: impl FnOnce(&mut dyn BufRead) -> Result<T>) -> Result<T> {
    let name = || path.display().to_string();
    if path.extension().is_none_or(|x| x != "zst") {
        let file = std::fs::File::open(path).with_context(name)?;
        return parse(&mut BufReader::new(file)).with_context(name);
    }
    let mut child = Command::new("zstd")
        .arg("-dcq")
        .arg(path)
        .stdout(Stdio::piped())
        .spawn()
        .context("zstd")?;
    let mut text = BufReader::new(child.stdout.take().context("zstd: no pipe")?);
    let out = parse(&mut text).with_context(name);
    ensure!(child.wait()?.success(), "{}: zstd failed", name());
    out
}

/// One order as it was sent, filled or not.
#[derive(Clone, Debug, PartialEq)]
pub struct Sent {
    pub stream: Stream,
    pub grid: u32,
    pub coin: String,
    pub sd: i8,
    /// when it was sent and when it arrived, ms
    pub send: i64,
    pub arrive: i64,
    /// when the engine took it away: its fill, or the end of its wave
    pub gone: i64,
    pub filled: bool,
    /// an order of the still line, on a coin outside the list
    pub line: bool,
    /// the order, $, before the ceiling of 500
    pub size: f64,
}

impl Sent {
    /// The order as a lot that takes nothing and ends flat: what a replay holds of an order that never fills.
    #[must_use]
    pub fn as_lot(&self) -> Lot {
        let flat = Exit {
            t: self.gone,
            net: 0.0,
        };
        Lot {
            stream: self.stream,
            grid: self.grid,
            coin: self.coin.clone(),
            sd: self.sd,
            send: self.send,
            arrive: self.arrive,
            fill: self.gone,
            line: self.line,
            size: self.size,
            p_in: 1.0,
            price: 1.0,
            share: 0.0,
            limit: flat,
            market: flat,
            quals: Vec::new(),
            walk: None,
            book: true,
        }
    }
}

/// Every order sent on one range at one flight. On disk: [`Sends::text`], zstd-compressed, under [`Sends::file_name`].
#[derive(Clone, Debug, PartialEq)]
pub struct Sends {
    pub ground: String,
    pub flight: i64,
    pub orders: Vec<Sent>,
}

impl Sends {
    #[must_use]
    pub fn file_name(&self) -> String {
        format!("sends-{}-{}ms.tsv.zst", self.ground, self.flight)
    }

    #[must_use]
    pub fn text(&self) -> String {
        let mut out = format!(
            "{SENDS_MARK}\n#ground\t{}\t{}\n{SENDS_HEAD}\n",
            self.ground, self.flight
        );
        for o in &self.orders {
            let _ = writeln!(
                out,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                o.stream.name(),
                o.grid,
                o.coin,
                o.sd,
                o.send,
                o.arrive,
                o.gone,
                u8::from(o.filled),
                u8::from(o.line),
                o.size
            );
        }
        out
    }

    pub fn parse(from: impl BufRead) -> Result<Self> {
        let mut lines = from.lines();
        let mut next = || -> Result<String> { Ok(lines.next().context("a short table")??) };
        ensure!(
            next()? == SENDS_MARK,
            "not a table of sent orders, version 1"
        );
        let ground = next()?;
        let [_, name, flight] = ground.split('\t').collect::<Vec<_>>()[..] else {
            bail!("the range's line");
        };
        ensure!(next()? == SENDS_HEAD, "other columns");
        let mut out = Sends {
            ground: name.to_owned(),
            flight: flight.parse()?,
            orders: Vec::new(),
        };
        for line in lines {
            let line = line?;
            out.orders
                .push(read_sent(&line).with_context(|| line.clone())?);
        }
        Ok(out)
    }

    pub fn read(path: &Path) -> Result<Self> {
        open(path, |r| Self::parse(r))
    }
}

fn read_sent(line: &str) -> Result<Sent> {
    let f: Vec<&str> = line.split('\t').collect();
    let [stream, grid, coin, sd, send, arrive, gone, filled, is_line, size] = f.as_slice() else {
        bail!("{} columns", f.len());
    };
    Ok(Sent {
        stream: Stream::read(stream)?,
        grid: grid.parse()?,
        coin: (*coin).to_owned(),
        sd: sd.parse()?,
        send: send.parse()?,
        arrive: arrive.parse()?,
        gone: gone.parse()?,
        filled: *filled == "1",
        line: *is_line == "1",
        size: size.parse()?,
    })
}

fn read_lot(line: &str, books: bool) -> Result<Lot> {
    let mut f: Vec<&str> = line.split('\t').collect();
    let book = match books.then(|| f.pop()) {
        None | Some(Some("1")) => true,
        Some(Some("0")) => false,
        Some(x) => bail!("book {x:?}"),
    };
    let [stream, grid, coin, sd, send, arrive, fill, is_line, size, p_in, price, share, t_out, net, t_market, net_market, quals, cap, knots] =
        f.as_slice()
    else {
        bail!("{} columns", f.len());
    };
    Ok(Lot {
        stream: Stream::read(stream)?,
        grid: grid.parse()?,
        coin: (*coin).to_owned(),
        sd: sd.parse()?,
        send: send.parse()?,
        arrive: arrive.parse()?,
        fill: fill.parse()?,
        line: *is_line == "1",
        size: size.parse()?,
        p_in: p_in.parse()?,
        price: price.parse()?,
        share: share.parse()?,
        limit: Exit {
            t: t_out.parse()?,
            net: net.parse()?,
        },
        market: Exit {
            t: t_market.parse()?,
            net: net_market.parse()?,
        },
        quals: read_pairs(quals)?,
        book,
        walk: if *cap == "-" {
            None
        } else {
            Some(Walk {
                cap: cap.parse()?,
                knots: read_knots(knots)?,
            })
        },
    })
}

fn read_knots(s: &str) -> Result<Vec<(f64, f64)>> {
    s.split(',')
        .filter(|x| !x.is_empty())
        .map(|x| {
            let (a, b) = x.split_once(':').with_context(|| format!("knot {x}"))?;
            Ok((a.parse()?, b.parse()?))
        })
        .collect()
}
