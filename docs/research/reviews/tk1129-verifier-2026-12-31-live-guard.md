# TK-1129 verifier: `bot/live` and `bot/guard`, 31.12.2026

**RETURN `t3/tk1129-live` @ `1e6c678d2d5ce9e346bf1f125c73c9fffaea0bd3`: L1 - L4 block step (a).** `bot/guard` @ `c5dee0ac6`: S1 - S4 block 20 $ orders. CI (GC, Quality) is green on both SHAs.

- **Scope vs owner words:** «надо доебаться»: both modules read whole, 18 tapes, the running unit's files read and not touched. The core was not read again, but for `past_closes`.
- **Speed first:** guard in made time under 1 s, as processes 28 s; feed 20 s; 40 coin-days twice in 31 s, 4 threads.
- Tapes: `kb/task/TK-1129/live-guard-tapes.rs.txt`. All figures are measured unless marked «read».

## 1 - 2. The feed and the past

| # | what happens | where | blocks |
|---|---|---|---|
| **L1** | **The core misses prints and the coin stays trusted.** A gap filled late by the slower connection counts as closed, but its prints are older than the newest and are withheld. Also, for the 2 s before a hole is told, the coin may send. Tape: one connection cut for 2 s, the other 0.9 s behind: 89 of 1 200 prints not given, 0 holes told; a blow with its top at 1.10 is sent as a short on a false extreme of 1.05, with the 16 ms limit too. **Live, 19:42 UTC: 1 359 filled late, 1 327 withheld, 0 coins blinded.** | `engine.rs:280-304`, `334-340` | step (a), 20 $ |
| **L2** | **Two silent connections are never replaced.** The rule needs another one talking. Tape, 20 s: one of two silent: replaced; both, or the only one: nothing asked for. Deaf until the renewal at 22.5 - 23 h, the unit `active`, nobody told. | `engine.rs:480-485` | step (a), 20 $ |
| **L3** | **The record holds no fill of an entry, and no ms or kind of an exit** (`Closed` has ids, coins, price; its time is that of hearing). It cannot be laid beside the replay's `fill` and `exit` rows. | `types.rs` `Note`, `disk.rs:386-389` | step (a) |
| **L4** | **A start by day costs the next morning; a restart in that morning costs the whole day.** At 00:01 all 833 coins lose their step until D-1's archive is out: 07:04 - 08:31 UTC on the last five days. An empty list is saved, and a process started in those hours never asks again (`missing` starts `false`). Safe for money (read; tonight's unit will show it). | `warm.rs:158`, `242` | step (a) |
| L5 | `exchangeInfo` gives rules once, at the start. A contract that stops trading stays «traded» (against 16A.4), a new tick or lot is not seen, a new listing never trades (read). | `warm.rs:123`, `159-166` | 20 $ |
| L6 | Midnight inside the first warm-up (up to 535 s): the list of D-2 stands all day (read). | `warm.rs:241` | neither |
| L7 | A late id of the same ms goes after a newer one (10, 12, 11). Digits past the eighth are cut and not counted. A full ring loses the brake's record until its next change, and the day's step count is not told (read). | `engine.rs:283`, `225-230`, `parse.rs:129` | neither |

**Held:** no print told twice; jumps past the window; `X` other than `MARKET`; too large a number is `Bad`, counted, then a hole; a cut in mid-frame; an unknown name in `SUBSCRIBE` is accepted (tried, public).
**The 240 closes hold:** the running minute is not taken, a gap or a young coin stays blind. They are asked once: under the live silence rule each silence costs still coins 4 h (read).
**For the coordinator:** a coin listed yesterday at noon gets a step from half a day and trades. 16A.3 says no; the replay does the same.

## 3. The dry run beside the replay: reasons `live.md` does not name

1. **Raw prints against aggregates.** 40 coin-days of 14.04, 04.12 and 28.12 through `Dry`: sends 73 / 73, 71 the same (both others BTWUSDT, 2 and 3 ms apart, one with another reference); closed pieces 73 / 66, 53 the same; 254.13 / 256.58 $. A check of code, no trading conclusion.
2. L1, L4 and L5: prints, mornings and coins the replay has.
3. No post-only refusal: the refused list is empty (`core.rs`, `Sim::new`), the replay reads the engine's.
4. Prices on `tickSize`; the replay's on the 80 % step. Market exits at the print; the replay walks the book.
5. A jam over 60 s pushes the clock ahead of its own late prints (`LAG_NS`). With both connections lost, minutes not heard count as minutes without a trade in the 240 closes.

