//! `book mark-gate` (TK-1125, H-571): what `book hold` does not print of the cells of key `ma` beside the live rule - the scoreboard of
//! the flying stick, the lots that stay / move / leave / come, the random control, the ten largest lots taken out, and, beside them, the
//! gap between the stick's extreme and the mark at the live send. The page `kb/task/TK-1125/mark-in-live.md`. Computes no new fill.
//!
//! Owner: «как взять палку ближе к ее концу, иссяканию ее инерции» · «убрать фиксированные 5% и сделать так, чтобы палки брались либо
//! целиком, либо не брались».

use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;

use super::delay::{read_lots, read_orders, Order};
use super::short::over_tape;
use super::{
    drawdown_of, float, grant, in_set, load_based, num, step_before, Lot, Set, Table, DAY_MS,
    DEPOSIT, GRIDS,
};
use crate::wickentry::markgate::{self, Row, BIG, KNOWN_MS, STAND_MS};
use crate::wickentry::tape::CoinTape;
use crate::wickwalk::num::f64_from_i64;

const BASE: u32 = 1504;
/// The window of a blow: its reference is the last print at or before the first 5 % print less this.
const WIN_MS: i64 = 1_000;
/// The stick's final extreme is read this long after the blow print.
const FINAL_MS: i64 = 60_000;
/// How far back the reference print is looked for.
const BACK_MS: i64 = 60_000;
const WHOLE: f64 = 0.1;
const MIDDLE: f64 = 0.25;
const HOUR_MS: i64 = 3_600_000;
const SETS: [(&str, Set); 2] = [("fine", Set::Fine), ("all", Set::All)];

pub struct Args {
    pub runs: Vec<PathBuf>,
    pub walk: PathBuf,
    pub days: PathBuf,
    pub tape: PathBuf,
    pub marks: Vec<PathBuf>,
    /// `name:id`; the first is the live rule
    pub cells: Vec<String>,
    pub threads: usize,
    pub draws: usize,
    pub seed: u64,
    pub out: PathBuf,
}

/// A blow of a coin and side on one grid.
type Blow = (u32, String, i8, i64);

fn blow_of(l: &Lot) -> Blow {
    (l.phase, l.coin.clone(), l.sd, l.t_blow)
}

fn order_blow(o: &Order) -> Blow {
    (o.phase, o.coin.clone(), o.sd, o.t_blow)
}

fn usd(l: &Lot) -> f64 {
    l.usd()
}

fn total(v: &[&Lot]) -> f64 {
    v.iter().map(|l| usd(l)).sum::<f64>() / GRIDS
}

/// The mean over the grids of each grid's drawdown of the $ booked at the exits.
fn fall(v: &[&Lot]) -> f64 {
    let mut by: BTreeMap<u32, Vec<(i64, f64)>> = BTreeMap::new();
    for l in v {
        by.entry(l.phase).or_default().push((l.t_out, usd(l)));
    }
    by.values_mut().map(|x| drawdown_of(x).0).sum::<f64>() / GRIDS
}

fn a_grid(n: usize) -> String {
    num(float(n) / GRIDS)
}

/// The final extreme of the stick as a share of its length that the fill stands short of: 0 = at the end of the stick.
fn share_of(tape: &mut CoinTape, x: &(String, i8, i64, f64)) -> f64 {
    let (_, sd, t_blow, price) = x;
    let (s, _, _) = tape.slice_usd_bm(t_blow - BACK_MS, t_blow + FINAL_MS + 1, t_blow - BACK_MS);
    let edge = t_blow - WIN_MS;
    let from = s.t.partition_point(|&t| t <= edge);
    let Some(reference) = from
        .checked_sub(1)
        .and_then(|k| s.pe8.get(k))
        .map(|&p| f64_from_i64(p) / 1e8)
    else {
        return f64::NAN;
    };
    let side = f64::from(*sd);
    let last = s
        .pe8
        .get(from..)
        .unwrap_or_default()
        .iter()
        .map(|&p| f64_from_i64(p) / 1e8)
        .fold(reference, |m, p| if side * (p - m) < 0.0 { p } else { m });
    let length = side * (reference - last);
    if length > 0.0 {
        (side * (price - last) / length).max(0.0)
    } else {
        f64::NAN
    }
}

