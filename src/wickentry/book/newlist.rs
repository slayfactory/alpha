//! `book elsewhere --lists`: another list for the blow entry (`macd-exit/new-list-prereg.md`). The lists are read from the table of the
//! known wicks of every coin, as it stood at the blow. Tables only, no verdict. Owner: «туда в любом случае не получится ни заходить ни
//! выходить хорошо, но на бумаге давать будут хорошо».

use super::*;

/// list A: a known wick of the coin this long before the blow
const WICK_SPAN_MS: i64 = DAY_MS;
/// list B: no known wick of the coin this long before the blow, or ever
const NO_WICK_MS: i64 = 30 * DAY_MS;
/// a contract is in its last days when its last day file is before the run's last day and under this many days ahead
const LAST_DAYS: i64 = 3;

/// Whether a fill on `day` is in its contract's last 72 h: the contract's last day file is before the run's last day and under
/// `LAST_DAYS` days ahead of the fill.
pub(super) fn in_last_days(last_file: i64, run_end: i64, day: i64) -> bool {
    last_file < run_end && last_file - day < LAST_DAYS
}

/// The lists a blow is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Flags {
    /// the engine's arming
    pub old: bool,
    pub a: bool,
    pub b: bool,
}

pub(super) const LISTS: [&str; 7] = ["old", "A", "B", "added A", "added B", "added", "C"];

impl Flags {
    pub(super) fn on(self, list: &str) -> bool {
        match list {
            "old" => self.old,
            "A" => self.a,
            "B" => self.b,
            "added A" => self.a && !self.old,
            "added B" => self.b && !self.old,
            "added" => (self.a || self.b) && !self.old,
            "old and added" => self.old || self.a || self.b,
            "C" => !self.a && !self.b && !self.old,
            _ => false,
        }
    }
}

/// The known wicks of every coin, ms, sorted.
pub(super) struct Wicks(HashMap<String, Vec<i64>>);

impl Wicks {
    /// From a table with the columns `sym` and `tk` (the minute the wick was known at).
    pub(super) fn read(path: &Path) -> Result<Wicks> {
        let mut out: HashMap<String, Vec<i64>> = HashMap::new();
        let (head, lines) = tsv::open(path)?;
        let at = tsv::places(&head, ["sym", "tk"])?;
        for line in lines {
            let line = line?;
            let [sym, tk] = tsv::fields(&line, &at)?;
            out.entry(sym.to_string())
                .or_default()
                .push(tsv::parse(tk)?);
        }
        for w in out.values_mut() {
            w.sort_unstable();
        }
        Ok(Wicks(out))
    }

    /// The lists of a blow at `t` of `coin`; `old` = the engine armed it.
    pub(super) fn flags(&self, coin: &str, t: i64, old: bool) -> Flags {
        let last = self.0.get(coin).and_then(|w| {
            let n = w.partition_point(|&x| x <= t);
            n.checked_sub(1).and_then(|i| w.get(i)).copied()
        });
        Flags {
            old,
            a: last.is_some_and(|x| x >= t - WICK_SPAN_MS),
            b: last.is_none_or(|x| x < t - NO_WICK_MS),
        }
    }
}

/// The $ printed beyond an order's price and at it while the order or its lot stood.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Printed {
    pub beyond: f64,
    pub at: f64,
}

/// The prints from `from` to `to` against a resting order of side `sd` at `price`: beyond = under a buy, over a sale.
pub(super) fn printed(
    t: &[i64],
    p: &[f64],
    usd: &[f64],
    (from, to): (i64, i64),
    price: f64,
    sd: f64,
) -> Printed {
    let start = t.partition_point(|&x| x < from);
    let mut out = Printed::default();
    let tol = price.abs() * 1e-9;
    for ((&tk, &pk), &v) in t.iter().zip(p).zip(usd).skip(start) {
        if tk > to {
            break;
        }
        let past = sd * (price - pk);
        if past > tol {
            out.beyond += v;
        } else if past >= -tol {
            out.at += v;
        }
    }
    out
}

/// Whether the order would have filled by the protocol's rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FillBy {
    Filled,
    /// something reached the order, less than the rule asks
    Part,
    Not,
    /// no tape, or no book at the arrival and too little beyond the price
    Unknown,
}

/// Filled when the $ beyond our price reach our lot, or the $ at our price reach what rested there on arrival plus our lot.
pub(super) fn fill_by(pr: Option<Printed>, rest: Option<f64>, lot: f64) -> FillBy {
    match (pr, rest) {
        (None, _) => FillBy::Unknown,
        (Some(pr), _) if pr.beyond >= lot => FillBy::Filled,
        (Some(_), None) => FillBy::Unknown,
        (Some(pr), Some(rest)) if pr.at >= rest + lot => FillBy::Filled,
        (Some(pr), Some(rest)) if pr.beyond > 0.0 || pr.at > rest => FillBy::Part,
        _ => FillBy::Not,
    }
}

type Prints = HashMap<LotId, Printed>;
/// whether a lot stays in a row
type Keep<'a> = &'a dyn Fn(&Item<'_>) -> bool;

fn lot_id(i: &Item<'_>) -> LotId {
    let t = &i.fill.trade;
    (
        i.fill.cell,
        t.phase.clone(),
        t.job.clone(),
        t.coin.clone(),
        t.pos.clone(),
        t.lot.clone(),
    )
}

fn fill_of(prints: &Prints, i: &Item<'_>) -> FillBy {
    fill_by(
        prints.get(&lot_id(i)).copied(),
        i.booked.at_price,
        i.fill.trade.size,
    )
}

/// One sent order with what the lists read of it.
struct Sent<'a> {
    order: &'a outside::Order,
    flags: Flags,
    /// the rule's mark at the bounce print (the order's own where the tape has none)
    moved: f64,
}

