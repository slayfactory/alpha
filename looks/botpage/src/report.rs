//! The page's JSON. A trade is a lot closed whole, as the site counts a position: its result is the sum of its pieces with
//! fees, the share of wins and risk/reward are the site page's (`stats`: wins `> 0`, losses `< 0`, mean over mean), the
//! largest fall is the counting's own (`sitecount::count::falls`) over the closed trades, as a share of the money at the start.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use sitecount::count::{count, falls, Piece};

use crate::chart;
use crate::follow::{dated, Follow};
use crate::run::{Lot, Run, DAY_MS, E8};

/// GMT+4, as the site shows time.
const GMT_MS: i64 = 4 * 3_600_000;
/// A bot with no minute written for this long is not working.
const DEAD_MS: i64 = 150_000;
/// The bot counts its coins once a minute: a count older than this says nothing of now.
const CENSUS_OLD_MS: i64 = 180_000;
/// The state file is taken over the rows once it is this much younger than a lot's last row.
const SETTLED_MS: i64 = 10_000;

/// A run folder and how far it has been read.
pub struct Folder {
    pub dir: PathBuf,
    follow: Follow,
    pub run: Run,
}

/// The `held` rows of `state.txt` and when it was written.
#[derive(Default)]
pub struct State {
    pub written_ms: i64,
    /// `(coin, long) -> (coins, $ paid)`, 1e-8.
    pub held: BTreeMap<(String, bool), (i64, i64)>,
}

impl State {
    /// `None` for a file that is not whole.
    pub fn parse(text: &str) -> Option<State> {
        if !text.ends_with('\n') || !text.lines().last()?.starts_with("end ") {
            return None;
        }
        let mut state = State::default();
        for line in text.lines() {
            match line.split(' ').collect::<Vec<_>>().as_slice() {
                ["run", _, written, _] => state.written_ms = written.parse().ok()?,
                ["held", coin, side, qty, cost] => {
                    let key = ((*coin).to_string(), *side == "long");
                    let value = (qty.parse().ok()?, cost.parse().ok()?);
                    state.held.insert(key, value);
                }
                _ => {}
            }
        }
        Some(state)
    }
}

/// The day of a file's name as the ms of its UTC midnight.
pub fn day_ms(date: &str) -> Option<i64> {
    let mut f = date.split('-').map(str::parse::<i64>);
    let (y, m, d) = (f.next()?.ok()?, f.next()?.ok()?, f.next()?.ok()?);
    let y = if m <= 2 { y - 1 } else { y };
    let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((era * 146_097 + doe - 719_468) * DAY_MS)
}

impl Folder {
    pub fn new(dir: &Path) -> Folder {
        Folder {
            dir: dir.to_path_buf(),
            follow: Follow::default(),
            run: Run::default(),
        }
    }

    /// Reads what has come. A file written anew starts the reading over.
    ///
    /// # Errors
    /// The folder cannot be read.
    pub fn refresh(&mut self) -> io::Result<()> {
        if self.follow.shrunk(&self.dir) {
            self.follow = Follow::default();
            self.run = Run::default();
        }
        for (_, name) in dated(&self.dir, "ticks", ".tsv")? {
            for line in self.follow.lines(&self.dir, &name)? {
                self.run.tick(&line);
            }
        }
        for (_, name) in dated(&self.dir, "events", ".log")? {
            for line in self.follow.lines(&self.dir, &name)? {
                self.run.event(&line);
            }
        }
        for (date, name) in dated(&self.dir, "minutes", ".tsv")? {
            let Some(day) = day_ms(&date) else { continue };
            for line in self.follow.lines(&self.dir, &name)? {
                self.run.minute(day, &line);
            }
        }
        for (_, name) in dated(&self.dir, "rows", ".tsv")? {
            for line in self.follow.lines(&self.dir, &name)? {
                self.run.row(&line);
            }
        }
        Ok(())
    }

    pub fn state(&self) -> Option<State> {
        State::parse(&std::fs::read_to_string(self.dir.join("state.txt")).ok()?)
    }
}

