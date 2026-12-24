# TK-1125 critic: H-539, quick fills at a smaller blow (`quick-small-draft.md` @ 9249904ff), 24.12.2026

**FIX, 6 texts. The look is honest, every number of it came out again. But the seven-cell run is not needed: the stored lots, cut to a life of 20 ms, already give the page's cells, and the main one misses the page's own bar: 1 211 $ at a drawdown of 38 $ on the fine step, better than live at an equal drawdown in 0.85 of the draws (asked 0.9) and than 5 % / 20 ms in 0.76 (asked 0.8). If the stored lots are the truth, a draw of such days passes both in 21 of 100. Left for the engine: two cells, the one clock and the network at 8 ms.**

Scope vs owner words: «почему именно 5%» - answered on the seen days (section 2): 5 is not special, with a quick order 3 % adds 446 $ to 766, on the fine step alone; «таймер мне совсем не нравится» - the page is a timer of 20 ms and says so; «не упарывайся жестко» - seven cells become two.
Speed first: the look 1 s of awk; the rebuild of 18 cells with 4 000 draws 10 s on one core from the stored tables. No engine, no lock, no tape.
Drop basis: 8 conditions, 5 checked as detectors (the life of 20 ms, the border, the fine step, the 500 $ limit, the deposit), 2 only label, 1 reject (LYNUSDT); table in text 6.
False positive: about 40 classes in the look, then 18 cells here, on 79 seen days; the main was picked after the look; 5 coins hold 435 of the 783 $ of its small lots.
False negative: reading 2 passes a rule as good as the stored one in 21 of 100, so its «no» says little; the paired $ against 5 % / 20 ms is +446 [182 .. 718].

Checked how: Rust reader `/data/tk1125/critic-small/qs.rs` over `/data/tk1125/recheck` (walk, orders), first-come deposit of 500 $, four grids, 3-day blocks. **Control:** cell 1700 cut to 20 / 50 / 100 ms gives 191 / 215 / 221 lots, H-530's engine 191 / 215 / 221; every contract 409 against 410. Its $ are 766 against 738 and live 1 054 against 1 009: the older walk's exit prices. A lot is kept if it fills within the life + 4 ms after the first print beyond the border.

## 1. The look
- Recounted once: 240 lots, +156.4 R, 126.7 without the best coin, 141.7 without the best day, 42 coins, 66 days, +71.9 / +84.5; every contract 560 lots, +0.29 R. All classes of the table agree. No order was left without a match.
- **Its clock is not the run's.** The look counts 20 ms from the arrival, `bl` from the first print beyond the border. By the run's clock the small lots are 235, +0.67 R a lot. Harmless here.
- **Its two halves do not add.** The row «5 % and more» is cell 1700; in the main cell these blows are taken at 3 % first. Of the 191 lots of 5 % / 20 ms the main loses 98 (433 $); its own lots of 5 % and more are 106 with 428 $, against 766. The small ones bring 783, the net is +446, not +783.
- R is over 5 $, but at 500 $ a stop of 0.75 % loses about 4 $: 121 of the 235 small lots stand at the limit. R a lot is understated for them, not flattered.

## 2. The page's table, from the stored lots (own exit prices, stop known at the fill)
| fine step | lots | $ | drawdown $ | $ at live's drawdown | better than live / than 5 % 20 ms at an equal drawdown | Oct / Nov / Dec |
|---|---|---|---|---|---|---|
| 5 % MACD (live) | 404 | 1 054 | 52 | 1 054 | - | 642 / 282 / 130 |
| 5 %, 20 ms | 191 | 766 | 32 | 1 254 | 0.70 / - | 445 / 258 / 63 |
| 4 %, 20 ms | 271 | 936 | 55 | 897 | 0.69 / 0.51 | 539 / 312 / 85 |
| 3 %, 10 ms | 256 | 747 | 38 | 1 028 | 0.44 / 0.30 | 379 / 162 / 207 |
| **3 %, 20 ms** | 341 | **1 211** | **38** | 1 667 | **0.85 / 0.76** | 631 / 356 / 225 |
| 3 %, 50 ms | 384 | 1 306 | 42 | 1 618 | 0.82 / 0.73 | 677 / 364 / 266 |
| 3 % MACD | 826 | 1 464 | 114 | 671 | 0.11 / 0.09 | 871 / 474 / 120 |

