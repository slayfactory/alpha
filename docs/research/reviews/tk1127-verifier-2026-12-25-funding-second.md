# TK-1127 / H-577, verifier: the second after a funding stamp, open half

**Correction, 25.12.2026 (mine, found by the executor):** the 49 fills of the last days are of **15 - 18 December**, not 16 - 18, and the rough look's rates end on 14 December, not 15. The counts and means below stand; read the dates so.

Branch `t3/tk1127-funding-second` @ dbdfc221f9881737f911fe78cface6f93b510a84, note `kb/task/TK-1127/funding-second.md`. 25.12.2026. % of a position after fees, open half of 1 October - 18 December 2026 (seen days). The page for the shut sample is with a critic; here only what of it rests on the code.

**RETURN: every number of the trade is right; one rule and five texts must change before a shut sample is spent.**
1. **299 of 299 fills come back,** the same ms and both nets: + 0.150 % without a stop, + 0.099 % with it, won 61.5 %.
2. **The rule to change: the caps.** The rate is cut by the caps of today's `fundingInfo`. They are not those of the day: they cut INITUSDT to 0.005 % while it paid 0.335, and leave GUAUSDT at 2.4 - 2.6 % while it paid 2.0. Here 2 fills of 301; on 2025 nobody knows how many.
3. **The lead lost on its last days.** To 15 December 250 fills + 0.144 % [+0.058; +0.230]; 16 - 18 December 49 fills **- 0.135 %** (no stop + 0.197 and - 0.088). The rough look had no rates of these three days.
4. **There is a moment inside a stamp.** The bulk of the fall starts 265 - 330 ms after T by the day's median, on 8 - 24 October at 140 - 210. The note's 41 - 67 ms are the first ticks, not the fall.
5. **The late coins and the sale lose if they are charged.** 1 381 of the 1 419 late entries and 739 of the 741 sales stand in the book before the bulk: - 0.220 % and - 0.261 %.

- Scope vs owner words: «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» - the order has a stop and pays + 0.10 % a fill, 61.5 % won: a small edge, not deals that bring very much. «проверь еще с ебаным шагом цены монеты…» - the step is in the order's price, told 80 fills under 0.01 % and 219 over it, both above zero (this split was not counted again). «не забывай проверять себя в спеке на хуйню» - this record.
- Speed first: no engine run. One pass over the days (2.5 min, 3 threads, most of it 16 000 premium zips), then each count in 2 s.

## How
Own Rust, no crate of the project: `funding-second-verify/ext.rs` (rates, premium index, the predicted rate, prints of T - 61 s .. T + 130 s), `ana.rs`, `ana2.rs`. 2 180 stamps with a predicted rate of 0.1 % and more, as told.

## 1. The cell, and the rough look beside it
k 1.25, buys, predicted <= - 0.3 %, out after 10 s; 299 fills, 227 stamps.

| | mean | won | by stamp | by day (39) | by 3 days (14) |
|---|---|---|---|---|---|
| no stop | + 0.150 | 62.5 | [+0.072; +0.228] | [+0.058; +0.241] | [+0.040; +0.260] |
| stop 1 rate | + 0.091 | 58.5 | [+0.011; +0.172] | [+0.009; +0.181] | [+0.010; +0.166] |
| **stop 2 rates** | **+ 0.099** | 61.5 | [+0.017; +0.182] | [+0.013; +0.189] | [+0.008; +0.185] |

- Sum, stop 2: + 29.5; without the best stamp + 25.9, coin (ARKUSDT) + 23.1, day (22 October) + 22.8, as told. **Without the best three:** stamps + 21.3, coins + 12.5, days + 13.6, 3-day blocks + 5.7.
- By block, stop 2: 22 October + 8.8, 18 November + 8.5, 30 November + 6.4, 1 October + 5.5; 4 October - 1.4, 16 October - 1.5, 3 November - 0.8, 15 December - 3.2, 18 December - 3.4.
- $: 84 and 168 a month, largest fall 33 and 39, Sharpe 6.5 and 9.1, as told. **But 500 $ are asked for up to four positions at once.** One deposit of 500 $, first come: 233 fills, **68 $ a month** with the stop; 227 fills, 138 $ without.

**What stands between the rough look and the cell:**

| step | fills | mean |
|---|---|---|
| rough look, its own list (rates end 15 December) | 118 + 117 + 45 = 280 | + 0.170 / + 0.166 / + 0.358; all + 0.198 |
| + the rates of 16 - 18 December | 338 | + 0.147 (the 58 new ones - 0.099) |
| + predicted rate for the paid one | 339 | + 0.135 |
| + price from T - 10 ms | 330 | + 0.149 |
| + the coin's step, rounded away | 299 | + 0.161 |
| + sale 4 ms later, worst print of 20 ms | 299 | + 0.150 |
| + stop 2 rates | 299 | + 0.099 |

