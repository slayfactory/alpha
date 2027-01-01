# TK-1129 verifier: the comparison tool (`bot/replay`), `t3/tk1129-tape` @ 4d2262722

**RETURN.** The tool finds every spoiled send, but it clears any blow the bot itself refused. A bot that refuses everything reads «unexplained 0», and that word decides step (a). CI: GC and Quality green on this SHA. Tried on the stored rows of 28.12, 14.04 and 04.12 on srv (`/root/tk1129-verify-replay`); no engine or replay run.

## 1. Can it hide a difference?

| spoil, one at a time | found |
|---|---|
| live record, 28.12: side, coin, price ± a tick, ms ± 1 / 5 / 50, doubled, dropped (26 sends x 14) | 364 of 364, against the replay and against the engine |
| live record: all 26 sends refused by the core's word, each of 8 (`Busy`, `NoRoom`, `Off`, `NotOurs`, `NotTraded`, `TooSmall`, `Late`, `WaveOver`) | **0 of 8** |
| replay rows, 3 days: a whole send moved ± 1 / 5 / 50 ms | 760 of 768 (six are LYN, two an exact 2 %) |
| all sends but one refused as `noroom` / as `NotTraded` | **0 of 3 days / 0 of 3** |
| an exit put 20 ms **before** its own fill | **8 of 95** |
| an exit's price 1 % off / an exit 5 s late | 43 / 70 of 95 |
| a fill of double size | 26 of 52 |
| a lot never closed | 50 of 52 (one is LYN, one was already the unexplained row) |
| a send of half or double size | 0 of 128 |

- **F1, blocks** `live.rs:152`: every refusal of the live core is «named». The replay sent on the same tape, so the refusal is the difference. `launch.md:246` does not list it («anything else is a fault»). A lot stuck open shows in the live record only as `Busy`, and is cleared.
- **F2, blocks** `rows.rs:326`, `:329`, `live.rs:298`, `:301`: names 3 and 5 take the bot's word. Room can be counted from the rows, the whole day before from the store. The one real case (28.12) is right: about 376 $ + 260 $ is over 500 $.
- **F3** `rows.rs:313`: name 9 has no lower bound (`b.ms >= f.ms`). `:429-432`: name 12 looks at neither the price nor how late the last piece is. `:307`: name 1 has no bound on the size.
- **F4** `rows.rs:265`: a send's size after the book's factor is compared nowhere (28 of 128 sends differ from `full`). Step (a) does not ask for size; the page should say so.

## 2. Not listening (real record of 31.12, a made blow every 10 s)

- Counted for every coin: down, and 1 040 s after both starts. After lost prints, by coin: made lines only, the record has no hole.
- **Not counted: silences.** The tool calls 19:36 - 19:57 listening; the program's own census has 0 coins open from 19:41. The 240 minutes have no clock either. Both are named only through the core's `Blind` line (2 of 2 real ones were); without it the blow is unexplained, so this is loud, not hidden.
- A blow never seen within 1 040 s of a start or hole is cleared, though the core writes a `Blind` line for those it sees.
- An extra send made while down, warming up or after a hole: unexplained, 3 of 3. **A send equal to the backtest's made in such a time: plain «equal», 3 of 3** (`live.rs:277`), even with the program down.

## 3. Totals and the gate

- A day counted again replaces its lines (`main.rs:431`; read, not run). Nothing adds up the 100, and the page does not say which column counts: a day wholly down shows 26 backtest sends, 0 unexplained.
- `start` holds a pid, no build. The binary was changed on 31.12 at 19:57 and the record does not say so: two builds go into one line. The default total lies inside the checkout, on srv a copy without git (`day.sh:11`).
- `--live` is not for this comparison only: `engine`, `run`, `market`, `prints` take it, any grid, any later date (`main.rs:77`, `tape.rs:23`). It has no lever but the grid. `day.sh:82` prints the closed day's $.
- The real opening is `env.sh:5`: the page asks to widen it, and that opens the day to the chain's usual readers too.

## 4. «One exit is left»

Holds as a count, by my own pairing. 14.04: 47 / 47 sends, 22 / 22 fills equal, 15 of 29 exits equal, 14 differ, 13 of them under names 9 and 12, TRUUSDT left. 28.12: 6 of 17 exits differ, all named. All 11 rows of the page match the stored reports. But «named» is not «explained»: AWEUSDT (04.12) sells 54 ms earlier and 1.16 % lower, much like TRUUSDT, and passes as name 12 because the engine's row says `blend`.

## Beside the object

`bot/live/src/warm.rs:49` reads the archive's `4.475E-4` as 4.475. The saved step of BOMEUSDT is 0.001, on the tape 0.0000001; 31 of 833 coins are off this way. Whether it changes the list: not counted. F1 would hide it as `NotOurs`.

Scope vs owner words: the tool is what step (a) needs, nothing extra; F1 and F2 are what «надо доебаться» is for.
Speed first: about 6 100 comparisons in under a minute on stored rows; `day.sh` itself was not run again.