/// A day beside the backtest: what `bot/replay/day.sh` wrote.
pub struct Day {
    pub date: String,
    day_ms: i64,
    preliminary: bool,
    ran_minutes: Option<i64>,
    /// `backtest, bot, equal, named apart, not explained` sends of «live vs replay».
    sends: [Option<i64>; 5],
    /// The replay of the bot's core over the day: which sends the sends' count means.
    lots: BTreeMap<(i64, String, bool), Lot>,
    /// The backtest's own lots of the day (the engine's rows): the day's $.
    pub(crate) engine: BTreeMap<(i64, String, bool), Lot>,
    /// `(coin, long, send ms) -> why` of the sends of one side alone, «live vs engine».
    why: BTreeMap<(String, bool, i64), String>,
}

impl Day {
    /// Why a send of one side has no pair, in a man's words.
    pub(crate) fn why(&self, key: &(i64, String, bool)) -> String {
        self.why
            .get(&(key.1.clone(), key.2, key.0))
            .map_or_else(|| "причина не названа".to_string(), |w| reason(w))
    }
}

/// A reason of the comparison as one plain phrase: the first line here the comparison's word begins with or holds.
fn reason(why: &str) -> String {
    const KNOWN: [(&str, &str); 27] = [
        ("down", "бот в это время был выключен"),
        (
            "sent while the record says: down",
            "по записи бот был выключен, а заявка ушла",
        ),
        ("warm-up after a start", "бот прогревался после запуска"),
        (
            "warm-up after a return",
            "монета вернулась в список и ещё прогревалась",
        ),
        ("hole proven", "у бота был пробел в ленте этой монеты"),
        ("lost prints", "бот потерял часть сделок этой монеты"),
        ("silence", "биржа по монетам молчала"),
        ("240 minutes", "монета ещё не в списке после запуска"),
        (
            "a coin left out",
            "бот эту монету не слушает по своему списку",
        ),
        (
            "sent on a coin left out",
            "заявка ушла по монете не из списка бота",
        ),
        (
            "the account refuses",
            "биржевой счёт не даёт торговать монетой: плечо или маржа",
        ),
        ("no room", "не было свободных денег"),
        (
            "sent with no room",
            "заявка ушла, хотя свободных денег не было",
        ),
        ("no whole day", "у монеты нет целого дня истории"),
        ("busy", "по монете уже была открыта сделка"),
        (
            "engine: LYN / BABY",
            "бектест считает эту монету иначе, чем бот",
        ),
        (
            "engine: a second send",
            "бектест отправил второй раз, бот так не делает",
        ),
        ("engine: no room", "в бектесте свободных денег не было"),
        ("engine: no whole day", "у монеты нет целого дня истории"),
        (
            "engine: exactly",
            "удар ровно на пороге: бот и бектест округляют по-разному",
        ),
        (
            "the live core refused it: Late",
            "бот отказался: заявка опоздала бы",
        ),
        (
            "the live core refused it: NotOurs",
            "бот отказался: эту монету он не торгует",
        ),
        ("the live core refused it", "бот отказался от входа"),
        (
            "refusals differ",
            "оба отказались от входа по разным причинам",
        ),
        (
            "sent what our replay refused",
            "бектест от этого входа отказался",
        ),
        (
            "only the backtest",
            "почему бот не отправил, ещё не объяснено",
        ),
        ("only live", "бектест такую заявку не отправил"),
    ];
    // the longest start that fits: a narrower word wins over the one it begins with
    let known = KNOWN
        .iter()
        .filter(|k| why.starts_with(k.0))
        .max_by_key(|k| k.0.len());
    known.map_or_else(|| "причина ещё не названа".to_string(), |k| k.1.to_string())
}

/// `(coin, long, send ms) -> reason` of the items of «== live vs engine».
fn reasons(text: &str) -> BTreeMap<(String, bool, i64), String> {
    let mut out = BTreeMap::new();
    let mut why = "";
    let section = text
        .lines()
        .skip_while(|l| *l != "== live vs engine")
        .skip(1)
        .take_while(|l| !l.starts_with("== "));
    for line in section {
        if let Some(item) = line.strip_prefix("    ") {
            let mut f = item.split_whitespace();
            let (Some(coin), Some(side), Some("ms"), Some(Ok(ms))) =
                (f.next(), f.next(), f.next(), f.next().map(str::parse))
            else {
                continue;
            };
            out.insert((coin.to_string(), side == "long", ms), why.to_string());
        } else if let Some(head) = line.strip_prefix("  ") {
            why = head.rsplit_once(": ").map_or(head, |h| h.0);
        }
    }
    out
}

