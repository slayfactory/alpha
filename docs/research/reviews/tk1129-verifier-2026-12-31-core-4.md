# TK-1129 verifier: the core of the live bot, fourth reading, 31.12.2026

**LAND `t3/tk1129-loop` @ `3ed09c65f595f8470b5b29d66cbaaa367e27d90e`.** F1 - F7 are repaired but for one missing alarm (G4). My walk is clean in all 8 worlds for the first time. What is left does not block 20 $ orders in the core. G1 needs a repair **in the hands** before orders.

- **Scope vs owner words:** the diff `6f08c2467..3ed09c65f` alone; «надо доебаться»: my original files and 12 new tapes. Of the hands (`t3/tk1129-join` @ `b0fc327b6`) only the road of a position question was read.
- **Speed first:** tapes 0.1 s, 100 000 lots 1.4 s, the loop 4 s, the five days on both versions at once about 3 min. CI (GC, Quality) is green on the SHA.
- Tests: `kb/task/TK-1129/core4-attack.rs.txt`, `core4-changes.diff.txt`.

## 1. My originals

- N1 - N5, h1 - h5 and the table of ms: as in the third reading. F1 - F7: all tapes pass as written but `p4`.
- **`p4`, `p6a`, `p6b`: right, not weaker.** They asked what one word does; by the order one word does nothing now. With two words `p4` ends in zero (the writer's copy, in CI), and coins told before the first print enter the brake as -0.49 $ (was -1 000.85 $).
- **`A4` (first set) fails now, and that is no fault.** It passed before only through F1's double count: its exchange contradicts itself and its account is silent, so 65 closes a minute go (the limit is 80). With an account that answers: 6 closes, done.
- **Walk**, 100 000 lots each, account silent / asked / polled / polled and the stream's words, with and without wrong «unknown»: **0 broken, 0 lots done with coins held** (was 39 and 228). Two live closes over the holding: 198 - 1 291 times, the exchange refuses them, as before.
- **Loop** at 120 $: at most 499.98 $ held, 0 second orders, nothing left in any world.

## 2. The new text

| # | what happens | where | blocks 20 $ orders? |
|---|---|---|---|
| **G1** | **Pace.** While a word differs, or a close is refused as over the position and its order's fate is unknown, the core asks 2 a second a lot (121 in the worst minute), without end. The hands answer each with a **whole round of lists**: all open orders, positions, trades. By the exchange's documents as I know them that is about 50 of the 2 400 weight a minute, so one such lot asks for about 6 000. The state comes when questions are already refused (`-1003`), and feeds it. | `exits.rs:534`, `1266`; hands `lib.rs` `act`, `lists` | the core does not; **the hands: yes** - positions alone, one list a second for all lots |
| G2 | A close's `Cancelled` total is booked when its `State` comes, asked 1 s later. If no question is ever answered, the lot never ends: the exchange is flat, the lot holds 800 $ of the room, a man is told in the first seconds and never again. With answers back after 30 s it ends within 1 s. | `1071`, `485` | does not |
| G3 | A close whose slot was taken is told by `Cancelled` alone: booked at the **entry's** price (-0.49 $, true -21 $), and the fill message after it corrects nothing. Needs 7 closes with no word. | `663` | does not |
| G4 | An entry called dead comes back by `State`, over: the coins have a stop, but **no alarm**, against the file's own header. | `1121` | does not |
| G5 | A `State` with coins and price 0 enters the brake as a loss of the whole lot. Old, not new. Whether the exchange ever says it: not counted. | `910` | does not |
| G6 | One wrong larger word, then the stop: the close goes for the larger number, is refused whole, the rest goes by market **58 ms later without the limit at the stop**. | `571` | does not |

- **Endless disagreement:** the stop stays (sold 0 - 58 ms after the cross), the alarm comes after 1 s, once.
- **No agreed slot left:** 40 closes in a row, each told by its total, all fills heard at the end: 600 of 600 open. 19 of the fills are no longer known to the lot and only raise the loop's alarm.
- A total below what was heard takes nothing back, and a man is told.

## 3. The restart road

- 9 cases, long and short: no print, first print at 0.3 s or 5 s, closes refused for 10 s (`-1003`, `-2022`, `-1007`), an old entry filling up to ten times. **All flat:** within 1 s of the last coin's arrival, 0.2 - 0.7 s after the refusals end, results -0.49 to -0.78 $ on 1 000 - 1 600 $.
- **A condition for the hands, not in the contract:** after the sale the core asks nothing more. Coins an old entry buys later stay without a stop unless someone polls (`r2`: 200 left at 60 s). So: hand the coins over only when no old order stands, or poll. The hands must also fill `asked` with the time the question was **written**.

## 4. The five days

- **Every row is the same** as at `6f08c2467`: 1 474 rows, 68 lots, 685 of 690 bounces, 249 of 249 tapes clean.
- A print through the loop: p50 280 - 320 ns against 287 - 305, no difference beyond the noise. The whole loop with the made exchange: 475 - 519 ns a print against 435 - 466, about +12 %: the lot is larger. Against a road of 4 ms it is nothing.
