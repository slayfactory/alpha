//! Hand made tapes and books with known answers: the touch, Y3, Y∞, every mark, the leak test of gate (d), the reading.

use std::collections::{BTreeSet, HashMap};

use super::super::walk::{Lot, Status};
use super::super::{Book, BANDS_PCT, HOUR_MS};
use super::count::{self, Item, Row, Set};
use super::marks::{self, place};
use super::read;
use super::world::{Asked, Liq, Tape, TapeSrc, World};
use super::write_rows;

/// 2026-10-05 12:30 UTC
const T0: i64 = 1_791_203_400_000;
const AGE_MS: i64 = 2000;
const _: () = assert!(HOUR_MS == marks::HOUR);

/// (ms after `T0`, price, $, the buyer was the maker)
type Print = (i64, f64, f64, bool);

#[derive(Clone, Default)]
struct Fake {
    tapes: HashMap<String, Vec<Print>>,
    /// (coin, ms after `T0`, best bid)
    books: Vec<(String, i64, f64)>,
    liqs: Vec<Liq>,
    day: Vec<String>,
}

struct Src(Vec<Print>);

impl TapeSrc for Src {
    fn slice(&mut self, a: i64, b: i64) -> Tape {
        let mut out = Tape::default();
        for &(t, p, usd, bm) in &self.0 {
            if (a..b).contains(&(T0 + t)) {
                out.t.push(T0 + t);
                out.p.push(p);
                out.usd.push(usd);
                out.bm.push(bm);
            }
        }
        out
    }
}

/// 10 000 $ a 1 % of distance on both sides, a spread of 0.1 %.
fn book(bid: f64) -> Book {
    let mut depth = [0.0; 14];
    for (d, pct) in depth.iter_mut().zip(BANDS_PCT) {
        *d = 10_000.0 * pct;
    }
    Book {
        bid,
        ask: bid * 1.001,
        age: 5,
        sgap: -1,
        b: depth,
        a: depth,
    }
}

impl World for Fake {
    fn tape(&self, coin: &str) -> Box<dyn TapeSrc + '_> {
        Box::new(Src(self.tapes.get(coin).cloned().unwrap_or_default()))
    }

    fn books(&self, coin: &str, _hour: i64, moments: &[i64]) -> anyhow::Result<Vec<Asked>> {
        Ok(moments
            .iter()
            .map(|&q| {
                self.books
                    .iter()
                    .rfind(|b| b.0 == coin && T0 + b.1 <= q)
                    .map_or(Asked::Miss, |b| Asked::Book(book(b.2)))
            })
            .collect())
    }

    fn liqs(&self, _coin: &str, a: i64, b: i64) -> anyhow::Result<Option<Vec<Liq>>> {
        Ok(Some(
            self.liqs
                .iter()
                .filter(|l| T0 + l.0 > a && T0 + l.0 <= b)
                .copied()
                .collect(),
        ))
    }

    fn day_list(&self, _t: i64) -> BTreeSet<String> {
        self.day.iter().cloned().collect()
    }
}

const COIN: &str = "AAAUSDT";

/// A long filled at 100: a bounce, then -0.5 % at +100 ms, -1 % at +200 ms, -2 % at +500 ms, -3.1 % at +800 ms.
fn falling() -> Fake {
    let mut w = Fake::default();
    w.tapes.insert(
        COIN.into(),
        vec![
            (-600_000, 100.0, 60_000.0, false),
            (-599_900, 101.0, 0.0, false),
            (-1_500, 100.0, 4_500.0, true),
            (0, 100.0, 500.0, true),
            (10, 100.2, 700.0, false),
            (100, 99.5, 1_000.0, true),
            (200, 99.0, 3_000.0, true),
            (500, 98.0, 100.0, true),
            (800, 96.9, 100.0, true),
            (900, 97.0, 100.0, false),
        ],
    );
    for (coin, to) in [("BBB", 99.0), ("CCC", 102.0), ("DDD", 97.0)] {
        w.tapes.insert(
            coin.into(),
            vec![(-120_000, 100.0, 1.0, true), (-1_000, to, 1.0, true)],
        );
        w.day.push(coin.into());
    }
    w.day.push(COIN.into());
    w.books = [
        (-2_000, 100.0),
        (10, 100.2),
        (100, 99.5),
        (200, 99.0),
        (500, 98.0),
        (800, 96.9),
        (900, 97.0),
    ]
    .iter()
    .map(|&(t, bid)| (COIN.to_string(), t, bid))
    .collect();
    // received: before the fill's minute, inside it (a long's and a short's), after the touch
    w.liqs = vec![
        (-70_000, true, 9_999.0),
        (100, true, 645.0),
        (150, false, 5_000.0),
        (201, true, 7_777.0),
    ];
    w
}