/// Everything the lists' tables are built from.
pub(super) struct Lists<'a, 'b> {
    pub tables: &'b Tables<'a>,
    pub items: &'b [Item<'a>],
    /// (order, the engine armed it, the move at the bounce print)
    pub orders: Vec<(&'b outside::Order, bool, f64)>,
    /// (cell, phase, job, coin, fill time) -> the lot's exit time
    pub closed: &'b HashMap<(u32, String, String, String, i64), i64>,
    pub wicks: Wicks,
    /// coin -> its last day with a file
    pub last_day: HashMap<String, i64>,
    /// the run's last day
    pub run_end: i64,
    /// the run's first day, days since 1970
    pub first_day: i64,
    pub market_day: i64,
    /// the run's months, `yyyymm`
    pub months: Vec<u32>,
    /// a walk was given: the real price is read
    pub booked: bool,
}

type ListKey = (u32, &'static str, &'static str);
type ListAccounts = HashMap<ListKey, (outside::Taken, outside::Standing)>;

/// A rule of the lists and what it keeps of the blows.
type Rule = (&'static str, fn(Flags) -> bool);
const RULES: [Rule; 4] = [
    ("a known wick in 24 h (A)", |f| f.a),
    ("no known wick in 30 days (B)", |f| f.b),
    ("A or B", |f| f.a || f.b),
    ("the engine's arming (old)", |f| f.old),
];

/// A part of the cost: the parts add up to the whole, $ a trade over the same trades.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Whole,
    /// the exits by the stop (their real price was seen before the protocol)
    Stops,
    /// the exits by signal and time
    Signal,
    /// the orders the fill rule does not fill: their model $ is not there
    Entry,
}

impl Part {
    /// Whether a filled lot's exit is of this part.
    fn takes(self, how: u8) -> bool {
        match self {
            Part::Whole => true,
            Part::Stops => how == HOW_STOP,
            Part::Signal => how != HOW_STOP,
            Part::Entry => false,
        }
    }

    /// Real less model of one trade, (usd, R): a lot the rule does not fill is the model's $ taken away (the entry), a filled one the
    /// exit's cost in its part by `how`; 0 in another part, so the parts add up. `None`: the fill or the real price is not known.
    fn pair(
        self,
        fill: FillBy,
        how: u8,
        model: (f64, f64),
        real: Option<(f64, f64)>,
    ) -> Option<(f64, f64)> {
        match fill {
            FillBy::Unknown => None,
            FillBy::Filled => {
                let real = real?;
                Some(if self.takes(how) {
                    (real.0 - model.0, real.1 - model.1)
                } else {
                    (0.0, 0.0)
                })
            }
            FillBy::Part | FillBy::Not => Some(match self {
                Part::Whole | Part::Entry => (-model.0, -model.1),
                Part::Stops | Part::Signal => (0.0, 0.0),
            }),
        }
    }
}

const PARTS: [(&str, Part); 4] = [
    ("whole", Part::Whole),
    ("the stops", Part::Stops),
    ("the exits by signal", Part::Signal),
    ("the entry", Part::Entry),
];

/// the account's deposit, $: every $ is printed beside its % of it
const DEPOSIT_USD: f64 = 500.0;

/// Beside every column of $ (and the band of the $ a trade) its % of the deposit.
fn percent(lines: &mut [Line]) {
    for l in lines {
        let mut out = Line::new();
        for (name, value) in std::mem::take(l) {
            let pct = (name.contains("usd") || name == "lo" || name == "hi")
                .then(|| value.parse::<f64>().ok())
                .flatten()
                .map(|v| v / DEPOSIT_USD * 100.0);
            let beside = pct.map(|v| (format!("{name}_pct"), v));
            out.push((name, value));
            if let Some((name, v)) = beside {
                num(&mut out, name, v);
            }
        }
        *l = out;
    }
}

/// A 500 $ deposit that reinvests: at its fill a trade is sized by the deposit then, over 500, and its result is booked at its exit.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Reinvested {
    pub end: f64,
    /// the deposit at the end of each asked month
    pub at_month: Vec<f64>,
    /// the deepest fall from a top of the booked deposit, %
    pub drawdown_pct: f64,
    /// (exit time, the scaled $) of every trade, in the order booked
    pub booked: Vec<(i64, f64)>,
}

/// `trades` = (fill time, exit time, $ on a 500 $ deposit); `months` = the months asked, `yyyymm` of GMT+4, ascending.
pub(crate) fn reinvest(trades: &[(i64, i64, f64)], months: &[u32]) -> Reinvested {
    let mut order = trades.to_vec();
    order.sort_by_key(|x| (x.0, x.1));
    let mut out = Reinvested {
        end: DEPOSIT_USD,
        at_month: vec![DEPOSIT_USD; months.len()],
        drawdown_pct: 0.0,
        booked: Vec::new(),
    };
    let mut top = DEPOSIT_USD;
    // (exit time, the scaled $) not yet booked
    let mut open: Vec<(i64, f64)> = Vec::new();
    let mut book = |open: &mut Vec<(i64, f64)>, to: i64, out: &mut Reinvested| {
        open.sort_by_key(|x| x.0);
        let done = open.partition_point(|x| x.0 <= to);
        for (t_out, usd) in open.drain(..done) {
            out.end += usd;
            out.booked.push((t_out, usd));
            top = top.max(out.end);
            out.drawdown_pct = out.drawdown_pct.max((top - out.end) / top * 100.0);
            for (at, &month) in out.at_month.iter_mut().zip(months) {
                if month >= month_of(t_out) {
                    *at = out.end;
                }
            }
        }
    };
    for (t_in, t_out, usd) in order {
        book(&mut open, t_in, &mut out);
        open.push((t_out, usd * out.end / DEPOSIT_USD));
    }
    book(&mut open, i64::MAX, &mut out);
    out
}

