//! `prepare` (16A.26, `first-day.md`): hedge mode on, then cross margin and 10x (or the coin's maximum where lower) on every traded
//! coin, one request at a time. It changes settings of the account and sends no order.

use alpha_bot_hands::LEVERAGE;
use alpha_bot_wire::{recover, Symbol, Writer};
use serde_json::Value;

use crate::drill::Around;

/// Between two changes: five a second, a fifth of the exchange's weight of a minute at the most.
pub const PACE_MS: u64 = 200;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Done {
    pub changed: u32,
    pub refused: u32,
    /// Coins already as they should be.
    pub right: u32,
}

pub struct Prepare<'a> {
    pub around: &'a mut dyn Around,
    pub writer: &'a Writer,
    /// The exchange's time.
    pub now_ms: &'a dyn Fn() -> u64,
    pub pace: &'a mut dyn FnMut(),
    pub say: &'a mut dyn FnMut(String),
}

impl Prepare<'_> {
    /// The status and the body of one signed request.
    fn ask(
        &mut self,
        post: bool,
        write: impl FnOnce(&Writer, u64, &mut Vec<u8>),
    ) -> Result<(u16, Value), String> {
        let mut out = Vec::new();
        write(self.writer, (self.now_ms)(), &mut out);
        let path = String::from_utf8(out).map_err(|e| e.to_string())?;
        let name = path.split('?').next().unwrap_or(&path);
        let (status, body) = if post {
            self.around.post(&path)
        } else {
            self.around.get(&path)
        }
        .map_err(|e| format!("{name}: {e}"))?;
        // the limits: nothing more is asked
        if status == 429 || status == 418 {
            return Err(format!("{name}: the exchange's limit ({status}), stopped"));
        }
        let body = serde_json::from_slice(&body).map_err(|e| format!("{name} {status}: {e}"))?;
        Ok((status, body))
    }

    fn list(
        &mut self,
        what: &str,
        write: fn(&Writer, u64, &mut Vec<u8>),
    ) -> Result<Vec<Value>, String> {
        match self.ask(false, write)? {
            (200, Value::Array(rows)) => Ok(rows),
            (status, body) => Err(format!("{what} answered {status}: {body}")),
        }
    }

    /// One change: said, counted, paced. `same` is the exchange's code for "it is so already".
    fn change(
        &mut self,
        done: &mut Done,
        what: &str,
        same: i64,
        write: impl FnOnce(&Writer, u64, &mut Vec<u8>),
    ) -> Result<bool, String> {
        let (status, body) = self.ask(true, write)?;
        (self.pace)();
        let ok = status == 200 || body["code"].as_i64() == Some(same);
        if ok {
            (self.say)(what.to_string());
        } else {
            done.refused += 1;
            (self.say)(format!("REFUSED {what}: {status} {body}"));
        }
        Ok(ok)
    }

    /// `coins`: the traded ones.
    pub fn run(&mut self, coins: &[&str]) -> Result<Done, String> {
        let mut done = Done::default();
        let (status, mode) = self.ask(false, recover::position_side)?;
        let hedge = mode["dualSidePosition"]
            .as_bool()
            .ok_or_else(|| format!("the position mode: {status} {mode}"))?;
        // without it nothing below is of use
        if !hedge && !self.change(&mut done, "hedge mode on", -4059, recover::hedge_mode)? {
            return Err("hedge mode was refused".into());
        }
        let config = self.list("symbolConfig", recover::symbol_config)?;
        let brackets = self.list("leverageBracket", recover::leverage_brackets)?;
        let of = |rows: &[Value], name: &str| -> Value {
            let row = rows.iter().find(|r| r["symbol"].as_str() == Some(name));
            row.cloned().unwrap_or(Value::Null)
        };
        for &name in coins {
            let Some(symbol) = Symbol::new(name.as_bytes()) else {
                continue;
            };
            let row = of(&config, name);
            let most = of(&brackets, name)["brackets"]
                .as_array()
                .and_then(|all| {
                    all.iter()
                        .filter_map(|b| b["initialLeverage"].as_i64())
                        .max()
                })
                .map_or(LEVERAGE, |max| max.min(LEVERAGE));
            let cross = row["marginType"].as_str() == Some("CROSSED");
            let leverage = row["leverage"].as_i64();
            if cross && leverage == Some(most) {
                done.right += 1;
                continue;
            }
            let mut ok = true;
            if !cross {
                let what = format!("{name}: margin cross");
                ok &= self.change(&mut done, &what, -4046, |w, ms, out| {
                    recover::margin_cross(w, &symbol, ms, out);
                })?;
            }
            if leverage != Some(most) {
                let was = leverage.map_or("?".into(), |l| l.to_string());
                let what = format!("{name}: leverage {was} -> {most}");
                ok &= self.change(&mut done, &what, 0, |w, ms, out| {
                    recover::set_leverage(w, &symbol, most.unsigned_abs(), ms, out);
                })?;
            }
            done.changed += u32::from(ok);
        }
        Ok(done)
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use alpha_bot_wire::sign::{Account, Key};

    use super::*;

    /// A made account: what it answers, what was posted.
    struct Made {
        hedge: bool,
        /// The answer of a leverage change of this coin, if not 200.
        refuse: &'static str,
        status: u16,
        posts: Vec<String>,
    }

    impl Around for Made {
        fn idle(&mut self, _fds: &mut Vec<libc::pollfd>) {}

        fn get(&mut self, path: &str) -> io::Result<(u16, Vec<u8>)> {
            let body = match path.split('?').next().unwrap_or(path) {
                "/fapi/v1/positionSide/dual" => format!(r#"{{"dualSidePosition":{}}}"#, self.hedge),
                "/fapi/v1/symbolConfig" => r#"[
                    {"symbol":"AUSDT","marginType":"CROSSED","leverage":10},
                    {"symbol":"BUSDT","marginType":"ISOLATED","leverage":20},
                    {"symbol":"CUSDT","marginType":"CROSSED","leverage":5},
                    {"symbol":"DUSDT","marginType":"CROSSED","leverage":20}]"#
                    .into(),
                "/fapi/v1/leverageBracket" => r#"[
                    {"symbol":"AUSDT","brackets":[{"initialLeverage":125}]},
                    {"symbol":"CUSDT","brackets":[{"initialLeverage":5},{"initialLeverage":2}]}]"#
                    .into(),
                other => panic!("{other}"),
            };
            Ok((200, body.into_bytes()))
        }

        fn delete(&mut self, path: &str) -> io::Result<(u16, Vec<u8>)> {
            panic!("{path}");
        }

        fn post(&mut self, path: &str) -> io::Result<(u16, Vec<u8>)> {
            assert!(!path.contains("order"), "{path}");
            let at = path.find("recvWindow=").or_else(|| path.find("timestamp="));
            let what = path.get(..at.unwrap_or(path.len())).unwrap_or(path);
            self.posts.push(what.to_string());
            if !self.refuse.is_empty() && what.contains(self.refuse) {
                return Ok((self.status, br#"{"code":-4161,"msg":"no"}"#.to_vec()));
            }
            Ok((200, b"{}".to_vec()))
        }
    }

    fn run(made: &mut Made) -> (Result<Done, String>, u32, Vec<String>) {
        let mut der = vec![
            0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22,
            0x04, 0x20,
        ];
        der.extend([7; 32]);
        let key = Key::ed25519_pkcs8(&der).expect("a key");
        let writer = Writer::new(
            1,
            Account::new(b"MADEUPKEY", key, true).expect("an account"),
        );
        let (mut paced, mut said) = (0, Vec::new());
        let done = Prepare {
            around: made,
            writer: &writer,
            now_ms: &|| 1,
            pace: &mut || paced += 1,
            say: &mut |line| said.push(line),
        }
        .run(&["AUSDT", "BUSDT", "CUSDT", "DUSDT"]);
        (done, paced, said)
    }

    #[test]
    fn prepare_changes_only_what_differs_and_sends_no_order() {
        let mut made = Made {
            hedge: false,
            refuse: "symbol=DUSDT",
            status: 400,
            posts: Vec::new(),
        };
        let (done, paced, said) = run(&mut made);
        let want = Done {
            changed: 1,
            refused: 1,
            right: 2,
        };
        assert_eq!(done, Ok(want), "{said:?}");
        assert_eq!(
            made.posts,
            [
                "/fapi/v1/positionSide/dual?dualSidePosition=true&",
                "/fapi/v1/marginType?marginType=CROSSED&symbol=BUSDT&",
                "/fapi/v1/leverage?leverage=10&symbol=BUSDT&",
                "/fapi/v1/leverage?leverage=10&symbol=DUSDT&",
            ]
        );
        assert_eq!(paced, 4);
        assert!(said.iter().any(|l| l.starts_with("REFUSED DUSDT")));
    }

    #[test]
    fn prepare_stops_at_the_exchanges_limit() {
        let mut made = Made {
            hedge: true,
            refuse: "symbol=BUSDT",
            status: 429,
            posts: Vec::new(),
        };
        let (done, _, _) = run(&mut made);
        assert!(done.is_err_and(|e| e.contains("429")));
        assert_eq!(made.posts.len(), 1);
    }
}