fn item(t_out: i64) -> Item {
    Item {
        set: Set::A,
        lot: Lot {
            file: 0,
            cell: 1,
            phase: "0".into(),
            job: "j".into(),
            coin: COIN.into(),
            pos: "1".into(),
            lot: "1".into(),
            sd: 1,
            rung: "0".into(),
            t_in: T0,
            p_in: 100.0,
            t_out: T0 + t_out,
            p_out: 100.4,
            how: 30,
            net_bps: 35.1,
            net_usd: 1.755,
            mfe_bps: 20.0,
            mae_bps: -310.0,
            size_usd: Some(500.0),
            taker_netted: false,
            planned: None,
        },
        blow_ms: T0,
        blow_pct: Some(4.5),
        macd_off: 0,
        held_usd: 2.0,
        held_status: Status::Walked,
    }
}

fn counted(w: &Fake, items: &[Item], clock: i64) -> Vec<Row> {
    count::count(items, w, 2, AGE_MS, clock).unwrap()
}

fn row(rows: &[Row], level: f64, look: i64) -> &Row {
    rows.iter()
        .find(|r| r.level.total_cmp(&level).is_eq() && r.look == look)
        .unwrap()
}

/// $ of a 500 $ long from 100 sold into `book(bid)`: its 5 coins are 5 x `bid` $, all in the first band, 2 000 000 $ a 100 % of
/// distance, so half their own depth from the best on average.
fn sold(bid: f64) -> f64 {
    let px = bid * (1.0 - 5.0 * bid / 2e6);
    500.0 * ((px - 100.0) / 100.0 * 1e4 - 1.4 - 3.5) * 1e-4
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 * b.abs().max(1.0)
}

#[test]
fn touches_and_the_two_holds() {
    let rows = counted(&falling(), &[item(10_000)], 0);
    assert_eq!(rows.len(), 6);
    // the bid of the book 100 ms after each touch: of +200 ms for the two first
    for (level, ms, bid) in [(0.5, 100, 99.0), (1.0, 200, 99.0), (2.0, 500, 98.0)] {
        let r = row(&rows, level, 0);
        let s = r.seen.unwrap();
        assert_eq!((s.ms - T0, s.now - T0), (ms, ms), "level {level}");
        assert!(near(s.sell.usd.unwrap(), sold(bid)), "level {level}");
        // the -3 % print at +800 ms, sold into the book of +900 ms
        let (at, stop) = s.stop.unwrap();
        assert_eq!(at - T0, 800);
        assert!(near(stop.usd.unwrap(), sold(97.0)));
        assert!(near(r.y3(2.0).unwrap(), sold(97.0) - sold(bid)));
        assert!(near(r.y_inf(2.0).unwrap(), 2.0 - sold(bid)));
        // one second later the lot is at its stop: out
        let later = row(&rows, level, 1000);
        assert!(later.seen.is_none() && later.out);
    }
}

#[test]
fn a_lot_that_left_before_the_fall_is_not_touched_and_without_a_stop_the_stored_exit_decides() {
    // gone at +150 ms: only the -0.5 % touch is before it, and the -3 % print is not
    let rows = counted(&falling(), &[item(150)], 0);
    assert!(row(&rows, 1.0, 0).seen.is_none() && !row(&rows, 1.0, 0).out);
    let r = row(&rows, 0.5, 0);
    assert!(r.seen.unwrap().stop.is_none());
    assert!(near(r.y3(2.0).unwrap(), r.y_inf(2.0).unwrap()));
}