**The difference is three days and the stop.** The rest of the rules moves the mean by 0.01 - 0.02 each.

## 2. Time
- Predicted rate: minutes closed by T - 60 s, right. Against the paid one: median gap 0.003 %, p90 0.010.
- Interval: the distance to the coin's stamp before, known. Only a coin's first stamp in the file takes the next one.
- Reference by T - 10 ms, order in the book at T - 6: the print has no time to reach us. From T - 14 ms: 300 fills, + 0.152 (no stop). Nothing hangs on it.
- Step: the day's prints before T; under 2 000 prints today's table, 30 of 299 fills. Harmless.
- **Caps: after the moment.** Today's list moves 29 predictions, 9 of them away from the paid rate (INITUSDT, 19 and 20 November). 11 rows paid exactly 2 % while the prediction stood over it (among them 1000000BOBUSDT + 10.4 %, PTBUSDT, GUAUSDT). No paid rate of the open half is over 2 %, 31 are exactly 2 %. With 2 % for every coin: 301 fills, + 0.106 / + 0.157.
- Fill: only by a print beyond the price, later than the arrival, up to T + 5 004 ms: kept. Before T none, refused 1. Fills at 241 / 342 / 2 112 ms after T (p10 / 50 / 90).
- Exit: the worst of the print before the arrival and those of the 20 ms after it. **In 191 of 299 there is no print in the 20 ms,** so the price is the last one before. By the next print of a seller, the one that hits the bid: + 0.161 no stop, + 0.124 stop 2. The worse of the two: + 0.135 / + 0.084. It holds. The worst print of a whole second: + 0.047 / + 0.002.
- Stop: the sale leaves in the ms of the trigger print, the news of it has no flight. With 4 ms more + 0.102, with 50 ms + 0.117: no gain hidden there. 18 stopped: - 26.2 with the stop, - 10.8 left to the 10 s.

## 3. The moment inside a stamp
**Another question, and the answer of the note hides the real one.** 0.25 of a rate of 0.1 % is 0.025 % of price, one tick of many coins. The first tick comes at once on some coin; it is not the fall.

| first print at | rates | stamps, coins | densest 10 ms hold | the same coins dealt again among the month's stamps |
|---|---|---|---|---|
| 0.25 of the rate | 0.1 % and more, 3+ coins (the note) | 277, 1 532 | 0.32 | 0.28 |
| 0.4 | 0.3 % and more, 3+ | 95, 361 | 0.48 | 0.35 |
| **0.4** | **0.5 % and more, 4+ (the coordinator)** | 18, 82 | **0.56** | **0.40** |

- The coordinator's four groups are true (13.10 00, 24.10 12, 20.11 16, 20.11 12); the first and the third are among the closest of the 18. In 14 of the 18 at least half of the coins stand inside 10 ms.
- The steepest 10 ms of each coin (rates of 0.3 % and more): two coins of one stamp within 10 ms in **0.36 of 640 pairs**, 0.16 when the coins are dealt again among the stamps of the same day. A common moment exists for a part of the coins, not for all.
- **Where the bulk starts,** steepest 10 ms of the stamp's mean move, p25 / median / p75 ms after T: October 160 / 263 / 311, November 267 / 291 / 311, December 281 / 309 / 330.
- **October holds two regimes.** Daily median: 1 - 6 October 285 - 315, 8 - 9 October 186 - 209, 13 - 24 October 139 - 199 (one day of two coins 49), from 28 October on 265 - 333. By hour 250 - 310, no hour stands out.
- Mean move over rate: 0.14 - 0.28 of it by 200 ms, 0.43 - 0.54 by 300, 0.78 - 0.88 by 400.

## 4. The late coins
- **1 419 entries, + 0.144 % is right** [+0.121; +0.168] by stamp.
- The set is not quite the one a trader has: it keeps only stamps where three coins do jump within 2 s. Every stamp with two coins and a first jump: 1 590 entries, **+ 0.134** [+0.114; +0.156].
- **All of it is the coins of 0.3 % and more:** 506 entries, + 0.481, won 89. Under 0.3 %: 1 084 entries, - 0.027.
- **Charged if opened before the bulk of the fall: 1 381 of 1 419, - 0.220 %.** By the coin's own fall (first print at 0.4 of the rate) 1 411, - 0.225. Always charged - 0.225. The coins of 0.3 % and more: - 0.301.

