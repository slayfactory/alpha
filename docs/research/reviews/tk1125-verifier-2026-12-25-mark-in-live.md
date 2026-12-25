# TK-1125 verifier: the mark at the entry of the live stick strategy (H-571), `t3/tk1125-mark-in-live` @ 5da267ebd, 25.12.2026

**LAND. The gate does what the page says, and every decision number comes out again from my own code: all 14 556 orders, the 441 lots A takes out and the 691 of C, the money, the control, both tips. Four texts must change. The one that matters: the 1 368 $ at live's drawdown leans on four AGTUSDT lots a grid that count as "fine" only by the step of the day before; by the step of the day itself it is 1 119 $ against live's 993.**

Scope vs owner words: «поискать выходы, входы или места, где можно срезать убыток с помощью Марка» - the entries are answered (exits are H-572). «не входили с лимитками там, где палка ещё летит» and «хотяб верхнюю/нижнюю треть четверть пятую» - both scoreboards are there and right but for one figure (text 2).
Speed first: my recount 1 min on 2 threads; the four lots by hand 10 s; the timing of the live cell 7 passes of 18 - 20 s under the lock, October of one grid.

Own code, nothing of the project's crates: srv `/data/tk1125/vq-ml/` (`src/main.rs`, `out.txt`, `same.txt` = the step of the day itself, `short.txt`, `hand.py`, `wall.sh`, `wall.txt`). $ and lots a grid. The choice among 150 cuts, the episode and the 1 s life are the critic's (`t3/tk1125-mark-in-live-critic`), not repeated here.

## 1. The gate in the engine

Read in `markgate.rs`, `blow.rs::flight_fill`, `driver.rs`, `run.rs`; then every order of 1504 judged again from the stored mark rows and the raw prints:

| cell | orders held back, mine / the page | rows as the engine's, of 14 556 |
|---|---|---|
| A | 1 060.25 / 1 060.25 (filled in live 428.50) | 14 555 |
| C | 1 636.00 / 1 636.00 (filled in live 670.25) | 14 555 |
| B | waits: 1 194 orders of four grids at my moment and my price, 0 otherwise; calm row known already: 2 840 at live's moment; never sent: 202 with the calm row after the life's end | all but 5 |

- **No later row is read.** A row counts from stamp + 250 ms on, the bound itself in; it stands to stamp + 60 000. The side is right.
- **Re-sends** after a refusal pass the gate again; a big row at the second or third send stops the rest. An order that rests or flies stays.
- **B's price** is the running extreme at its own moment, the window of 1 s before the blow print in it. Its end is the end of the wave.
- **The six orders that differ are one thing:** the send comes 2 - 4 ms before the wave's end and dies in the 4 ms of flight. The engine calls it «not sent». XNYUSDT 1792574694132 in one grid, five of B. No lot in it.
- **The two folders** share no stamp at all, so which one wins never matters. No order without a known row in its 60 s.
- **Old cells.** 1504: `fills.tsv` byte-equal in all four grids (log; two repeated here), `blow-orders.tsv` in grid 0. 3404: 5 283 rows, no other column than `mfe_bps` / `mae_bps` differs, in 53 / 52 / 51 / 52 rows. All 208 are lots whose exit `stop-news` moved, which is just what `34c1f32f3` counts anew. The explanation holds.

## 2. The lots, by my own code

| fine step | mine | the page |
|---|---|---|
| A takes out | 441 lots = 110.25, + 13.4 R, 67 $; the same lots, one by one | 110.25, + 13.3 R |
| C takes out | 691 lots = 172.75, + 46.4 R, 232 $; the same lots, one by one | 172.75, + 46.3 R |

Every contract: A 1 425 of the 1 444 that go, C 2 163 of 2 170, the rest (19 and 7) lose their place to lots the freed deposit let in.

**By hand,** prints from Binance's public daily files, rows from the store:

| lot | order | mark rows known in the 60 s before the send | live |
|---|---|---|---|
| **out** QUSDT short, 17.10 07:47:57.073 | 0.075 = the extreme | one of + 1.34 %, 7.1 s before | stopped, - 1.32 $ |
| **out** AINUSDT short, 06.11 00:53:44.042 | 0.14203 = the extreme | + 2.28 %, + 1.06 %, + 1.55 %; the last 10.0 s before | stopped, - 4.85 $ |
| **kept** QUSDT long, 19.10 07:15:01.061 | 0.117463 = the extreme | none; the largest 0.88 % | stopped, - 3.02 $ |
| **kept** MAGMAUSDT short, 01.11 03:45:30.041 | 0.47002 = the extreme | none; the largest 0.14 % | won, + 7.21 $ |

## 3. The headline

| fine step | $ | fall | lots | won | $ at live's fall |
|---|---|---|---|---|---|
| live, mine / the page | 954.8 / 954.2 | 52.4 / 52.4 | 406.25 | 56.1 | 955 |
| A | 887.7 / 887.6 | 34.0 / 34.0 | 296 | 63.2 | 1 369 / 1 368 |
| B | 896.6 / 896.0 | 46.3 / 46.3 | 387.5 | 56.2 | 1 015 |
| C | 730.5 / 730.4 | 32.5 / 32.5 | 234.5 | 64.9 | 1 178 |