#[test]
fn the_second_look_reads_the_tape_a_second_later() {
    let mut w = falling();
    // no fall beyond -1.5 %: the second look of the -1 % touch exists
    let tape = w.tapes.get_mut(COIN).unwrap();
    tape.retain(|x| x.0 <= 200);
    tape.push((1_200, 98.5, 100.0, true));
    tape.push((1_250, 98.6, 100.0, false));
    w.books = vec![(COIN.into(), -2_000, 99.0), (COIN.into(), 1_300, 98.8)];
    let rows = counted(&w, &[item(10_000)], 0);
    let s = row(&rows, 1.0, 1000).seen.unwrap();
    assert_eq!((s.ms - T0, s.now - T0), (200, 1200));
    // sold into the book of +1 300 ms
    assert!(near(s.sell.usd.unwrap(), sold(98.8)));
    assert!(near(s.to_look.mae_bps, -150.0));
}

#[test]
fn the_clock_of_four_ms_misses_the_rest_of_the_sweep() {
    // the mutant the protocol first wrote: the sweep that filled us goes on to -1.1 % in the fill's own millisecond
    let mut w = falling();
    let tape = w.tapes.get_mut(COIN).unwrap();
    let fill = tape.iter().position(|x| x.0 == 0).unwrap();
    tape.insert(fill + 1, (0, 98.9, 10.0, true));
    let engine = counted(&w, &[item(10_000)], 0);
    assert_eq!(row(&engine, 1.0, 0).seen.unwrap().ms, T0);
    let late = counted(&w, &[item(10_000)], 4);
    assert_eq!(row(&late, 1.0, 0).seen.unwrap().ms - T0, 200);
    // and every row holds both clocks for gate (b)
    let clocks = row(&engine, 1.0, 0).clocks;
    assert_eq!(clocks[0].unwrap().0 - T0, 0);
    assert_eq!(clocks[1].unwrap().0 - T0, 200);
    // the stop order of the first clock fills at the first seller's print 100 ms later
    assert_eq!(clocks[0].unwrap().1.unwrap() - T0, 100);
}

#[test]
fn every_mark_at_the_touch_of_one_per_cent() {
    let rows = counted(&falling(), &[item(10_000)], 0);
    let s = row(&rows, 1.0, 0).seen.unwrap();
    let mark = |id: &str| s.marks[place(id).unwrap()];
    let is = |id: &str, want: f64| {
        let got = mark(id).unwrap_or(f64::NAN);
        assert!(near(got, want), "{id}: {got} against {want}");
    };
    is("F1", 0.2);
    is("F2", 0.2);
    // the last print 250 ms or more before the touch is the one of -1 500 ms at 100
    is("F3", 1.0);
    // $ against: 500 (the fill) + 1 000 + 3 000; the hour before blow - 1 s holds 64 500 $
    is("F4", 4_500.0 / (64_500.0 / 60.0));
    // the book before +200 ms has its bid at 99.5: from 99 down to 98.01 is 10 000 $ a 1 % of the best bid
    let resting = 10_000.0 * (99.0 - 98.01) / 99.5 * 100.0;
    is("F5", resting / 4_500.0);
    is("F5_250ms", resting / 18_000.0);
    is("F5_5s", resting / (9_000.0 / 5.0));
    is("F7", 0.001 / 1.0005 * 100.0);
    is("F8", 4.5);
    assert!(mark("F9").unwrap() < 0.0, "a long in a falling tape");
    // the others moved -1, +2, -3 %: the median against a long is 1
    is("F11", 1.0);
    is("F12", 64_500.0);
    // received within the last 60 s, of the longs' side, up to the touch print's millisecond
    is("F13", 645.0 / 64_500.0);
    is("F14", 4.0);
    is("F14_100ms", 40_000.0 / 4_500.0);
    is("F14_500ms", 2.0);
    // two minutes of the hour have prints: ranges 1 % and 0
    is("F15", 1.0 / 0.5);
    // the day before the blow never went under 100
    is("F16", 1.0);
    assert!(!s.book_old);
}

#[test]
fn a_book_older_than_the_fill_is_told() {
    let mut w = falling();
    w.books = vec![(COIN.into(), -2_000, 100.0)];
    let mut rows = counted(&w, &[item(10_000)], 0);
    // the fake book says it is 5 ms old: at +200 ms that is after the fill
    assert!(!row(&rows, 1.0, 0).seen.unwrap().book_old);
    let tape = w.tapes.get_mut(COIN).unwrap();
    tape.retain(|x| x.0 != 100 && x.0 != 200);
    tape.insert(5, (3, 99.0, 3_000.0, true));
    rows = counted(&w, &[item(10_000)], 0);
    assert!(row(&rows, 1.0, 0).seen.unwrap().book_old);
}

