//! What the bot's files say, line by line: its lots (from the rows), and from the events its starts, stops, alarms and the
//! blows whose stops it set.

use std::collections::{BTreeMap, BTreeSet};

use alpha_bot::exits::stop_order_px;
use alpha_bot::size::stop_share;
use alpha_bot::types::Side;

pub const E8: f64 = 1e8;
pub const DAY_MS: i64 = 86_400_000;
/// Alarms older than this are let go.
const KEEP_MS: i64 = 2 * DAY_MS;

/// A lot: the entry sent at `send_ms` (the blow's stamp) and everything the rows say of it. `send_ms < 0`: coins sold that no
/// entry of this record bought.
#[derive(Clone, Debug, Default)]
pub struct Lot {
    pub coin: String,
    pub long: bool,
    pub send_ms: i64,
    pub sent: bool,
    /// The entry's limit price, 1e-8, and what it asked for, px(1e-8) x coins(1e-8).
    pub limit: i64,
    pub ordered: i128,
    /// `(ms, px, coins)` of each buy and `(ms, px, coins, flags)` of each closed piece, 1e-8.
    pub buys: Vec<(i64, i64, i64)>,
    pub sales: Vec<(i64, i64, i64, String)>,
    /// Coins bought, 1e-8; what they cost, px(1e-8) x coins(1e-8).
    pub filled: i128,
    pub cost: i128,
    pub first_px: i64,
    pub first_ms: i64,
    /// Coins closed and what they brought.
    pub closed: i128,
    pub got: i128,
    /// The rows' own $ of the closed pieces, 1e-8, fees in.
    pub net: i128,
    pub last_ms: i64,
    pub how: BTreeSet<String>,
    /// The order is over with nothing bought: unfilled, refused or held.
    pub missed: bool,
    /// Dry: the exchange would have refused the entry.
    pub would: bool,
}

impl Lot {
    pub fn open_coins(&self) -> i128 {
        (self.filled - self.closed).max(0)
    }

    /// The average entry price, 1e-8.
    pub fn entry_px(&self) -> f64 {
        if self.filled > 0 {
            float(self.cost) / float(self.filled)
        } else {
            0.0
        }
    }

    pub fn exit_px(&self) -> f64 {
        if self.closed > 0 {
            float(self.got) / float(self.closed)
        } else {
            0.0
        }
    }

    /// $ of the coins bought.
    pub fn usd_in(&self) -> f64 {
        float(self.cost) / E8 / E8
    }

    /// $ result of the closed coins by their prices alone; `None` with no entry in the record.
    pub fn gross(&self) -> Option<f64> {
        if self.filled <= 0 {
            return None;
        }
        let sign = if self.long { 1.0 } else { -1.0 };
        let paid = self.entry_px() * float(self.closed);
        Some(sign * (float(self.got) - paid) / E8 / E8)
    }

    pub fn net_usd(&self) -> f64 {
        float(self.net) / E8
    }
}

#[allow(
    clippy::cast_precision_loss,
    reason = "shown to a man in dollars and cents"
)]
fn float(v: i128) -> f64 {
    v as f64
}

/// `1.23456789` as 1e-8.
pub fn fixed(text: &str) -> Option<i64> {
    let (sign, text) = text.strip_prefix('-').map_or((1, text), |t| (-1, t));
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    if whole.is_empty() || part.len() > 8 || !part.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let part: i64 = format!("{part:0<8}").parse().ok()?;
    let whole: i64 = whole.parse().ok()?;
    whole
        .checked_mul(100_000_000)?
        .checked_add(part)
        .map(|v| sign * v)
}

/// A blow the bot sent an order on.
#[derive(Clone, Copy, Debug)]
struct Blow {
    sig_ms: i64,
    long: bool,
    reference: i64,
    extreme: i64,
}

/// The bot's newest count of its coins (`events`, once a minute): how many it watches, how many nothing holds, and how long the
/// longest warm-up or hole still lasts.
#[derive(Clone, Copy, Debug)]
pub struct Census {
    pub ms: i64,
    pub coins: i64,
    pub open: i64,
    pub left_s: i64,
}

#[derive(Default)]
pub struct Run {
    pub census: Option<Census>,
    pub lots: BTreeMap<(i64, String, bool), Lot>,
    blows: Vec<Blow>,
    ticks: BTreeMap<String, i64>,
    /// `(ms, text)`.
    pub alarms: Vec<(i64, String)>,
    pub last_start_ms: i64,
    pub stopped: bool,
    /// The end of the newest minute written.
    pub last_minute_ms: i64,
}

