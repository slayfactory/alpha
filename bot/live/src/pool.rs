//! The living list of left-out coins (В-409), held by the slow thread alone: the counted file in force, the coins of it that
//! have woken since, and what the record is told of both. Nothing here is on the decision thread.
//!
//! Leaving the pool is once a day, by the file ([`Pool::take`]). Coming back is at once ([`Pool::reading`]): a left-out coin
//! whose price stands 2 % or more from any of its own readings of the last 60 s is in again until the next counted list.

use alpha_bot::quiet::{self, Bad};
use alpha_bot::types::{Px, LEFT_OUT};
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::path::PathBuf;

/// How often the left-out coins' prices are read.
pub const READ_EVERY_MS: i64 = 10_000;
/// A reading older than this is compared with no longer.
const MEMORY_MS: i64 = 60_000;
/// This far from a reading of the memory, in hundredths of the earlier price, is a wake.
const WAKE_PCT: i128 = 2;

/// What a reading of the file gave.
#[derive(Debug, PartialEq, Eq)]
pub enum Took {
    /// The list in force stands.
    Same,
    /// Another list, or another day of it.
    New,
    /// The file is not a list: the one in force stands. Said once for each trouble.
    Bad(String),
}

#[derive(Debug, Default)]
pub struct Pool {
    file: PathBuf,
    /// Where the woken coins are kept over a restart: `day <TAB> coin`.
    memory: Option<PathBuf>,
    /// The counted list in force, and its day; before the first good file there is none and the whole pool is in.
    counted: BTreeSet<String>,
    day: Option<i64>,
    woken: BTreeSet<String>,
    trouble: Option<Option<Bad>>,
    /// coin -> (ms, price) of the last minute.
    seen: HashMap<String, VecDeque<(i64, Px)>>,
    /// Readings that failed or came late.
    pub failed: u64,
}

/// `YYYY-MM-DD` of a day since 1970.
fn date(day: i64) -> String {
    crate::clock::date_of_day(day)
}

fn joined<'a>(names: impl Iterator<Item = &'a String>) -> String {
    names.map(String::as_str).collect::<Vec<_>>().join(",")
}

impl Pool {
    pub fn new(file: PathBuf) -> Pool {
        Pool {
            file,
            ..Pool::default()
        }
    }

    /// The woken coins live in `file` too: a restart of the program does not put them out again.
    #[must_use]
    pub fn remembering(mut self, file: PathBuf) -> Pool {
        self.memory = Some(file);
        self
    }

    /// The coins woken under the list of `day`, as the file has them.
    fn remembered(&self, day: i64) -> BTreeSet<String> {
        let text = self
            .memory
            .as_ref()
            .and_then(|f| std::fs::read_to_string(f).ok());
        let day = date(day);
        text.iter()
            .flat_map(|t| t.lines())
            .filter_map(|l| l.split_once('\t'))
            .filter(|l| l.0 == day)
            .map(|l| l.1.to_string())
            .collect()
    }

    /// Writes them anew; a failure is said and costs a restart its memory, no more.
    fn remember(&self) {
        let (Some(file), Some(day)) = (self.memory.as_ref(), self.day) else {
            return;
        };
        let day = date(day);
        let text: String = self.woken.iter().map(|c| format!("{day}\t{c}\n")).collect();
        if let Err(e) = std::fs::write(file, text) {
            eprintln!("the woken coins are not kept: {e}");
        }
    }

    /// Is the coin left out now? `LYNUSDT` is by the program itself, list or no list (В-356).
    pub fn out(&self, coin: &str) -> bool {
        LEFT_OUT.contains(&coin) || self.counted.contains(coin) && !self.woken.contains(coin)
    }

    /// The names left out now.
    pub fn names(&self) -> BTreeSet<String> {
        let counted = self.counted.iter().filter(|n| !self.woken.contains(*n));
        let always = LEFT_OUT.iter().map(|n| n.to_string());
        counted.cloned().chain(always).collect()
    }

    /// The words of the record for the list as it stands: its day and its names.
    pub fn standing(&self) -> String {
        let day = self.day.map_or_else(|| "none".to_string(), date);
        format!("day={day}\tnames={}", joined(self.names().iter()))
    }