- Plus over minus, worst lot, months, long / short: the same. Every contract: 1 264 / 999 / 1 188 / 744 $, falls 143.2 / 92.7 / 130.7 / 94.6: the same.
- **Reinvested,** added up from the reader's lots: 2 739 / 2 555 / 2 433 / 1 936, falls 9.6 / 7.1 / 9.2 / 6.4 %; every contract 2 446 / 2 419 / 2 337 / 1 645. The same.
- **My own draws** (another generator, 4 000, grid x day x side): A 888 $ against 781 (724 .. 841), as much in 0.0003; fall 34.0 against 42.1, as little in 0.004. B 0.61 / 0.47, C 0.004 / 0.015. Every contract A 0.34 / 0.20. The same.
- **The step of which day.** "Fine" takes the step of the day before. On 23 October AGTUSDT's step was already five times coarser (0.00001, about 1.4 bps of the price); the reading keeps 4 of its lots a grid of that day (- 12.3 $), the day of live's worst evening. By the step of the day itself: live 993 $, fall 42.5, 404.25 lots; A 894 $, fall 34.0, 291 lots; **at live's fall 1 119 against 993, + 13 % and not + 43 %.** A still beats all but 0.002 of the draws by the fall. A live bot knows the step of the moment; the day's own step is the nearer reading.

## 4. The scoreboards

Second one, my own reader of prints, on `book hold`'s lots, last third by tip half / whole:

| | live | A | B | C |
|---|---|---|---|---|
| fine | 77.2 / 63.0 | 80.7 / 64.4 | 77.6 / 63.8 | 85.0 / 67.9 |
| every contract | 75.1 / 63.1 | 76.4 / 63.5 | 75.7 / 63.6 | 77.4 / 63.9 |

Fifths and quarters too. Live fine, half: 64.9 / 71.5 / 77.2, the rest 92.75 lots - 91.3 R = `share.rs`.

First one: stopped within 1 s 109.75 / 70.25 / 106.75 / 52.25, within 0.1 s 77 / 53.25 / 75 / 39.25, live's dead taken out 23.75 (- 103 $) / 1.5 / 37.75, whole sticks lost 12.5 / 5 / 22.5: the same. **One slip:** `gate-board.tsv` keeps one price a blow, the last cell's, so live's share is read at B's price where B filled elsewhere. Live's "> 0.25" is 204.25, not 202. A and C are right; B's 192.25 is at its own price (read, not recounted).

## 5. What A frees

Right: 0 new lots at the fine step.
- **The coin:** nothing. All other orders of A's run are live's, row by row; a dropped order lets no new one in.
- **The deposit:** live's 500 $ refuses 27 fine lots of the four grids. A holds back 4 of them, the other 23 are refused in A too: the lots that stand in their way stay.
- Every contract: 15.75 new, + 1.9 R. C: 1 at the fine step, + 1.5 R.

## 6. The live path

- **Key off:** the verdict is `Send` at once; a print more costs one test of an empty `Option`. No allocation an event, no map on the event path; the rows are a slice behind an `Arc`, cloned once a window.
- **Key on:** the rows are looked at only at a send, 60 of them at most. The map of coins is asked once a coin and job. 75 M rows are loaded only when a cell asks.
- **Wall,** cell 1504 alone, October, grid 0, in turns, against the last engine before the branch (`b7c70d4f7`): before 19.4 / 18.4 / 19.0 s, after 17.9 / 17.6 / 18.6 s. No slower. `fills.tsv` and `blow-orders.tsv` byte-equal.
- **CI** on 5da267ebd: GC and Quality, success.

## Texts, ready to paste (`mark-in-live/results.md`)

1. **Under the headline table,** add: "Fine = the price step of the day before. By the step of the day itself (AGTUSDT's was five times coarser from 23 October) live is 993 $ at a fall of 42.5, A 894 $ at 34.0: 1 119 $ at live's fall against 993, + 13 % and not + 43 % (verifier)."
2. **Scoreboard 1, live,** "80.75 / 202" -> "80.75 / 204.25". And in `markgate_read.rs::run` the key of `blows` / `share` needs the price beside the blow (the next edit of the reader; no other figure of the page moves).
3. **Orders,** "B sends 299.5 later (101.5 filled)" -> "B sends 299.5 later: 101.5 of them were filled in live, 54.25 in B".
4. **Deviations,** "the stored rows predate the fix `34c1f32f3`" -> add "; all 208 rows are lots whose exit `stop-news` moved".

## Not checked

Sharpe, the bands of `news-diff.tsv` and `news-equal.tsv`, the gap fifths, the ten largest lots (none carries the decision); the size of an order against the book. Flight other than 4 ms.
