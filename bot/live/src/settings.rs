//! The settings of `live`: one `key value` a line. Anything missing, doubled, unknown or out of bounds is a refusal before the first
//! connection.

use crate::address::{Address, Host};
use alpha_bot::size;
use alpha_bot::types::{OwnStop, Usd, E8};
use alpha_bot_hands::crowd::CROWD_CEILING;
use alpha_bot_hands::dummy::CEILING;
use alpha_bot_hands::trigger::CEILING as TRIGGER_CEILING;
use rustls::ClientConfig;
use std::path::PathBuf;
use std::sync::Arc;

/// No setting may ask for more, per order or out at once.
pub const CEILING_USD: i64 = 500;
/// The most a flat order may be: it goes by no stop, no brake and no launch line (`size.rs`), so it stays small.
pub const FLAT_USD: i64 = 20;
/// An exchange's time is taken only from a request answered faster than this, when the file does not say.
pub const CLOCK_RTT_MS: i64 = 5;
/// An order's dollars when the file does not say.
pub const ORDER_USD: i64 = 20;
/// The exchange's smallest order.
const LEAST_USD: i64 = 5;

/// The flag without which an address that is not this machine's is refused.
pub const REAL_FLAG: &str = "--send-orders-to-the-real-exchange";

/// The furthest `own_stop_out`, bps. The widest level of a lot is 5 % (9.1), so a stop stood out never reaches the spare stop.
pub const OWN_OUT_MAX: u32 = 300;
const _: () = assert!(500 + OWN_OUT_MAX < alpha_bot_hands::stops::STOP_BPS);

/// `lines`: how the feed's connections share the coins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lines {
    /// Every connection of `--conns` carries our coins (absent, or `lines ours`).
    #[default]
    Ours,
    /// The first of them every contract, the others ours.
    FullOurs,
    /// `lines split 2 | 4`: our coins in that many groups, each on two connections of its own.
    Split(u8),
    /// `lines split 2+ours | 4+ours`: the same, and one more connection that carries all our coins.
    SplitOurs(u8),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub order_usd: i64,
    pub max_out_usd: i64,
    pub api: Host,
    pub stream: Host,
    pub rest: Host,
    pub archive: Host,
    /// The safety program's socket.
    pub guard: PathBuf,
    /// The one certificate to trust instead of the public ones: a made exchange.
    pub root_cert: Option<PathBuf>,
    /// Dummy orders a UTC day at most (`dummies.md`); 0 = the key is absent, none.
    pub dummies: u32,
    /// Crowd dummies a UTC day at most (`dummies.md`); 0 = the key is absent, none.
    pub crowd_dummies: u32,
    /// Trigger dummies a UTC day at most (`dummies.md`); 0 = the key is absent, none.
    pub trigger_dummies: u32,
    /// `own_stop market|limit`: every lot's stop lies on the exchange from its entry on (`mechanics.md`). Absent or `off` = the
    /// bot sells at the level itself.
    pub own_stop: Option<OwnStop>,
    /// `own_stop_out <bps>`, 0 - [`OWN_OUT_MAX`]: the exchange's stop stands that far beyond the lot's level and the bot's own sale
    /// goes at the level; 0 or absent = it stands at the level.
    pub own_stop_out: u32,
    /// `size rule`: the step's deposit; `None` = `size flat`.
    pub deposit_usd: Option<i64>,
    /// Live: the longest round trip an offset of the clock is taken from, ms.
    pub clock_rtt_ms: i64,
    /// The living list of left-out coins (В-409); without it the program's own names alone are left out.
    pub quiet_list: Option<PathBuf>,
    pub lines: Lines,
}

fn host(value: &str) -> Option<Host> {
    let (name, port) = value.rsplit_once(':')?;
    let port: u16 = port.parse().ok()?;
    (!name.is_empty() && port > 0).then(|| (name.to_string(), port))
}

