//! The second thread: everything written. It reads the ring and may take its time; a full ring is counted by the first thread.
//!
//! Files of a day (UTC), tab separated: `minutes-*.tsv` one line a minute for all coins; `missing-*.tsv` the lost ids of a coin
//! in an hour; `events-*.log` connections, holes and every note of the core; `sends-*.tsv` for each order sent the coin's prints
//! of the second before it and of the 60 s after, with the time each was heard and the connection; with dummies on, `dummies-*.tsv`
//! one line a moment and `dummy-prints-*.tsv` the coin's prints around each one sent (`dummies.md`).

use crate::blind::Blind;
use crate::clock::{date_of_day, DAY_MS};
use crate::engine::{Edge, PrintRec, Rec, Shared, LATE, MARKET, TAKER_BUY};
use crate::lines;
use crate::ring::Consumer;
use crate::steps::{self, DayCount};
use crate::trades::{Row, What};
use alpha_bot::main_loop::Settings;
use alpha_bot::types::{Note, Side, E8, NS_IN_MS};
use alpha_bot_hands::dummy::{Moment, Shot};
use alpha_bot_hands::own::OwnShot;
use alpha_bot_hands::shots::OrderShot;
use alpha_bot_hands::trigger::TrigShot;
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::Receiver;
use std::sync::Arc;

const MINUTE_NS: i64 = 60_000_000_000;
const BEFORE_NS: i64 = 1_000_000_000;
const AFTER_NS: i64 = 60_000_000_000;
/// A coin's prints are kept in memory this long: a dummy is written down when its end is known, 3 s after its send at most.
const KEPT_NS: i64 = 4_000_000_000;
/// Delay histogram of the whole run: buckets of 0.1 ms up to 10 s.
const BUCKETS: usize = 100_000;

/// A hole of a coin's trade ids, as the comparison reads it.
pub fn hole_line(at_ns: i64, coin: &str, from: Edge, to: Edge) -> String {
    let e8 = E8.unsigned_abs();
    let px = |p: i64| format!("{}.{:08}", p.unsigned_abs() / e8, p.unsigned_abs() % e8);
    format!(
        "{at_ns}\thole\t{coin} from={} from_ms={} from_px={} to={} to_ms={} to_px={} lost={}",
        from.0,
        from.1,
        px(from.2),
        to.0,
        to.1,
        px(to.2),
        to.0.saturating_sub(from.0).saturating_sub(1),
    )
}

/// What the slow thread hands the disk thread beside the ring.
pub enum Word {
    /// A new listing: it takes the next index of the table.
    Coin(String),
    /// A line of the events file.
    Line {
        at_ns: i64,
        kind: &'static str,
        words: String,
    },
    /// The living list as it stands: written again at the head of each new day's file. `broken` = coins that have left the feed
    /// or come back to it, so their day's count of price steps is not whole.
    Pool { standing: String, broken: Vec<u16> },
    /// A new connection of the feed.
    Socket(lines::Socket),
}

pub const MINUTES_HEAD: &str = "minute_utc\tprints\tagain\tmissing\tfilled_late\twithheld\tunknown\tbad\tdelay_p50_ms\tdelay_p90_ms\tdelay_p99_ms\tinside_p50_us\tinside_p99_us\tinside_p999_us\tinside_max_us\town_p999_us\town_max_us\tring_lost";

/// How far over the limit of 16A.13 the news of a send was, in real time; 0 = in time.
fn late_by(at_ns: i64, sig_ms: i64) -> i64 {
    let age = at_ns.div_euclid(NS_IN_MS) - sig_ms;
    (age - Settings::default().late_ms).max(0)
}

/// What the run heard, for the line at its end.
#[derive(Clone, Debug, Default)]
pub struct Totals {
    pub prints: u64,
    pub missing: u64,
    pub filled_late: u64,
    pub lost_links: u64,
    pub holes: u64,
    pub delay_ms: [f64; 3],
    pub max_inside_us: u64,
    pub bytes: u64,
}

#[derive(Default)]
struct Minute {
    at: i64,
    prints: u64,
    missing: u64,
    filled: u64,
    /// From the kernel's receive stamp to the end of the core's work, of every print.
    inside_ns: Vec<u32>,
    /// The same from the read's return: a long wait before it is the network's (a lost segment holds what came after).
    own_ns: Vec<u32>,
    delays_us: Vec<i64>,
    /// Times no print of any coin was heard for over [`QUIET_NS`]: what 16A.13's silence rule would have done.
    quiet: u32,
}

/// The silence rule's second (16A.13).
const QUIET_NS: i64 = 1_000_000_000;

pub const DUMMIES_HEAD: &str =
    "coin\tside\tmoment\twhy\tsig_ms\tsent_ns\toffset_ns\tack_ms\tstream_ms\tanswer_ns\tconn\tstatus\tcode";
const PRINTS_HEAD: &str =
    "kind\torder\tcoin\tt_ms\theard_ns\tconn\tpx_e8\tqty_e8\ttrade_id\ttaker_buy";
/// A dummy's prints are kept from this long before its send.
const DUMMY_BEFORE_NS: i64 = 100_000_000;
const DUMMY_AFTER_NS: i64 = 1_000_000_000;