/// The compared days: folders `DATE/` with `live.txt`, `bot.tsv` and `engine.tsv`; `DATE.final` beside one = its numbers are checked.
#[derive(Default)]
pub struct Days(pub Vec<Day>);

impl Days {
    pub fn read(dir: &Path) -> Days {
        let mut days = Vec::new();
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Days::default();
        };
        for entry in entries.flatten() {
            let Ok(date) = entry.file_name().into_string() else {
                continue;
            };
            let Some(day_ms) = day_ms(&date).filter(|_| date.len() == 10) else {
                continue;
            };
            let read = |name: &str| std::fs::read_to_string(entry.path().join(name));
            let (Ok(text), Ok(replay), Ok(engine)) =
                (read("live.txt"), read("bot.tsv"), read("engine.tsv"))
            else {
                continue;
            };
            // a file still being written has not said its last word
            if !text.contains("\nSTEP (a)") {
                continue;
            }
            let lots = |text: &str| {
                let mut run = Run::default();
                for line in text.lines() {
                    run.row(line);
                }
                run.lots
            };
            let preliminary = !dir.join(format!("{date}.final")).exists();
            let (ran_minutes, sends) = said(&text);
            let replay = lots(&replay);
            let mut engine = lots(&engine);
            name_exits(&mut engine, &replay);
            days.push(Day {
                date,
                day_ms,
                preliminary,
                ran_minutes,
                sends,
                lots: replay,
                engine,
                why: reasons(&text),
            });
        }
        days.sort_by(|a, b| b.date.cmp(&a.date));
        Days(days)
    }

    /// The compared day of a send.
    pub(crate) fn day(&self, send_ms: i64) -> Option<&Day> {
        self.0
            .iter()
            .find(|d| send_ms >= d.day_ms && send_ms < d.day_ms + DAY_MS)
    }

    /// Does the backtest have the send of this lot? `None` = the day is not compared.
    fn has(&self, key: &(i64, String, bool)) -> Option<bool> {
        Some(self.day(key.0)?.lots.get(key).is_some_and(|l| l.sent))
    }
}

/// The backtest's rows name no exit: the prints before the last part are the take's, the last one a stop where part of it was
/// the resting limit (`blend`), else as the bot's core sold the same lot over the same day.
fn name_exits(
    engine: &mut BTreeMap<(i64, String, bool), Lot>,
    replay: &BTreeMap<(i64, String, bool), Lot>,
) {
    for (key, lot) in engine {
        let core = replay
            .get(key)
            .and_then(|l| l.sales.iter().max_by_key(|s| s.0));
        let last = lot.sales.iter().map(|s| s.0).max();
        for sale in &mut lot.sales {
            if Some(sale.0) != last {
                sale.3 = "take".to_string();
            } else if sale.3 == "blend" {
                sale.3 = "limit".to_string();
            } else if let Some(c) = core.filter(|c| c.3 != "take") {
                sale.3.clone_from(&c.3);
            }
        }
    }
}

/// The numbers of `live.txt` the page shows.
fn said(text: &str) -> (Option<i64>, [Option<i64>; 5]) {
    let after = |line: &str, mark: &str| -> Option<i64> {
        let (_, rest) = line.split_once(mark)?;
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        rest.get(..end)?.parse().ok()
    };
    let ran = text.lines().find_map(|l| after(l, "the program ran "));
    let mut sends = [None; 5];
    let section = text
        .lines()
        .skip_while(|l| *l != "== live vs replay")
        .skip(1)
        .take_while(|l| !l.starts_with("== "));
    for line in section {
        if line.starts_with("backtest sends ") {
            sends[0] = after(line, "backtest sends ");
            sends[1] = after(line, "live sends ");
            sends[2] = after(line, "equal ");
            (sends[3], sends[4]) = (Some(0), Some(0));
        } else if line.starts_with("named: ") {
            sends[3] = after(line, "named: ");
        } else if line.starts_with("unexplained: ") {
            sends[4] = after(line, "unexplained: ");
        }
    }
    (ran, sends)
}

