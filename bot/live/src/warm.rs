//! What the bot needs of the past before it may send (spec 1.1, 1.6, 16A.3 - 4): the exchange's steps, yesterday's price step and
//! the closes of the last 240 minutes. Yesterday's step is the bot's own count ([`crate::steps`]); at a first start, or for a day
//! not counted whole, it is read from the exchange's public daily archive of aggregate trades (what the backtest counts) when the
//! day is out. The closes come from the public one-minute candles. The 1 040 s of bars the core warms on live prints. No key.

use crate::address::Address;
use crate::clock::{date_of_day, now_ns, DAY_MS};
use crate::engine::{Cmd, Shared};
use crate::http::Client;
use crate::parse::fixed;
use crate::slow::Contract;
use crate::steps;
use alpha_bot::coin::{Rules, StepCount};
use alpha_bot::types::{Coin, Px};
use std::collections::HashMap;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::SyncSender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Candles asked for: 240 whole minutes and the one under way. Weight 2 of the 2 400 a minute.
const CANDLES: usize = 241;
/// Between two candle requests: 1 200 weight a minute, half of the allowance.
const PACE: Duration = Duration::from_millis(100);
const ARCHIVE_THREADS: usize = 4;
/// A missing step of yesterday is asked for again this often.
const ASK_AGAIN: Duration = Duration::from_secs(600);

/// A symbol as it stands in a URL.
fn encoded(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b == b'_' {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// The price of the second column; the header line has no number.
fn count_line(count: &mut StepCount, line: &[u8]) {
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    if let Some(px) = line
        .split(|&b| b == b',')
        .nth(1)
        .and_then(|p| fixed(p, &mut 0))
    {
        count.print(px);
    }
}

/// Prices of the second column, in file order.
pub fn step_of_csv(csv: &str) -> Option<Px> {
    let mut count = StepCount::default();
    for line in csv.lines() {
        count_line(&mut count, line.as_bytes());
    }
    count.finish()
}

/// The same of a day's zip, unpacked as a stream (the packed file is all that is held); a cut or wrong file counts nothing.
pub fn step_of_zip(zip: &[u8]) -> io::Result<Option<Px>> {
    let mut count = StepCount::default();
    crate::zip::lines(zip, |line| count_line(&mut count, line))?;
    Ok(count.finish())
}

/// `(open time, close)` of the minutes that are over at `now_ms`; 0 = a minute with no trade (the candle repeats the close
/// before it).
pub fn closes_of(body: &[u8], now_ms: i64) -> io::Result<Vec<(i64, Px)>> {
    let v: serde_json::Value = serde_json::from_slice(body)?;
    Ok(v.as_array()
        .ok_or_else(|| io::Error::other("candles are not a list"))?
        .iter()
        .filter_map(|k| {
            let (open, end) = (k[0].as_i64()?, k[6].as_i64()?);
            let close = fixed(k[4].as_str()?.as_bytes(), &mut 0)?;
            let traded = k[8].as_u64() != Some(0);
            (end < now_ms).then_some((open, if traded { close } else { 0 }))
        })
        .collect())
}

/// Yesterday's steps of the coins from the archive, read in the order given; a coin whose file is not there is left out.
fn from_archive(
    address: &Address,
    wanted: &[String],
    day: i64,
    threads: usize,
) -> Vec<(String, Px)> {
    let next = AtomicUsize::new(0);
    let date = date_of_day(day);
    let one = |client: &mut Option<Client>, name: &str| -> io::Result<Option<Px>> {
        if client.is_none() {
            *client = Some(address.archive()?);
        }
        let Some(c) = client.as_mut() else {
            return Ok(None);
        };
        let s = encoded(name);
        let (status, body) = c.get(&format!(
            "/data/futures/um/daily/aggTrades/{s}/{s}-aggTrades-{date}.zip"
        ))?;
        if status != 200 {
            return Ok(None);
        }
        step_of_zip(&body)
    };
    std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut client = None;
                    let mut got = Vec::new();
                    while let Some(name) = wanted.get(next.fetch_add(1, Relaxed)) {
                        match one(&mut client, name) {
                            Ok(Some(step)) => got.push((name.clone(), step)),
                            Ok(None) => {}
                            Err(e) => {
                                eprintln!("archive {name} {date}: {e}");
                                client = None;
                            }
                        }
                    }
                    got
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().unwrap_or_default())
            .collect()
    })
}

