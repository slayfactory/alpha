//! Makes the charts' files, in its own thread: a slow exchange does not hold the page's numbers. A print is asked for
//! once and kept in `tape/`; the file is made anew when the trade's marks change (a sale, the day's comparison).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::chart::{self, Job, WARM_MS};
use crate::tape::{holding, joined, stored, Exchange, Print, Span, Taped};

/// Asked before the shown window beyond the warm-up: a quiet coin's first print comes late.
const SPARE_MS: i64 = 30_000;
/// The window is whole this long after its end.
const LAG_MS: i64 = 5_000;
/// A trade still open is drawn anew this often.
const OPEN_MS: i64 = 20_000;
/// A page that did not come is asked again after.
const AGAIN_MS: i64 = 60_000;

struct Made {
    mark: String,
    complete: bool,
    next_ms: i64,
}

/// The prints of one chart as the exchange gave them, and how far they were asked for.
#[derive(Default)]
struct Held {
    to: i64,
    rows: Vec<(u64, Print)>,
}

impl Held {
    fn parse(text: &str) -> Option<Held> {
        let mut lines = text.lines();
        let to = lines.next()?.parse().ok()?;
        let mut rows = Vec::new();
        for line in lines {
            let mut f = line.split('\t').map(str::parse::<i64>);
            let mut next = || f.next()?.ok();
            let (id, ms, px, qty, sell) = (next()?, next()?, next()?, next()?, next()?);
            let print = Print {
                ms,
                px,
                qty,
                sell: sell != 0,
            };
            rows.push((u64::try_from(id).ok()?, print));
        }
        Some(Held { to, rows })
    }

    fn text(&self) -> String {
        let mut out = format!("{}\n", self.to);
        for (id, p) in &self.rows {
            let _ = writeln!(
                out,
                "{id}\t{}\t{}\t{}\t{}",
                p.ms,
                p.px,
                p.qty,
                u8::from(p.sell)
            );
        }
        out
    }
}

/// What another chart of the coin holds from `need` on, when its prints begin no later: a print is asked for once,
/// though two trades' windows (or two runs of one coin) lie on each other.
fn seed(tape: &Path, coin: &str, need: i64) -> Option<Held> {
    let tail = format!("-{coin}.tsv");
    let mut best: Option<Held> = None;
    for source in std::fs::read_dir(tape).ok()?.flatten() {
        let Ok(files) = std::fs::read_dir(source.path()) else {
            continue;
        };
        for file in files.flatten() {
            if !file.file_name().to_string_lossy().ends_with(&tail) {
                continue;
            }
            let Some(mut held) = std::fs::read_to_string(file.path())
                .ok()
                .and_then(|t| Held::parse(&t))
            else {
                continue;
            };
            let covers = held.rows.first().is_some_and(|r| r.1.ms <= need) && held.to > need;
            if covers && best.as_ref().is_none_or(|b| held.to > b.to) {
                held.rows.retain(|r| r.1.ms >= need);
                best = Some(held);
            }
        }
    }
    best
}

pub struct Maker {
    out: PathBuf,
    tape: PathBuf,
    stores: Vec<PathBuf>,
    exchange: Exchange,
    made: BTreeMap<(&'static str, String), Made>,
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// Written beside and renamed.
fn write(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

impl Maker {
    pub fn new(out: PathBuf, tape: PathBuf, stores: Vec<PathBuf>) -> Maker {
        Maker {
            out,
            tape,
            stores,
            exchange: Exchange::default(),
            made: BTreeMap::new(),
        }
    }

    /// Works through what the page's loop leaves in `todo`, one chart at a time.
    pub fn spawn(mut self, todo: Arc<Mutex<Vec<Job>>>) {
        std::thread::spawn(move || loop {
            let jobs = todo.lock().map(|t| t.clone()).unwrap_or_default();
            if !self.step(&jobs, now_ms()) {
                std::thread::sleep(Duration::from_millis(500));
            }
        });
    }

    /// Makes one chart that wants it; false = none does. First those a tick store holds, then the money's, then the
    /// newest.
    pub fn step(&mut self, jobs: &[Job], now: i64) -> bool {
        let wants = |job: &&Job| {
            self.made
                .get(&(job.source, job.name()))
                .is_none_or(|m| m.mark != job.mark() || (!m.complete && now >= m.next_ms))
        };
        let rank = |j: &&Job| {
            let (from, to) = j.window(now);
            let at_hand = holding(&self.stores, &j.coin, from - WARM_MS - SPARE_MS, to).is_some();
            (at_hand, j.source == "live", j.send_ms)
        };
        let Some(job) = jobs.iter().filter(wants).max_by_key(rank) else {
            return false;
        };
        let (next_ms, complete) = self.make(job, now).unwrap_or_else(|e| {
            eprintln!("chart {}/{}: {e}", job.source, job.name());
            (now + AGAIN_MS, false)
        });
        let made = Made {
            mark: job.mark(),
            complete,
            next_ms,
        };
        self.made.insert((job.source, job.name()), made);
        true
    }

    fn make(&mut self, job: &Job, now: i64) -> Result<(i64, bool), String> {
        let (from, to) = job.window(now);
        let need = from - WARM_MS - SPARE_MS;
        let open = job.window(now + 1).1 != to;
        let whole = !open && now >= to + LAG_MS;
        let until = to.min(now - 1_000);
        let (prints, gaps) = match stored(&self.stores, &job.coin, need, to).filter(|_| whole) {
            Some(prints) => (prints, Vec::new()),
            None => match self.asked(job, need, until)? {
                Some(taped) => taped,
                // more pages to come: on with them at the next step
                None => return Ok((now, false)),
            },
        };
        let json = chart::file(job, &prints, &gaps, now);
        let path = self
            .out
            .join(job.source)
            .join(format!("{}.json", job.name()));
        write(&path, &json.to_string()).map_err(|e| format!("{}: {e}", path.display()))?;
        let next = if open { now + OPEN_MS } else { to + LAG_MS };
        Ok((next, whole))
    }

    /// The prints kept, with what has come since asked for; `None` = not all of them yet.
    fn asked(&mut self, job: &Job, need: i64, until: i64) -> Result<Option<Taped>, String> {
        let path = self
            .tape
            .join(job.source)
            .join(format!("{}.tsv", job.name()));
        let mut held = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| Held::parse(&t))
            .or_else(|| seed(&self.tape, &job.coin, need))
            .unwrap_or_default();
        if held.to < until {
            let after = held.rows.last().map(|r| r.0);
            let (new, end) = self.exchange.span(&job.coin, after, need, until);
            held.rows.extend(new);
            held.to = match (end, held.rows.last()) {
                (Span::Done, _) => until,
                (_, Some(last)) => last.1.ms,
                (_, None) => held.to,
            };
            write(&path, &held.text()).map_err(|e| format!("{}: {e}", path.display()))?;
            match end {
                Span::Done => {}
                Span::More => return Ok(None),
                Span::Failed => return Err("the exchange did not give the prints".to_string()),
            }
        }
        Ok(Some(joined(&held.rows)))
    }
}