fn cents(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// A price to eight digits, without the tail of the arithmetic.
fn price(v: f64) -> f64 {
    (v * E8).round() / E8
}

/// How a lot ended, in words.
fn how(lot: &Lot) -> String {
    const WORDS: [(&str, &str); 9] = [
        ("own stop", "свой стоп"),
        ("take", "тейк"),
        ("limit", "стоп"),
        ("market stop", "стоп"),
        ("stop", "стоп на бирже"),
        ("market colour", "по цвету"),
        ("market silence", "тишина на ленте"),
        ("market restart", "после перезапуска"),
        ("guard", "страховка"),
    ];
    let mut out: Vec<&str> = Vec::new();
    for (flag, word) in WORDS {
        if lot.how.contains(flag) && !out.contains(&word) {
            out.push(word);
        }
    }
    out.join(" + ")
}

struct Trade {
    out_ms: i64,
    net: Option<f64>,
    json: Value,
}

fn trade(key: &(i64, String, bool), lot: &Lot, net: Option<f64>, how: &str, days: &Days) -> Trade {
    let known = lot.filled > 0;
    let gross = lot.gross();
    let fee = gross
        .zip(net)
        .map(|(g, n)| cents(g - n))
        .filter(|f| *f >= 0.0);
    let exit = (lot.closed > 0).then(|| price(lot.exit_px() / E8));
    Trade {
        out_ms: lot.last_ms,
        net,
        json: json!({
            "coin": lot.coin, "long": lot.long,
            "c": known.then(|| chart::name(key.0, &lot.coin, lot.long)),
            "in_ms": known.then_some(lot.first_ms), "out_ms": lot.last_ms,
            "in_px": known.then(|| price(lot.entry_px() / E8)), "out_px": exit,
            "usd": known.then(|| cents(lot.usd_in())), "fee": fee, "net": net.map(cents),
            "how": how, "bt": days.has(key), "would": lot.would,
        }),
    }
}

/// What the page shows of one run. `money` = orders are real; `start` = the account's $ at the run's start.
pub fn report(
    run: &Run,
    state: Option<&State>,
    money: bool,
    start: f64,
    now_ms: i64,
    days: &Days,
) -> Value {
    let today = (now_ms + GMT_MS).div_euclid(DAY_MS);
    let (mut trades, mut open) = (Vec::new(), Vec::new());
    let (mut sent, mut filled, mut missed) = (0_u32, 0_u32, 0_u32);
    let mut held = state.map(|s| s.held.clone()).unwrap_or_default();
    // newest first: the state's coins belong to the newest lot of their coin and side
    for (key, lot) in run.lots.iter().rev() {
        if lot.sent && (lot.send_ms + GMT_MS).div_euclid(DAY_MS) == today {
            sent += 1;
            filled += u32::from(lot.filled > 0);
            missed += u32::from(lot.filled == 0 && lot.missed);
        }
        let done = (lot.closed > 0).then(|| lot.net_usd());
        if lot.filled == 0 {
            // coins of no entry in this record, sold
            if lot.closed > 0 {
                trades.push(trade(key, lot, done, &how(lot), days));
            }
            continue;
        }
        if lot.open_coins() == 0 {
            trades.push(trade(key, lot, done, &how(lot), days));
            continue;
        }
        let side = (lot.coin.clone(), lot.long);
        let mine = held.remove(&side);
        // without money the program keeps its lots in memory: a restart loses them
        if !money && lot.first_ms < run.last_start_ms {
            trades.push(trade(key, lot, done, "оборвана перезапуском", days));
        } else if mine.is_none() && state.is_some_and(|s| s.written_ms > lot.last_ms + SETTLED_MS) {
            trades.push(trade(key, lot, done, "закрыта мимо записи бота", days));
        } else {
            let px = lot.entry_px() / E8;
            let coins = mine.map_or_else(
                || lot.usd_in() * share(lot.open_coins(), lot.filled),
                |(_, cost)| dollars(cost),
            );
            open.push(json!({
                "c": chart::name(key.0, &lot.coin, lot.long),
                "coin": lot.coin, "long": lot.long, "px": price(px), "usd": cents(coins),
                "stop": run.stop(lot).map(price), "since_ms": lot.first_ms,
                "taken": done.map(cents),
            }));
        }
    }
    // held by the account and not in the rows (a restart's find)
    for ((coin, long), (qty, cost)) in held {
        if qty > 0 {
            open.push(json!({
                "coin": coin, "long": long, "px": price(dollars(cost) / dollars(qty)),
                "usd": cents(dollars(cost)), "stop": null, "since_ms": null, "taken": null,
            }));
        }
    }
    trades.sort_by_key(|t| std::cmp::Reverse(t.out_ms));

    let closed: Vec<(i64, f64)> = trades
        .iter()
        .filter_map(|t| t.net.map(|n| (t.out_ms, n)))
        .collect();
    let total: f64 = closed.iter().map(|c| c.1).sum();
    let todays: f64 = closed
        .iter()
        .filter(|c| (c.0 + GMT_MS).div_euclid(DAY_MS) == today)
        .map(|c| c.1)
        .sum();
    let wins: Vec<f64> = closed.iter().map(|c| c.1).filter(|v| *v > 0.0).collect();
    let losses: Vec<f64> = closed.iter().map(|c| -c.1).filter(|v| *v > 0.0).collect();
    let mean = |v: &[f64]| v.iter().sum::<f64>() / count(v.len());
    let reward = (!wins.is_empty() && !losses.is_empty()).then(|| mean(&wins) / mean(&losses));
    let pieces: Vec<Piece> = closed.iter().map(|c| (c.0, 0.0, c.1)).collect();
    let (fall, fall_pct) = falls(&pieces, start, false);
    // coins already closed of the open lots are money on the account too
    let taken: f64 = open.iter().filter_map(|o| o["taken"].as_f64()).sum();

    // a day is shown with the run that has sends in it
    let compared: Vec<Value> = days.0.iter().map(|d| compared(run, d)).collect();
    let alarms = alarms(run, now_ms);
    json!({
        "absent": false, "generated_ms": now_ms, "money": money, "start": start,
        "alive": !run.stopped && now_ms - run.last_minute_ms < DEAD_MS,
        "stopped": run.stopped,
        "coins": coins(run, now_ms),
        "last_minute_ms": (run.last_minute_ms > 0).then_some(run.last_minute_ms),
        "account": cents(start + total + taken),
        "today": cents(todays), "total": cents(total),
        "fall": cents(fall), "fall_pct": cents(fall_pct), "reward": reward.map(cents),
        "n": closed.len(), "wins": wins.len(),
        "orders": {"sent": sent, "filled": filled, "missed": missed},
        "open": open,
        "trades": trades.into_iter().map(|t| t.json).collect::<Vec<_>>(),
        "alarms": alarms,
        "days": compared,
    })
}

/// The coins an order can go out on, of those watched, and the seconds the rest still wait; `null` = not known: no count, an old
/// one, or one from before the last start.
fn coins(run: &Run, now_ms: i64) -> Value {
    run.census
        .filter(|c| c.ms >= run.last_start_ms && now_ms - c.ms < CENSUS_OLD_MS)
        .map_or(Value::Null, |c| {
            let left = (c.left_s - (now_ms - c.ms).max(0) / 1000).max(0);
            json!({"open": c.open, "of": c.coins, "left_s": left})
        })
}

#[allow(
    clippy::cast_precision_loss,
    reason = "shown to a man in dollars and cents"
)]
fn dollars(v: i64) -> f64 {
    v as f64 / E8
}

