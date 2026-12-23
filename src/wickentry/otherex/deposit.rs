//! The frozen book's one 500 $ deposit of a grid: first come (fill time, coin, job, pos), a lot only while its whole size fits, held to its exit
//! (`book::followtables::grant`; the stored column `first_come` of `all-deposit-lots.tsv`).

pub const DEPOSIT: f64 = 500.0;

/// One filled lot as the deposit sees it.
#[derive(Clone, Debug, Default)]
pub struct Held {
    pub grid: u32,
    pub t_in: i64,
    pub coin: String,
    pub job: String,
    pub pos: String,
    pub t_out: i64,
    pub size: f64,
}

/// For every lot, whether its grid's deposit takes it; `offered` = the lots that exist in this book.
#[must_use]
pub fn grant(lots: &[Held], offered: impl Fn(usize) -> bool) -> Vec<bool> {
    let mut order: Vec<usize> = (0..lots.len()).filter(|&i| offered(i)).collect();
    order.sort_by(|&a, &b| {
        let key = |i: usize| {
            lots.get(i).map(|l| {
                (
                    l.grid,
                    l.t_in,
                    l.coin.as_str(),
                    l.job.as_str(),
                    l.pos.as_str(),
                )
            })
        };
        key(a).cmp(&key(b))
    });
    let mut took = vec![false; lots.len()];
    // (exit ms, $ held)
    let mut held: Vec<(i64, f64)> = Vec::new();
    let mut grid = None;
    for i in order {
        let Some(l) = lots.get(i) else { continue };
        if grid != Some(l.grid) {
            grid = Some(l.grid);
            held.clear();
        }
        held.retain(|h| h.0 > l.t_in);
        let used: f64 = held.iter().map(|h| h.1).sum();
        if used + l.size <= DEPOSIT + 1e-9 {
            held.push((l.t_out, l.size));
            if let Some(t) = took.get_mut(i) {
                *t = true;
            }
        }
    }
    took
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lot(grid: u32, t_in: i64, t_out: i64, size: f64) -> Held {
        Held {
            grid,
            t_in,
            t_out,
            size,
            ..Held::default()
        }
    }

    #[test]
    fn first_come_and_a_taken_away_lot_frees_its_room() {
        let lots = [
            lot(0, 10, 100, 400.0),
            lot(0, 20, 30, 200.0),
            lot(0, 100, 110, 300.0),
            lot(1, 20, 30, 500.0),
        ];
        assert_eq!(grant(&lots, |_| true), [true, false, true, true]);
        assert_eq!(grant(&lots, |i| i != 0), [false, true, true, true]);
    }
}