- Main less live +157 $ [-136 .. 457]; less 5 % / 20 ms +446 [182 .. 718]. Sharpe 14.5 against 11.1 and 11.9, higher in 0.94 and 0.91 of the draws.
- **Every contract: worse.** 1 275 $ at a drawdown of 276 $ against live 1 559 at 146; better at an equal drawdown in 0.29. One lot loses 118 $ (LIGHTUSDT, blow 4.0 %, out 4 ms after the fill), one 52 $ (HANAUSDT). The page lives on the step border of 0.01 %, itself found on these days.
- **Where the small lots earn:** 187 lots on blows that never became a 5 % / 20 ms trade +168 R; 48 lots beside such a trade -12 R. The second group is the owner's «втыкаться посередине палки», known only afterwards.
- 4 % is worse than 3 and 5 at an equal drawdown because of one path (55 $ against 38 and 32). The bar rests on a number this unsteady; it is the page's own and is not loosened after the count.

## 3. Can the bar be met
400 samples of 27 blocks from the stored lots, 200 draws in each: 0.9 against live in 36 of 100, 0.8 against 5 % / 20 ms in 40, both in 21. The main would have to earn about 7 % more than stored, at the same drawdown. The one clock takes instead (model): the stop's trigger comes under 4 ms after the fill in 81 of its lots, 41 of live's and 26 of 5 % / 20 ms; at H-536's 55 $ for live's 41 that is about -110, -55 and -35 $. So the run most likely ends at «small blows pay, the book is not better».
**Reading 1 is no test.** It reads the lots the look has read: +0.67 R, 3-day blocks [0.46 .. 0.87], coin-days [0.44 .. 0.89], 0.62 without the best day. H-530 found no new lot on the fine step at 5 %.

## 4. What could kill it, counted
| | small lots of the main (235) | live (404) |
|---|---|---|
| filled in the first ms of the order | 147 lots, 91 of 157 R (58 %) | 123, 107 of 211 (51 %) |
| filled in the first 4 ms | 212 lots, 86 % of the R | 183, 73 % |
| sent again after a refusal | 16 lots, 14 % of the R | 50, 19 % |
| stopped; trigger under 4 ms after the fill | 122; 65 | 184; 41 |
| loss of a stopped lot, R: half / 90 % / worst | 0.50 / 1.95 / 5.2 (26 $) | 1.01 / 1.69 / 3.5 |
| first book after the exit | 716 of 783 $ | 994 of 1 054 $ |

- **The network is the real danger,** more than for live: nine of ten small lots fill in the 4 ms that a line of 8 ms does not have. The stored tables cannot say what is left; the engine can.
- The refusal is a smaller part here than in live. The bounce of 2 % does not kill: blows of 3 - 3.5 % earn 0.71 R a lot, 4 - 5 % 0.76. Fees are 0.049 R a lot, inside the numbers, against 0.031 in live.
- The 500 $ limit cuts the size of half of the small lots by up to a quarter; it costs profit, not safety. A full lot holds the whole deposit, yet one lot a grid is refused for it (22 on every contract): the trades last 4 s at the median.
- Not counted: how crowded the bursts are (the page prints it), the cut by the next second's prints apart from the limit.

## 5. Cells
Life 10 and 50 and the border 4 are in the table above; 2.5 % is a step further along a line chosen after the look and gives no word. All four go. The engine is asked the two things the stored lots cannot give.

## The six texts
**1. «Where it comes from», after «Nobody crossed the two.»:** «From the stored lots the cross is known (critic, `docs/research/reviews/tk1125-critic-2026-12-24-quick-small.md`, own exit prices, stop known at the fill): fine step, 3 % / 20 ms 1 211 $ at a drawdown of 38 $, 5 % / 20 ms 766 at 32, 4 % / 20 ms 936 at 55, 3 % / 10 ms 747 at 38, 3 % / 50 ms 1 306 at 42, live 1 054 at 52. Every contract: 1 275 at 276 against live 1 559 at 146, worse. The same cut gives H-530's lots at 5 % (191 / 215 / 221).»

