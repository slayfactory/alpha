//! Makes the charts' files, in its own thread: a slow exchange does not hold the page's numbers. A print is asked for
//! once and kept in `tape/`; the file is made anew when the trade's marks change (a sale, the day's comparison). From the
//! exchange the shown window comes first and the MACD's warm-up before it afterwards: a busy coin's chart does not wait for
//! 1 040 s of prints to be drawn, only its histogram does.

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
    /// The shown window is in the file: what is left is the warm-up.
    shown: bool,
    next_ms: i64,
}

/// The prints of one chart as the exchange gave them, ids in a row, and how far they were asked for.
struct Held {
    to: i64,
    /// They begin with the warm-up.
    warm: bool,
    rows: Vec<(u64, Print)>,
}

impl Held {
    /// The first line: `to`, then 0 where the warm-up is still to come.
    fn parse(text: &str) -> Option<Held> {
        let mut lines = text.lines();
        let mut head = lines.next()?.split('\t');
        let to = head.next()?.parse().ok()?;
        let warm = head.next() != Some("0");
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
        Some(Held { to, warm, rows })
    }

    fn text(&self) -> String {
        let mut out = format!("{}\t{}\n", self.to, u8::from(self.warm));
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

    /// Puts the warm-up before the window once it has reached it (`ended`: the exchange has no more of it); false = not yet.
    fn join(&mut self, front: &[(u64, Print)], ended: bool) -> bool {
        let first = self.rows.first().map_or(u64::MAX, |r| r.0);
        let reached = ended || front.last().is_some_and(|r| r.0.saturating_add(1) >= first);
        if reached {
            let mut all: Vec<_> = front.iter().filter(|r| r.0 < first).copied().collect();
            all.append(&mut self.rows);
            self.rows = all;
            self.warm = true;
        }
        reached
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

    /// Makes one chart that wants it; false = none does. First those a tick store holds, then the money's, then those
    /// with no window shown yet, the newest.
    pub fn step(&mut self, jobs: &[Job], now: i64) -> bool {
        let wants = |job: &&Job| {
            self.made
                .get(&(job.source, job.name()))
                .is_none_or(|m| m.mark != job.mark() || (!m.complete && now >= m.next_ms))
        };
        let rank = |j: &&Job| {
            let (from, to) = j.window(now);
            let at_hand = holding(&self.stores, &j.coin, from - WARM_MS - SPARE_MS, to).is_some();
            let seen = self.made.get(&(j.source, j.name()));
            let unseen = seen.is_none_or(|m| !m.shown);
            (at_hand, j.source == "live", unseen, j.send_ms)
        };
        let Some(job) = jobs.iter().filter(wants).max_by_key(rank) else {
            return false;
        };
        let made = self.make(job, now).unwrap_or_else(|e| {
            eprintln!("chart {}/{}: {e}", job.source, job.name());
            Made {
                mark: job.mark(),
                complete: false,
                shown: false,
                next_ms: now + AGAIN_MS,
            }
        });
        self.made.insert((job.source, job.name()), made);
        true
    }

    fn make(&mut self, job: &Job, now: i64) -> Result<Made, String> {
        let (from, to) = job.window(now);
        let need = from - WARM_MS - SPARE_MS;
        let open = job.window(now + 1).1 != to;
        let whole = !open && now >= to + LAG_MS;
        let until = to.min(now - 1_000);
        let at_hand = stored(&self.stores, &job.coin, need, to).filter(|_| whole);
        let ((prints, gaps), held, shown) = match at_hand {
            Some(prints) => ((prints, Vec::new()), true, true),
            None => self.asked(job, need, from, until)?,
        };
        if !prints.is_empty() || held {
            let json = chart::file(job, &prints, &gaps, now);
            let path = self
                .out
                .join(job.source)
                .join(format!("{}.json", job.name()));
            write(&path, &json.to_string()).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        // more pages to come: on with them at the next step
        let next_ms = match (held, open) {
            (false, _) => now,
            (true, true) => now + OPEN_MS,
            (true, false) => to + LAG_MS,
        };
        Ok(Made {
            mark: job.mark(),
            complete: held && whole,
            shown,
            next_ms,
        })
    }

    /// The prints kept, with one batch more of what is not there yet: the window up to `until` first, then the warm-up.
    /// With them: are they all, and is the window among them.
    fn asked(
        &mut self,
        job: &Job,
        need: i64,
        from: i64,
        until: i64,
    ) -> Result<(Taped, bool, bool), String> {
        let dir = self.tape.join(job.source);
        let path = dir.join(format!("{}.tsv", job.name()));
        let read = |path: &Path| {
            let text = std::fs::read_to_string(path).ok()?;
            Held::parse(&text)
        };
        let mut held = read(&path)
            .or_else(|| seed(&self.tape, &job.coin, need))
            .unwrap_or(Held {
                to: 0,
                warm: false,
                rows: Vec::new(),
            });
        let keep = |path: &Path, held: &Held| {
            write(path, &held.text()).map_err(|e| format!("{}: {e}", path.display()))
        };
        let failed = || "the exchange did not give the prints".to_string();
        if held.to < until {
            let after = held.rows.last().map(|r| r.0);
            let (new, end) = self.exchange.span(&job.coin, after, from, until);
            held.rows.extend(new);
            held.to = match (end, held.rows.last()) {
                (Span::Done, _) => until,
                (_, Some(last)) => last.1.ms,
                (_, None) => held.to,
            };
            keep(&path, &held)?;
            if end == Span::Failed {
                return Err(failed());
            }
        } else if !held.warm {
            let beside = dir.join(format!("{}.warm", job.name()));
            let mut front = read(&beside).unwrap_or(Held {
                to: 0,
                warm: true,
                rows: Vec::new(),
            });
            let after = front.rows.last().map(|r| r.0);
            let first = held.rows.first().map_or(until, |r| r.1.ms);
            let (new, end) = self.exchange.span(&job.coin, after, need, first);
            front.rows.extend(new);
            if held.join(&front.rows, end == Span::Done) {
                keep(&path, &held)?;
                let _ = std::fs::remove_file(&beside);
            } else {
                keep(&beside, &front)?;
            }
            if end == Span::Failed {
                return Err(failed());
            }
        }
        let shown = held.to >= until;
        Ok((joined(&held.rows), shown && held.warm, shown))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(ids: std::ops::Range<u64>) -> Vec<(u64, Print)> {
        ids.map(|id| {
            let print = Print {
                ms: i64::try_from(id).unwrap() * 10,
                px: 1,
                qty: 1,
                sell: false,
            };
            (id, print)
        })
        .collect()
    }

    #[test]
    fn the_warm_up_goes_before_the_window_once_it_reaches_it() {
        let mut held = Held {
            to: 2_000,
            warm: false,
            rows: rows(100..200),
        };
        assert!(!held.join(&rows(0..60), false));
        assert!(held.join(&rows(0..130), false));
        assert_eq!(held.rows, rows(0..200));
        let back = Held::parse(&held.text()).unwrap();
        assert!(back.warm && back.rows == held.rows && back.to == 2_000);
        // a file with no second word was asked from the warm-up on
        assert!(Held::parse("5\n").unwrap().warm && !Held::parse("5\t0\n").unwrap().warm);
    }
}