pub struct Warm {
    pub address: Address,
    /// The coin table in the order of the indexes; a new reading of `exchangeInfo` changes it.
    pub contracts: Arc<Mutex<Vec<Contract>>>,
    pub dir: PathBuf,
    pub shared: Arc<Shared>,
    pub cmds: SyncSender<Cmd>,
    /// Yesterday's step missing: the step of the day before stands, never finer than the tick now, until yesterday's is out
    /// (16A.3); off by `--no-old-step`: no trade.
    pub old_step: bool,
}

/// How far the past was had.
#[derive(Clone, Copy, Debug, Default)]
pub struct Warmed {
    pub coins: usize,
    pub with_step: usize,
    pub from_archive: usize,
    pub with_closes: usize,
    /// Coins that stand on the step of the day before yesterday.
    pub old_step: usize,
}

/// What a reading of the steps gave.
#[derive(Clone, Copy, Debug, Default)]
pub struct Steps {
    /// The day whose steps were wanted.
    pub day: i64,
    pub have: usize,
    pub fetched: usize,
    pub old: usize,
    /// Coins that could trade today, the left-out ones aside, and lack yesterday's step.
    pub missing: usize,
}

/// Could the coin trade on the day after `day`, its step aside? A crypto perpetual in USDT, trading, with no settlement date,
/// under a name the order's requests carry, and first traded no later than `day` began (16A.3, 16A.4).
pub fn tradable(c: &Contract, day: i64) -> bool {
    !c.out && stepped(c, day)
}

/// The same, the living list aside: a left-out coin's step is read with the others, so that one that wakes is traded without a
/// download of its day in the middle of its burst.
fn stepped(c: &Contract, day: i64) -> bool {
    c.trading
        && c.crypto
        && c.onboard_ms <= day * DAY_MS
        && alpha_bot_wire::Symbol::new(c.name.as_bytes()).is_some()
}

/// The coins whose step of `day` is to be had and is not in `have`, the left-out ones last: nothing waits for theirs.
fn unstepped<'a>(contracts: &'a [Contract], day: i64, have: &HashMap<String, Px>) -> Vec<&'a str> {
    let mut lack: Vec<&Contract> = contracts
        .iter()
        .filter(|c| stepped(c, day) && !have.contains_key(&c.name))
        .collect();
    lack.sort_by_key(|c| c.out);
    lack.iter().map(|c| c.name.as_str()).collect()
}

/// How many coins that could trade lack their step of `day`: those alone make the archive be asked again.
fn awaited(contracts: &[Contract], day: i64, have: &HashMap<String, Px>) -> usize {
    contracts
        .iter()
        .filter(|c| tradable(c, day) && !have.contains_key(&c.name))
        .count()
}

impl Warm {
    fn now_ms(&self) -> i64 {
        (now_ns() + self.shared.offset_ns.load(Relaxed)) / 1_000_000
    }

    fn contracts(&self) -> io::Result<Vec<Contract>> {
        self.contracts
            .lock()
            .map(|c| c.clone())
            .map_err(|_| io::Error::other("the coin table is lost"))
    }

    /// The saved steps of `day` and what the archive adds for `names`; how many it added.
    fn day_steps(
        &self,
        day: i64,
        names: &[&str],
        threads: usize,
    ) -> io::Result<(HashMap<String, Px>, usize)> {
        let mut have: HashMap<String, Px> = steps::load(&self.dir, day)?.into_iter().collect();
        let wanted: Vec<String> = names
            .iter()
            .filter(|&&n| !have.contains_key(n))
            .map(|&n| n.to_string())
            .collect();
        let got = from_archive(&self.address, &wanted, day, threads);
        let fetched = got.len();
        have.extend(got);
        if fetched > 0 {
            let mut all: Vec<(String, Px)> = have.iter().map(|(n, s)| (n.clone(), *s)).collect();
            all.sort();
            steps::save(&self.dir, day, &all)?;
        }
        Ok((have, fetched))
    }

