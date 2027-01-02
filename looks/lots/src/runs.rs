//! TK-1129 `chat-checks.md`: do the dealt lots' losses come in runs, and do the lots differ by the minute of the hour or the hour of
//! the day. A sequence is one grid of one book; a lot's result is known at its last piece's time, and only what is known at a
//! lot's fill counts for it. Every error is by day: lots of one day are not independent.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};
use std::fmt::Write as _;

use crate::deal::Path;
use crate::roads::{DAY_MS, HOUR_MS};

/// One taken lot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct One {
    pub at: i64,
    pub close: i64,
    pub usd: f64,
}

/// A ratio of two sums and its error by day.
#[derive(Default)]
struct Days(BTreeMap<i64, (f64, f64)>);

impl Days {
    fn add(&mut self, at: i64, y: f64) {
        let d = self.0.entry(at.div_euclid(DAY_MS)).or_default();
        d.0 += y;
        d.1 += 1.0;
    }

    /// (lots, ratio, error): the delta method over the days.
    fn read(&self) -> (f64, f64, f64) {
        let (y, n) = self
            .0
            .values()
            .fold((0.0, 0.0), |s, d| (s.0 + d.0, s.1 + d.1));
        let days = f64::from(u32::try_from(self.0.len()).unwrap_or(u32::MAX));
        if n <= 0.0 || days < 2.0 {
            return (n, f64::NAN, f64::NAN);
        }
        let r = y / n;
        let ss: f64 = self.0.values().map(|d| (d.0 - r * d.1).powi(2)).sum();
        (n, r, (ss * days / (days - 1.0)).sqrt() / n)
    }
}

/// The lots of `seq` (by fill) with the run of losses known at each fill: (lot, losses in a row, ms of the last loss known).
fn known(seq: &[One]) -> Vec<(One, u32, Option<i64>)> {
    let mut open: BinaryHeap<Reverse<(i64, bool)>> = BinaryHeap::new();
    let (mut run, mut last) = (0, None);
    let mut out = Vec::with_capacity(seq.len());
    for l in seq {
        while open.peek().is_some_and(|x| x.0 .0 <= l.at) {
            let Some(Reverse((t, lost))) = open.pop() else {
                break;
            };
            run = if lost { run + 1 } else { 0 };
            if lost {
                last = Some(t);
            }
        }
        out.push((*l, run, last));
        open.push(Reverse((l.close, l.usd < 0.0)));
    }
    out
}

/// The kept lots when nothing is taken for `pause` ms after a close that makes `k` losses in a row. The deposit is not dealt anew:
/// the skipped lots' room stays empty.
fn paused(seq: &[One], k: u32, pause: i64) -> Vec<One> {
    let mut open: BinaryHeap<Reverse<(i64, bool)>> = BinaryHeap::new();
    let (mut run, mut until) = (0, i64::MIN);
    let mut out = Vec::new();
    for l in seq {
        while open.peek().is_some_and(|x| x.0 .0 <= l.at) {
            let Some(Reverse((t, lost))) = open.pop() else {
                break;
            };
            run = if lost { run + 1 } else { 0 };
            if lost && run >= k {
                until = until.max(t + pause);
            }
        }
        if l.at < until {
            continue;
        }
        open.push(Reverse((l.close, l.usd < 0.0)));
        out.push(*l);
    }
    out
}

/// $ and the largest fall of the closed path.
fn path(lots: &[One]) -> (f64, f64) {
    let mut by: Vec<&One> = lots.iter().collect();
    by.sort_by_key(|l| l.close);
    let mut p = Path::default();
    for l in by {
        p.add(l.usd);
    }
    (p.usd, p.fall)
}