impl Run {
    /// One line of a `rows-DATE.tsv`.
    pub fn row(&mut self, line: &str) {
        let f: Vec<&str> = line.split('\t').collect();
        let [_, coin, side, kind, ms, px, qty, _, send_ms, _, _, usd, flags] = f.as_slice() else {
            return;
        };
        let (Ok(side), Ok(ms), Ok(send_ms)) = (
            side.parse::<i64>(),
            ms.parse::<i64>(),
            send_ms.parse::<i64>(),
        ) else {
            return;
        };
        let (Some(px), Some(qty), Some(usd)) = (fixed(px), fixed(qty), fixed(usd)) else {
            return;
        };
        let long = side > 0;
        let closes = matches!(*kind, "exit" | "sold");
        let send_ms = if send_ms > 0 {
            send_ms
        } else if closes {
            // what a restart found: the oldest lot of the coin and side still open
            self.lots
                .values()
                .find(|l| l.coin == *coin && l.long == long && l.open_coins() > 0)
                .map_or(-ms, |l| l.send_ms)
        } else {
            return;
        };
        let lot = self
            .lots
            .entry((send_ms, (*coin).to_string(), long))
            .or_insert_with(|| Lot {
                coin: (*coin).to_string(),
                long,
                send_ms,
                ..Lot::default()
            });
        match *kind {
            "send" => {
                (lot.sent, lot.limit) = (true, px);
                lot.ordered = i128::from(px) * i128::from(qty);
            }
            "fill" => {
                if lot.filled == 0 {
                    (lot.first_px, lot.first_ms) = (px, ms);
                }
                lot.buys.push((ms, px, qty));
                lot.filled += i128::from(qty);
                lot.cost += i128::from(px) * i128::from(qty);
                lot.last_ms = lot.last_ms.max(ms);
            }
            "exit" | "sold" => {
                lot.closed += i128::from(qty);
                lot.got += i128::from(px) * i128::from(qty);
                lot.net += i128::from(usd);
                lot.last_ms = lot.last_ms.max(ms);
                lot.how.insert((*flags).to_string());
                lot.sales.push((ms, px, qty, (*flags).to_string()));
            }
            // of a lot with coins this is a take or a stop that did not fill
            "unfilled" | "refused" | "held" => lot.missed = lot.filled == 0,
            "would" => lot.would = true,
            _ => {}
        }
    }

    /// One line of a `ticks-DATE.tsv`.
    pub fn tick(&mut self, line: &str) {
        if let Some((coin, tick)) = line.split_once('\t') {
            if let Ok(tick) = tick.trim().parse() {
                self.ticks.insert(coin.to_string(), tick);
            }
        }
    }

    /// One line of a `minutes-DATE.tsv` of the day that began at `day_ms`.
    pub fn minute(&mut self, day_ms: i64, line: &str) {
        let Some((h, m)) = line.split('\t').next().and_then(|t| t.split_once(':')) else {
            return;
        };
        if let (Ok(h), Ok(m)) = (h.parse::<i64>(), m.parse::<i64>()) {
            let end = day_ms + (h * 60 + m + 1) * 60_000;
            self.last_minute_ms = self.last_minute_ms.max(end);
        }
    }

    /// One line of an `events-DATE.log`.
    pub fn event(&mut self, line: &str) {
        let mut f = line.splitn(3, '\t');
        let (Some(ns), Some(kind)) = (f.next(), f.next()) else {
            return;
        };
        let Ok(ms) = ns.parse::<i64>().map(|ns| ns / 1_000_000) else {
            return;
        };
        let rest = f.next().unwrap_or_default();
        match kind {
            "coins" => self.coins(ms, rest),
            "start" => {
                self.last_start_ms = self.last_start_ms.max(ms);
                self.stopped = false;
                self.alarm(ms, "бот запущен заново".into());
            }
            "unit stopped" => {
                self.stopped = true;
                self.alarm(ms, "бот остановлен".into());
            }
            "alarm" => self.alarm(ms, words(rest)),
            "ALARM" => self.alarm(ms, "часть записи бота потеряна".into()),
            "clock" if rest.starts_with("entries closed") => {
                self.alarm(ms, "часы биржи известны неточно: входы закрыты".into());
            }
            "note" if rest.starts_with("Bounce ") && rest.contains("sent: Ok(") => {
                self.blow(rest);
            }
            "note" if rest.starts_with("Alarm ") => self.alarm(ms, words(rest)),
            _ => {}
        }
    }

