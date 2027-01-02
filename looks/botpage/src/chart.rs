//! One trade's chart file: the prints of its window, the MACD 12 / 104 / 42 histogram on 0.25-s bars by the bot core's own
//! bars (`alpha_bot::bars`), the bot's trade and the backtest's as marks, and the differences between the two.

use alpha_bot::bars::{Bars, Macd, BAR_MS};
use serde_json::{json, Value};

use crate::report::Days;
use crate::run::{Lot, Run, E8};
use crate::tape::Print;

/// The bars' grid of the core (`main_loop::Settings::bar_off_ms`).
const OFF_MS: i64 = 125;
/// A lot no row ever closes (a restart, a sale beside the record) is drawn to this long after its last row.
const OPEN_MOST_MS: i64 = 3_600_000;
/// Shown before the blow and after the last sale.
pub const BEFORE_MS: i64 = 60_000;
pub const AFTER_MS: i64 = 180_000;
/// The MACD's warm-up: 40 x 104 bars.
pub const WARM_MS: i64 = 1_040_000;

/// What a chart is made of, apart from the prints.
#[derive(Clone, Debug)]
pub struct Job {
    pub source: &'static str,
    pub coin: String,
    pub long: bool,
    pub send_ms: i64,
    pub bot: Option<Lot>,
    pub bot_stop: Option<f64>,
    pub bt: Option<Lot>,
    /// The day is compared: a missing `bt` is then a trade the backtest does not have.
    pub compared: bool,
    /// The comparison's reason for a trade of one side alone.
    pub why: Option<String>,
}

/// The name of a lot's chart file, without `.json`.
pub fn name(send_ms: i64, coin: &str, long: bool) -> String {
    let side = if long { 'L' } else { 'S' };
    format!("{send_ms}-{side}-{coin}")
}

/// The charts of a run: every lot of the bot that bought, and every lot of the backtest the bot does not have.
pub fn jobs(source: &'static str, run: &Run, days: &Days) -> Vec<Job> {
    let job = |key: &(i64, String, bool), bot: Option<&Lot>, bt: Option<&Lot>, why| Job {
        source,
        coin: key.1.clone(),
        long: key.2,
        send_ms: key.0,
        bot_stop: bot.or(bt).and_then(|l| run.stop(l)),
        bot: bot.cloned(),
        bt: bt.cloned(),
        compared: days.day(key.0).is_some(),
        why,
    };
    let mut out = Vec::new();
    for (key, lot) in run.lots.iter().filter(|l| l.1.filled > 0) {
        let day = days.day(key.0);
        let theirs = day.and_then(|d| d.engine.get(key));
        let bt = theirs.filter(|l| l.filled > 0);
        let why = day.filter(|_| bt.is_none()).map(|d| {
            if theirs.is_some_and(|l| l.sent) {
                "заявка бектеста не исполнилась".to_string()
            } else {
                d.why(key)
            }
        });
        out.push(job(key, Some(lot), bt, why));
    }
    for day in &days.0 {
        for (key, lot) in day.engine.iter().filter(|l| l.1.filled > 0) {
            let mine = run.lots.get(key);
            if mine.is_some_and(|l| l.filled > 0) {
                continue;
            }
            let why = if mine.is_some_and(|l| l.sent) {
                "заявка бота не исполнилась".to_string()
            } else {
                day.why(key)
            };
            out.push(job(key, None, Some(lot), Some(why)));
        }
    }
    out
}

impl Job {
    pub fn name(&self) -> String {
        name(self.send_ms, &self.coin, self.long)
    }

    fn lots(&self) -> impl Iterator<Item = &Lot> {
        self.bot.iter().chain(self.bt.iter())
    }

    /// The shown window; a lot still open runs to `now_ms`.
    pub fn window(&self, now_ms: i64) -> (i64, i64) {
        let last = self
            .lots()
            .map(|l| {
                if l.filled > 0 && l.open_coins() > 0 {
                    now_ms.min(l.last_ms + OPEN_MOST_MS)
                } else {
                    l.last_ms.max(l.send_ms)
                }
            })
            .max()
            .unwrap_or(self.send_ms);
        (self.send_ms - BEFORE_MS, last + AFTER_MS)
    }

    /// Changes when the marks do: the file is then made anew.
    pub fn mark(&self) -> String {
        format!(
            "{:?}|{:?}|{}|{:?}",
            self.bot, self.bt, self.compared, self.why
        )
    }
}

/// Bars of the prints closed up to `to_ms`: `(start of the bar, histogram in 1e-7 of the first price)`.
pub fn histogram(prints: &[Print], from_ms: i64, to_ms: i64) -> Vec<(i64, i64)> {
    let mut bars = Bars::new(OFF_MS);
    let mut macd = Macd::new(12, 104, 42);
    let unit = prints.first().map_or(1.0, |p| float(p.px) / E8);
    let mut out = Vec::new();
    let mut close = |end: i64, px: i64| {
        let bar = macd.push(end, px);
        if let Some(h) = bar.hist.filter(|_| end > from_ms) {
            #[allow(clippy::cast_possible_truncation, reason = "a height on the chart")]
            out.push((end - BAR_MS, (h / unit * 1e7).round() as i64));
        }
    };
    for p in prints {
        if p.ms > to_ms {
            break;
        }
        bars.on_print(p.ms, p.px, &mut close);
    }
    bars.close_until(to_ms, &mut close);
    out
}