#[allow(clippy::cast_precision_loss, reason = "a share of a lot")]
fn share(part: i128, whole: i128) -> f64 {
    part as f64 / whole as f64
}

/// The same texts of the last day as one line each, newest first.
fn alarms(run: &Run, now_ms: i64) -> Vec<Value> {
    let mut by: BTreeMap<&str, (i64, u32)> = BTreeMap::new();
    for (ms, text) in run.alarms.iter().filter(|a| a.0 > now_ms - DAY_MS) {
        let e = by.entry(text).or_default();
        *e = (e.0.max(*ms), e.1 + 1);
    }
    let mut v: Vec<_> = by.into_iter().collect();
    v.sort_by_key(|a| std::cmp::Reverse(a.1 .0));
    v.into_iter()
        .map(|(text, (ms, n))| json!({"ms": ms, "text": text, "n": n}))
        .collect()
}

/// A lot's order in $: what its send asked for, else what it bought.
fn order_usd(l: &Lot) -> f64 {
    #[allow(clippy::cast_precision_loss, reason = "dollars of an order")]
    let asked = l.ordered as f64 / E8 / E8;
    if asked > 0.0 {
        asked
    } else {
        l.usd_in()
    }
}

/// The backtest's $ as a share of its own order, times the bot's order.
fn on_order(theirs: &Lot, order: f64) -> Option<f64> {
    let own = order_usd(theirs);
    theirs
        .gross()
        .filter(|_| own > 0.0)
        .map(|g| g / own * order)
}