/// What is known of one coin's mark: the stored records, the rows read from them and the stored hours.
#[derive(Default)]
struct Coin {
    stored: Vec<(i64, i64, i64)>,
    rows: Vec<Row>,
    hours: HashSet<i64>,
}

impl Coin {
    fn read(dirs: &[PathBuf], coin: &str) -> Result<Coin> {
        let stored = markgate::stored(dirs, coin)?;
        let mut hours = HashSet::new();
        for d in dirs {
            let path = d.join(format!("{coin}.hours"));
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            for line in text.lines() {
                let mut f = line.split_whitespace();
                if let (Some(h), Some("ok")) = (f.next(), f.next()) {
                    hours.insert(h.parse::<i64>().with_context(|| line.to_string())?);
                }
            }
        }
        Ok(Coin {
            rows: markgate::rows_of(stored.clone()),
            stored,
            hours,
        })
    }

    /// Every hour of the 60 s before the send is stored.
    fn covered(&self, send: i64) -> bool {
        [send - STAND_MS, send]
            .iter()
            .all(|t| self.hours.contains(&t.div_euclid(HOUR_MS)))
    }

    /// sd x (the last known mark / `price` - 1), %; NaN = no row in 60 s.
    fn gap(&self, send: i64, sd: i8, price: f64) -> f64 {
        let n = self.stored.partition_point(|r| r.0 <= send - KNOWN_MS);
        n.checked_sub(1)
            .and_then(|k| self.stored.get(k))
            .filter(|r| send - r.0 <= STAND_MS)
            .map_or(f64::NAN, |r| {
                f64::from(sd) * (f64_from_i64(r.1) / 1e8 / price - 1.0) * 100.0
            })
    }

    /// A big row became known after the send and no later than `until`.
    fn big_while(&self, send: i64, until: i64, sd: i8) -> bool {
        let side = f64::from(sd);
        let from = self.rows.partition_point(|r| r.t <= send - KNOWN_MS);
        self.rows
            .iter()
            .skip(from)
            .take_while(|r| r.t <= until - KNOWN_MS)
            .any(|r| -side * r.moved >= BIG)
    }

    /// The standing big row at the send: its age in ms and move in the blow's way, %.
    fn standing(&self, send: i64, sd: i8) -> (f64, f64) {
        markgate::standing(&self.rows, send, f64::from(sd))
            .and_then(|i| self.rows.get(i))
            .map_or((f64::NAN, f64::NAN), |r| {
                (f64_from_i64(send - r.t), -f64::from(sd) * r.moved)
            })
    }