impl Settings {
    pub fn parse(text: &str) -> Result<Settings, String> {
        const KEYS: [&str; 18] = [
            "order_usd",
            "max_out_usd",
            "api",
            "stream",
            "rest",
            "archive",
            "guard",
            "root_cert",
            "size",
            "deposit_usd",
            "clock_rtt_ms",
            "quiet_list",
            "lines",
            "dummies",
            "trigger_dummies",
            "own_stop",
            "crowd_dummies",
            "own_stop_out",
        ];
        let mut values: [Option<&str>; 18] = [None; 18];
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, value) = line
                .split_once(char::is_whitespace)
                .ok_or_else(|| format!("settings: no value in «{line}»"))?;
            let at = KEYS
                .iter()
                .position(|k| *k == key)
                .ok_or_else(|| format!("settings: unknown key {key}"))?;
            let slot = values.get_mut(at).ok_or("settings")?;
            if slot.replace(value.trim()).is_some() {
                return Err(format!("settings: {key} twice"));
            }
        }
        let [order, max_out, api, stream, rest, archive, guard, root_cert, size, deposit, rtt, quiet, lines, dummies, triggers, own, crowds, out] =
            values;
        let own_stop = match own {
            None | Some("off") => None,
            Some("market") => Some(OwnStop::Market),
            Some("limit") => Some(OwnStop::Limit),
            Some(other) => {
                return Err(format!(
                    "settings: own_stop {other} is neither off, market nor limit"
                ))
            }
        };
        let lines = match lines {
            None | Some("ours") => Lines::Ours,
            Some("full+ours") => Lines::FullOurs,
            Some("split 2") => Lines::Split(2),
            Some("split 4") => Lines::Split(4),
            Some("split 2+ours") => Lines::SplitOurs(2),
            Some("split 4+ours") => Lines::SplitOurs(4),
            Some(other) => {
                return Err(format!(
                    "settings: lines {other} is not ours, full+ours, split 2|4 or split 2|4+ours"
                ))
            }
        };
        let dollars = |key: &str, value: &str| {
            value
                .parse::<i64>()
                .map_err(|_| format!("settings: {key} is not a whole number of dollars"))
        };
        let within = |key: &str, value: i64, least: i64, most: i64| {
            if (least..=most).contains(&value) {
                Ok(value)
            } else {
                Err(format!(
                    "settings: {key} {value} is outside {least} - {most}"
                ))
            }
        };
        let own_stop_out = out.map_or(Ok(0), |v| {
            let v = v
                .parse()
                .map_err(|_| "settings: own_stop_out is not a number".to_string())?;
            within("own_stop_out", v, 0, i64::from(OWN_OUT_MAX))
        })?;
        let own_stop_out = u32::try_from(own_stop_out).map_err(|_| "settings: own_stop_out")?;
        if own_stop_out > 0 && own_stop.is_none() {
            return Err("settings: own_stop_out wants own_stop market or limit".into());
        }
        let (order_usd, max_out_usd, deposit_usd) = match size {
            None | Some("flat") => {
                if deposit.is_some() {
                    return Err("settings: deposit_usd is for size rule".into());
                }
                let order = order.map_or(Ok(ORDER_USD), |v| dollars("order_usd", v))?;
                let order = within("order_usd", order, LEAST_USD, FLAT_USD)?;
                let max_out = max_out.ok_or("settings: max_out_usd is missing")?;
                let max_out = dollars("max_out_usd", max_out)?;
                let max_out = within("max_out_usd", max_out, order, CEILING_USD)?;
                (order, max_out, None)
            }
            Some("rule") => {
                if order.is_some() {
                    return Err("settings: order_usd is for size flat".into());
                }
                let deposit = deposit.ok_or("settings: size rule needs deposit_usd")?;
                let deposit = dollars("deposit_usd", deposit)?;
                let deposit = within("deposit_usd", deposit, FLAT_USD, CEILING_USD)?;
                if let Some(max_out) = max_out {
                    if dollars("max_out_usd", max_out)? != deposit {
                        return Err("settings: with size rule max_out_usd is the deposit".into());
                    }
                }
                (ORDER_USD, deposit, Some(deposit))
            }
            Some(other) => return Err(format!("settings: size {other} is neither flat nor rule")),
        };
        let clock_rtt_ms = rtt.map_or(Ok(CLOCK_RTT_MS), |v| {
            let v = v
                .parse()
                .map_err(|_| "settings: clock_rtt_ms is not a number".to_string())?;
            within("clock_rtt_ms", v, 1, 1_000)
        })?;
        let dummies = dummies.map_or(Ok(0), |v| {
            let v = v
                .parse()
                .map_err(|_| "settings: dummies is not a number".to_string())?;
            within("dummies", v, 1, i64::from(CEILING))
        })?;
        let triggers = triggers.map_or(Ok(0), |v| {
            let v = v
                .parse()
                .map_err(|_| "settings: trigger_dummies is not a number".to_string())?;
            within("trigger_dummies", v, 1, i64::from(TRIGGER_CEILING))
        })?;
        let crowds = crowds.map_or(Ok(0), |v| {
            let v = v
                .parse()
                .map_err(|_| "settings: crowd_dummies is not a number".to_string())?;
            within("crowd_dummies", v, 1, i64::from(CROWD_CEILING))
        })?;
        let address = |key: &str, value: Option<&str>| {
            value
                .and_then(host)
                .ok_or_else(|| format!("settings: {key} is missing or not name:port"))
        };
        Ok(Settings {
            order_usd,
            max_out_usd,
            api: address("api", api)?,
            stream: address("stream", stream)?,
            rest: address("rest", rest)?,
            archive: address("archive", archive)?,
            guard: guard.ok_or("settings: guard is missing")?.into(),
            root_cert: root_cert.map(Into::into),
            deposit_usd,
            clock_rtt_ms,
            quiet_list: quiet.map(Into::into),
            lines,
            own_stop,
            own_stop_out,
            dummies: u32::try_from(dummies).map_err(|_| "settings: dummies")?,
            crowd_dummies: u32::try_from(crowds).map_err(|_| "settings: crowd_dummies")?,
            trigger_dummies: u32::try_from(triggers).map_err(|_| "settings: trigger_dummies")?,
        })
    }

    /// Is any address one that is not this machine's? Orders there need [`REAL_FLAG`].
    pub fn real(&self) -> bool {
        [&self.api, &self.stream, &self.rest, &self.archive]
            .iter()
            .any(|h| h.0 != "127.0.0.1" && h.0 != "localhost")
    }

    pub fn tls(&self) -> Result<Arc<ClientConfig>, String> {
        let Some(path) = &self.root_cert else {
            return crate::http::tls_config().map_err(|e| e.to_string());
        };
        let der = std::fs::read(path).map_err(|e| format!("root_cert: {e}"))?;
        alpha_bot_net::http::tls_trusting(der).map_err(|e| format!("root_cert: {e}"))
    }

    pub fn address(&self, tls: Arc<ClientConfig>) -> Address {
        Address {
            rest: self.rest.clone(),
            stream: self.stream.clone(),
            archive: self.archive.clone(),
            tls,
        }
    }

    /// The core's sizes: every order the flat dollars of the file and no more out than it allows; or the rule of 8.1 with the
    /// brake and the launch line, on the deposit (14, 15).
    pub fn size(&self) -> size::Settings {
        match self.deposit_usd {
            None => sizes(self.order_usd, self.max_out_usd),
            Some(deposit) => {
                let usd: Usd = deposit * E8;
                let whole = size::Settings::default();
                size::Settings {
                    flat: None,
                    max: usd,
                    small: whole.small.min(usd),
                    room: usd,
                    deposit: usd,
                    ..whole
                }
            }
        }
    }
}