pub const TRIGGERS_HEAD: &str = "coin\tside\tblow_bps\twhy\tsig_ms\tsent_ns\toffset_ns\ttrigger_e8\tlimit_e8\tqty_e8\treply_ns\tnew_ms\tnew_ns\ttouch_ms\ttouch_heard_ns\ttriggered_ms\ttriggered_ns\torder_ms\texpired_ms\texpired_ns\tstatus\tcode\tcancel_code\tprints_10ms\treading";
/// The prints in this long before the touch tell how busy the coin was; the words for it (the thirds of the crowd page, and
/// under them the calm of the dummies' table).
const BEFORE_TOUCH_MS: i64 = 10;
/// A line of `own-stops-DATE.tsv`: a lot's own stop as it ended (`bot/hands`, `own`); `touch` = the first print heard through its
/// level after the exchange took it.
pub const OWN_STOPS_HEAD: &str = "coin\tside\torder\tkind\tlevel_e8\tqty_e8\tfilled_e8\tsig_ms\tsent_ns\toffset_ns\treply_ns\tcode\tnew_ms\tnew_ns\ttouch_ms\ttouch_heard_ns\ttriggered_ms\ttriggered_ns\tmatch_ms\tfill_ns\tcancel_ns\tcancel_reply_ns\tcancel_code\tstatus";
/// A line of `orders-DATE.tsv`: a real order's road (`bot/hands`, `shots`). `prints_10ms` = the coin's raw prints heard by the
/// send with an exchange's stamp in the 10 ms up to the signal's; -1 = the send's word was not kept.
pub const ORDERS_HEAD: &str = "coin\tside\torder\tkind\tsig_ms\tsent_ns\toffset_ns\torder_ms\treply_ns\tcode\tfill_ms\tfill_ns\tconn\tprints_10ms";
/// The counts of sends kept for their lines.
const ORDERS_KEPT: usize = 128;

fn reading(prints: usize) -> &'static str {
    match prints {
        0..=10 => "calm",
        11..=83 => "quiet",
        84..=294 => "middle",
        _ => "crowd",
    }
}

/// How many trigger dummies the record of the exchange's day `day` says were sent.
pub fn triggers_sent(dir: &Path, day: i64) -> u32 {
    sent_lines(&dir.join(format!("trigger-dummies-{}.tsv", date_of_day(day))))
}

fn sent_lines(path: &Path) -> u32 {
    count_sent(path, |l| l.split('\t').nth(2) != Some("crowd"))
}

fn count_sent(path: &Path, counted: impl Fn(&str) -> bool) -> u32 {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let sent = text.lines().filter(|l| l.split('\t').nth(3) == Some("-"));
    u32::try_from(sent.filter(|l| counted(l)).count()).unwrap_or(u32::MAX)
}

/// The crowd dummies the day's record says were sent: the coin's name, the count in the line's last column, whether it filled.
pub fn crowd_sent(dir: &Path, day: i64) -> Vec<(String, u32, bool)> {
    let path = dir.join(format!("dummies-{}.tsv", date_of_day(day)));
    let text = std::fs::read_to_string(path).unwrap_or_default();
    text.lines()
        .filter_map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let sent = c.get(2) == Some(&"crowd") && c.get(3) == Some(&"-");
            let n = c.last()?.parse().ok()?;
            sent.then(|| {
                (
                    c.first().map_or_else(String::new, |n| n.to_string()),
                    n,
                    c.get(11) == Some(&"filled"),
                )
            })
        })
        .collect()
}

/// How many dummies the record of the exchange's day `day` says were sent.
pub fn dummies_sent(dir: &Path, day: i64) -> u32 {
    sent_lines(&dir.join(format!("dummies-{}.tsv", date_of_day(day))))
}

/// The table of `bot/replay` (`rows::HEAD`).
pub const ROWS_HEAD: &str =
    "grid\tcoin\tside\tkind\tms\tprice\tcoins\tattempt\tsend_ms\tstep\tlot\tusd\tflags";

fn eight(v: i64) -> String {
    let sign = if v < 0 { "-" } else { "" };
    let (v, e8) = (v.unsigned_abs(), E8.unsigned_abs());
    format!("{sign}{}.{:08}", v / e8, v % e8)
}

struct Counted {
    out: BufWriter<File>,
    bytes: u64,
}

impl Counted {
    fn open(dir: &Path, name: &str, head: &str) -> io::Result<Counted> {
        let path = dir.join(name);
        let new = !path.exists();
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        let mut c = Counted {
            out: BufWriter::new(file),
            bytes: 0,
        };
        if new && !head.is_empty() {
            c.line(format_args!("{head}"))?;
        }
        Ok(c)
    }

    fn line(&mut self, args: std::fmt::Arguments<'_>) -> io::Result<()> {
        let s = format!("{args}\n");
        self.bytes += s.len() as u64;
        self.out.write_all(s.as_bytes())
    }
}

struct Day {
    day: i64,
    minutes: Counted,
    missing: Counted,
    events: Counted,
    sends: Counted,
    lines: Counted,
    /// Made at the first line: none without dummies.
    dummies: Option<Counted>,
    dummy_prints: Option<Counted>,
    triggers: Option<Counted>,
    trigger_prints: Option<Counted>,
    own_stops: Option<Counted>,
    orders: Option<Counted>,
}