#[allow(clippy::cast_precision_loss, reason = "a price on the chart")]
fn float(v: i64) -> f64 {
    v as f64
}

fn price(v: f64) -> f64 {
    (v * E8).round() / E8
}

fn pct(v: f64) -> f64 {
    (v * 1_000.0).round() / 1_000.0
}

fn marks(l: &Lot, stop: Option<f64>) -> Value {
    let px = |v: i64| price(float(v) / E8);
    let buys: Vec<Value> = l.buys.iter().map(|b| json!([b.0, px(b.1)])).collect();
    let sales: Vec<Value> = l
        .sales
        .iter()
        .map(|s| json!([s.0, px(s.1), word(&s.3)]))
        .collect();
    json!({
        "send_ms": l.send_ms, "open": l.filled > 0 && l.open_coins() > 0, "limit": px(l.limit), "buys": buys, "sales": sales, "stop": stop.map(price),
        "pct": result(l).map(pct),
    })
}

/// A closed piece's flag, in words.
fn word(flag: &str) -> &'static str {
    match flag {
        "take" => "тейк",
        "limit" | "market stop" => "стоп",
        "stop" => "стоп на бирже",
        "own stop" => "свой стоп",
        "market colour" | "blend" => "по цвету",
        "market silence" => "тишина",
        "market restart" => "после перезапуска",
        "guard" => "страховка",
        _ => "выход",
    }
}

/// The result by the prices, % of the lot's own order (of what was bought where the order is not in the rows); before
/// commission (the backtest's rows carry none).
fn result(l: &Lot) -> Option<f64> {
    let gross = l.gross().filter(|_| l.closed > 0)?;
    #[allow(clippy::cast_precision_loss, reason = "dollars of an order")]
    let ordered = l.ordered as f64 / E8 / E8;
    let order = if ordered > 0.0 { ordered } else { l.usd_in() };
    (order > 0.0).then(|| gross / order * 100.0)
}

/// The bot beside the backtest: times as bot minus backtest, prices as % of the backtest's.
fn differences(bot: &Lot, bt: &Lot) -> Value {
    let both_in = bot.filled > 0 && bt.filled > 0;
    let both_out = bot.closed > 0 && bt.closed > 0;
    let over = |a: f64, b: f64| (b > 0.0).then(|| pct((a / b - 1.0) * 100.0));
    json!({
        "in_ms": both_in.then(|| bot.first_ms - bt.first_ms),
        "in_pct": both_in.then(|| over(bot.entry_px(), bt.entry_px())).flatten(),
        "out_ms": both_out.then(|| bot.last_ms - bt.last_ms),
        "out_pct": both_out.then(|| over(bot.exit_px(), bt.exit_px())).flatten(),
        "bot": result(bot).map(pct), "bt": result(bt).map(pct),
    })
}

/// The file of a chart. `prints` hold the warm-up and the window; `gaps` are spans whose prints are not known.
pub fn file(job: &Job, prints: &[Print], gaps: &[(i64, i64)], now_ms: i64) -> Value {
    let (from, to) = job.window(now_ms);
    let shown: Vec<&Print> = prints
        .iter()
        .filter(|p| p.ms >= from && p.ms <= to)
        .collect();
    let (mut t, mut p, mut u) = (Vec::new(), Vec::new(), Vec::new());
    let mut s = String::new();
    let (mut ms, mut px) = (from, 0_i64);
    for q in &shown {
        t.push(q.ms - ms);
        p.push(q.px - px);
        (ms, px) = (q.ms, q.px);
        #[allow(clippy::cast_possible_truncation, reason = "dollars of a print")]
        u.push((float(q.px) / E8 * float(q.qty) / E8).round() as i64);
        s.push(if q.sell { '1' } else { '0' });
    }
    // the histogram is the core's only with its warm-up behind it
    let warm = prints
        .first()
        .is_some_and(|f| f.ms <= from - WARM_MS + BEFORE_MS);
    let h = if warm {
        histogram(prints, from, to.min(now_ms))
    } else {
        Vec::new()
    };
    let (t0, values): (Option<i64>, Vec<i64>) =
        (h.first().map(|b| b.0), h.iter().map(|b| b.1).collect());
    let both = job.bot.as_ref().zip(job.bt.as_ref());
    json!({
        "coin": job.coin, "long": job.long, "from": from, "to": to,
        "t": t, "p": p, "u": u, "s": s, "h": {"t0": t0, "bar": BAR_MS, "v": values},
        "gaps": gaps,
        "bot": job.bot.as_ref().map(|l| marks(l, job.bot_stop)),
        "bt": job.bt.as_ref().map(|l| marks(l, None)),
        "compared": job.compared, "why": job.why,
        "diff": both.map(|(a, b)| differences(a, b)),
    })
}