/// Every print, book row and liquidation after the touch print moved.
fn moved_after(w: &Fake, touch: i64) -> Fake {
    let mut out = w.clone();
    for (coin, tape) in &mut out.tapes {
        let cut = if coin == COIN {
            tape.iter().position(|x| x.0 == touch).unwrap() + 1
        } else {
            tape.iter().position(|x| x.0 >= touch).unwrap_or(tape.len())
        };
        for x in tape.iter_mut().skip(cut) {
            *x = (x.0 + 1, x.1 * 0.5, x.2 * 7.0 + 1.0, !x.3);
        }
        // and one more in the touch's own millisecond, after the touch print
        tape.insert(cut, (touch, 42.0, 1e9, true));
    }
    for b in out.books.iter_mut().filter(|b| b.1 >= touch) {
        b.2 *= 0.5;
    }
    out.liqs.push((touch + 1, true, 1e9));
    out
}

#[test]
fn no_mark_reads_anything_after_the_touch_print() {
    let w = falling();
    let before = counted(&w, &[item(10_000)], 0);
    for (level, touch) in [(0.5, 100), (1.0, 200), (2.0, 500)] {
        let after = counted(&moved_after(&w, touch), &[item(10_000)], 0);
        let (a, b) = (
            row(&before, level, 0).seen.unwrap(),
            row(&after, level, 0).seen.unwrap(),
        );
        assert_eq!(a.ms, b.ms);
        assert_eq!(a.marks, b.marks, "level {level}");
    }
    // the test has teeth: the touch print itself is read
    let mut other = falling();
    let tape = other.tapes.get_mut(COIN).unwrap();
    tape.iter_mut()
        .filter(|x| x.0 == 200)
        .for_each(|x| x.2 = 1.0);
    let changed = counted(&other, &[item(10_000)], 0);
    let at = place("F4").unwrap();
    assert_ne!(
        row(&before, 1.0, 0).seen.unwrap().marks[at],
        row(&changed, 1.0, 0).seen.unwrap().marks[at]
    );
}

#[test]
fn depth_between_two_bands_is_spread_evenly() {
    let b = book(100.0);
    assert!(near(marks::depth_within(&b.b, 0.05), 500.0));
    assert!(near(marks::depth_within(&b.b, 1.25), 12_500.0));
    assert!(near(marks::depth_within(&b.b, 0.0), 0.0));
    assert!(near(marks::depth_within(&b.b, 50.0), 100_000.0));
}

#[test]
fn the_table_written_is_the_table_read() {
    let items = [item(10_000)];
    let rows = counted(&falling(), &items, 0);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("touch.tsv");
    write_rows(&path, &items, &rows).unwrap();
    let back = read::read_rows(&path).unwrap();
    assert_eq!(back.len(), 6);
    for (r, b) in rows.iter().zip(&back) {
        assert_eq!((r.level, r.look, r.out), (b.level, b.look, b.out));
        assert_eq!(r.seen.is_some(), b.touched);
        if let Some(s) = r.seen {
            assert!(near(b.y3().unwrap(), r.y3(2.0).unwrap()));
            assert_eq!(s.marks, b.marks);
        }
    }
}

fn args(dir: &std::path::Path) -> read::Args {
    read::Args {
        touch: dir.join("touch.tsv"),
        out: dir.join("read"),
        draws: 500,
        shuffles: 300,
        seed: 1,
    }
}