/// Lines `kind key lots value error`, and for `pause` `kind k usd fall_usd lots`. Lots are a mean of the sequences.
#[must_use]
pub fn read(seqs: &[Vec<One>]) -> String {
    let n = f64::from(u32::try_from(seqs.len().max(1)).unwrap_or(1));
    let mut sorted: Vec<Vec<One>> = seqs.to_vec();
    for s in &mut sorted {
        s.sort_by_key(|l| (l.at, l.close));
    }
    let mut plain = Days::default();
    let mut after: [Days; 4] = Default::default();
    let mut hour: [Days; 2] = Default::default();
    let mut minute: [(Days, Days); 3] = Default::default();
    let mut day: [(Days, Days); 24] = Default::default();
    for seq in &sorted {
        for (l, run, last) in known(seq) {
            let lost = f64::from(u8::from(l.usd < 0.0));
            plain.add(l.at, lost);
            for (k, a) in (1_u32..).zip(after.iter_mut()) {
                if run >= k {
                    a.add(l.at, lost);
                }
            }
            let near = last.is_some_and(|t| l.at - t <= HOUR_MS);
            if let Some(h) = hour.get_mut(usize::from(!near)) {
                h.add(l.at, lost);
            }
            let m = l.at.rem_euclid(HOUR_MS) / 60_000;
            let bucket = usize::from(m >= 5) + usize::from(m >= 55);
            let of_day = usize::try_from(l.at.rem_euclid(DAY_MS) / HOUR_MS).unwrap_or(0);
            for at in [minute.get_mut(bucket), day.get_mut(of_day)] {
                if let Some((won, usd)) = at {
                    won.add(l.at, f64::from(u8::from(l.usd > 0.0)));
                    usd.add(l.at, l.usd);
                }
            }
        }
    }
    let mut out = String::new();
    let mut loss = |kind: &str, key: &str, d: &Days| {
        let (lots, p, se) = d.read();
        let _ = writeln!(
            out,
            "{kind}\t{key}\t{:.1}\t{:.2}\t{:.2}",
            lots / n,
            p * 100.0,
            se * 100.0
        );
    };
    loss("plain", "-", &plain);
    for (k, a) in (1..).zip(&after) {
        loss("after", &k.to_string(), a);
    }
    for (key, d) in ["within", "none"].iter().zip(&hour) {
        loss("hour", key, d);
    }
    let minutes = ["00-04", "05-54", "55-59"]
        .iter()
        .map(|k| ("minute", (*k).to_owned()))
        .zip(&minute);
    let hours = (0..24).map(|h| ("hod", format!("{h:02}"))).zip(&day);
    for ((kind, key), (won, usd)) in minutes.chain(hours) {
        let (lots, w, se) = won.read();
        let (_, u, ue) = usd.read();
        let _ = writeln!(
            out,
            "{kind}\t{key}\t{:.1}\t{:.2}\t{:.2}\t{u:.3}\t{ue:.3}",
            lots / n,
            w * 100.0,
            se * 100.0
        );
    }
    for k in 0..=4_u32 {
        let (mut usd, mut fall, mut lots) = (0.0, 0.0, 0.0);
        for seq in &sorted {
            let kept = if k == 0 {
                seq.clone()
            } else {
                paused(seq, k, HOUR_MS)
            };
            let (u, f) = path(&kept);
            usd += u;
            fall += f;
            lots += f64::from(u32::try_from(kept.len()).unwrap_or(u32::MAX));
        }
        let _ = writeln!(
            out,
            "pause\t{k}\t{:.1}\t{:.1}\t{:.1}",
            usd / n,
            fall / n,
            lots / n
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lot(at: i64, close: i64, usd: f64) -> One {
        One { at, close, usd }
    }

    #[test]
    fn a_loss_counts_only_from_its_close() {
        // the second is filled while the first is still open
        let seq = [
            lot(0, 100, -1.0),
            lot(50, 60, -1.0),
            lot(70, 80, 2.0),
            lot(200, 210, -1.0),
        ];
        let runs: Vec<u32> = known(&seq).iter().map(|x| x.1).collect();
        assert_eq!(runs, [0, 0, 1, 1]);
    }

    #[test]
    fn a_pause_drops_the_lots_filled_inside_it_and_they_make_no_run() {
        let seq = [
            lot(0, 10, -1.0),
            lot(20, 30, -1.0),
            lot(40, 50, -5.0),
            lot(1_040, 1_050, 3.0),
        ];
        let kept = paused(&seq, 2, 1_000);
        assert_eq!(kept, [seq[0], seq[1], seq[3]]);
        assert_eq!(path(&kept), (1.0, 2.0));
    }

    #[test]
    fn the_error_is_by_day_and_lots_are_a_mean_of_the_sequences() {
        let seq = vec![
            lot(0, 1, -1.0),
            lot(DAY_MS + 360_000, DAY_MS + 360_001, 1.0),
        ];
        let text = read(&[seq.clone(), seq]);
        // one loss of two lots, each day all or nothing
        assert!(text.contains("plain\t-\t2.0\t50.00\t50.00\n"), "{text}");
        assert!(text.contains("minute\t00-04\t1.0\t"), "{text}");
        assert!(text.contains("minute\t05-54\t1.0\t"), "{text}");
        assert!(text.contains("pause\t0\t0.0\t1.0\t2.0\n"), "{text}");
    }
}