/// Of the lots in `from` those not in `not_in` (keyed by the lot), the four grids / 4: how many and their fixed $.
pub(super) fn only_in(from: &[(usize, f64)], not_in: &[(usize, f64)], grids: usize) -> (f64, f64) {
    let keys: HashSet<usize> = not_in.iter().map(|x| x.0).collect();
    let of: Vec<f64> = from
        .iter()
        .filter(|x| !keys.contains(&x.0))
        .map(|x| x.1)
        .collect();
    let n = float(grids);
    (float(of.len()) / n, of.iter().sum::<f64>() / n)
}

/// A named value of one grid of the reinvest table.
type Value = (&'static str, f64);

/// The GMT+4 day of a time.
fn day4(t: i64) -> i64 {
    (t + GMT4_MS).div_euclid(DAY_MS)
}

/// The account's daily returns over the days `first ..= last`, a day without an exit as 0; an exit outside counts in the nearest day.
pub(super) fn daily_returns(booked: &[(i64, f64)], (first, last): (i64, i64)) -> Vec<f64> {
    let mut by: BTreeMap<i64, f64> = BTreeMap::new();
    for &(t_out, usd) in booked {
        *by.entry(day4(t_out).clamp(first, last.max(first)))
            .or_default() += usd;
    }
    let mut end = DEPOSIT_USD;
    (first..=last)
        .map(|d| {
            let got = by.get(&d).copied().unwrap_or(0.0);
            let r = got / end;
            end += got;
            r
        })
        .collect()
}

/// The mean over the spread of the daily returns, x sqrt 365; NaN without a spread.
pub(super) fn sharpe(returns: &[f64]) -> f64 {
    let n = float(returns.len());
    let avg = returns.iter().sum::<f64>() / n;
    let var = returns.iter().map(|r| (r - avg) * (r - avg)).sum::<f64>() / (n - 1.0);
    avg / var.sqrt() * 365.0_f64.sqrt()
}

/// The main metrics of one grid's account (owner: «почему метрики не написал основные?»): `grid` as `reinvest` takes it, `trades` the
/// same trades, `r` their account, `days` the window.
fn metrics(
    grid: &[(i64, i64, f64)],
    trades: &[&Trade],
    r: &Reinvested,
    days: (i64, i64),
) -> Vec<Value> {
    let pct = |u: f64| u / DEPOSIT_USD * 100.0;
    let wins: Vec<f64> = grid.iter().map(|x| x.2).filter(|&u| u > 0.0).collect();
    let losses: Vec<f64> = grid.iter().map(|x| x.2).filter(|&u| u <= 0.0).collect();
    let (mean_win, mean_loss) = (pct(mean(&wins)), pct(mean(&losses)));
    let gained: f64 = r.booked.iter().map(|x| x.1).filter(|&u| u > 0.0).sum();
    let lost: f64 = r.booked.iter().map(|x| x.1).filter(|&u| u <= 0.0).sum();
    let worst = grid.iter().map(|x| x.2).fold(f64::NAN, f64::min);
    let of =
        |f: &dyn Fn(&Trade) -> f64| quantile(&sorted(trades.iter().map(|&t| f(t)).collect()), 500);
    let returns = daily_returns(&r.booked, days);
    vec![
        ("win_pct", float(wins.len()) / float(grid.len()) * 100.0),
        ("mean_win_pct", mean_win),
        ("mean_loss_pct", mean_loss),
        ("win_loss", mean_win / -mean_loss),
        ("profit_factor", gained / -lost),
        ("sharpe", sharpe(&returns)),
        ("worst_pct", pct(worst)),
        ("mfe_pct_median", of(&|t| t.mfe * 100.0)),
        ("mae_pct_median", of(&|t| t.mae * 100.0)),
        (
            "days_plus",
            float(returns.iter().filter(|&&x| x > 0.0).count()),
        ),
        (
            "days_minus",
            float(returns.iter().filter(|&&x| x < 0.0).count()),
        ),
        ("loss_run", float(loss_run(trades, Price::Model))),
        (
            "hold_s_median",
            of(&|t| float_ms(t.t_out - t.t_in) / 1000.0),
        ),
    ]
}

/// Milliseconds as a float.
fn float_ms(ms: i64) -> f64 {
    f64::from(u32::try_from(ms).unwrap_or(u32::MAX))
}

/// The two readings of the 5 % rule.
const MARKS: [&str; 2] = ["bounce", "order"];

fn cell_line(name: &str, list: &str) -> Line {
    let mut l = Line::new();
    put(&mut l, "cell", name);
    put(&mut l, "list", list);
    l
}

impl Lists<'_, '_> {
    /// The cells of the reading: X3, `a` and the twin.
    fn spots(&self) -> Vec<&Spot> {
        [MAIN_CELL, "a-be4-w1000", TWIN_CELL]
            .iter()
            .filter_map(|n| self.tables.reader.spots.iter().find(|s| s.name == *n))
            .collect()
    }

    /// The prints against the order of every listed lot, a coin-day loaded once.
    pub(super) fn printed(&self, ticks: &Path, last_day: i64, threads: usize) -> Prints {
        let cells: HashSet<u32> = self.spots().iter().map(|s| s.id).collect();
        let mut by_coin: BTreeMap<&str, Vec<&Item<'_>>> = BTreeMap::new();
        for i in self.items {
            let f = self.flags_of(i);
            if cells.contains(&i.fill.cell) && (f.old || f.a || f.b) {
                by_coin.entry(&i.fill.trade.coin).or_default().push(i);
            }
        }
        let coins: Vec<(&str, Vec<&Item<'_>>)> = by_coin.into_iter().collect();
        par_map(&coins, threads, |(coin, of)| {
            let mut list = of.clone();
            list.sort_by_key(|i| i.fill.stamp.t_order);
            let mut tape = CoinTape::with_last_day(ticks, coin, last_day);
            let mut day: Option<i64> = None;
            let mut loaded = (Vec::new(), Vec::new(), Vec::new(), false);
            let mut out = Vec::with_capacity(list.len());
            for i in list {
                let x = &i.fill.trade;
                // `t_order_ms` is the arrival: the engine has added the order's flight already
                let from = i.fill.stamp.t_order;
                let d = from.div_euclid(DAY_MS);
                if day != Some(d) {
                    day = Some(d);
                    loaded = outside::day_tape(&mut tape, d);
                }
                let (t, p, usd, ok) = &loaded;
                if *ok {
                    let pr = printed(t, p, usd, (from, x.t_out), x.p_in, f64::from(x.sd));
                    out.push((lot_id(i), pr));
                }
            }
            out
        })
        .into_iter()
        .flatten()
        .collect()
    }

    fn flags_of(&self, i: &Item<'_>) -> Flags {
        let t = &i.fill.trade;
        self.wicks
            .flags(&t.coin, i.fill.stamp.t_blow, i.group == "I")
    }

    /// The lots of a cell on a list, under the rule at one of the two marks.
    fn lots(&self, cell: u32, list: &str, mark: &str) -> Vec<&Item<'_>> {
        self.items
            .iter()
            .filter(|i| {
                let moved = if mark == "order" {
                    i.fill.max1s
                } else {
                    i.move_pct()
                };
                i.fill.cell == cell && moved >= RULE_PCT && self.flags_of(i).on(list)
            })
            .collect()
    }

    fn sent(&self) -> Vec<Sent<'_>> {
        self.orders
            .iter()
            .map(|&(order, old, moved)| Sent {
                order,
                flags: self.wicks.flags(&order.coin, order.stamp.t_blow, old),
                moved,
            })
            .collect()
    }

    /// One deposit a list, the first order sent takes it.
    fn accounts(&self, sent: &[Sent<'_>]) -> ListAccounts {
        let mut out = ListAccounts::new();
        for s in self.spots() {
            for list in LISTS {
                for mark in MARKS {
                    let of: Vec<&outside::Order> = sent
                        .iter()
                        .filter(|x| {
                            let moved = if mark == "order" {
                                x.order.max1s
                            } else {
                                x.moved
                            };
                            x.order.cell == s.id && moved >= RULE_PCT && x.flags.on(list)
                        })
                        .map(|x| x.order)
                        .collect();
                    out.insert((s.id, list, mark), outside::by_order(&of, self.closed));
                }
            }
        }
        out
    }

    /// The closed lots the list's account took, at the model or the real price, those `keep` leaves.
    fn ones(
        &self,
        of: &[&Item<'_>],
        taken: &outside::Taken,
        real: bool,
        keep: &dyn Fn(&Item<'_>) -> bool,
    ) -> Vec<outside::One> {
        account(of, real, Some(taken))
            .iter()
            .filter(|h| h.fill.trade.taken && h.fill.trade.closed() && keep(h.item))
            .map(|h| {
                let t = &h.fill.trade;
                outside::One {
                    t_in: t.t_in,
                    usd: t.usd(Price::Model),
                    r: t.r_of(Price::Model),
                }
            })
            .collect()
    }

    fn prices(&self) -> &'static [(&'static str, bool)] {
        if self.booked {
            &[("model", false), ("real", true)]
        } else {
            &[("model", false)]
        }
    }

    /// The count a reader checks first: fills, the account's trades and their model $, the rule at either mark.
    fn check(&self, accounts: &ListAccounts) -> Vec<Line> {
        let ctx = &self.tables.reader.ctx;
        let mut out = Vec::new();
        for s in self.spots() {
            for list in LISTS {
                for mark in MARKS {
                    let Some((taken, _)) = accounts.get(&(s.id, list, mark)) else {
                        continue;
                    };
                    let of = self.lots(s.id, list, mark);
                    let trades = self.ones(&of, taken, false, &|_| true);
                    let mut l = cell_line(&s.name, list);
                    put(&mut l, "mark", mark);
                    num(&mut l, "fills", ctx.per_grid(of.len()));
                    put(
                        &mut l,
                        "fills_grid_0",
                        of.iter().filter(|i| i.fill.trade.phase == "0").count(),
                    );
                    let mut a = outside::answer(ctx, "", &trades);
                    a.retain(|c| c.0 != "row");
                    l.append(&mut a);
                    out.push(l);
                }
            }
        }
        out
    }

    /// § 5: what every rule of ours removes, orders and fills a grid, no $.
    fn rules(&self, sent: &[Sent<'_>], accounts: &ListAccounts) -> Vec<Line> {
        let ctx = &self.tables.reader.ctx;
        let spots = self.spots();
        let mut out = Vec::new();
        let mut row =
            |cell: &str, rule: &str, base: (usize, usize), gone: (Option<usize>, Option<usize>)| {
                let mut l = Line::new();
                put(&mut l, "cell", cell);
                put(&mut l, "rule", rule);
                num(&mut l, "orders", ctx.per_grid(base.0));
                num(&mut l, "fills", ctx.per_grid(base.1));
                let part = |n: Option<usize>| n.map_or(f64::NAN, |n| ctx.per_grid(n));
                num(&mut l, "orders_removed", part(gone.0));
                num(&mut l, "fills_removed", part(gone.1));
                out.push(l);
            };
        for s in &spots {
            let every: Vec<&Sent<'_>> = sent.iter().filter(|x| x.order.cell == s.id).collect();
            let lots: Vec<&Item<'_>> = self.items.iter().filter(|i| i.fill.cell == s.id).collect();
            let ruled: Vec<&&Sent<'_>> = every.iter().filter(|x| x.moved >= RULE_PCT).collect();
            let filled: Vec<&&Item<'_>> =
                lots.iter().filter(|i| i.move_pct() >= RULE_PCT).collect();
            let flags: Vec<Flags> = filled.iter().map(|i| self.flags_of(i)).collect();
            row(
                &s.name,
                "5 % within 1 s",
                (every.len(), lots.len()),
                (
                    Some(every.len() - ruled.len()),
                    Some(lots.len() - filled.len()),
                ),
            );
            let base = (ruled.len(), filled.len());
            for (rule, keeps) in RULES {
                let gone = (
                    ruled.iter().filter(|x| !keeps(x.flags)).count(),
                    flags.iter().filter(|&&f| !keeps(f)).count(),
                );
                row(&s.name, rule, base, (Some(gone.0), Some(gone.1)));
            }
            let waves = ruled.iter().filter(|x| x.order.wave).count();
            row(
                &s.name,
                "order taken away by the second MACD",
                base,
                (Some(waves), None),
            );
            for list in ["old", "added"] {
                if let Some((_, n)) = accounts.get(&(s.id, list, "bounce")) {
                    let fills = self.lots(s.id, list, "bounce").len();
                    let taken = accounts
                        .get(&(s.id, list, "bounce"))
                        .map_or(0, |(taken, _)| {
                            self.ones(&self.lots(s.id, list, "bounce"), taken, false, &|_| true)
                                .len()
                        });
                    row(
                        &s.name,
                        &format!("the first order takes the deposit, list {list}"),
                        (n.sent, fills),
                        (Some(n.sent - n.taken), Some(fills.saturating_sub(taken))),
                    );
                }
            }
        }
        // one blow a coin and side a minute: what the twin has and X3 does not
        if let (Some(main), Some(twin)) = (
            spots.iter().find(|s| s.name == MAIN_CELL),
            spots.iter().find(|s| s.name == TWIN_CELL),
        ) {
            let lot_key = |i: &Item<'_>| {
                let t = &i.fill.trade;
                (t.phase.clone(), t.coin.clone(), t.sd, t.t_in)
            };
            let held_lots: HashSet<_> = self
                .items
                .iter()
                .filter(|i| i.fill.cell == main.id)
                .map(lot_key)
                .collect();
            let of: Vec<&Sent<'_>> = sent
                .iter()
                .filter(|x| x.order.cell == twin.id && x.moved >= RULE_PCT)
                .collect();
            let lots: Vec<&Item<'_>> = self
                .items
                .iter()
                .filter(|i| i.fill.cell == twin.id && i.move_pct() >= RULE_PCT)
                .collect();
            row(
                MAIN_CELL,
                "one blow a coin and side a minute (base: the twin)",
                (of.len(), lots.len()),
                // the twin's blows are its own: an order of it has no pair by time, a fill has
                (
                    None,
                    Some(
                        lots.iter()
                            .filter(|i| !held_lots.contains(&lot_key(i)))
                            .count(),
                    ),
                ),
            );
        }
        out
    }

    /// § 3.1: the fill rule over the trades of each list's account.
    fn fill_table(&self, accounts: &ListAccounts, prints: &Prints) -> Vec<Line> {
        let ctx = &self.tables.reader.ctx;
        let mut out = Vec::new();
        for s in self.spots() {
            for list in LISTS {
                let Some((taken, _)) = accounts.get(&(s.id, list, "bounce")) else {
                    continue;
                };
                let of = self.lots(s.id, list, "bounce");
                let held = account(&of, false, Some(taken));
                let trades: Vec<&Held<'_, '_>> = held
                    .iter()
                    .filter(|h| h.fill.trade.taken && h.fill.trade.closed())
                    .collect();
                let by: Vec<(FillBy, f64)> = trades
                    .iter()
                    .map(|h| (fill_of(prints, h.item), h.fill.trade.usd(Price::Model)))
                    .collect();
                let mut l = cell_line(&s.name, list);
                num(&mut l, "trades", ctx.per_grid(by.len()));
                for (word, kind) in [
                    ("filled", FillBy::Filled),
                    ("part", FillBy::Part),
                    ("not", FillBy::Not),
                    ("unknown", FillBy::Unknown),
                ] {
                    let of: Vec<f64> = by.iter().filter(|x| x.0 == kind).map(|x| x.1).collect();
                    num(
                        &mut l,
                        format!("{word}_pct"),
                        100.0 * float(of.len()) / float(by.len()),
                    );
                    num(
                        &mut l,
                        format!("{word}_model_usd"),
                        of.iter().sum::<f64>() / ctx.grids,
                    );
                }
                out.push(l);
            }
        }
        out
    }

    /// The exits on thin books by volume band: less than the lot within 0.5 % of the best price, and less than it in the whole depth.
    fn thin_exits(&self, accounts: &ListAccounts) -> Vec<Line> {
        let ctx = &self.tables.reader.ctx;
        let mut out = Vec::new();
        for s in self.spots() {
            for list in ["old", "added A", "added B", "added"] {
                let Some((taken, _)) = accounts.get(&(s.id, list, "bounce")) else {
                    continue;
                };
                let of = self.lots(s.id, list, "bounce");
                let held = account(&of, true, Some(taken));
                for band in BANDS.iter().map(|b| b.1).chain([NO_FILE, "all"]) {
                    let trades: Vec<&Held<'_, '_>> = held
                        .iter()
                        .filter(|h| h.fill.trade.taken && h.fill.trade.closed())
                        .filter(|h| band == "all" || h.item.band == band)
                        .collect();
                    let near: Vec<&&Held<'_, '_>> = trades
                        .iter()
                        .filter(|h| h.item.booked.near.is_some())
                        .collect();
                    let short: Vec<&&&Held<'_, '_>> = near
                        .iter()
                        .filter(|h| h.item.booked.near.is_some_and(|v| v < h.fill.trade.size))
                        .collect();
                    let mut l = cell_line(&s.name, list);
                    put(&mut l, "volume", band);
                    num(&mut l, "trades", ctx.per_grid(trades.len()));
                    num(&mut l, "books", ctx.per_grid(near.len()));
                    num(
                        &mut l,
                        "short_near_pct",
                        100.0 * float(short.len()) / float(near.len()),
                    );
                    num(
                        &mut l,
                        "short_near_usd",
                        short
                            .iter()
                            .map(|h| h.fill.trade.usd(Price::Model))
                            .sum::<f64>()
                            / ctx.grids,
                    );
                    let deep = trades
                        .iter()
                        .filter(|h| h.item.booked.deep_short == Some(true))
                        .count();
                    num(&mut l, "beyond_depth", ctx.per_grid(deep));
                    out.push(l);
                }
            }
        }
        out
    }

    /// MAIN: real less model in pairs over the trades of a list's account, whole or one part of it (PS-1481). `rule`: the lots the fill
    /// rule reads; `None` = every trade taken as filled.
    fn cost(
        &self,
        of: &[&Item<'_>],
        taken: &outside::Taken,
        rule: Option<&Prints>,
        part: Part,
    ) -> Vec<outside::One> {
        account(of, true, Some(taken))
            .iter()
            .filter(|h| h.fill.trade.taken && h.fill.trade.closed())
            .filter_map(|h| {
                let fill = rule.map_or(FillBy::Filled, |p| fill_of(p, h.item));
                let model = &h.item.fill.trade;
                let of = |t: &Trade| (t.usd(Price::Model), t.r_of(Price::Model));
                let real = h.item.known.then(|| of(&h.fill.trade));
                let (usd, r) = part.pair(fill, model.how, of(model), real)?;
                Some(outside::One {
                    t_in: h.fill.trade.t_in,
                    usd,
                    r,
                })
            })
            .collect()
    }

    /// The owner's «с реинвестом скока и за каждый месяц»: every list's account of the lots that fit the deposit at their fill, at the
    /// real price; each grid and the four grids / 4.
    fn reinvested(&self, prints: &Prints) -> Vec<Line> {
        let mut out = Vec::new();
        if !self.booked {
            return out;
        }
        let phases: BTreeSet<&str> = self
            .items
            .iter()
            .map(|i| i.fill.trade.phase.as_str())
            .collect();
        for s in self.spots() {
            for list in ["old", "added", "old and added"] {
                let of = self.lots(s.id, list, "bounce");
                let held = account(&of, true, None);
                for fills in ["all", "by the fill rule"] {
                    for (side, sd) in SIDES {
                        let trades: Vec<&Held<'_, '_>> = held
                            .iter()
                            .filter(|h| h.fill.trade.taken && h.fill.trade.closed())
                            .filter(|h| sd == 0 || h.fill.trade.sd == sd)
                            .filter(|h| fills == "all" || fill_of(prints, h.item) == FillBy::Filled)
                            .collect();
                        // (grid, trades, fixed $, account, metrics)
                        let mut grids = Vec::new();
                        for &phase in &phases {
                            let of: Vec<&Trade> = trades
                                .iter()
                                .map(|h| &h.fill.trade)
                                .filter(|t| t.phase == phase)
                                .collect();
                            let grid: Vec<(i64, i64, f64)> = of
                                .iter()
                                .map(|t| (t.t_in, t.t_out, t.usd(Price::Model)))
                                .collect();
                            let fixed: f64 = grid.iter().map(|x| x.2).sum();
                            let r = reinvest(&grid, &self.months);
                            let days = (self.first_day, self.run_end);
                            let more = metrics(&grid, &of, &r, days);
                            grids.push((phase, grid.len(), fixed, r, more));
                        }
                        let rows: Vec<(&str, Vec<(String, f64)>)> = grids
                            .iter()
                            .map(|g| (g.0, self.reinvest_values(float(g.1), g.2, &g.3, &g.4)))
                            .collect();
                        let n = float(grids.len());
                        let avg = |f: &dyn Fn(&Reinvested) -> f64| {
                            grids.iter().map(|g| f(&g.3)).sum::<f64>() / n
                        };
                        let all = Reinvested {
                            end: avg(&|r| r.end),
                            at_month: (0..self.months.len())
                                .map(|k| avg(&|r| r.at_month.get(k).copied().unwrap_or(f64::NAN)))
                                .collect(),
                            drawdown_pct: avg(&|r| r.drawdown_pct),
                            booked: Vec::new(),
                        };
                        let count = grids.iter().map(|g| float(g.1)).sum::<f64>() / n;
                        let fixed = grids.iter().map(|g| g.2).sum::<f64>() / n;
                        let more: Vec<Value> = grids.first().map_or_else(Vec::new, |first| {
                            (0..first.4.len())
                                .filter_map(|k| {
                                    let name = first.4.get(k)?.0;
                                    let of = grids.iter().filter_map(|g| g.4.get(k));
                                    Some((name, of.map(|v| v.1).sum::<f64>() / n))
                                })
                                .collect()
                        });
                        // the mean row's months are those of the mean deposits; the ends of the range are by column
                        let mean_row = self.reinvest_values(count, fixed, &all, &more);
                        let edge = |pick: fn(f64, f64) -> f64| -> Vec<(String, f64)> {
                            mean_row
                                .iter()
                                .enumerate()
                                .map(|(k, (name, _))| {
                                    let of = rows.iter().filter_map(|row| row.1.get(k));
                                    (name.clone(), of.map(|v| v.1).fold(f64::NAN, pick))
                                })
                                .collect()
                        };
                        let (low, high) = (edge(f64::min), edge(f64::max));
                        let mut rows = rows;
                        rows.push(("4 grids / 4", mean_row));
                        rows.push(("lowest grid", low));
                        rows.push(("highest grid", high));
                        for (grid, values) in rows {
                            let mut l = cell_line(&s.name, list);
                            put(&mut l, "fills", fills);
                            put(&mut l, "side", side);
                            put(&mut l, "grid", grid);
                            for (name, v) in values {
                                num(&mut l, name, v);
                            }
                            out.push(l);
                        }
                    }
                }
            }
        }
        out
    }

    /// The columns of one row of the reinvest table.
    fn reinvest_values(
        &self,
        trades: f64,
        fixed: f64,
        r: &Reinvested,
        more: &[Value],
    ) -> Vec<(String, f64)> {
        let mut l: Vec<(String, f64)> = vec![
            ("trades".into(), trades),
            ("fixed_usd".into(), fixed),
            ("end_usd".into(), r.end),
        ];
        let mut start = DEPOSIT_USD;
        for (&month, &at) in self.months.iter().zip(&r.at_month) {
            l.push((
                format!("{}_pct", month_name(month)),
                (at / start - 1.0) * 100.0,
            ));
            start = at;
        }
        l.push(("drawdown_pct".into(), r.drawdown_pct));
        l.extend(more.iter().map(|&(name, v)| (name.into(), v)));
        l
    }

    /// The lots a list's own account takes and the joint account of old and added refuses (the other list held the money), and the
    /// reverse way (taken together, refused alone): trades and fixed $, the four grids / 4.
    fn displaced(&self, prints: &Prints) -> Vec<Line> {
        let mut out = Vec::new();
        if !self.booked {
            return out;
        }
        let grids = self
            .items
            .iter()
            .map(|i| i.fill.trade.phase.as_str())
            .collect::<BTreeSet<_>>()
            .len();
        for s in self.spots() {
            let joint = self.lots(s.id, "old and added", "bounce");
            let joint = account(&joint, true, None);
            for list in ["added", "old"] {
                let own = self.lots(s.id, list, "bounce");
                let own = account(&own, true, None);
                for fills in ["all", "by the fill rule"] {
                    let taken = |held: &[Held<'_, '_>]| -> Vec<(usize, f64)> {
                        held.iter()
                            .filter(|h| h.fill.trade.taken && h.fill.trade.closed())
                            .filter(|h| self.flags_of(h.item).on(list))
                            .filter(|h| fills == "all" || fill_of(prints, h.item) == FillBy::Filled)
                            .map(|h| {
                                (
                                    std::ptr::from_ref(h.item).addr(),
                                    h.fill.trade.usd(Price::Model),
                                )
                            })
                            .collect()
                    };
                    let (alone, together) = (taken(&own), taken(&joint));
                    let mut l = cell_line(&s.name, list);
                    put(&mut l, "fills", fills);
                    for (name, from, not_in) in [
                        ("refused_together", &alone, &together),
                        ("taken_only_together", &together, &alone),
                    ] {
                        let (lots, usd) = only_in(from, not_in, grids);
                        num(&mut l, name, lots);
                        num(&mut l, format!("{name}_fixed_usd"), usd);
                    }
                    out.push(l);
                }
            }
        }
        out
    }

    /// § 4: every list at the model and the real price, all fills and those that pass the queue, and the cuts the protocol names.
    fn answers(&self, accounts: &ListAccounts, prints: &Prints) -> Vec<Line> {
        let ctx = &self.tables.reader.ctx;
        let last = |i: &Item<'_>| {
            let day = i.fill.trade.t_in.div_euclid(DAY_MS);
            self.last_day
                .get(&i.fill.trade.coin)
                .is_some_and(|&d| in_last_days(d, self.run_end, day))
        };
        let mut out = Vec::new();
        for s in self.spots() {
            for list in LISTS {
                let Some((taken, _)) = accounts.get(&(s.id, list, "bounce")) else {
                    continue;
                };
                let of = self.lots(s.id, list, "bounce");
                // C is read at the model price alone: no book is fetched for it
                let prices = self.prices().iter().filter(|x| list != "C" || !x.1);
                for &(price, real) in prices {
                    let by_rule = |i: &Item<'_>| fill_of(prints, i) == FillBy::Filled;
                    let days: [(&str, Keep<'_>); 5] = [
                        ("all", &|_| true),
                        ("without 4 Dec", &|i| {
                            i.fill.trade.t_in.div_euclid(DAY_MS) != DEC_4
                        }),
                        ("without 4 Dec 22:46-23:10", &|i| {
                            !EVENT.contains(&i.fill.trade.t_in)
                        }),
                        ("without a contract's last 72 h", &|i| !last(i)),
                        ("a contract's last 72 h alone", &last),
                    ];
                    let fills: [(&str, Keep<'_>); 2] =
                        [("all", &|_| true), ("by the fill rule", &by_rule)];
                    for (word, rule) in fills {
                        for (day, keep) in days {
                            let trades = self.ones(&of, taken, real, &|i| rule(i) && keep(i));
                            let mut l = cell_line(&s.name, list);
                            put(&mut l, "price", price);
                            put(&mut l, "fills", word);
                            put(&mut l, "days", day);
                            let mut a = outside::answer(ctx, "", &trades);
                            a.retain(|c| c.0 != "row");
                            l.append(&mut a);
                            out.push(l);
                        }
                    }
                }
                if self.booked && list != "C" {
                    for (fills, rule) in [("all", None), ("by the fill rule", Some(prints))] {
                        for (word, part) in PARTS {
                            // every trade taken as filled has no part of the entry
                            if rule.is_none() && part == Part::Entry {
                                continue;
                            }
                            let pairs = self.cost(&of, taken, rule, part);
                            let mut l = cell_line(&s.name, list);
                            put(&mut l, "price", "real less model");
                            put(&mut l, "fills", fills);
                            put(&mut l, "days", word);
                            let mut a = outside::answer(ctx, "", &pairs);
                            a.retain(|c| c.0 != "row");
                            l.append(&mut a);
                            out.push(l);
                        }
                    }
                }
            }
        }
        out
    }

    /// The full columns of every list (wins, worst loss, drawdown, known books), all fills and those that pass the queue.
    fn cells(&self, accounts: &ListAccounts, prints: &Prints) -> Vec<Line> {
        let mut out = Vec::new();
        for s in self.spots() {
            for list in LISTS {
                let Some((taken, _)) = accounts.get(&(s.id, list, "bounce")) else {
                    continue;
                };
                let of = self.lots(s.id, list, "bounce");
                for fills in ["all", "by the fill rule"] {
                    let head = [("name", s.name.as_str()), ("list", list), ("fills", fills)];
                    let rows = self.tables.set_rows(
                        &head,
                        &of,
                        &|i| fills == "all" || fill_of(prints, i) == FillBy::Filled,
                        Some(taken),
                    );
                    out.extend(
                        rows.into_iter().filter(|l| {
                            (self.booked && list != "C") || value(l, "price") == "model"
                        }),
                    );
                }
            }
        }
        out
    }

    /// Parts (step and volume bands, sides, days) and months of the lists beside, the two answering cells.
    fn parts(&self, accounts: &ListAccounts) -> (Vec<Line>, Vec<Line>) {
        let (mut splits, mut months) = (Vec::new(), Vec::new());
        for s in self.spots() {
            if s.name == TWIN_CELL {
                continue;
            }
            for list in ["old", "added A", "added B", "added"] {
                let Some((taken, _)) = accounts.get(&(s.id, list, "bounce")) else {
                    continue;
                };
                let of = self.lots(s.id, list, "bounce");
                let (a, b) = self
                    .tables
                    .splits(&s.name, list, &of, self.market_day, taken);
                let booked = |l: &Line| self.booked || value(l, "price") == "model";
                splits.extend(a.into_iter().filter(&booked));
                months.extend(b.into_iter().filter(&booked));
            }
        }
        (splits, months)
    }

    fn standing(&self, accounts: &ListAccounts) -> Vec<Line> {
        let ctx = &self.tables.reader.ctx;
        let mut out = Vec::new();
        for s in self.spots() {
            for list in LISTS {
                let Some((_, n)) = accounts.get(&(s.id, list, "bounce")) else {
                    continue;
                };
                let mut l = cell_line(&s.name, list);
                num(&mut l, "sent", ctx.per_grid(n.sent));
                num(&mut l, "taken", ctx.per_grid(n.taken));
                put(&mut l, "most_standing", n.most);
                num(
                    &mut l,
                    "two_and_more_pct",
                    100.0 * float(n.together) / float(n.sent),
                );
                out.push(l);
            }
        }
        out
    }

    pub(super) fn report(&self, prints: &Prints) -> Vec<(&'static str, Vec<Line>)> {
        let sent = self.sent();
        let accounts = self.accounts(&sent);
        let (splits, months) = self.parts(&accounts);
        let mut out = vec![
            ("lists-check.tsv", self.check(&accounts)),
            ("lists-rules.tsv", self.rules(&sent, &accounts)),
            ("lists-fill.tsv", self.fill_table(&accounts, prints)),
            ("lists-thin.tsv", self.thin_exits(&accounts)),
            ("lists-answers.tsv", self.answers(&accounts, prints)),
            ("lists-cells.tsv", self.cells(&accounts, prints)),
            ("lists-splits.tsv", splits),
            ("lists-months.tsv", months),
            ("lists-account.tsv", self.standing(&accounts)),
            ("lists-reinvest.tsv", self.reinvested(prints)),
            ("lists-displaced.tsv", self.displaced(prints)),
        ];
        for (_, lines) in &mut out {
            percent(lines);
        }
        out
    }

    /// The fills of the listed blows of the three cells, one directory a run with the run's `fills.tsv` lines, for `book walk`.
    pub(super) fn walk_list(&self, runs: &[PathBuf], out: &Path) -> Result<()> {
        let cells: HashSet<u32> = self.spots().iter().map(|s| s.id).collect();
        let keep: HashSet<LotId> = self
            .items
            .iter()
            .filter(|i| {
                let f = self.flags_of(i);
                cells.contains(&i.fill.cell) && i.move_pct() >= RULE_PCT && (f.old || f.a || f.b)
            })
            .map(|i| {
                let t = &i.fill.trade;
                (
                    i.fill.cell,
                    t.phase.clone(),
                    t.job.clone(),
                    t.coin.clone(),
                    t.pos.clone(),
                    t.lot.clone(),
                )
            })
            .collect();
        let mut written = 0;
        for dir in runs {
            let name = dir.file_name().context("a run directory has no name")?;
            let to = out.join(name);
            std::fs::create_dir_all(&to).with_context(|| format!("create {}", to.display()))?;
            let (head, lines) = tsv::open(&dir.join("fills.tsv"))?;
            let at = tsv::places(&head, ["cell", "phase", "job", "coin", "pos", "lot"])?;
            let mut text = head.join("\t") + "\n";
            for line in lines {
                let line = line?;
                let [cell, phase, job, coin, pos, lot] = tsv::fields(&line, &at)?;
                let key = (
                    tsv::parse(cell)?,
                    phase.into(),
                    job.into(),
                    coin.into(),
                    pos.into(),
                    lot.into(),
                );
                if keep.contains(&key) {
                    text.push_str(&line);
                    text.push('\n');
                    written += 1;
                }
            }
            let p = to.join("fills.tsv");
            std::fs::write(&p, text).with_context(|| format!("write {}", p.display()))?;
        }
        ensure!(
            written == keep.len(),
            "walk list: {written} lines written for {} lots",
            keep.len()
        );
        println!("walk list: {written} lots -> {}", out.display());
        Ok(())
    }
}

#[cfg(test)]
#[path = "newlist_tests.rs"]
mod tests;