/// One day: the sends as `day.sh` counted them, and the $ of both sides' rows by their prices (the backtest's rows carry no
/// $, so neither side's fees are in). The backtest's orders are the size of 8.1: its $ are brought to the bot's order of the
/// same send, else of the bot's send nearest in time.
fn compared(run: &Run, day: &Day) -> Value {
    let of_day = |key: &(i64, String, bool)| key.0 >= day.day_ms && key.0 < day.day_ms + DAY_MS;
    let mine: Vec<(i64, f64)> = run
        .lots
        .iter()
        .filter(|(k, l)| of_day(k) && l.sent)
        .map(|(k, l)| (k.0, order_usd(l)))
        .collect();
    let order_at = |key: &(i64, String, bool)| {
        let twin = run.lots.get(key).filter(|l| l.sent).map(order_usd);
        twin.or_else(|| {
            let nearest = mine.iter().min_by_key(|m| (m.0 - key.0).abs());
            nearest.map(|m| m.1)
        })
    };
    let bot_day: f64 = run
        .lots
        .iter()
        .filter(|(k, l)| of_day(k) && l.closed > 0)
        .filter_map(|(_, l)| l.gross())
        .sum();
    let bt_day: f64 = day
        .engine
        .iter()
        .filter(|(k, l)| of_day(k) && l.closed > 0)
        .filter_map(|(k, l)| on_order(l, order_at(k)?))
        .sum();
    let (mut both, mut bot, mut bt) = (0_u32, 0.0, 0.0);
    for (key, lot) in run.lots.iter().filter(|(k, _)| of_day(k)) {
        let Some(other) = day.engine.get(key) else {
            continue;
        };
        if let (true, true, Some(a), Some(b)) = (
            lot.closed > 0,
            other.closed > 0,
            lot.gross(),
            on_order(other, order_usd(lot)),
        ) {
            both += 1;
            bot += a;
            bt += b;
        }
    }
    let [bt_sends, bot_sends, equal, named, unexplained] = day.sends;
    // the backtest's trades the bot does not have: they open from the day
    let bt_only: Vec<Value> = day
        .engine
        .iter()
        .filter(|(k, l)| l.filled > 0 && run.lots.get(k).is_none_or(|m| m.filled == 0))
        .map(|(k, l)| {
            json!({"c": chart::name(k.0, &l.coin, l.long), "coin": l.coin, "long": l.long, "ms": l.first_ms})
        })
        .collect();
    json!({
        "date": day.date, "preliminary": day.preliminary, "ran_minutes": day.ran_minutes,
        "bot_sends": bot_sends, "bt_sends": bt_sends, "equal": equal, "named": named,
        "unexplained": unexplained, "bt_only": bt_only,
        "bot_usd": cents(bot_day), "bt_usd": cents(bt_day),
        "both": both, "both_bot_usd": cents(bot), "both_bt_usd": cents(bt),
    })
}