/// 24 blocks of 3 days, one blow a block and set side, four grids; Y3 = the sale at -1 % against the stop. F5 is high exactly where
/// holding pays when `sorted`, else it has nothing to do with Y3.
fn synthetic(sorted: bool) -> String {
    let mut out = String::from("set\tphase\tcoin\tsd\tt_in_ms\tlevel\tlook_ms\ttouch_ms\tout\tbook_old\theld_usd\tsell_usd\tstop_ms\tstop_usd\tyinf_usd\tmfe_bps\tmae_bps\tmfe1_bps\tmae1_bps\tmfe3_bps\tmae3_bps");
    for m in &marks::MARKS {
        out.push('\t');
        out.push_str(m.id);
    }
    out.push('\n');
    let mut rng = crate::wickentry::retune::natr::Rng(7);
    for set in ["A", "B"] {
        for sd in [1, -1] {
            for k in 0..48_i64 {
                let back = k % 2 == 0;
                let mark = if sorted {
                    if back {
                        10.0
                    } else {
                        1.0
                    }
                } else {
                    f64::from(u8::try_from(rng.below(2)).unwrap())
                };
                // a dip comes back to +4 $, an avalanche is stopped at -15 $; selling at the touch takes -5 $
                let (stop_ms, stop, held) = if back {
                    ("", String::new(), 4.0)
                } else {
                    ("9", "-15".to_string(), -20.0)
                };
                for grid in ["0", "250", "500", "750"] {
                    let t = 1_790_812_800_000 + k * 129_600_000 + i64::from(sd + 1) * 3_600_000;
                    out.push_str(&format!(
                        "{set}\t{grid}\tC{}\t{sd}\t{t}\t1\t0\t{t}\t0\t0\t{held}\t-5\t{stop_ms}\t{stop}\t{}\t10\t-50\t10\t-100\t10\t-300",
                        k % 6,
                        held + 5.0
                    ));
                    for m in &marks::MARKS {
                        if m.id == "F5" {
                            out.push_str(&format!("\t{mark}"));
                        } else {
                            out.push_str(&format!("\t{}", rng.below(1000)));
                        }
                    }
                    out.push('\n');
                }
            }
        }
    }
    out
}

fn reading(sorted: bool) -> (String, String, String) {
    let dir = tempfile::tempdir().unwrap();
    let a = args(dir.path());
    std::fs::write(&a.touch, synthetic(sorted)).unwrap();
    read::run(&a).unwrap();
    let file = |n: &str| std::fs::read_to_string(a.out.join(n)).unwrap();
    (file("d.tsv"), file("verdicts.tsv"), file("rule.tsv"))
}

fn cells<'a>(table: &'a str, starts: &str, mark: &str) -> Vec<Vec<&'a str>> {
    table
        .lines()
        .filter(|l| l.starts_with(starts))
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|c| c.contains(&mark))
        .collect()
}

#[test]
fn a_mark_that_sorts_the_touches_is_named_and_beats_both_stops() {
    let (d, verdicts, rule) = reading(true);
    let f5 = &cells(&d, "1\t0\tA\tlong", "F5")[0];
    // held3 of a dip = +4, of an avalanche = -15; minus the sale of -5: D = 9 - (-10)
    assert_eq!(f5[14], "19");
    assert_eq!((f5[18], f5[5]), ("1", "main"));
    let beats = cells(&verdicts, "1\t0\tlong", "F5");
    assert!(beats[0][12].starts_with("beats both"), "{beats:?}");
    // 24 avalanches a grid: the rule keeps 24 x 4 - 24 x 5, the stop 24 x 4 - 24 x 15, selling -48 x 5
    let lines = cells(&rule, "1\t0\tA\tlong", "F5");
    assert_eq!(lines[0][7], "-24");
    let stop = &cells(&rule, "1\t0\tA\tlong", "-3 % stop")[0];
    let sell = &cells(&rule, "1\t0\tA\tlong", "sell at the touch")[0];
    assert_eq!((stop[7], sell[7]), ("-264", "-240"));
    // at 5 $ a mean stop the -15 $ stop is made three times smaller
    assert_eq!(stop[8], "-88");
}

#[test]
fn a_mark_of_noise_is_not_named() {
    let (d, verdicts, _) = reading(false);
    for side in ["long", "short"] {
        for c in cells(&d, &format!("1\t0\tA\t{side}"), "F5") {
            assert_eq!(c[18], "0", "{c:?}");
        }
    }
    assert!(cells(&verdicts, "1\t0\t", "F5").is_empty());
}

#[test]
fn a_blow_is_one_coin_and_side_within_a_minute() {
    let at = |coin: &str, sd: i8, t_in: i64| read::Row {
        coin: coin.into(),
        sd,
        t_in,
        ..read::Row::default()
    };
    let rows = [
        at("A", 1, 0),
        at("A", 1, 110_000),
        at("A", 1, 55_000),
        at("A", -1, 0),
        at("B", 1, 0),
        at("A", 1, 171_000),
    ];
    let b = read::blows(&rows);
    assert!(b[0] == b[2] && b[2] == b[1]);
    assert_ne!(b[0], b[5]);
    assert_ne!(b[0], b[3]);
    assert_ne!(b[0], b[4]);
}
