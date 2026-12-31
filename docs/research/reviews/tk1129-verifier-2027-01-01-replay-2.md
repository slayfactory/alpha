# TK-1129 verifier: the comparison tool, second reading, `t3/tk1129-tape` @ 669f2b1ac

**RETURN.** F1 - F4 are closed. Three new faults block the count of 100: on the program's real record 9 of 13 correct sends read «price differs»; one lot that never closes clears every later refusal; a claimed silence or hole clears every missing send. GC and Quality are green on this SHA. Tried with the built binary on srv (`/root/tk1129-verify-replay2`), on the stored rows of 28.12, 14.04, 04.12 and a copy of the real record.

## What holds

| my tape of the first reading | old | now |
|---|---|---|
| every send refused by one word (`Busy`, `NoRoom`, `Gap`; `NotCrypto`) | 0 of 8 words | 128 of 128 sends; 127 (LYNUSDT, right) |
| all sends but one `noroom` / `NotTraded`, beside the engine | 0 / 0 of 3 days | 122 / 124 of 125 (the rest named, not looked into) |
| exit 20 ms before its fill / 5 s late / 1 % off | 8 / 70 / 43 of 95 | 95 / 95 / 86 of 95 |
| fill of double size | 26 of 52 | 52 of 52 |
| live size of 8.1 doubled, beside our replay | not compared | 128 of 128 |

- Clean days: 0 unexplained of 128 sends beside our replay and beside the engine. Replay beside the engine: 0 / 1 / 0; the one is TRUUSDT, a true difference of the two exit forms, not noise. A fresh run of 28.12 gives the stored rows, 67 of 67.
- Found, one each: wrong side with the true one refused, 20 ms late with a hole claimed, two coins exchanged, a send doubled, a send on `TSLAUSDT`, an extra send an hour later, an extra send under claimed silences, a refused blow missing from the log.
- The door: `run`, `market`, `prints` refuse 10.10.2025, 31.01.2026, 31.12 and 01.01.2027, `--live` without the variable too; 2025 also with both (`tape.rs:31`: nothing before 1 February 2026).
- The same day twice replaces its line; six runs at once leave one line; a day with no sends gives 26 unexplained; a torn line in `rows-` stops the run, one in `sends-` is passed over.

## Blocks the count of 100

- **G1. The price is read from the wrong field.** `live.rs:172` takes `extreme` from `sends-DATE.tsv`; our replay's row holds the order's price, 0.05 % short of it (`drive.rs:109`, `toward_extreme`). Tape: the real record beside the bot's **own** rows: 9 of 13 «price differs» (C98USDT 0.010648 against 0.010653). In that format the clean days give **109 false alarms of 128 sends, 85 a hundred**. The same slip at `live.rs:433`: a true `NoRoom` is never paired (51 unexplained lines for 26 sends). `made` writes the order's price as `extreme` (`live.rs:874`), so no test saw it. With the price put right: 13 of 13 equal. Every other field, the build and the newer binary's `Blind` with its reason are read right. Compare extreme with extreme: 14 of 128 sends are on coins whose tick (today's) is not the 80 % step.
- **G2. A stuck lot explains everything after it.** `live.rs:443` counts the room from the bot's own rows, `:462` then names `NoRoom`. Tape: the first lot never closed, every later send refused `NoRoom`: cleared 24 of 24 / 30 of 45 / 51 of 53; on 28.12 the tool prints no «STOPS». The missing exit stands only under «not counted» (`main.rs:468`). Without the rows file all 122 are found: count the room from our replay's lots.
- **G3. Silences, holes and «no coin open» are still the bot's word** (`live.rs:223`, `:226`, `:233`). Tape: no send made all day, and a silence counted every 15 min, or a hole line a coin, or `open: 0` each minute: **128 of 128 cleared, each of the three**, no «STOPS», also when the core's own word was `Off`. `total` does not print the sends not listened to (`live.rs:806`), so 100 can be reached beside any number missed. Hold a silence to the store's prints (the newer dry run has no silence rule, any count is a fault), print the not-listening sends in the total and set a limit.
- **G4. The count has no beginning.** The page says it starts at 1798750172441 ms with build `f3b11dabf`; no code knows it. `total` adds all builds (`live.rs:785`): KOMAUSDT of 31.12, sent by the build before, goes in, counted or unexplained. One unexplained line stops the count for good; there is no way to begin again. A program up for two days or more has no `start` line in the three files, and its build reads `unknown`.

## Does not block the 100 (sends alone), but belongs before exits are trusted

- **G5. Name 9 has no upper bound** (`rows.rs:397`): the engine's sale may come any time later. Tape: every lot sold whole 1 ms after its fill: 25 lots pass as name 9, the engine's sale 37 ms to 13.4 s after the fill. All 5 true cases are at exactly 8 ms: bound it there.
- Whole lots, the tape's own price at the wrong time (three days, found of all; the worst one not found):

| spoil | found | worst, $ |
|---|---|---|
| exits 1 / 5 / 20 / 200 ms late | 46 / 49 / 48 / 51 of 52 | -12.65 (TAKEUSDT, 1 ms) / -0.62 / -3.51 / 0 |
| exits 5 ms early | 37 of 52 | -17.75 |
| stop 0.2 % / 0.5 % / 2 % farther | 28 of 32 / 26 of 30 / 20 of 21 | -2.02 / -2.02 / -6.78 (LYN) |
| stop 0.5 % nearer | 16 of 35 | -20.01 |
| all sold 1 ms after the fill | 16 of 52 | -21.31 (SYSUSDT) |
| right ms, price 0.2 % / 0.5 % worse | 42 / 44 of 52 | -1.02 / -1.78 |

- Size sent: ten times or half the order with `beside_book: None`, and a log with no `Sized` line, are «equal», 128 of 128 (`live.rs:135`, `:373`). Step (a) does not ask for size; before the 20 $ orders something must.
- Lateness: a send heard 20 s late is «equal», 128 of 128. That is the ladder's wording; the tool should still print the largest «would have been late».
- A study can read a closed day through the door: `--live` and one variable open any one later date, no record is asked for, and `bot.tsv` keeps prices and coins, so the $ is one line of awk. What really holds is the store: `new-day/env.sh` ends at 30.12.

## Time and memory

`day.sh` for 28.12, end to end: 69 s wall at a load of 55 on 8 cores, 55 s of processor, peak 1.4 GB (the page's 18 - 25 s: not repeated, the host was busy). A comparison of 14.04 held 2.1 GB. Beside an engine run capped at 40 GB of 62 it fits.

Not checked: the real 31.12 against the archive (not out yet); whether its one silence and 697 holes were true.

Scope vs owner words: «Проверяй спеку бота нового» - the tool and its page only, five items, nothing built.
Speed first: spoils applied to all sends or lots of a day in one run, three days side by side, no engine run; about 150 runs, the slowest set 3 min 20 s.
