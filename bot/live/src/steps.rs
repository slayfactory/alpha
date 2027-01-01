//! Spec 16A.3: a coin's price step for a day comes from a whole previous day of its prints. Here the bot's own day is counted: the
//! raw prints are joined as the exchange joins them ([`crate::join`], the backtest counts aggregate trades) and fed to the core's
//! [`StepCount`]. A day is whole when the count began before its first millisecond and no id of the coin was lost in it.
//!
//! The result of day `D` is the file `steps-of-D.tsv` (symbol, step in 1e-8 $), written when `D` ends and read after a restart.

use crate::clock::{date_of_day, DAY_MS};
use crate::join::Join;
use alpha_bot::coin::StepCount;
use alpha_bot::types::Px;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Default)]
struct One {
    join: Join,
    count: StepCount,
    broken: bool,
}

pub struct DayCount {
    day: i64,
    /// Did the count run at the day's start?
    from_start: bool,
    coins: Vec<One>,
}

impl DayCount {
    /// `now_ms` on the exchange's clock: the day under way is not whole.
    pub fn new(now_ms: i64) -> DayCount {
        DayCount {
            day: now_ms.div_euclid(DAY_MS),
            from_start: false,
            coins: Vec::new(),
        }
    }

    fn one(&mut self, coin: usize) -> Option<&mut One> {
        if coin >= self.coins.len() {
            self.coins.resize_with(coin + 1, One::default);
        }
        self.coins.get_mut(coin)
    }

    /// Ids of this coin were lost and not filled: its day is not whole.
    pub fn hole(&mut self, coin: usize) {
        if let Some(c) = self.one(coin) {
            c.broken = true;
        }
    }

    /// One `MARKET` print, each id once. `Some(day, steps)` when this print is the first of a later day and the day that ended
    /// was counted from its start.
    pub fn print(
        &mut self,
        coin: usize,
        px: Px,
        taker_buy: bool,
        t_ms: i64,
        id: u64,
    ) -> Option<(i64, Vec<(usize, Px)>)> {
        let day = t_ms.div_euclid(DAY_MS);
        let mut ended = None;
        if day > self.day {
            if self.from_start {
                let steps = self
                    .coins
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| !c.broken)
                    .filter_map(|(i, c)| c.count.finish().map(|s| (i, s)))
                    .collect();
                ended = Some((self.day, steps));
            }
            self.coins.iter_mut().for_each(|c| *c = One::default());
            (self.day, self.from_start) = (day, true);
        }
        // A print of the day before, heard after midnight, is left out.
        if day == self.day {
            if let Some(c) = self.one(coin) {
                // A print filled later than its neighbours cannot be joined backwards: it counts alone.
                if c.join.starts(px, taker_buy, t_ms, id) {
                    c.count.print(px);
                }
            }
        }
        ended
    }
}

pub fn path(dir: &Path, day: i64) -> PathBuf {
    dir.join(format!("steps-of-{}.tsv", date_of_day(day)))
}

/// Writes the whole file and then gives it its name, so that a reader never sees a half. An empty list is not written: it
/// would stand for a day that was never read.
pub fn save(dir: &Path, day: i64, steps: &[(String, Px)]) -> io::Result<()> {
    if steps.is_empty() {
        return Ok(());
    }
    let tmp = dir.join("steps.tmp");
    let mut f = std::fs::File::create(&tmp)?;
    for (name, step) in steps {
        writeln!(f, "{name}\t{step}")?;
    }
    f.sync_all()?;
    std::fs::rename(tmp, path(dir, day))
}

/// Empty when there is no file.
pub fn load(dir: &Path, day: i64) -> io::Result<Vec<(String, Px)>> {
    let text = match std::fs::read_to_string(path(dir, day)) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    Ok(text
        .lines()
        .filter_map(|l| {
            let (name, step) = l.split_once('\t')?;
            Some((name.to_string(), step.parse().ok()?))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const D: i64 = 20_000 * DAY_MS;

    #[test]
    fn only_a_day_counted_from_its_start_and_without_a_hole() {
        let mut c = DayCount::new(D + 5_000);
        assert_eq!(c.print(0, 100_000, true, D + 6_000, 1), None);
        // The day under way at the start gives nothing.
        assert_eq!(c.print(0, 100_000, true, D + DAY_MS, 2), None);
        c.print(1, 250_000, true, D + DAY_MS + 1, 7);
        c.print(0, 100_500, false, D + DAY_MS + 2, 3);
        c.hole(1);
        let (day, steps) = c.print(0, 100_000, true, D + 2 * DAY_MS, 4).unwrap();
        assert_eq!(day, 20_001);
        assert_eq!(steps.len(), 1, "the coin with a hole is not whole");
        assert_eq!(steps[0].0, 0);
    }

    #[test]
    fn joined_prints_are_counted_once() {
        // Ten prints on a step of 500 and forty fills of one order off it: joined they are eleven prints with one off (a fifth
        // may be off), so the step is 500; counted raw, forty of fifty would be off and the step would be 1.
        let mut c = DayCount::new(D - 1);
        let mut id = 0;
        let mut print = |c: &mut DayCount, px, t_ms| {
            id += 1;
            c.print(0, px, true, t_ms, id)
        };
        for i in 0..10 {
            print(&mut c, 100_000 + 500 * (i % 2), D + i);
        }
        for _ in 0..40 {
            print(&mut c, 100_001, D + 20);
        }
        let (_, steps) = print(&mut c, 100_000, D + DAY_MS).unwrap();
        assert_eq!(steps, [(0, 500)]);
    }

    #[test]
    fn a_file_written_is_read_back() {
        let dir = std::env::temp_dir().join(format!("alpha-bot-steps-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let steps = vec![("AUSDT".to_string(), 500), ("币安人生USDT".to_string(), 1)];
        save(&dir, 20_000, &steps).unwrap();
        assert_eq!(load(&dir, 20_000).unwrap(), steps);
        assert!(load(&dir, 19_999).unwrap().is_empty());
        save(&dir, 19_999, &[]).unwrap();
        assert!(!path(&dir, 19_999).exists(), "an empty list is not saved");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