    /// Reads the file; `today` = the day under way. On [`Took::New`] the second value is the record's words.
    pub fn take(&mut self, today: i64) -> (Took, Option<String>) {
        let read = std::fs::read_to_string(&self.file)
            .map_err(|e| (None, e.to_string()))
            .and_then(|text| {
                quiet::read(&text, Some(today)).map_err(|b| (Some(b), format!("{b:?}")))
            });
        match read {
            Ok(list) => {
                self.trouble = None;
                // a coin that woke stays in until the next counted list: a later day's
                if self.day == Some(list.day) && self.counted == list.names {
                    return (Took::Same, None);
                }
                let before = self.names();
                if self.day != Some(list.day) {
                    self.woken = self.remembered(list.day);
                }
                (self.day, self.counted) = (Some(list.day), list.names);
                let after = self.names();
                let words = format!(
                    "{}\tadded={}\tdropped={}",
                    self.standing(),
                    joined(after.difference(&before)),
                    joined(before.difference(&after))
                );
                (Took::New, Some(words))
            }
            Err((kind, words)) => {
                if self.trouble == Some(kind) {
                    return (Took::Same, None);
                }
                self.trouble = Some(kind);
                let kept = self.day.map_or_else(
                    || "none yet, the whole pool is traded".to_string(),
                    |d| format!("of {} stays", date(d)),
                );
                let words = format!(
                    "the list {} is not taken: {words}; the list in force: {kept}",
                    self.file.display()
                );
                (Took::Bad(words), None)
            }
        }
    }

    /// The coins whose prices are to be read: those the counted list holds and that have not woken.
    pub fn asleep(&self) -> impl Iterator<Item = &str> {
        let counted = self.counted.iter().filter(|n| !self.woken.contains(*n));
        counted
            .map(String::as_str)
            .filter(|n| !LEFT_OUT.contains(n))
    }

    /// One reading of the exchange's prices, at `now_ms`: the coins it wakes, each with the price it stood at and the one it
    /// stands at.
    pub fn reading(&mut self, now_ms: i64, prices: &HashMap<String, Px>) -> Vec<(String, Px, Px)> {
        let mut woke = Vec::new();
        let asleep: Vec<String> = self.asleep().map(str::to_string).collect();
        for name in asleep {
            let Some(&px) = prices.get(&name) else {
                continue;
            };
            let seen = self.seen.entry(name.clone()).or_default();
            while seen.front().is_some_and(|r| now_ms - r.0 > MEMORY_MS) {
                seen.pop_front();
            }
            let far = |was: Px| {
                (i128::from(px) - i128::from(was)).abs() * 100 >= i128::from(was) * WAKE_PCT
            };
            if let Some(&(_, was)) = seen.iter().find(|r| r.1 > 0 && far(r.1)) {
                self.seen.remove(&name);
                self.woken.insert(name.clone());
                woke.push((name, was, px));
            } else {
                seen.push_back((now_ms, px));
            }
        }
        if !woke.is_empty() {
            self.remember();
        }
        woke
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: &str = "2026-12-31";

    fn file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tk1129-pool-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join(name)
    }

    fn list(path: &PathBuf, date: &str, names: &[&str]) {
        let names = names.iter().map(|n| n.to_string()).collect();
        std::fs::write(path, quiet::write(date, "x=1", &names)).unwrap();
    }

    fn today() -> i64 {
        quiet::day_of(DAY).unwrap() + 1
    }

    fn taken(name: &str, coins: &[&str]) -> (Pool, PathBuf) {
        let path = file(name);
        list(&path, DAY, coins);
        let mut pool = Pool::new(path.clone());
        assert_eq!(pool.take(today()).0, Took::New);
        (pool, path)
    }

    fn at(coin: &str, px: Px) -> HashMap<String, Px> {
        HashMap::from([(coin.to_string(), px)])
    }