    /// `Census { coins: 486, ..., open: 428, ... }`; a line without every number it needs is left out.
    fn coins(&mut self, ms: i64, text: &str) {
        let num = |name: &str| -> Option<i64> {
            let (_, after) = text.split_once(name)?;
            after.split([',', ' ']).next()?.parse().ok()
        };
        let (Some(coins), Some(open), Some(warm), Some(hole)) = (
            num(" coins: "),
            num(" open: "),
            num(" warm_up_left_s: "),
            num(" hole_left_s: "),
        ) else {
            return;
        };
        if self.census.is_none_or(|c| c.ms <= ms) {
            self.census = Some(Census {
                ms,
                coins,
                open,
                left_s: warm.max(hole),
            });
        }
    }

    fn alarm(&mut self, ms: i64, text: String) {
        self.alarms.retain(|a| a.0 > ms - KEEP_MS);
        self.alarms.push((ms, text));
    }

    fn blow(&mut self, note: &str) {
        let num = |name: &str| -> Option<i64> {
            let (_, after) = note.split_once(name)?;
            after.split([',', ' ']).next()?.parse().ok()
        };
        let (Some(sig_ms), Some(reference), Some(extreme)) =
            (num("sig_ms: "), num("reference: "), num("extreme: "))
        else {
            return;
        };
        self.blows.push(Blow {
            sig_ms,
            long: note.contains("side: Long"),
            reference,
            extreme,
        });
    }

    /// The price at which the bot closes a lot that went against it: the bot's own rule on its own note of the blow.
    pub fn stop(&self, lot: &Lot) -> Option<f64> {
        if lot.first_px <= 0 {
            return None;
        }
        let near = |b: &&Blow| (b.extreme - lot.first_px).abs();
        let blow = self
            .blows
            .iter()
            .filter(|b| b.sig_ms == lot.send_ms && b.long == lot.long)
            .min_by_key(near)?;
        let side = if lot.long { Side::Long } else { Side::Short };
        let tick = self.ticks.get(&lot.coin).copied().unwrap_or(1).max(1);
        let share = stop_share(blow.reference, blow.extreme);
        let px = stop_order_px(side, lot.first_px, share, tick);
        Some(float(i128::from(px)) / E8)
    }
}

/// An alarm of the bot in a man's words.
fn words(text: &str) -> String {
    const KNOWN: [(&str, &str); 29] = [
        (
            "both lines gone",
            "оборвались обе линии одной группы монет: входы по ней закрыты, пока линия не вернётся",
        ),
        (
            "Stop(",
            "биржа ответила отказом, после которого новые входы закрыты",
        ),
        ("Foreign(", "на счету заявка или сделка не от бота"),
        ("Differs(", "счёт на бирже расходится с учётом бота"),
        (
            "NotOurs",
            "на счету сделки, которых бот не видел: заявки не отправляются",
        ),
        (
            "Leftover(",
            "после запуска на счету осталась монета: бот её не ведёт",
        ),
        ("Unreadable", "ответ биржи не прочитан"),
        (
            "Lost(",
            "оборвалась связь бота с биржей по заявкам или счёту",
        ),
        ("Unsendable(", "заявку не удалось составить"),
        (
            "Fired",
            "сработала страховочная программа: бот больше ничего не отправляет",
        ),
        ("Fenced", "бот зависал или пропала страховочная программа"),
        ("Disk", "не записалось состояние бота на диск"),
        ("Clock", "часы биржи известны неточно"),
        ("Spilt", "переполнен внутренний учёт бота"),
        ("Unguarded(", "биржа не приняла страховочный стоп"),
        ("Mode(", "плечо или режим маржи не те: по монете входов нет"),
        ("Uncounted(", "биржа не приняла таймер отмены заявки"),
        (
            "Blind",
            "после перезапуска биржа не прислала списки: позиции закрыты по записи бота",
        ),
        ("Paused", "биржа просит подождать: запросы остановлены"),
        (
            "what: Refused",
            "биржа трижды отклонила снятие или закрытие",
        ),
        ("what: Silent", "биржа не отвечает о заявке"),
        (
            "what: Stranger",
            "пришёл ответ о заявке, которой бот не ведёт",
        ),
        (
            "what: Orphan",
            "пришли монеты от заявки, которой бот не ведёт",
        ),
        (
            "what: Extra",
            "на счету монет больше, чем в учёте: лишнее продаётся по рынку",
        ),
        ("what: Missing", "на счету монет меньше, чем в учёте"),
        ("what: Mismatch", "биржа и бот расходятся по заявке"),
        (
            "no word on any connection",
            "биржа молчит по всем соединениям, бот переподключается",
        ),
        (
            "the delay line is full",
            "очередь сделок ленты переполнилась",
        ),
        ("hole", "потерян кусок ленты"),
    ];
    KNOWN
        .iter()
        .find(|k| text.starts_with(k.0) || (k.0.contains(' ') && text.contains(k.0)))
        .map_or_else(|| format!("бот пишет: {text}"), |k| k.1.to_string())
}