    /// Yesterday's steps: the file, then the archive for what it lacks; and the rules to the core. `threads` read the archive:
    /// [`ARCHIVE_THREADS`] at the start, one while the bot trades.
    fn steps(&self, threads: usize) -> io::Result<Steps> {
        let day = self.now_ms().div_euclid(DAY_MS) - 1;
        let contracts = self.contracts()?;
        let (have, fetched) =
            self.day_steps(day, &unstepped(&contracts, day, &HashMap::new()), threads)?;
        let lacking = unstepped(&contracts, day, &have);
        let older = if self.old_step && !lacking.is_empty() {
            self.day_steps(day - 1, &lacking, threads)?.0
        } else {
            HashMap::new()
        };
        let mut old = 0;
        for (i, c) in contracts.iter().enumerate() {
            let fresh = have.get(&c.name).copied();
            // a coin the exchange has made coarser since is judged by the coarse grid at once
            let step = fresh.or_else(|| older.get(&c.name).map(|&s| s.max(c.tick)));
            let is_old = fresh.is_none() && step.is_some() && tradable(c, day);
            old += usize::from(is_old);
            let mut rules = Rules::new(c.tick, c.lot, c.min_usd, tradable(c, day), false, step);
            rules.foreign = !c.crypto;
            let coin = Coin(u16::try_from(i).map_err(io::Error::other)?);
            let cmd = Cmd::Rules {
                coin,
                rules,
                old: is_old,
            };
            if self.cmds.send(cmd).is_err() {
                break;
            }
        }
        Ok(Steps {
            day,
            have: have.len(),
            fetched,
            old,
            missing: awaited(&contracts, day, &have),
        })
    }

    /// The 240 closes of the coins of `only`, in its order, or of every coin; how many coins had any.
    pub fn closes(&self, only: Option<&[u16]>) -> usize {
        let mut client: Option<Client> = None;
        let mut had = 0;
        let contracts = self.contracts().unwrap_or_default();
        let every = || (0..u16::MAX).take(contracts.len()).collect();
        let coins: Vec<u16> = only.map_or_else(every, <[u16]>::to_vec);
        for i in coins {
            if self.shared.stop.load(Relaxed) {
                break;
            }
            let Some(c) = contracts.get(usize::from(i)) else {
                continue;
            };
            // what is never traded needs no past
            if !c.crypto || c.out {
                continue;
            }
            let started = Instant::now();
            let got = (|| -> io::Result<(i64, Vec<(i64, Px)>)> {
                if client.is_none() {
                    client = Some(self.address.rest()?);
                }
                let Some(cl) = client.as_mut() else {
                    return Ok((0, Vec::new()));
                };
                let body = cl.ok(&format!(
                    "/fapi/v1/klines?symbol={}&interval=1m&limit={CANDLES}",
                    encoded(&c.name)
                ))?;
                let now_ms = self.now_ms();
                Ok((now_ms, closes_of(&body, now_ms)?))
            })();
            match got {
                Ok((now_ms, closes)) if !closes.is_empty() => {
                    had += 1;
                    let coin = Coin(i);
                    let cmd = Cmd::Closes {
                        coin,
                        now_ms,
                        closes,
                    };
                    if self.cmds.send(cmd).is_err() {
                        break;
                    }
                }
                Err(e) => {
                    eprintln!("candles {}: {e}", c.name);
                    client = None;
                }
                _ => {}
            }
            std::thread::sleep(PACE.saturating_sub(started.elapsed()));
        }
        had
    }

    pub fn all(&self) -> io::Result<(Warmed, Steps)> {
        let with_closes = self.closes(None);
        let steps = self.steps(ARCHIVE_THREADS)?;
        let warmed = Warmed {
            coins: self.contracts()?.len(),
            with_step: steps.have,
            from_archive: steps.fetched,
            with_closes,
            old_step: steps.old,
        };
        Ok((warmed, steps))
    }