## 5. The sale
- The account is right: 741 entries, + 0.470 never charged, - 0.262 always, the mean charge 0.732.
- **«0.64 of the charged entries» is read wrongly:** it is the share of all entries that may be charged before the sum is zero, if the charge falls evenly. It does not fall evenly, it falls by time. At T + 4 ms 739 of 741 stand before the bulk, at T + 100 706: - 0.261 and - 0.276.
- After the bulk nothing is left: sent at T + 200 ms the 141 entries behind it pay - 0.044, at T + 300 the 436 pay - 0.160.
- **The exchange says it charges.** Binance's page on funding gives a position opened at 08:00:05 UTC as one that can still be charged, with a deviation of 15 seconds (an older copy: 1 minute): <https://www.binance.com/en/support/faq/360033525031> (read through a search, not opened). So - 0.26 is the number to expect, + 0.47 the hope.

## 6. Tests, CI, files
- GC and Quality: success on the head. `kb.py check` 0 errors. Merges with master bd0f2846a without a conflict. The eight tables compared are byte for byte those of the run.
- Tests hold the fill beyond the price, the refusal, the 20 ms, the take and the stop, the formula. **No test of `open_day`, of the caps or of the late coins.**
- No price of the shut half: 379 + 6 053 + 2 180 + 2 593 rows with a stamp, none on a shut day. The code reads of a shut day only the last two minutes before a stamp at 00:00. The 2025 list in `/dev/shm` holds rates, no price.
- 1.3 GB of premium zips stand only in `/dev/shm/tk1127-fundsec`. My windows of the open half: `/data/tk1127/funding-verify/win.bin.zst`.

## What to change
**The rule (code and page), before any shut price is read:**
1. Caps: 2 % for every coin on 1 October - 18 December. For 2025 the cap by month and coin comes from the paid rates alone (the largest paid, if many stamps stand exactly on it; the cap itself was public on the day), written into the page before the run. Beside the result: how many stamps stand at a cap. A test with a rate over the cap.

**Texts for the note:**
2. § 2, after the candidate's table: «To 15 December 250 fills, + 0.144 %; 16 - 18 December 49 fills, - 0.135 % (no stop + 0.197 and - 0.088). Without the best three coins the sum is + 12.5, without the best three blocks + 5.7.»
3. § 3: «The $ count every position in full, up to four at once. On one deposit of 500 $, first come: 68 $ a month with the stop, 138 $ without.»
4. § 4, for «No common millisecond was measured» and the months: «0.25 of a small rate is one tick: these ms are the first ticks. The bulk (steepest 10 ms, rates of 0.3 % and more) starts at 263 / 291 / 309 ms in October / November / December, median; on 8 - 24 October at 140 - 210 by the day. Two coins of a stamp fall within 10 ms of each other in 0.36 of the pairs against 0.16 by chance.»
5. § 4, the last line: «The 1 419 come from stamps where three coins jump within 2 s; every stamp gives 1 590 entries, + 0.134 %. All of it is rates of 0.3 % and more (506, + 0.481; the rest - 0.027). 1 381 of the 1 419 are opened before the bulk of the fall: charged, they pay - 0.220 %.»
6. § 5, the head of the last column and the last line: «share of all entries that may be charged before the sum is zero, if the charge falls evenly»; «739 of 741 entries at T + 4 ms stand before the bulk, and the exchange's own page says a position opened within 15 seconds after T can be charged: expect - 0.26 %.»

**H-577 in the bank:** «the same ms on all coins» goes to «the bulk 140 - 330 ms after T by the day, within 10 ms for a third of the pairs of coins».

## Development: what works
- **The order past the rate stands on its own**: k 1, 1.25, 1.5, 2 without a stop + 0.042, + 0.150, + 0.167, + 0.172, the same way by the next seller's price. It is the only one of the three that is on the receiving side.
- **One live probe answers two questions:** a small position opened at T + 5 ms and one at T + 400 ms, both ways. If the exchange pays a position opened after T, the buy of 299 fills would get 0.72 % a fill on top, seven times its own mean; the sale would lose as much.
- The regime of 8 - 24 October (the bulk at 140 - 210 ms) is a thing of the exchange that can be read from prints of any day: worth a column beside the shut sample, chosen by nothing.

## Not checked
- The ordinary overshoot (27 745 fills, - 0.097), T - 30 and T + 30 minutes, flights of 20 and 50 ms, the later cancels: read in the code, not counted again.
- The book: no snapshot was read, here or there. 287 of 299 fills have 500 $ traded beyond the price, + 0.092.
- 41 stamps at - 0.3 % and lower belong to coins that are not in the store: the shut sample takes such coins, the open half did not.
- The page's bar and its power: with the critic.
