# Third reading: the guard and the core's wait (TK-1129, verifier, 01.01.2027)

**RETURN `t3/tk1129-hands` @ `7b0787b93f86d3088e1ebdab100820aecb250305`.** G1 - G6 are repaired and hold under other timings. Three new faults, F1 - F3 below, each a few lines to repair; F2 and F3 came with this change. **None blocks (a2) or (b), all three block (d).** CI (GC, Quality) is green on the SHA.

- **Scope vs owner words:** «Проверяй спеку бота нового»: only `d9b832b17..7b0787b93` in `bot/guard`, `bot/src`, `bot/net`, `pulse.rs`, items 1 - 4 of the brief. No key, no request to Binance.
- **Speed first:** made time 54 s, processes 29 s, TLS 43 s, 41 walks of 100 000 lots in two sets of about 2 min, the days on one core beside them.
- Tapes: `kb/task/TK-1129/guard-2-tapes.rs.txt`, part «third reading». Figures are measured in made worlds unless marked «read»; times count from the bot's last pulse.

## 1. G1 - G6, then and now

| # | at `d9b832b17` | now | with other timing |
|---|---|---|---|
| G1 | sold beside a living bot, 3 of 3 | 0 of 3 | **the real hands' process**, below; the socket's bot with gaps 0 - 12 s: 0 of 8 sold |
| G2 | `Flat` with an entry standing | 0 of 24 | cancels, lists, reads failing in 8 ways, 1 - 8 times, roads 10 - 700 ms: 1 920 runs, 0 standing at `Flat`, `Flat` always said |
| G3 | 3.0 - 61 s | 1.0 - 1.3 s | hang, 503, 429 begun at any 25 ms around the firing: 1.6 s at most. One 429 to a close: that coin 2.1 s (was 31 s). 418: 121 s, meant so. Exchange silent 0 - 5 s: 6.8 s |
| G4 | 0 sold | hung disk 0.94 s, slow disk 0.92 s | 4 ms of run in each 300 / 500 / 900 / 1 100: 1.2 / 1.0 / 1.9 / 2.3 s; 10 ms in 2 s: 4.0 s |
| G5 | 0 sold in 60 s | 1.0 s | clock +1.1 s to +1 day, -4 s, -10 min, before, at and after the firing: 40 runs, 1.9 s at most, no close while the bot lives |
| G6 | 60 s, 600 s | 2.0 s, 2.0 s | walk, section 3 |

- Small ones: 33 names no longer fire (held coins first); a restored guard asks 2 lists in its first second (was 15); 20 lots refused: 180 orders in 10 s (was 400); an answer by drops: 1.4 s (was never). **Still so:** a log pipe that nobody reads: 0 sold until it is read; a mark never written and the guard killed too: 0 sold (`hands.md` says it).

**The guard killed by -9 beside the real hands** (core, hands and `Socket` in one process, the guard in another, real clock), away for 0.1, 1, 5 and 30 s, 9 runs with 2 - 3 positions held, 2 with none. **Sold by the guard: 0 of 11. Fenced: never**, the bot's own closes went on. Entries stop within 96 ms, are allowed again 113 - 203 ms after its start; the first went after 0.2 - 0.8 s (one run had no signal). Then the bot stood still for 1.6 s: the new guard fired in 11 of 11. Killed ten times in 15 s: 0 sold. Killed after it had fired: the bot hears `Fired`, 0 entries.

## 2. The promise, worst last close

Answers after 5 ms: 1 lot 1.06 s, 5 lots 1.10 s, 20 lots 1.12 s, 20 on both sides 1.18 s. After 50 ms: 1.20, 1.22, 1.41, 1.67 s. No worse than before but for noise of 0.1 s.
The resting stop fires in the middle: 372 runs, 1.8 s, nothing left. A part sold by another in the middle: 336 runs, 2.5 s, nothing left. An entry fills in the middle: 387 runs, 2.0 s.

## 3. The core

- **Lists failing 60 s and 600 s from the first `-2022`: a stopped lot stays open 8.3 s at worst in both** (polled and stream; 7.3 - 7.4 s in the other two). Before: 65 s and no end. 0 lots over 15 s.
- 8 worlds: 0 broken, worst 7.3, 7.3, 7.4, 8.3 s; with one wrong «unknown» in ten 7.6, 7.6, 7.9, 7.8 s.
- Sold by nobody's order, lists well: 9.3 - 10.6 s, 0 lots over 20 orders. **Lists failing too:** 43 % of the lots send over 20 refused closes (31 - 65 a minute), and one stopped lot in eight waits for the list (66 s, 607 s), because its entry filled after the sale. The same at `3ed09c65f`: not a loss.
- The three days: 1 331 rows, the same as `3ed09c65f`. My older tapes: only two bars of «under 20 orders a minute» are now 30, as `attack.rs` says.

## 4. New faults

| # | what happens | where | repair |
|---|---|---|---|
| **F1** | **The name server is silent: nothing is sold until it answers**, while the guard's own reading line to the exchange works. Silent 60 s: sold at 61 - 62 s; silent only from 0.5 to 3 s: 6.1 s; refusing for 10 s: 10.1 s. A closing line idle for 5 s is made anew and asks the name, with no limit on that wait. One cause can take both: a bot whose line is cut cannot come back without the name, goes silent, and the guard cannot sell either. | `http.rs:89`, `https.rs:19` | keep the last good address and use it at once; ask the name beside it |
| **F2** | **Two standstills of the machine over 1 s with under 100 ms of run between: the guard fires beside a living bot.** 5 of 6 pairs with the real hands (50 ms of run, six times), 0 of 6 with 300 ms; one such standstill alone: 0 of 20. The bot's pulse is read, then the same turn notes the pause and sets `delayed` over it, so the next pause gives no delay. | `lib.rs:350` | set `delayed` only if no pulse came in that turn |
| **F3** | **The time refused is asked again with no pause.** Clock off by over 1 s and `/fapi/v1/time` answering 503 or 429 for 60 s: 2 464 requests, weight 4 900 - 6 000 a minute against 2 400, so a ban; `Retry-After` is not kept. | `lib.rs:563`, `:526` | one a second, not before `away` |

**A close under 5 $ refused** (whether hedge mode refuses it is open: `wire.md`, question 2). Guard: the others are sold at 1.03 s; the rest gets 120 closes a minute and two log lines a second for as long as it stands, never `Flat`, and a bot started again hears `Fired`. Core: one close a second (21 496 in 6 h), its coin's side is taken, **a man is told once, at the third refusal, and never again**; allowed again, it is sold within 1 s. This holds for any code but `-2022`. Ask: the same alarm each minute as for `-2022`; a growing pause in the guard. Not a block.

**Not checked:** the live program's own loop beside the guard (`bot/live`), the real name service of srv, whether Binance takes a close under 5 $.