    /// The moves in the blow's way of the `n` rows after the send's last known one.
    fn after(&self, send: i64, sd: i8, n: usize) -> String {
        let from = self.rows.partition_point(|r| r.t <= send - KNOWN_MS);
        self.rows
            .iter()
            .skip(from)
            .take(n)
            .map(|r| format!("{:.2}", -f64::from(sd) * r.moved))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

struct Data {
    /// by blow: the live rule's and each cell's orders
    orders: BTreeMap<u32, BTreeMap<Blow, Order>>,
    stopped: BTreeSet<(u32, u32, String, i8, i64)>,
    share: HashMap<Blow, f64>,
    coins: HashMap<String, Coin>,
}

impl Data {
    fn stop_ms(&self, l: &Lot) -> Option<i64> {
        self.stopped
            .contains(&(l.cell, l.phase, l.coin.clone(), l.sd, l.t_in))
            .then(|| l.t_out - l.t_in)
    }

    fn share(&self, l: &Lot) -> f64 {
        self.share.get(&blow_of(l)).copied().unwrap_or(f64::NAN)
    }

    fn order(&self, cell: u32, b: &Blow) -> Option<&Order> {
        self.orders.get(&cell).and_then(|m| m.get(b))
    }
}

fn keys(v: &[&Lot]) -> BTreeSet<Blow> {
    v.iter().map(|l| blow_of(l)).collect()
}

fn scoreboard(t: &mut Table, set: &str, name: &str, d: &Data, live: &[&Lot], v: &[&Lot]) {
    let fast: Vec<&Lot> = v
        .iter()
        .copied()
        .filter(|l| d.stop_ms(l).is_some_and(|x| x <= 1_000))
        .collect();
    let dead: Vec<&Lot> = v
        .iter()
        .copied()
        .filter(|l| d.stop_ms(l).is_some_and(|x| x <= 100))
        .collect();
    let have = keys(v);
    let live_dead: Vec<&Lot> = live
        .iter()
        .copied()
        .filter(|l| d.stop_ms(l).is_some_and(|x| x <= 100))
        .collect();
    let taken_out: Vec<&Lot> = live_dead
        .iter()
        .copied()
        .filter(|l| !have.contains(&blow_of(l)))
        .collect();
    let whole = v.iter().filter(|l| d.share(l) <= WHOLE).count();
    let middle = v.iter().filter(|l| d.share(l) > MIDDLE).count();
    let unknown = v.iter().filter(|l| !d.share(l).is_finite()).count();
    let whole_lost: Vec<&Lot> = live
        .iter()
        .copied()
        .filter(|l| d.share(l) <= WHOLE && !have.contains(&blow_of(l)))
        .collect();
    let r = |x: &[&Lot]| num(x.iter().map(|l| l.r()).sum::<f64>() / GRIDS);
    t.push(&[
        set.into(),
        name.into(),
        a_grid(v.len()),
        a_grid(fast.len()),
        r(&fast),
        a_grid(dead.len()),
        num(total(&dead)),
        a_grid(live_dead.len()),
        num(total(&live_dead)),
        a_grid(taken_out.len()),
        num(total(&taken_out)),
        a_grid(whole),
        a_grid(middle),
        a_grid(unknown),
        a_grid(whole_lost.len()),
        num(total(&whole_lost)),
    ]);
}

/// Lots that stay (same fill), move, leave and come, a grid, with their R.
fn moves(t: &mut Table, set: &str, name: &str, live: &[&Lot], v: &[&Lot]) {
    let cell: HashMap<Blow, &Lot> = v.iter().map(|l| (blow_of(l), *l)).collect();
    let had = keys(live);
    let (mut stay, mut moved, mut gone) = (Vec::new(), Vec::new(), Vec::new());
    for &l in live {
        match cell.get(&blow_of(l)) {
            Some(c) if c.t_in == l.t_in => stay.push((l, *c)),
            Some(c) => moved.push((l, *c)),
            None => gone.push(l),
        }
    }
    let new: Vec<&Lot> = v
        .iter()
        .copied()
        .filter(|l| !had.contains(&blow_of(l)))
        .collect();
    let r = |x: &mut dyn Iterator<Item = f64>| num(x.sum::<f64>() / GRIDS);
    t.push(&[
        set.into(),
        name.into(),
        a_grid(stay.len()),
        r(&mut stay.iter().map(|x| x.1.r())),
        r(&mut stay.iter().map(|x| x.0.r())),
        a_grid(moved.len()),
        r(&mut moved.iter().map(|x| x.1.r())),
        r(&mut moved.iter().map(|x| x.0.r())),
        a_grid(gone.len()),
        r(&mut gone.iter().map(|l| l.r())),
        num(total(&gone)),
        a_grid(new.len()),
        r(&mut new.iter().map(|l| l.r())),
        num(total(&new)),
    ]);
}

fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The live lots with as many taken out at random, per grid, day and side, as the cell loses: where the cell's own pure loss stands.
fn random(
    t: &mut Table,
    set: &str,
    name: &str,
    live: &[&Lot],
    v: &[&Lot],
    draws: usize,
    seed: u64,
) {
    let have = keys(v);
    let mut groups: BTreeMap<(u32, i64, i8), (Vec<usize>, usize)> = BTreeMap::new();
    for (i, l) in live.iter().enumerate() {
        let g = groups
            .entry((l.phase, l.t_in.div_euclid(DAY_MS), l.sd))
            .or_default();
        g.0.push(i);
        g.1 += usize::from(!have.contains(&blow_of(l)));
    }
    let left: Vec<&Lot> = live
        .iter()
        .copied()
        .filter(|l| have.contains(&blow_of(l)))
        .collect();
    let (pure_usd, pure_dd) = (total(&left), fall(&left));
    let mut state = seed;
    let (mut usds, mut dds) = (Vec::new(), Vec::new());
    let mut out = vec![false; live.len()];
    for _ in 0..draws {
        out.fill(false);
        for (members, k) in groups.values() {
            let mut m = members.clone();
            for j in 0..*k {
                let span = m.len() - j;
                let pick = j + usize::try_from(next(&mut state) % span as u64).unwrap_or(0);
                m.swap(j, pick);
                if let Some(x) = m.get(j).and_then(|&i| out.get_mut(i)) {
                    *x = true;
                }
            }
        }
        let kept: Vec<&Lot> = live
            .iter()
            .zip(&out)
            .filter(|(_, &o)| !o)
            .map(|(l, _)| *l)
            .collect();
        usds.push(total(&kept));
        dds.push(fall(&kept));
    }
    let share = |x: &[f64], f: &dyn Fn(f64) -> bool| {
        num(float(x.iter().filter(|&&v| f(v)).count()) / float(x.len()))
    };
    let at = |x: &mut Vec<f64>, q: usize| {
        x.sort_by(f64::total_cmp);
        num(x
            .get((x.len().saturating_sub(1)) * q / 1000)
            .copied()
            .unwrap_or(f64::NAN))
    };
    let above = share(&usds, &|x| x >= pure_usd);
    let below = share(&dds, &|x| x <= pure_dd);
    t.push(&[
        set.into(),
        name.into(),
        a_grid(live.len() - left.len()),
        num(pure_usd),
        num(pure_dd),
        at(&mut usds, 25),
        at(&mut usds, 500),
        at(&mut usds, 975),
        above,
        at(&mut dds, 25),
        at(&mut dds, 500),
        at(&mut dds, 975),
        below,
    ]);
}

fn fifths(t: &mut Table, set: &str, d: &Data, live: &[&Lot]) {
    let mut with: Vec<(f64, &Lot)> = Vec::new();
    let mut without: Vec<&Lot> = Vec::new();
    for &l in live {
        let gap = d
            .order(l.cell, &blow_of(l))
            .zip(d.coins.get(&l.coin))
            .map_or(f64::NAN, |(o, c)| c.gap(o.t_send, l.sd, o.price));
        if gap.is_finite() {
            with.push((gap, l));
        } else {
            without.push(l);
        }
    }
    with.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut push = |name: &str, lo: f64, hi: f64, v: &[&Lot]| {
        let r: f64 = v.iter().map(|l| l.r()).sum();
        let stops = v.iter().filter(|l| d.stop_ms(l).is_some()).count();
        t.push(&[
            set.into(),
            name.into(),
            num(lo),
            num(hi),
            a_grid(v.len()),
            num(r / float(v.len())),
            num(total(v)),
            num(float(stops) / float(v.len())),
        ]);
    };
    let n = with.len();
    for k in 0..5 {
        let part = with.get(n * k / 5..n * (k + 1) / 5).unwrap_or_default();
        let (lo, hi) = (
            part.first().map_or(f64::NAN, |x| x.0),
            part.last().map_or(f64::NAN, |x| x.0),
        );
        let v: Vec<&Lot> = part.iter().map(|x| x.1).collect();
        push(&format!("{}", k + 1), lo, hi, &v);
    }
    push("no row", f64::NAN, f64::NAN, &without);
}

/// Orders of the live rule in the book while a big row became known, orders without stored rows, and how each cell's send went.
fn orders_table(d: &Data, cells: &[(String, u32)]) -> Table {
    let mut t = Table::new("gate-orders.tsv", "cell what orders lots_filled");
    let Some((live_name, live_id)) = cells.first() else {
        return t;
    };
    let Some(live) = d.orders.get(live_id) else {
        return t;
    };
    let mut count = |name: &str, what: &str, f: &dyn Fn(&Blow, &Order) -> bool| {
        let v: Vec<&Order> = live.iter().filter(|(b, o)| f(b, o)).map(|x| x.1).collect();
        t.push(&[
            name.into(),
            what.into(),
            a_grid(v.len()),
            a_grid(v.iter().filter(|o| o.filled).count()),
        ]);
    };
    let sent = |o: &Order| o.t_order > 0;
    count(live_name, "orders sent", &|_, o| sent(o));
    count(
        live_name,
        "in the book when a big row became known",
        &|_, o| {
            sent(o)
                && d.coins
                    .get(&o.coin)
                    .is_some_and(|c| c.big_while(o.t_send, o.t_gone, o.sd))
        },
    );
    count(live_name, "without stored mark rows", &|_, o| {
        sent(o) && !d.coins.get(&o.coin).is_some_and(|c| c.covered(o.t_send))
    });
    for (name, id) in cells.iter().skip(1) {
        let of = |b: &Blow| d.order(*id, b).filter(|x| x.t_order > 0);
        count(name, "sent as live", &|b, o| {
            sent(o) && of(b).is_some_and(|x| x.t_send == o.t_send)
        });
        count(name, "sent later", &|b, o| {
            sent(o) && of(b).is_some_and(|x| x.t_send != o.t_send)
        });
        count(name, "never sent", &|b, o| sent(o) && of(b).is_none());
    }
    t
}

/// The ten largest lots by $ that the cell `a` takes out of the live rule's fine-step book.
fn largest(d: &Data, live: &[&Lot], v: &[&Lot], n: usize) -> Table {
    let mut t = Table::new(
        "gate-largest.tsv",
        "coin grid side t_blow_ms send_after_blow_ms price usd r end_ms stop share gap_pct row_age_ms row_move_pct rows_after_pct",
    );
    let have = keys(v);
    let mut gone: Vec<&Lot> = live
        .iter()
        .copied()
        .filter(|l| !have.contains(&blow_of(l)))
        .collect();
    gone.sort_by(|a, b| usd(b).abs().total_cmp(&usd(a).abs()));
    let mut seen = BTreeSet::new();
    for l in gone {
        // one line a blow: the four grids hold the same one
        if !seen.insert((l.coin.clone(), l.sd, l.t_blow)) {
            continue;
        }
        if seen.len() > n {
            break;
        }
        let Some(o) = d.order(l.cell, &blow_of(l)) else {
            continue;
        };
        let coin = d.coins.get(&l.coin);
        let (age, moved) = coin.map_or((f64::NAN, f64::NAN), |c| c.standing(o.t_send, l.sd));
        t.push(&[
            l.coin.clone(),
            l.phase.to_string(),
            l.sd.to_string(),
            l.t_blow.to_string(),
            (o.t_send - l.t_blow).to_string(),
            format!("{}", o.price),
            num(usd(l)),
            num(l.r()),
            (l.t_out - l.t_in).to_string(),
            u8::from(d.stop_ms(l).is_some()).to_string(),
            num(d.share(l)),
            num(coin.map_or(f64::NAN, |c| c.gap(o.t_send, l.sd, o.price))),
            num(age),
            num(moved),
            coin.map_or_else(String::new, |c| c.after(o.t_send, l.sd, 5)),
        ]);
    }
    t
}

pub fn run(args: &Args) -> Result<()> {
    ensure!(args.cells.len() > 1, "--cell: the live rule and one more");
    let cells: Vec<(String, u32)> = args
        .cells
        .iter()
        .map(|x| {
            let (name, id) = x
                .split_once(':')
                .with_context(|| format!("--cell {x}: name:id"))?;
            Ok((name.to_string(), id.parse()?))
        })
        .collect::<Result<_>>()?;
    let ids: Vec<u32> = cells.iter().map(|c| c.1).collect();
    let (_, days, mut lots) = load_based(&args.runs, &args.walk, &args.days, BASE)?;
    for l in &mut lots {
        l.step = step_before(l, &days);
    }
    let every = read_orders(&args.runs, |c| ids.contains(&c))?;
    let stopped = read_lots(&args.runs, &every, &days, |c| ids.contains(&c))?
        .into_iter()
        .filter(|h| h.end == "stop")
        .map(|h| (h.lot.cell, h.lot.phase, h.lot.coin, h.lot.sd, h.lot.t_in))
        .collect();
    let mut orders: BTreeMap<u32, BTreeMap<Blow, Order>> = BTreeMap::new();
    for o in every {
        orders.entry(o.cell).or_default().insert(order_blow(&o), o);
    }
    let mine: Vec<&Lot> = lots.iter().filter(|l| ids.contains(&l.cell)).collect();
    // one tape read a blow and price
    let mut blows: BTreeMap<Blow, (String, i8, i64, f64)> = BTreeMap::new();
    for l in &mine {
        blows.insert(blow_of(l), (l.coin.clone(), l.sd, l.t_blow, l.p_in));
    }
    let asked: Vec<(String, i8, i64, f64)> = blows.values().cloned().collect();
    let got = over_tape(&args.tape, &asked, |x| &x.0, args.threads, share_of);
    let share: HashMap<Blow, f64> = blows.keys().cloned().zip(got).collect();
    let mut coins = HashMap::new();
    for l in &mine {
        if !coins.contains_key(&l.coin) {
            coins.insert(l.coin.clone(), Coin::read(&args.marks, &l.coin)?);
        }
    }
    for o in orders.values().flat_map(BTreeMap::values) {
        if !coins.contains_key(&o.coin) {
            coins.insert(o.coin.clone(), Coin::read(&args.marks, &o.coin)?);
        }
    }
    let d = Data {
        orders,
        stopped,
        share,
        coins,
    };
    let mut board = Table::new(
        "gate-board.tsv",
        "set cell lots stops_1s r_stops_1s stops_100ms usd_stops_100ms live_stops_100ms live_usd_100ms taken_out_100ms usd_taken_out whole middle share_unknown live_whole_lost usd_live_whole_lost",
    );
    let mut moved = Table::new(
        "gate-moves.tsv",
        "set cell stay r_stay r_stay_live moved r_moved r_moved_live gone r_gone usd_gone new r_new usd_new",
    );
    let mut control = Table::new(
        "gate-random.tsv",
        "set cell gone usd_live_less_gone dd_live_less_gone usd_q025 usd_q50 usd_q975 share_usd_at_least dd_q025 dd_q50 dd_q975 share_dd_at_most",
    );
    let mut gap = Table::new(
        "gate-gap.tsv",
        "set fifth gap_from gap_to lots r_a_lot usd stopped_share",
    );
    std::fs::create_dir_all(&args.out)?;
    let live_id = cells.first().map_or(0, |c| c.1);
    for (set, s) in SETS {
        let of = |cell: u32| {
            let v: Vec<&Lot> = mine.iter().copied().filter(|l| l.cell == cell).collect();
            grant(&in_set(&v, s))
        };
        let live = of(live_id);
        ensure!(!live.is_empty(), "the live cell {live_id} has no lot");
        fifths(&mut gap, set, &d, &live);
        for (name, id) in &cells {
            let v = of(*id);
            scoreboard(&mut board, set, name, &d, &live, &v);
            println!(
                "{set} {name}: {} lots, {:.1} $ of {DEPOSIT} $, fall {:.1} $",
                a_grid(v.len()),
                total(&v),
                fall(&v)
            );
            if *id != live_id {
                moves(&mut moved, set, name, &live, &v);
                random(&mut control, set, name, &live, &v, args.draws, args.seed);
            }
        }
        if set == "fine" {
            if let Some((_, a)) = cells.get(1) {
                largest(&d, &live, &of(*a), 10).write(&args.out)?;
            }
        }
    }
    board.write(&args.out)?;
    moved.write(&args.out)?;
    control.write(&args.out)?;
    gap.write(&args.out)?;
    orders_table(&d, &cells).write(&args.out)
}