pub fn sizes(order_usd: i64, max_out_usd: i64) -> size::Settings {
    let usd = |d: i64| -> Usd { d * E8 };
    let whole = size::Settings::default();
    size::Settings {
        flat: Some(usd(order_usd)),
        max: usd(order_usd),
        small: whole.small.min(usd(order_usd)),
        room: usd(max_out_usd),
        ..whole
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHOLE: &str = "max_out_usd 100\napi 127.0.0.1:1\nstream 127.0.0.1:1\nrest 127.0.0.1:1\narchive 127.0.0.1:1\nguard /tmp/g\n";

    #[test]
    fn a_flat_500_cannot_start() {
        for size in ["", "size flat\n"] {
            let text = format!(
                "{size}order_usd 500\n{}",
                WHOLE.replace("max_out_usd 100", "max_out_usd 500")
            );
            let refused = Settings::parse(&text).unwrap_err();
            assert_eq!(refused, "settings: order_usd 500 is outside 5 - 20");
        }
    }

    #[test]
    fn size_rule_goes_by_the_deposit() {
        let base = WHOLE.replace("max_out_usd 100\n", "");
        let parse = |lines: &str| Settings::parse(&format!("{base}{lines}"));
        let s = parse("size rule\ndeposit_usd 250\n").unwrap();
        let size = s.size();
        assert_eq!((size.flat, s.max_out_usd), (None, 250));
        assert_eq!(
            (size.max, size.room, size.deposit),
            (250 * E8, 250 * E8, 250 * E8)
        );
        assert!(parse("size rule\n").is_err(), "no deposit");
        assert!(parse("size rule\ndeposit_usd 501\n").is_err());
        assert!(parse("size rule\ndeposit_usd 250\norder_usd 20\n").is_err());
        assert!(parse("size rule\ndeposit_usd 250\nmax_out_usd 500\n").is_err());
        assert!(parse("size rule\ndeposit_usd 250\nmax_out_usd 250\n").is_ok());
    }

    #[test]
    fn whole_or_refused() {
        let s = Settings::parse(WHOLE).unwrap();
        assert_eq!((s.order_usd, s.max_out_usd, s.real()), (20, 100, false));
        assert_eq!(s.size().flat, Some(20 * E8));
        assert_eq!(s.size().room, 100 * E8);
        let with = |line: &str| Settings::parse(&format!("{WHOLE}{line}\n"));
        assert!(with("order_usd 501").is_err());
        assert!(with("order_usd 4").is_err());
        assert!(with("order_usd 200").is_err());
        assert!(with("order_usd 21").is_err(), "a flat order stays small");
        assert!(with("deposit_usd 100").is_err(), "for size rule only");
        assert!(with("size big").is_err());
        assert!(with("order_usd many").is_err());
        assert!(with("max_out_usd 100").is_err(), "twice");
        assert!(with("leverage 20").is_err());
        let lines = |l: &str| with(l).map(|s| s.lines);
        assert_eq!(
            (s.lines, lines("lines ours")),
            (Lines::Ours, Ok(Lines::Ours))
        );
        assert_eq!(lines("lines full+ours"), Ok(Lines::FullOurs));
        assert_eq!(lines("lines split 2"), Ok(Lines::Split(2)));
        assert_eq!(lines("lines split 4"), Ok(Lines::Split(4)));
        assert_eq!(lines("lines split 2+ours"), Ok(Lines::SplitOurs(2)));
        assert_eq!(lines("lines split 4+ours"), Ok(Lines::SplitOurs(4)));
        for bad in [
            "lines all",
            "lines split",
            "lines split 1",
            "lines split 3",
            "lines split 8",
            "lines split 3+ours",
            "lines split+ours",
            "lines split 2+full",
            "lines ours+split 2",
        ] {
            assert!(with(bad).is_err(), "{bad}");
        }
        assert_eq!(s.dummies, 0);
        assert_eq!(with("dummies 300").unwrap().dummies, 300);
        assert!(with("dummies 301").is_err());
        assert!(with("dummies 0").is_err());
        assert!(with("dummies many").is_err());
        assert_eq!(s.own_stop, None);
        assert_eq!(with("own_stop off").unwrap().own_stop, None);
        assert_eq!(
            with("own_stop market").unwrap().own_stop,
            Some(OwnStop::Market)
        );
        assert_eq!(
            with("own_stop limit").unwrap().own_stop,
            Some(OwnStop::Limit)
        );
        assert!(with("own_stop on").is_err());
        assert_eq!(s.trigger_dummies, 0);
        assert_eq!(with("trigger_dummies 200").unwrap().trigger_dummies, 200);
        assert!(with("trigger_dummies 201").is_err());
        assert!(with("trigger_dummies 0").is_err());
        assert_eq!(s.crowd_dummies, 0);
        assert_eq!(with("crowd_dummies 200").unwrap().crowd_dummies, 200);
        assert!(with("crowd_dummies 201").is_err() && with("crowd_dummies 0").is_err());
        assert!(Settings::parse(&WHOLE.replace("max_out_usd 100", "max_out_usd 501")).is_err());
        for line in WHOLE.lines() {
            assert!(Settings::parse(&WHOLE.replace(line, "")).is_err(), "{line}");
        }
        let real = WHOLE.replace("api 127.0.0.1:1", "api ws-fapi.binance.com:443");
        assert!(Settings::parse(&real).unwrap().real());
    }
}