**2. The look, after «The rule is met.»:** «The look counts from the arrival, the run from the first print beyond the border: 235 lots by the run's clock. The rows do not add: at 3 % the main loses 98 of the 191 lots of 5 % / 20 ms, so its small lots bring 783 $ and the book 446.»

**3. «The run» with its table, whole ->** «**The run (no new code), two new cells.** Cell 1504 with `be=3` and `bl=20`: at 4 ms, and with the network at 8 ms (`bf` = `ml` = 8). Beside them the stored 1504, 3300 and 1808 (live at 8 ms). One engine turn, four grids, one walk; every 4 ms cell also through `book stop-news` at 4 ms, the row that is read. Gates: 1504 and 3300 equal to the stored ones on every grid; the main has the stored lots' 341 on the fine step, a difference over 2 % is explained lot by lot before any $ is read. No other life and no other border: they are in the table above.»

**4. «Reading», points 1 - 4 ->** «1. **The new part** is a row, no test: the look has read these lots (+0.67 R [0.44 .. 0.89]). 2. **The book:** the main's $ at an equal drawdown, 3-day blocks drawn together: better in 0.9 of the draws or more than the live headline (4 / 4: 954 $ at 52 $) **and** in 0.8 or more than 5 % / 20 ms at the same clock. Known before the run: 0.85 and 0.76 on the stored lots; a rule as good as these lots passes both in 21 of 100, so a miss is «not shown», never «worse». 3. **The network:** at 8 ms the main is better than live at 8 ms (1808) at an equal drawdown in more than half of the draws. 4. «Candidate on seen days, fine step» = 2 and 3 and a mean win of at least the mean loss. 2 without 3: «only with a line of 4 ms». 3 without 2: «small quick blows pay, the book is not shown to be better». Neither: «no». Every contract stands beside with its worst lot, and the word names the fine step. The paired $ (main less live, main less 5 % / 20 ms) with bands are rows.»

**5. «Known against it», added at the end:** «Counted on the stored lots, fine step: 212 of the 235 small lots (86 % of their R) fill in the first 4 ms, 147 in the first one; of live's 404 183 and 123. In 65 of them the stop's trigger comes under 4 ms after the fill (live 41 of 404), so the one clock costs the main more. The 500 $ limit cuts 121 of them. Beside a trade of 5 % / 20 ms the small lots lose (48 lots, -12 R), alone they earn (187, +168 R): known only afterwards. Five coins hold 435 of their 783 $. On every contract one lot loses 118 $ (LIGHTUSDT).»

**6. «Drop basis» ->** the table, and under it: «**After the run** no further border or life is tried on these days. A candidate goes as a row into the honest look (`new-days-freeze.md` § 4), no word, before those days are opened.»

| condition | whose | formula | checked as a detector | removes |
|---|---|---|---|---|
| LYNUSDT | his (В-356) | by name | not needed | rejects |
| the fine step | ours, found on these days | step of the day before under 0.01 % of the price | critic: every contract is worse than live (0.29) | every contract beside |
| the border 3 % | ours, after the look | `be=3` | critic: 4 % 0.69, 5 % 0.70 against live, 3 % 0.85 | defines the trade |
| the life 20 ms | ours, a timer | `bl=20` from the first print beyond the border | critic: 10 / 50 ms 0.44 / 0.82 | 485 of 826 lots |
| the 500 $ limit | his | size | critic: 121 of 235 small lots | cuts the size |
| one deposit | his | first come | critic: 1 lot a grid | missed ones counted |
| small / own blow, beside a 5 % trade | ours | within 60 s, afterwards | - | label only |
| blow class, time to the fill | ours | rows | - | label only |

## Development
- What would lift the book is not a third border but the 48 lots: the order at 3 % that is hit while the blow is still going. No sign known at the send that parts them from the 187 has been looked for; that is a page of its own, if this one holds.
- On 79 new days the pair main less 5 % / 20 ms would be seen in about 9 of 10 cases if it is as large as here (+446 $, half-width about 270 $), in about 1 of 3 if it is half of that (model).
- Life 50 ms is as good as 20 (0.82 / 0.73): the thing that matters is «not after the burst», not the number 20. That speaks for the clockless form the owner asks for.

Material: srv `/data/tk1125/critic-small/` (`qs.rs`, `qs.txt`). Seen days only, 1 October - 18 December 2026.