    #[test]
    fn each_bad_file_keeps_what_is_in_force() {
        let (mut pool, path) = taken("bad", &["AUSDT"]);
        let good = std::fs::read_to_string(&path).unwrap();
        let mut refused = |pool: &mut Pool, today: i64| {
            let (took, words) = pool.take(today);
            assert!(words.is_none() && pool.out("AUSDT") && pool.out("LYNUSDT"));
            took
        };
        std::fs::remove_file(&path).unwrap();
        assert!(
            matches!(refused(&mut pool, today()), Took::Bad(_)),
            "absent"
        );
        assert_eq!(refused(&mut pool, today()), Took::Same, "one alarm");
        std::fs::write(&path, good.replace("AUSDT", "BUSDT")).unwrap();
        assert!(matches!(refused(&mut pool, today()), Took::Bad(w) if w.contains("Sum")));
        std::fs::write(&path, &good).unwrap();
        assert!(matches!(refused(&mut pool, today() + 3), Took::Bad(w) if w.contains("Old")));
        let many: Vec<String> = (0..81).map(|i| format!("C{i}USDT")).collect();
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        list(&path, DAY, &many);
        assert!(matches!(refused(&mut pool, today()), Took::Bad(w) if w.contains("Many")));
        // with no good file yet the whole pool is in, LYNUSDT aside
        let mut none = Pool::new(file("none"));
        assert!(matches!(none.take(today()).0, Took::Bad(w) if w.contains("whole pool")));
        assert!(!none.out("BTCUSDT") && none.out("LYNUSDT"));
    }

    #[test]
    fn two_per_cent_within_a_minute_wakes() {
        let (mut pool, _) = taken("wake", &["AUSDT"]);
        assert!(pool.reading(0, &at("AUSDT", 10_000)).is_empty());
        assert!(pool.reading(10_000, &at("AUSDT", 10_199)).is_empty());
        // from the first reading, not the last
        let woke = pool.reading(20_000, &at("AUSDT", 9_800));
        assert_eq!(woke, [("AUSDT".to_string(), 10_000, 9_800)]);
        assert!(!pool.out("AUSDT"));
        assert_eq!(pool.asleep().count(), 0);
    }

    #[test]
    fn a_slow_two_per_cent_over_ten_minutes_is_no_wake() {
        let (mut pool, _) = taken("slow", &["AUSDT"]);
        for i in 0..=60 {
            let px = 10_000 + i * 200 / 60;
            assert!(pool.reading(i * READ_EVERY_MS, &at("AUSDT", px)).is_empty());
        }
        assert!(pool.out("AUSDT"));
    }

    #[test]
    fn a_woken_coin_stays_in_until_the_next_counted_day() {
        let (mut pool, path) = taken("next", &["AUSDT", "BUSDT"]);
        pool.reading(0, &at("AUSDT", 100));
        assert_eq!(pool.reading(1, &at("AUSDT", 102)).len(), 1);
        assert_eq!(pool.take(today()).0, Took::Same);
        assert!(!pool.out("AUSDT") && pool.out("BUSDT"));
        list(&path, "2027-01-01", &["AUSDT"]);
        let (took, words) = pool.take(today() + 1);
        assert_eq!(took, Took::New);
        assert!(pool.out("AUSDT") && !pool.out("BUSDT"));
        assert_eq!(
            words.unwrap(),
            "day=2027-01-01\tnames=AUSDT,LYNUSDT\tadded=AUSDT\tdropped=BUSDT"
        );
    }

    #[test]
    fn a_restart_keeps_the_woken_in() {
        let path = file("restart");
        list(&path, DAY, &["AUSDT"]);
        let start = || Pool::new(path.clone()).remembering(file("woken"));
        let mut pool = start();
        pool.take(today());
        pool.reading(0, &at("AUSDT", 100));
        pool.reading(1, &at("AUSDT", 103));
        let mut pool = start();
        pool.take(today());
        assert!(!pool.out("AUSDT"));
        list(&path, "2027-01-01", &["AUSDT"]);
        pool.take(today() + 1);
        assert!(pool.out("AUSDT"));
    }

    /// A reading that does not come changes nothing: the memory of the last minute stands.
    #[test]
    fn a_reading_without_the_coin_changes_nothing() {
        let (mut pool, _) = taken("failed", &["AUSDT"]);
        pool.reading(0, &at("AUSDT", 100));
        assert!(pool.reading(10_000, &HashMap::new()).is_empty());
        assert!(pool.out("AUSDT"));
        assert_eq!(pool.reading(20_000, &at("AUSDT", 102)).len(), 1);
    }
}