    /// The first thread is told only when the whole of it is in.
    fn given(&self) -> io::Result<(Warmed, Steps)> {
        let w = self.all()?;
        let _ = self.cmds.send(Cmd::PastIn);
        Ok(w)
    }

    /// At the start, and again: after each midnight, every 10 minutes while a step of yesterday is missing, when
    /// `exchangeInfo` has changed; the 240 closes also after each silence (16A.13: the core has dropped them).
    pub fn run(self) {
        let started = Instant::now();
        let mut seen = self.shared.listed.load(Relaxed);
        // a failed first reading is asked again like a missing step
        let mut last = Steps {
            day: self.now_ms().div_euclid(DAY_MS) - 1,
            missing: 1,
            ..Steps::default()
        };
        match self.given() {
            Ok((w, steps)) => {
                eprintln!("warm-up in {:.0} s: {w:?}", started.elapsed().as_secs_f64());
                last = steps;
            }
            Err(e) => eprintln!("warm-up: {e}"),
        }
        let mut asked = Instant::now();
        while !self.shared.stop.load(Relaxed) {
            std::thread::sleep(Duration::from_secs(1));
            let wanted: Vec<u16> = self
                .shared
                .wanted
                .lock()
                .map(|mut w| w.drain(..).collect())
                .unwrap_or_default();
            if !wanted.is_empty() {
                let started = Instant::now();
                let had = self.closes(Some(&wanted));
                eprintln!(
                    "the closes again after a silence or a hole: {had} of {} coins in {:.0} s",
                    wanted.len(),
                    started.elapsed().as_secs_f64()
                );
            }
            let now = self.now_ms();
            // A minute for the disk thread to write what it counted.
            let turned = now.div_euclid(DAY_MS) - 1 > last.day && now % DAY_MS > 60_000;
            let again = last.missing > 0 && asked.elapsed() > ASK_AGAIN;
            let listed = self.shared.listed.load(Relaxed);
            if turned || again || listed != seen {
                (seen, asked) = (listed, Instant::now());
                match self.steps(1) {
                    Ok(s) => {
                        eprintln!("steps: {s:?}");
                        last = s;
                    }
                    Err(e) => eprintln!("steps: {e}"),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rules `steps()` gives two coins at day `D`, with the file of D-2 alone saved and no archive to ask.
    fn told(old_step: bool, dir: &str) -> Vec<(u16, Rules, bool)> {
        let dir = std::env::temp_dir().join(format!("alpha-warm-{}-{dir}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let shared = Arc::new(Shared::default());
        let day = (now_ns() / 1_000_000).div_euclid(DAY_MS) - 1;
        // AUSDT's tick is finer than its step of D-2, BUSDT's has been made coarser than it
        let older = [("AUSDT".to_string(), 50_000), ("BUSDT".to_string(), 10_000)];
        steps::save(&dir, day - 1, &older).unwrap();
        let body = br#"{"symbols":[
            {"symbol":"AUSDT","contractType":"PERPETUAL","underlyingType":"COIN","quoteAsset":"USDT","status":"TRADING","deliveryDate":4133404800000,"onboardDate":0,"filters":[{"filterType":"PRICE_FILTER","tickSize":"0.00010"},{"filterType":"LOT_SIZE","stepSize":"1"}]},
            {"symbol":"BUSDT","contractType":"PERPETUAL","underlyingType":"COIN","quoteAsset":"USDT","status":"TRADING","deliveryDate":4133404800000,"onboardDate":0,"filters":[{"filterType":"PRICE_FILTER","tickSize":"0.00100"},{"filterType":"LOT_SIZE","stepSize":"1"}]}]}"#;
        let mut address = Address::binance().unwrap();
        address.archive = ("127.0.0.1".to_string(), 1);
        let (cmds, rx) = std::sync::mpsc::sync_channel(8);
        let warm = Warm {
            address,
            contracts: Arc::new(Mutex::new(crate::slow::trading(body).unwrap())),
            dir: dir.clone(),
            shared,
            cmds,
            old_step,
        };
        let steps = warm.steps(1).unwrap();
        assert_eq!((steps.have, steps.missing), (0, 2));
        assert_eq!(steps.old, if old_step { 2 } else { 0 });
        drop(warm);
        let _ = std::fs::remove_dir_all(&dir);
        rx.iter()
            .filter_map(|c| match c {
                Cmd::Rules { coin, rules, old } => Some((coin.0, rules, old)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn with_d1_not_out_the_step_of_d2_stands_never_finer_than_the_tick() {
        let got: Vec<(u16, i64, bool, bool)> = told(true, "on")
            .into_iter()
            .map(|(c, r, old)| (c, r.step80, r.traded, old))
            .collect();
        // BUSDT's step of D-2 is 0.0001, its tick now 0.001
        assert_eq!(got, [(0, 50_000, true, true), (1, 100_000, true, true)]);
    }

    #[test]
    fn with_no_old_step_a_missing_d1_is_no_trade() {
        for (_, rules, old) in told(false, "off") {
            assert!(!rules.traded && !old && rules.step80 == 0, "{rules:?}");
        }
    }

    #[test]
    fn a_step_from_the_archives_csv() {
        let mut csv = String::from("agg_trade_id,price,quantity,first_trade_id,last_trade_id,transact_time,is_buyer_maker\n");
        for i in 0..10 {
            csv += &format!("{i},1.2{:03},1,1,1,1,true\n", 345 + 5 * i);
        }
        assert_eq!(step_of_csv(&csv), Some(50_000));
        assert_eq!(step_of_csv("agg_trade_id,price\n"), None);
    }

    #[test]
    fn small_prices_as_the_archive_writes_them() {
        let csv =
            "agg_trade_id,price,quantity\n1,4.475E-4,1\n2,4.476E-4,1\n3,4.475E-4,1\n4,4.477E-4,1\n";
        assert_eq!(step_of_csv(csv), Some(10));
    }

    #[test]
    fn a_coin_first_traded_after_yesterday_began_is_not_traded() {
        let mut c = crate::slow::trading(br#"{"symbols":[{"symbol":"AUSDT","contractType":"PERPETUAL","underlyingType":"COIN","quoteAsset":"USDT","status":"TRADING","deliveryDate":4133404800000,"onboardDate":864000001}]}"#).unwrap().remove(0);
        // yesterday = day 10, which began at 864 000 000 ms
        assert!(!tradable(&c, 10));
        assert!(tradable(&c, 11));
        c.trading = false;
        assert!(!tradable(&c, 11));
    }

    #[test]
    fn left_out_coins_are_read_last_and_not_waited_for() {
        let one = crate::slow::trading(br#"{"symbols":[{"symbol":"AUSDT","contractType":"PERPETUAL","underlyingType":"COIN","quoteAsset":"USDT","status":"TRADING","deliveryDate":4133404800000,"onboardDate":0}]}"#).unwrap().remove(0);
        let coins = [
            ("AUSDT", true),
            ("BUSDT", false),
            ("CUSDT", true),
            ("DUSDT", false),
        ]
        .map(|(name, out)| Contract {
            name: name.into(),
            out,
            ..one.clone()
        });
        let mut have = HashMap::new();
        assert_eq!(
            unstepped(&coins, 10, &have),
            ["BUSDT", "DUSDT", "AUSDT", "CUSDT"]
        );
        assert_eq!(awaited(&coins, 10, &have), 2);
        have.insert("BUSDT".to_string(), 1);
        have.insert("DUSDT".to_string(), 1);
        assert_eq!(unstepped(&coins, 10, &have), ["AUSDT", "CUSDT"]);
        assert_eq!(awaited(&coins, 10, &have), 0);
    }

    #[test]
    fn closes_of_the_minutes_that_are_over() {
        let body =
            br#"[[60000,"1","2","0.5","1.5","9",119999],[120000,"1.5","2","1","1.7","9",179999]]"#;
        assert_eq!(closes_of(body, 150_000).unwrap(), [(60_000, 150_000_000)]);
    }

    #[test]
    fn a_symbol_in_a_url() {
        assert_eq!(encoded("1000PEPEUSDT"), "1000PEPEUSDT");
        assert_eq!(encoded("币USDT"), "%E5%B8%81USDT");
    }
}