## 4. The guard

| # | what happens | where | blocks |
|---|---|---|---|
| **S1** | **On a full disk it dies at its first word.** `eprintln!` panics when stderr cannot be written. Process with stderr on `/dev/full`, bot killed: guard dead (exit 101), 0 sold; on `/dev/null`: sold. The same full disk stops `bot/live` (`disk.rs`, `run`), so nobody sells. | `main.rs:80` | 20 $ |
| **S2** | **It cannot sell if the list of orders fails.** List 503, positions readable: 0 closes in 60 s. A cancel answered by nothing: 0 closes in 10 min, as the whole round carries one timestamp and the rest is refused for time. | `lib.rs:185-193`, `168` | 20 $ |
| **S3** | **It bans its own address.** 45 weight each 0.5 s = 5 400 a minute of 2 400; over after 26 s, and it goes on after `Flat`. Then 429, and 418 for 2 min to 3 days. A close refused for 26 s may never go. | `lib.rs:17`, `184-200` | 20 $ |
| **S4** | **Started again it knows nothing.** Fired and unsold, then restarted beside a dead bot: 0 closes in 10 min. The bot started again hears `Well` and may trade. `hands.md` names the arming, not this. | `lib.rs:70-83`, `108` | 20 $ |
| S5 | **It sells beside a living bot after a pause.** The interrupted read ends the loop, and silence is judged before the waiting pulses are read. Stopped 3 s by signal: both, 40 of 40 sold; the guard alone, 39 of 40. A VM pause without a signal: not tried. | `main.rs:70-80` | neither: rare, ends flat |
| S6 | Clock +1.1 s between two pulses: fires, bot alive. Clock -10 min: no read for 10 min, `Well` all the while, closes refused for time. | `main.rs:46`, `lib.rs:108-111` | neither |
| S7 | A pulse names 32, open orders first, with repeats: 33 orders on two coins hide a held one, and all is sold. | `pulse.rs:22`, `hands/lib.rs:875-883` | neither |

**Held:** death between a fill and its pulse (it sells by the exchange's list, 1.0 s after the last pulse); two coins and both sides in one round; the same process says `Fired` for good.
**Newer head `2e7e3dc83`, diff read only:** S6's silence and pauses are on the monotonic clock. S1 - S5 stand; its 1 s `recvWindow` makes the second half of S2 easier to meet.

## 5. A dead machine today

The entry's rest (`GTX`) and the take (`GTC`) stand until someone cancels them: no end time. The entry can fill hours later with no stop. Up to 500 $ of coins stay until a man sells: no stop of ours rests there, and after a reboot the guard waits for a pulse. **What would cover the coins:** a `STOP_MARKET` with `closePosition=true` for each held side. [In hedge mode](https://developers.binance.com/docs/derivatives/usds-margined-futures/trade/rest-api/New-Algo-Order) `positionSide` must be sent, `quantity` and `reduceOnly` must not. It goes by `/fapi/v1/algoOrder` ([the old road refuses it, -4120](https://github.com/nautechsystems/nautilus_trader/issues/3287)), weight 0 by that page, one order and one cancel a lot. It must stand farther than our own stop, or it fires at each of them before the limit of 9A; how far, and how many false stops: not counted. The guard's `openOrders` and `allOpenOrders` do not cover such orders. **What would cover the orders:** [`countdownCancelAll`](https://developers.binance.com/docs/derivatives/usds-margined-futures/trade/rest-api/Auto-Cancel-All-Open-Orders), per symbol, weight 10, repeated as a heartbeat: every 5 s = 120 of the 2 400 a minute a coin. It leaves the coins; a false one costs the take. Whether it also removes the algo stop, the pages found do not say: try that first.

**Not checked:** the unit over midnight; a real 429 / 418; the smallest close the exchange takes in hedge mode (under 5 $); a joined bot binary (there is none).