impl Day {
    fn open(dir: &Path, day: i64) -> io::Result<Day> {
        let d = date_of_day(day);
        Ok(Day {
            day,
            minutes: Counted::open(dir, &format!("minutes-{d}.tsv"), MINUTES_HEAD)?,
            missing: Counted::open(dir, &format!("missing-{d}.tsv"), "hour_utc\tcoin\tmissing")?,
            events: Counted::open(dir, &format!("events-{d}.log"), "")?,
            sends: Counted::open(dir, &format!("sends-{d}.tsv"), PRINTS_HEAD)?,
            lines: Counted::open(dir, &format!("lines-{d}.tsv"), lines::HEAD)?,
            dummies: None,
            dummy_prints: None,
            triggers: None,
            trigger_prints: None,
            own_stops: None,
            orders: None,
        })
    }

    fn bytes(&self) -> u64 {
        let more = [
            &self.dummies,
            &self.dummy_prints,
            &self.triggers,
            &self.trigger_prints,
            &self.own_stops,
            &self.orders,
        ];
        let more: u64 = more.into_iter().flatten().map(|c| c.bytes).sum();
        let rows = self.minutes.bytes + self.missing.bytes + self.events.bytes + self.sends.bytes;
        rows + self.lines.bytes + more
    }

    fn flush(&mut self) -> io::Result<()> {
        for f in [
            &mut self.minutes,
            &mut self.missing,
            &mut self.events,
            &mut self.sends,
            &mut self.lines,
        ] {
            f.out.flush()?;
        }
        let more = [
            &mut self.dummies,
            &mut self.dummy_prints,
            &mut self.triggers,
            &mut self.trigger_prints,
            &mut self.own_stops,
            &mut self.orders,
        ];
        for f in more.into_iter().flatten() {
            f.out.flush()?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum To {
    Sends,
    Dummy,
    Trigger,
}

struct Window {
    coin: u16,
    order: u32,
    until_ns: i64,
    /// A dummy's or a trigger dummy's: its prints go to their own file.
    to: To,
}

pub struct Disk {
    dir: PathBuf,
    names: Vec<String>,
    new_names: Receiver<Word>,
    /// The living list's words, for each new day.
    standing: Option<String>,
    /// The time of the `start` line: no line of the list stands before it.
    started_ns: i64,
    shared: Arc<Shared>,
    sockets: lines::Sockets,
    day: Option<Day>,
    minute: Minute,
    /// Lines of holes lost, as last told.
    holes_lost: u64,
    /// again, unknown, bad, withheld, ring_lost at the last minute line.
    last: [u64; 5],
    hour: i64,
    /// When the last market print in order was heard.
    heard_ns: i64,
    hour_missing: Vec<i64>,
    history: Vec<VecDeque<PrintRec>>,
    windows: Vec<Window>,
    /// Coins of trigger dummies in the air and the moment from which their prints are not forgotten.
    holds: Vec<(u16, i64)>,
    /// (order, prints before its send) of the latest sends.
    sent_prints: VecDeque<(u32, usize)>,
    histogram: Vec<u64>,
    /// Today's own count of the price steps, tomorrow's list.
    count: DayCount,
    totals: Totals,
    closed_bytes: u64,
}

/// The value under which `q` of the sorted list lies.
fn at(v: &[i64], q: f64) -> f64 {
    let i = (v.len().saturating_sub(1) as f64 * q) as usize;
    v.get(i).map_or(f64::NAN, |&us| us as f64 / 1000.0)
}

impl Disk {
    pub fn new(
        dir: &Path,
        names: Vec<String>,
        new_names: Receiver<Word>,
        shared: Arc<Shared>,
    ) -> io::Result<Disk> {
        std::fs::create_dir_all(dir)?;
        Ok(Disk {
            dir: dir.to_path_buf(),
            names,
            new_names,
            standing: None,
            started_ns: 0,
            shared,
            sockets: lines::Sockets::default(),
            day: None,
            minute: Minute::default(),
            last: [0; 5],
            hour: 0,
            heard_ns: 0,
            holes_lost: 0,
            hour_missing: Vec::new(),
            history: Vec::new(),
            windows: Vec::new(),
            holds: Vec::new(),
            sent_prints: VecDeque::new(),
            histogram: vec![0; BUCKETS],
            count: DayCount::new(crate::clock::now_ns() / 1_000_000),
            totals: Totals::default(),
            closed_bytes: 0,
        })
    }

    fn name(&self, coin: u16) -> &str {
        self.names
            .get(usize::from(coin))
            .map_or("?", String::as_str)
    }

    fn day(&mut self, t_ns: i64) -> io::Result<&mut Day> {
        let day = t_ns.div_euclid(DAY_MS * 1_000_000);
        if self.day.as_ref().is_none_or(|d| day > d.day) {
            if let Some(mut old) = self.day.take() {
                old.flush()?;
                self.closed_bytes += old.bytes();
            }
            let mut new = Day::open(&self.dir, day)?;
            if let Some(standing) = &self.standing {
                new.events
                    .line(format_args!("{t_ns}\tleft out\t{standing}"))?;
            }
            self.day = Some(new);
        }
        self.day
            .as_mut()
            .ok_or_else(|| io::Error::other("no day file"))
    }

    fn word(&mut self, word: Word) -> io::Result<()> {
        match word {
            Word::Coin(name) => self.names.push(name),
            Word::Line { at_ns, kind, words } => {
                let at_ns = at_ns.max(self.started_ns + NS_IN_MS);
                let events = &mut self.day(at_ns)?.events;
                events.line(format_args!("{at_ns}\t{kind}\t{words}"))?;
                events.out.flush()?;
            }
            Word::Socket(socket) => self.sockets.add(socket),
            Word::Pool { standing, broken } => {
                self.standing = Some(standing);
                for coin in broken {
                    self.count.hole(usize::from(coin));
                }
            }
        }
        Ok(())
    }

    fn close_hour(&mut self, t_ns: i64) -> io::Result<()> {
        let hour = self.hour;
        let lost: Vec<(String, i64)> = self
            .hour_missing
            .iter_mut()
            .enumerate()
            .map(|(c, m)| (c, std::mem::take(m)))
            .filter(|&(_, m)| m > 0)
            .map(|(c, m)| (self.names.get(c).cloned().unwrap_or_default(), m))
            .collect();
        let d = self.day(t_ns)?;
        for (name, m) in lost {
            d.missing.line(format_args!("{}\t{name}\t{m}", hour % 24))?;
        }
        Ok(())
    }

    fn close_minute(&mut self) -> io::Result<()> {
        let m = std::mem::take(&mut self.minute);
        if m.at == 0 {
            return Ok(());
        }
        let now = [
            self.shared.again.load(Relaxed),
            self.shared.unknown.load(Relaxed),
            self.shared.bad.load(Relaxed),
            self.shared.withheld.load(Relaxed),
            self.shared.ring_lost.load(Relaxed),
        ];
        let d: [u64; 5] = std::array::from_fn(|i| now[i] - self.last[i]);
        self.last = now;
        let unwritten = self.shared.holes_lost.load(Relaxed);
        if unwritten > self.holes_lost {
            let n = unwritten - self.holes_lost;
            self.holes_lost = unwritten;
            let at_ns = m.at * MINUTE_NS;
            eprintln!("ALARM: {n} lines of holes lost: the record's queue was full");
            self.day(at_ns)?
                .events
                .line(format_args!("{at_ns}\tALARM\t{n} hole lines lost"))?;
        }
        let mut v = m.delays_us;
        v.sort_unstable();
        let mut inside = m.inside_ns;
        inside.sort_unstable();
        let mut own = m.own_ns;
        own.sort_unstable();
        let us = |v: &[u32], q: f64| {
            let i = (v.len().saturating_sub(1) as f64 * q) as usize;
            v.get(i).map_or(0.0, |&ns| f64::from(ns) / 1000.0)
        };
        let t_ns = m.at * MINUTE_NS;
        let of_day = m.at.rem_euclid(1440);
        let day = self.day(t_ns)?;
        day.minutes.line(format_args!(
            "{:02}:{:02}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{}",
            of_day / 60,
            of_day % 60,
            m.prints,
            d[0],
            m.missing,
            m.filled,
            d[3],
            d[1],
            d[2],
            at(&v, 0.5),
            at(&v, 0.9),
            at(&v, 0.99),
            us(&inside, 0.5),
            us(&inside, 0.99),
            us(&inside, 0.999),
            us(&inside, 1.0),
            us(&own, 0.999),
            us(&own, 1.0),
            d[4],
        ))?;
        if m.quiet > 0 {
            day.events.line(format_args!(
                "{t_ns}\tsilence\twould have been silent {} times",
                m.quiet
            ))?;
        }
        day.flush()?;
        v.clear();
        inside.clear();
        own.clear();
        (self.minute.delays_us, self.minute.inside_ns) = (v, inside);
        self.minute.own_ns = own;
        Ok(())
    }

    fn print_line(sends: &mut Counted, name: &str, order: u32, p: &PrintRec) -> io::Result<()> {
        sends.line(format_args!(
            "p\t{order}\t{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            p.t_ms,
            p.heard_ns,
            p.slot,
            p.px,
            p.qty,
            p.id,
            u8::from(p.flags & TAKER_BUY != 0),
        ))
    }

    fn print(&mut self, p: PrintRec) -> io::Result<()> {
        let minute = p.heard_ns.div_euclid(MINUTE_NS);
        if minute > self.minute.at {
            self.close_minute()?;
            self.minute.at = minute;
        }
        let hour = minute.div_euclid(60);
        if hour > self.hour {
            if self.hour != 0 {
                // Into the file of the hour's own day.
                self.close_hour(self.hour * 60 * MINUTE_NS)?;
            }
            self.hour = hour;
        }
        self.day(p.heard_ns)?;
        let c = usize::from(p.coin);
        if c >= self.history.len() {
            self.history.resize_with(c + 1, VecDeque::new);
            self.hour_missing.resize(c + 1, 0);
        }
        if p.flags & MARKET != 0 {
            let taker_buy = p.flags & TAKER_BUY != 0;
            if let Some((day, got)) = self.count.print(c, p.px, taker_buy, p.t_ms, p.id) {
                let named: Vec<(String, i64)> = got
                    .into_iter()
                    .map(|(c, s)| (self.names.get(c).cloned().unwrap_or_default(), s))
                    .collect();
                steps::save(&self.dir, day, &named)?;
            }
        }
        let late = p.flags & LATE != 0;
        let gap = u64::from(p.gap);
        self.totals.prints += 1;
        self.totals.missing += gap;
        self.totals.filled_late += u64::from(late);
        self.minute.prints += 1;
        self.minute.missing += gap;
        self.minute.filled += u64::from(late);
        if let Some(m) = self.hour_missing.get_mut(c) {
            *m += i64::from(p.gap) - i64::from(late);
        }
        // The news delay is of a print as first heard; a late one came by the other way round.
        if !late && p.flags & MARKET != 0 {
            if self.heard_ns > 0 && p.heard_ns - self.heard_ns > QUIET_NS {
                self.minute.quiet += 1;
            }
            self.heard_ns = p.heard_ns;
            let us = (p.heard_ns - p.t_ms * 1_000_000) / 1000;
            self.minute.delays_us.push(us);
            let bucket = (us.max(0) / 100).min(BUCKETS as i64 - 1) as usize;
            if let Some(b) = self.histogram.get_mut(bucket) {
                *b += 1;
            }
        }
        self.minute.inside_ns.push(p.wait_ns);
        self.minute.own_ns.push(p.own_ns);
        self.totals.max_inside_us = self.totals.max_inside_us.max(u64::from(p.wait_ns / 1000));
        if let Some(h) = self.history.get_mut(c) {
            let held = self.holds.iter().filter(|h| h.0 == p.coin);
            let held = held.map(|h| h.1).min().unwrap_or(i64::MAX);
            while h
                .front()
                .is_some_and(|f| p.heard_ns - f.heard_ns > KEPT_NS && f.heard_ns < held)
            {
                h.pop_front();
            }
            h.push_back(p);
        }
        self.windows.retain(|w| w.until_ns >= p.heard_ns);
        if let Some(day) = self.day.as_mut() {
            let name = self.names.get(c).map_or("?", String::as_str);
            for w in self.windows.iter().filter(|w| w.coin == p.coin) {
                let own = match w.to {
                    To::Sends => Some(&mut day.sends),
                    To::Dummy => day.dummy_prints.as_mut(),
                    To::Trigger => day.trigger_prints.as_mut(),
                };
                let Some(to) = own else {
                    continue;
                };
                Self::print_line(to, name, w.order, &p)?;
            }
        }
        Ok(())
    }

    fn note(&mut self, note: Note, why: Option<Blind>, at_ns: i64) -> io::Result<()> {
        // a send refused `Blind` has the core's reason in its row
        let events = &mut self.day(at_ns)?.events;
        match why {
            Some(why) => events.line(format_args!("{at_ns}\tnote\t{note:?}\t{why:?}"))?,
            None => events.line(format_args!("{at_ns}\tnote\t{note:?}"))?,
        }
        let Note::Bounce {
            coin,
            side,
            sig_ms,
            reference,
            extreme,
            sent: Ok(order),
        } = note
        else {
            return Ok(());
        };
        let name = self.name(coin.0).to_string();
        let Some(day) = self.day.as_mut() else {
            return Ok(());
        };
        day.sends.line(format_args!(
            "send\t{}\t{name}\t{sig_ms}\t{at_ns}\t{side:?}\treference {reference}\textreme {extreme}\twould have been late by {} ms",
            order.0,
            late_by(at_ns, sig_ms)
        ))?;
        for p in self.history.get(usize::from(coin.0)).into_iter().flatten() {
            if at_ns - p.heard_ns <= BEFORE_NS {
                Self::print_line(&mut day.sends, &name, order.0, p)?;
            }
        }
        self.windows.push(Window {
            coin: coin.0,
            order: order.0,
            until_ns: at_ns + AFTER_NS,
            to: To::Sends,
        });
        Ok(())
    }

    /// One line of the record of dummies and, for one that was sent, the coin's prints around the send.
    fn dummy(&mut self, s: Shot, at_ns: i64) -> io::Result<()> {
        let name = self.name(s.coin.0).to_string();
        let dash = |v: &'static str| if v.is_empty() { "-" } else { v };
        let moment = match s.moment {
            Moment::Stick => "stick",
            Moment::Bounce => "bounce",
            Moment::Crowd => "crowd",
        };
        let (head, tail) = match s.aggs_10ms {
            Some(n) => ("\taggs_10ms", format!("\t{n}")),
            None => ("", String::new()),
        };
        let side = match s.side {
            Side::Long => "LONG",
            Side::Short => "SHORT",
        };
        let dir = self.dir.clone();
        self.day(at_ns)?;
        let Some(day) = self.day.as_mut() else {
            return Ok(());
        };
        let date = date_of_day(day.day);
        if day.dummies.is_none() {
            let name = format!("dummies-{date}.tsv");
            day.dummies = Some(Counted::open(
                &dir,
                &name,
                &format!("{DUMMIES_HEAD}{head}"),
            )?);
        }
        let Some(file) = day.dummies.as_mut() else {
            return Ok(());
        };
        file.line(format_args!(
            "{name}\t{side}\t{moment}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}{tail}",
            dash(s.why),
            s.sig_ms,
            s.sent_ns,
            s.offset_ns,
            s.ack_ms,
            s.stream_ms,
            s.answer_ns,
            s.conn,
            dash(s.status),
            s.code,
        ))?;
        file.out.flush()?;
        if !s.why.is_empty() {
            return Ok(());
        }
        if day.dummy_prints.is_none() {
            let file = format!("dummy-prints-{date}.tsv");
            day.dummy_prints = Some(Counted::open(&dir, &file, PRINTS_HEAD)?);
        }
        let Some(prints) = day.dummy_prints.as_mut() else {
            return Ok(());
        };
        let sent = s.sent_ns.saturating_add(s.offset_ns);
        let kept = self.history.get(usize::from(s.coin.0));
        for p in kept.into_iter().flatten() {
            if p.heard_ns >= sent.saturating_sub(DUMMY_BEFORE_NS) {
                Self::print_line(prints, &name, 0, p)?;
            }
        }
        self.windows.push(Window {
            coin: s.coin.0,
            order: 0,
            until_ns: sent.saturating_add(DUMMY_AFTER_NS),
            to: To::Dummy,
        });
        Ok(())
    }

    /// At the send, the coin's prints are held; at the end, one line of the record and the prints around the touch.
    fn trigger(&mut self, s: TrigShot, at_ns: i64) -> io::Result<()> {
        let sent = s.sent_ns.saturating_add(s.offset_ns);
        if s.why.is_empty() && s.status == "sent" {
            self.holds
                .push((s.coin, sent.saturating_sub(DUMMY_BEFORE_NS)));
            return Ok(());
        }
        let name = self.name(s.coin).to_string();
        let dir = self.dir.clone();
        self.day(at_ns)?;
        // the print that reached the trigger after the exchange took it
        let from_ms = if s.new_ms > 0 {
            s.new_ms
        } else {
            sent / 1_000_000
        };
        let kept = self.history.get(usize::from(s.coin));
        let prints = || kept.into_iter().flatten();
        let reached = |px: i64| {
            if s.short {
                px <= s.trigger
            } else {
                px >= s.trigger
            }
        };
        let touch = s
            .why
            .is_empty()
            .then(|| prints().find(|p| p.t_ms >= from_ms && reached(p.px)))
            .flatten()
            .copied();
        let before = touch.map(|t| {
            let from = t.t_ms - BEFORE_TOUCH_MS;
            prints()
                .filter(|p| p.t_ms >= from && p.t_ms < t.t_ms)
                .count()
        });
        let Some(day) = self.day.as_mut() else {
            return Ok(());
        };
        let date = date_of_day(day.day);
        if day.triggers.is_none() {
            let file = format!("trigger-dummies-{date}.tsv");
            day.triggers = Some(Counted::open(&dir, &file, TRIGGERS_HEAD)?);
        }
        let Some(file) = day.triggers.as_mut() else {
            return Ok(());
        };
        let side = if s.short { "SHORT" } else { "LONG" };
        let dash = |v: &'static str| if v.is_empty() { "-" } else { v };
        file.line(format_args!(
            "{name}\t{side}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            s.blow_bps,
            dash(s.why),
            s.sig_ms,
            s.sent_ns,
            s.offset_ns,
            s.trigger,
            s.limit,
            s.qty,
            s.reply_ns,
            s.new_ms,
            s.new_ns,
            touch.map_or(0, |t| t.t_ms),
            touch.map_or(0, |t| t.heard_ns),
            s.triggered_ms,
            s.triggered_ns,
            s.order_ms,
            s.expired_ms,
            s.expired_ns,
            dash(s.status),
            s.code,
            s.cancel_code,
            before.map_or(-1, |n| i64::try_from(n).unwrap_or(i64::MAX)),
            before.map_or("-", reading),
        ))?;
        file.out.flush()?;
        if !s.why.is_empty() {
            return Ok(());
        }
        let held = sent.saturating_sub(DUMMY_BEFORE_NS);
        if let Some(i) = self.holds.iter().position(|h| h == &(s.coin, held)) {
            self.holds.swap_remove(i);
        }
        if day.trigger_prints.is_none() {
            let file = format!("trigger-prints-{date}.tsv");
            day.trigger_prints = Some(Counted::open(&dir, &file, PRINTS_HEAD)?);
        }
        let Some(out) = day.trigger_prints.as_mut() else {
            return Ok(());
        };
        let around = touch.map_or(sent, |t| t.heard_ns);
        for p in prints() {
            if p.heard_ns >= around.saturating_sub(DUMMY_BEFORE_NS) {
                Self::print_line(out, &name, 0, p)?;
            }
        }
        self.windows.push(Window {
            coin: s.coin,
            order: 0,
            until_ns: around.saturating_add(DUMMY_AFTER_NS),
            to: To::Trigger,
        });
        Ok(())
    }

    /// One line of the record of real orders; at the send only the coin's prints are counted.
    fn order(&mut self, s: OrderShot, at_ns: i64) -> io::Result<()> {
        if s.sent {
            let kept = self.history.get(usize::from(s.coin));
            let from = s.sig_ms - BEFORE_TOUCH_MS;
            let n = kept
                .into_iter()
                .flatten()
                .filter(|p| p.t_ms > from && p.t_ms <= s.sig_ms)
                .count();
            if self.sent_prints.len() >= ORDERS_KEPT {
                self.sent_prints.pop_front();
            }
            self.sent_prints.push_back((s.id, n));
            return Ok(());
        }
        let name = self.name(s.coin).to_string();
        let prints = self.sent_prints.iter().rev().find(|p| p.0 == s.id);
        let prints = prints.map_or(-1, |p| i64::try_from(p.1).unwrap_or(-1));
        let dir = self.dir.clone();
        self.day(at_ns)?;
        let Some(day) = self.day.as_mut() else {
            return Ok(());
        };
        if day.orders.is_none() {
            let file = format!("orders-{}.tsv", date_of_day(day.day));
            day.orders = Some(Counted::open(&dir, &file, ORDERS_HEAD)?);
        }
        let Some(file) = day.orders.as_mut() else {
            return Ok(());
        };
        file.line(format_args!(
            "{name}\t{}\t{}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{prints}",
            if s.short { "SHORT" } else { "LONG" },
            s.id,
            s.kind,
            s.sig_ms,
            s.sent_ns,
            s.offset_ns,
            s.order_ms,
            s.reply_ns,
            s.code,
            s.fill_ms,
            s.fill_ns,
            s.conn,
        ))
    }

    /// One line of the record of own stops.
    fn own(&mut self, s: OwnShot, at_ns: i64) -> io::Result<()> {
        let name = self.name(s.coin).to_string();
        let dir = self.dir.clone();
        self.day(at_ns)?;
        let from_ms = if s.new_ms > 0 {
            s.new_ms
        } else {
            s.sent_ns.saturating_add(s.offset_ns) / 1_000_000
        };
        let reached = |px: i64| {
            if s.short {
                px >= s.level
            } else {
                px <= s.level
            }
        };
        let kept = self.history.get(usize::from(s.coin));
        let touch = kept
            .into_iter()
            .flatten()
            .find(|p| p.t_ms >= from_ms && reached(p.px))
            .copied();
        let Some(day) = self.day.as_mut() else {
            return Ok(());
        };
        if day.own_stops.is_none() {
            let file = format!("own-stops-{}.tsv", date_of_day(day.day));
            day.own_stops = Some(Counted::open(&dir, &file, OWN_STOPS_HEAD)?);
        }
        let Some(file) = day.own_stops.as_mut() else {
            return Ok(());
        };
        file.line(format_args!(
            "{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            if s.short { "SHORT" } else { "LONG" },
            s.id,
            if s.limit { "limit" } else { "market" },
            s.level,
            s.qty,
            s.filled,
            s.sig_ms,
            s.sent_ns,
            s.offset_ns,
            s.reply_ns,
            s.code,
            s.new_ms,
            s.new_ns,
            touch.map_or(0, |t| t.t_ms),
            touch.map_or(0, |t| t.heard_ns),
            s.triggered_ms,
            s.triggered_ns,
            s.match_ms,
            s.fill_ns,
            s.cancel_ns,
            s.cancel_reply_ns,
            s.cancel_code,
            s.status,
        ))?;
        file.out.flush()
    }

    /// One row of a lot into the file of its send's day, on the disk at once: there are few.
    fn row(&mut self, r: Row) -> io::Result<()> {
        let of = if r.send_ms > 0 { r.send_ms } else { r.ms };
        let date = date_of_day(of.div_euclid(DAY_MS));
        let mut file = Counted::open(&self.dir, &format!("rows-{date}.tsv"), ROWS_HEAD)?;
        let kind = match r.what {
            What::Send => "send",
            What::Refused => "refused",
            What::Fill => "fill",
            What::Exit => "exit",
            What::Held => "held",
            What::Unfilled => "unfilled",
            What::Sold => "sold",
            What::Would => "would",
        };
        // a refusal says the exchange's code
        let code = if r.code == 0 {
            String::new()
        } else {
            r.code.to_string()
        };
        let flags = if r.code == 0 { r.flags } else { code.as_str() };
        file.line(format_args!(
            "0\t{}\t{}\t{kind}\t{}\t{}\t{}\t1\t{}\t{}\t{}\t{}\t{}",
            self.name(r.coin),
            if r.side == Side::Long { 1 } else { -1 },
            r.ms,
            eight(r.px),
            eight(r.qty),
            r.send_ms,
            eight(r.step),
            eight(r.lot),
            eight(r.usd),
            flags
        ))?;
        file.out.flush()?;
        self.closed_bytes += file.bytes;
        Ok(())
    }

    fn line(&mut self, l: lines::LineSec) -> io::Result<()> {
        // its socket was handed over before the first thread had the line: at most a word not yet read
        if !self.sockets.knows(l.slot, l.port) {
            while let Ok(w) = self.new_names.try_recv() {
                self.word(w)?;
            }
        }
        let kernel = self.sockets.ask(l.slot, l.port);
        let row = lines::row(&l, kernel);
        let day = self.day(l.sec.saturating_mul(1_000_000_000))?;
        day.lines.line(format_args!("{row}"))
    }

    fn take(&mut self, r: Rec) -> io::Result<()> {
        match r {
            Rec::Print(p) => self.print(p),
            Rec::Line(l) => self.line(l),
            Rec::Note { note, why, at_ns } => self.note(note, why, at_ns),
            Rec::Risk(r) => crate::risk::save(&self.dir, &r),
            Rec::Row(r) => self.row(r),
            Rec::WouldShut {
                quickest_ns,
                error_ns,
                at_ns,
            } => {
                let quickest = quickest_ns.map(|q| q as f64 / 1e6);
                let error = error_ns as f64 / 1e6;
                self.day(at_ns)?.events.line(format_args!(
                    "{at_ns}\tclock\tentries would be closed: quickest print of the last minute {quickest:?} ms, offset within {error:.2} ms"
                ))
            }
            Rec::Clock {
                sound,
                quickest_ns,
                at_ns,
            } => {
                let word = if sound { "open" } else { "closed" };
                let quickest = quickest_ns.map(|q| q as f64 / 1e6);
                eprintln!("entries {word} by the clock: quickest print of the last minute {quickest:?} ms");
                self.day(at_ns)?.events.line(format_args!(
                    "{at_ns}\tclock\tentries {word}: quickest print of the last minute {quickest:?} ms after its stamp"
                ))
            }
            Rec::Deaf { secs, at_ns } => {
                eprintln!("ALARM: no word on any connection for {secs} s");
                self.day(at_ns)?.events.line(format_args!(
                    "{at_ns}\talarm\tno word on any connection for {secs} s: every one is replaced"
                ))
            }
            Rec::LineFull { prints, at_ns } => {
                eprintln!("ALARM: the delay line is full, {prints} prints left early");
                self.day(at_ns)?.events.line(format_args!(
                    "{at_ns}\talarm\tthe delay line is full: {prints} prints left early"
                ))
            }
            Rec::Census { census, at_ns } => self
                .day(at_ns)?
                .events
                .line(format_args!("{at_ns}\tcoins\t{census:?}")),
            Rec::Alarm { what, at_ns } => {
                eprintln!("ALARM: {what:?}");
                self.day(at_ns)?
                    .events
                    .line(format_args!("{at_ns}\talarm\t{what:?}"))
            }
            Rec::Dummy { shot, at_ns } => self.dummy(shot, at_ns),
            Rec::Trigger { shot, at_ns } => self.trigger(shot, at_ns),
            Rec::Own { shot, at_ns } => self.own(shot, at_ns),
            Rec::Order { shot, at_ns } => self.order(shot, at_ns),
            Rec::Listed {
                coin,
                ms,
                on,
                at_ns,
            } => {
                let name = self.name(coin.0).to_string();
                let not = if on { "" } else { "not " };
                self.day(at_ns)?.events.line(format_args!(
                    "{at_ns}\tstop list\t{name}\t{not}on the list asked {ms} ms after taken"
                ))
            }
            Rec::PositionAsked { coin, at_ns } => {
                let name = self.name(coin).to_string();
                self.day(at_ns)?.events.line(format_args!(
                    "{at_ns}\tposition asked\t{name}\tnot answered: the simulator keeps no account"
                ))
            }
            Rec::Group {
                group,
                shut,
                spare,
                at_ns,
            } => {
                if shut {
                    eprintln!("ALARM: group {group}: both lines gone");
                    self.day(at_ns)?.events.line(format_args!(
                        "{at_ns}\talarm\tgroup {group}: both lines gone: its coins send nothing"
                    ))
                } else if spare {
                    self.day(at_ns)?.events.line(format_args!(
                        "{at_ns}\tgroup {group}\tboth its own lines are gone: its coins are open on the line `ours`"
                    ))
                } else {
                    self.day(at_ns)?.events.line(format_args!(
                        "{at_ns}\tgroup {group}\ta line stands again: its coins are open, each after its own gap"
                    ))
                }
            }
            Rec::Link { slot, what, at_ns } => {
                self.totals.lost_links += u64::from(matches!(
                    what,
                    crate::engine::LinkWhat::Lost(_) | crate::engine::LinkWhat::Silent
                ));
                self.day(at_ns)?
                    .events
                    .line(format_args!("{at_ns}\tconnection {slot}\t{what:?}"))
            }
            Rec::Hole {
                coin,
                from,
                to,
                at_ns,
            } => {
                self.totals.holes += 1;
                self.count.hole(usize::from(coin));
                let name = self.name(coin).to_string();
                let line = hole_line(at_ns, &name, from, to);
                self.day(at_ns)?.events.line(format_args!("{line}"))
            }
        }
    }

    fn finish(mut self) -> io::Result<Totals> {
        let t_ns = self.minute.at * MINUTE_NS;
        if t_ns != 0 {
            self.close_hour(t_ns)?;
        }
        self.close_minute()?;
        let n: u64 = self.histogram.iter().sum();
        for (k, q) in [0.5, 0.9, 0.99].into_iter().enumerate() {
            let mut left = (n as f64 * q).ceil() as u64;
            let bucket = self.histogram.iter().position(|&c| {
                let here = c >= left;
                left = left.saturating_sub(c);
                here && c > 0
            });
            self.totals.delay_ms[k] = bucket.map_or(f64::NAN, |b| b as f64 / 10.0);
        }
        if let Some(mut d) = self.day.take() {
            d.flush()?;
            self.closed_bytes += d.bytes();
        }
        self.totals.bytes = self.closed_bytes;
        Ok(self.totals)
    }

    /// Until the first thread is gone and the ring is empty. A write error stops the bot: a record it cannot keep is a fault.
    pub fn run(
        mut self,
        mut ring: Consumer<Rec>,
        engine_done: &std::sync::atomic::AtomicBool,
    ) -> io::Result<Totals> {
        let started = crate::clock::now_ns();
        self.started_ns = started;
        self.day(started)?.events.line(format_args!(
            "{started}\tstart\tpid {}\tcommit {}",
            std::process::id(),
            env!("BOT_COMMIT")
        ))?;
        loop {
            let done = engine_done.load(std::sync::atomic::Ordering::Acquire);
            while let Ok(w) = self.new_names.try_recv() {
                if let Err(e) = self.word(w) {
                    self.shared.stop.store(true, Relaxed);
                    return Err(e);
                }
            }
            let mut any = false;
            while let Some(r) = ring.pop() {
                any = true;
                if let Err(e) = self.take(r) {
                    self.shared.stop.store(true, Relaxed);
                    return Err(e);
                }
            }
            if !any {
                if done {
                    return self.finish();
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
    }
}
