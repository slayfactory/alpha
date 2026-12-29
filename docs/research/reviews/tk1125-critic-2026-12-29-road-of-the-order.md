# TK-1125 critic: the road of the order - which one cell carries 2025, and the marks for it

Reviewed: `kb/task/TK-1125/clean-2025.md`, `clean-2025/prereg.md`, `looks/src/assembly/forward/clean.rs`, `tools/p42/tk1125/clean-2025/srv.sh` @ 0f5b477ed (`t3/tk1125-clean-2025-b`). Verdict: **FIX before the run: the marks were written for 4 ms; at 7 ms B, C and D move, and G and H turn over.** Nothing of 2025 was opened.

Owner (29.12): «что такое новость. и как заявка идет 1.5 если у меня 4 мс задержка» · «нет задержку 4 мс не e2e. 4 мс только на постановку лимитки» · «ну давай сдеаем задержку 3 мс, что в целом тоже более менее реально» · «меня интересует всегда просадка и риск ревард» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии»

Row = largest fall % of 500 $ / risk-reward / $ (bad case % = one in twenty redraws of 3-day blocks is worse, the brake replayed). February - July | 1 October - 18 December 2026, seen days, LYNUSDT out, mean of four grids. «7 ms» = every second of sending takes its 6 or its 8 ms lots by the same coin toss in every set (model on measured lots). Brake = `sitecount::brake::LAUNCH`.

Scope vs owner words: «задержку 3 мс» -> the main cell stays 7 ms, and section 2 says how hard that is; «просадка и риск ревард» -> G is judged by $ per $ of bad case, not by $ alone; «ищем взлом» -> the 3 - 5 % sticks are kept unopened for the road the robot really has, not judged on a road where they cannot pass.
Speed first: stored lots only, no engine run; the replay takes 10 - 25 s a count on 3 threads; the dump of one cell of one range 164 - 502 s.
Drop basis: 7 conditions (marks A, B, C, D, F, G, H), 7 checked as detectors (keep and drop shares on histories of 168 days; A's $ over live and E at 8 ms), 0 only label.
False positive: a kept G says the brake did better on 2025 than sending a smaller size, not that losses come together there.
False negative: a reading at 7 ms alone can call version 4 weak where the real road (about 5 ms) pays. The 4 ms row of the text below catches that case and nothing else.
Axes: "one cell of 7 ms is the road" = false plus (harder than the measured road and harder than his own 3 ms). "Version 4 stands at 7 ms" = true plus on both ranges. "The sticks are worse than version 4" = true minus at 7 ms on October - December only, false plus at the measured road. "The brake costs too much at 7 ms" = false minus.

## 1. The best working variant at this road

**Version 4 with the brake, at every road from 4 to 8 ms; at 7 ms 8.5 / 1.79 / 2 915 (9.6) | 7.1 / 1.93 / 768 (8.1).** Without the brake 13.8 / 1.73 / 3 293 (18.1) | 9.7 / 1.92 / 911 (12.7).

## 2. Which cell: 7 ms carries the marks, 4 ms runs only after a dropped A, 8 ms not at all

Version 4 with the brake, $ (bad case %):

| road | February - July | October - December |
|---|---|---|
| news as measured + order 0.6 ms (29.12, quiet) | 4 009 (8.2) | 1 254 (8.2) |
| news + 1.3 ms (the whole round trip) | 3 786 (8.5) | 1 163 (8.2) |
| news + 3 ms (his number) | 3 189 (9.3) | 933 (8.5) |
| fixed 4 ms | 4 366 (7.4) | 1 381 (7.7) |
| fixed 5 ms | 3 919 (7.9) | 1 140 (8.2) |
| fixed 6 ms | 3 469 (8.5) | 848 (8.4) |
| fixed 7 ms | 2 924 (9.6) | 774 (8.4) |
| fixed 8 ms | 2 369 (10.2) | 699 (7.7) |

(5 and 7 ms = the mix of their neighbours, the middle of many tosses; the 2 915 | 768 above are one toss.) By $ the measured road is a fixed cell of about **5 ms**; his 3 ms is a cell of about **6 ms**, not 7, because the seconds with fast news give back more than the slow ones take. So 7 ms gives 23 - 27 | 33 - 38 % less $ than the measured road.

**Why 7 ms still carries the marks:**
1. It is his number plus the news, and it was named before the run.
2. The rush was not measured. All 60 orders went in quiet minutes and none at the touch.
3. The news of 2025 may be slower (section 3): 4.4 + 3 = 7.4 ms.
4. A, B and the new G are still kept there on almost every history of the seen size. So a keep at 7 ms holds on every faster road, while a keep at 4 ms says nothing about a rush.

**What it costs:** $ of 2025 at 7 ms are a floor, not a forecast. The report must say so beside the row.

**4 ms:** a second pass after a *dropped* A only. The plan's rule is the other way round (after a kept A), where 4 ms can change nothing: a keep at the harder road already stands. After a drop it separates "version 4 does not pay" from "version 4 does not pay at 7 ms". It can turn the drop into «too few to say: the road decides», never into a keep, and it has no other mark. **8 ms:** out; no decision hangs on it.

## 3. Is the news of 2026 a fair guess for 2025?

**Fair as a middle, not proven; if it is off, 2025 is slower.** Middles by day (`feed-lateness.md`): 1 February 4.4, 1 March 4.5, 1 April 3.9, 1 May 3.4, 1 June 3.6, 1 July 2.9, 1 October 3.3, 1 November 3.3, 1 December 3.2 ms. The slow days lie before Binance split its futures websocket into `/public`, `/market` and `/private` (old address closed 23.04.2026, by the changelog). That is a coincidence in time; the cause is not proven. All of 2025 lies before the split, so 4.4 is the nearer guess than 3.3.

Unknown: no day of 2025 was measured; the recorder's machine is not ours; 13 - 138 sends a day stand behind each middle. What would answer without opening a price: the two time columns only (exchange time, time heard) of the free Tardis days 1 May and 1 June 2025, which lie before the closed range. Not done, it needs the coordinator's word.

## 4. Is 3 ms fair for placing an order?

**Yes, as the hard side: 2 - 5 times the quiet one-way time.** Ours (29.12, AWS Tokyo, 60 post-only orders): send to answer 1.32 ms at the middle, 1.51 at 90 of 100, 6.0 at 99; one way about 0.6, under 1.3. From outside: a trader on the Binance forum, July 2024, AWS Tokyo, futures over websocket, saw 4 - 6 ms from send to `updateTime` ([thread 21334](https://dev.binance.vision/t/server-delay-and-overloaded/21334)); another in the same thread 10 - 15 ms, with «Server is currently overloaded» on futures in critical conditions; a futures round trip of about 6 ms against 1.6 on spot ([thread 21511](https://dev.binance.vision/t/usd-m-futures-high-websocket-api-latency/21511)). I found no published order time for 2025 - 2026. So 2024 stood above his 3 ms, and today's quiet minute stands far below it.

**Only a timed order can show:** the second of a blow on that coin (queue, overload answers), an order at the touch, the robot's own work between the print and the send, the fill's news on the user stream, and the tail (at 99 of 100 our 60 orders are one order). A cheap test: the same 6 $ post-only order sent at the moment of a blow, on the far side 3 % away. There are about 45 sticks of 3 % a day, so one day answers.

**A trap at launch** (outside, nautilus_trader [issue 5629](https://github.com/nautechsystems/nautilus_trader/issues/5629), 9 - 10.11.2026, Google Tokyo): `@aggTrade` on `/market` comes 130 - 150 ms late; raw `@trade` on `/public` 3.8 ms and `@bookTicker` 3.7 ms at the middle. The robot must hear `@trade` on `/public`.

## 5. The marks at 7 ms

Bars by the plan's own rule (`clean-2025.md:76`): a $ bar is the half-width of its difference on February - July, rounded to ten, and is set again only where that moved by a tenth or more. Half-width = half of the 2.5 - 97.5 % span over histories of 56 three-day blocks (168 days); 7 ms from 2 000 histories. «Keeps / drops» = of 100 such histories of the seen size, February - July and October - December.

| mark | 4 ms bar | half-width at 4 ms -> 7 ms | 7 ms bar | keeps / drops |
|---|---|---|---|---|
| A own $ | +820 | 825 -> 744 (moved 9.8 %) | **+820, stands** | own $ alone 100 / 0 and 100 / 0 |
| A $ over live | +450 | 465 -> 452 at 8 ms (no 6 ms lots of live) | **+450, stands** | all of A at 8 ms 95 / 0 and 100 / 0 |
| B | +390 | 387 -> 310 | **+310** | 90 / 0 and 100 / 0 |
| C | +50 | 49 -> 70 | **+70** | 6 / 17 and 1 / 32 |
| D | -40 | 36 -> 49 | **-50** | 70 / 4 and 52 / 9 |
| E | +450 | 450 -> 449 at 8 ms | **+450, stands** | at 8 ms 98 / 0 and 100 / 0 |
| F | four conditions | - | **as they were** | 19 / 81 and 65 / 35 |
| G, old text | 0.90 / 0.85 $ | - | out | 25 / 26 and 5 / 65 |
| **G, new text** | - | - | **1.10 $ per $ of bad case** | **99 / 0 and 91 / 1** |

**Why G's text changes.** At 4 ms the brake cost 4 - 5 % of $; at 7 ms it costs 13 | 17 %, because more lots stand in a fall. Bad case falls by 43 | 36 % at the same time. The old bar on $ alone would drop, on 65 of 100 October - December histories, a brake that earns 1.30 - 1.52 times as much per $ of bad case. The new bar asks the brake to beat a plain smaller size, which leaves $ per $ of bad case where it was (1.00).

G / set 2 at 7 ms, 5 / 50 / 95 %: fall 0.53 / 0.68 / 0.85 | 0.62 / 0.73 / 0.88; bad case 0.49 / 0.57 / 0.73 | 0.52 / 0.64 / 0.74; $ 0.81 / 0.87 / 0.93 | 0.74 / 0.83 / 0.90; $ per $ of bad case 1.22 / 1.52 / 1.79 | 1.14 / 1.30 / 1.56; risk / reward -0.03 / +0.04 / +0.12 | -0.12 / -0.03 / +0.05.

**How far the middle of 6 and 8 can be off.** Test: 6 ms guessed from the 4 and 8 ms lots, against the real 6 ms lots. Half-widths 764 against 748 (own $) and 333 against 330 (B): good to 2 %. $ 3 705 against 3 789 | 1 154 against 1 011; fall 13.9 against 12.4 | 8.8 against 11.4. The step from 6 to 8 is half as wide, so about a quarter of that error (model): $ up to 1 | 4 %, fall 1 - 3 points. The bars are safe; a printed fall at 7 ms is not, until the real lots stand there.

**C is near blind here, D is weak.** Seen size of C at 7 ms: +41 $ on February - July, +4 on October - December, against a bar of 70; it is kept on 6 | 1 of 100 histories, so «too few to say» or a drop is its likely answer and the limit stays at the stop's price. D: +23 and -3; a kept D means «not worse», as the plan already says.

## 6. H (the 3 - 5 % sticks) goes out of this reading

| road | $ per % of bad case, H | the same, version 4 with the brake |
|---|---|---|
| measured (order 0.6 - 1.3 ms) | 150 - 140 / 35 - 31 | 98 - 90 / 31 - 28 |
| order 3 ms | 110 / 21.4 | 68 / 21.9 |
| cell of 7 ms | 101 / 15.2 | 61 / 18.5 |

(February - July / October - December.) At 7 ms the seen October - December size drops H on 89 of 100 histories and the February - July size never does. **So a mark at 7 ms answers "how long is the road", not "do the sticks pay".** On the measured road the sticks are better on both ranges. Reading them now would spend the only unopened days on the wrong question. They wait for the robot's own timed road; the run also gets 1.5 - 2 h shorter (estimate of the pass's cell).

## 7. Which stored lever turns its sign (8 ms against 4 ms)

| lever | at 4 ms, $ | at 8 ms, $ | turns? |
|---|---|---|---|
| order 0.05 % short | +884 / +48 | +601 / +22 | no |
| long on a still coin | +1 540 / +332 | +711 / +295 | no |
| 1 s life | - | costs 75 $ on October - December, fall 9.7 -> 8.1, risk / reward 1.75 -> 1.86, the same $ per bad case | no |
| size by the book; limit at the stop | - | without them 773 (17.4) and 619 (19.3) against 830 (11.6) | no, they help more |
| bounce 2 % against a smaller one | - | smaller adds 99 - 281 on February - July, inside the noise; on October - December only 1.5 % does (+51) | no, 2 % stays |
| **early third at 2.5 %** | risk / reward +0.08 / +0.02 | **0.00 / -0.05, $ -53 / -35** | **yes: it no longer pays** |
| **limit 0.25 % better (mark C)** | +33 on October - December | +44 with risk / reward -0.04; **-6 on October - December, fall and bad case worse** | **on October - December only** (back to +12 there when the fill's news is counted once, section 8) |

The third turns by a hair (35 - 53 $, inside the noise), so it stays in version 4 as frozen. Version 4 without the third at 8 ms, October - December: 8.2 / 1.91 / 864 (11.9). No new lever is chosen.

## 8. The engine counts the news twice after a fill

A stop's print counts only from fill + one road, and the sale leaves one road later. So the earliest stop fill is fill + two roads; the early third waits the same. In life the fill's print is itself the news, so one road is enough. Re-read on the stored walks (model): at 8 ms with the brake 2 369 -> 2 654 | 699 -> 831 $, risk / reward 1.74 -> 1.79 | 1.84 -> 1.93, bad case 10.2 -> 9.6 | 7.7 -> 7.6; at 7 ms on October - December 768 -> 862. **Do not change it for 2025:** it leans the same way in every set and it is the hard side. Say it beside the row. For the robot it is a lever: the stop must be armed by the print that fills us, not by the exchange's fill message.

## 9. Ready texts, word for word

**T1. `clean-2025.md:80`** - the heading: «### The marks (7 ms, the main delay; re-set 29.12 before the run, `tk1125-critic-2026-12-29-road-of-the-order.md`)». In the paragraph under it, instead of «printed at 4 ms (8 ms after a kept A)»: «printed at 7 ms (4 ms only after a dropped A)».

**T2. `clean-2025.md:102 - 104` and the same rows of `prereg.md:41`:**
- A and E: not a letter changes (+820, +450; +450).
- B, keep: «>= +310 $ and fall not larger by > 4 points». Drop: as it is.
- C, keep: «>= +70 $ and fall not larger». Drop: as it is.
- D, keep: «risk / reward higher, fall not larger, $ not lower by > 50». Drop: as it is.
- F: not a letter changes.

**T3. `clean-2025.md:76`, a new sentence at its end, and the same after the marks' table of `prereg.md`:** «For the main delay of 7 ms (29.12, before the run, from the seen 6 and 8 ms lots) the half-widths are: A 452 (8 ms), B 310, C 70, D 49, E 449 (8 ms), version 4's own $ 744. By the same rule A, E and the +820 $ stand; B moves to +310, C to +70, D to -50.» In `clean-2025.md:110` and its twin in `prereg.md`, first: «At 4 ms:»; after it: «At 7 ms a true C of the seen size (+41 | +4 $) is kept on 6 | 1 of 100 histories.»

**T4. G, `clean-2025.md:129` and `prereg.md:51`:** keep: «largest fall and bad case <= 0.9 of set 2's, $ per $ of bad case >= 1.10 of set 2's, risk / reward not below by more than 0.10»; drop: «fall not smaller, or $ per $ of bad case below set 2's». In `prereg.md`, instead of the sentence with the 4 ms shares («G / set 2 at 5 / 50 / 90 % ... drops it in 0 | 2»): «G / set 2 at 7 ms, 5 / 50 / 95 % of histories of 56 three-day blocks, February - July | October - December: fall 0.53 / 0.68 / 0.85 | 0.62 / 0.73 / 0.88, bad case 0.49 / 0.57 / 0.73 | 0.52 / 0.64 / 0.74, $ 0.81 / 0.87 / 0.93 | 0.74 / 0.83 / 0.90, $ per $ of bad case 1.22 / 1.52 / 1.79 | 1.14 / 1.30 / 1.56. Such a history keeps G in 99 | 91 of 100 and drops it in 0 | 1. A plain smaller size would stand at 1.00.»

**T5. The road, instead of «their numbers ... are not re-set yet: the critic's text comes before the run» (`clean-2025.md`, «The delay») and as a new line of `prereg.md`:** «One reading at 7 ms for the whole road carries every mark: the news as measured in 2026 (3.3 | 3.7 ms at the middle, 4.4 - 4.5 on the two oldest days) and his 3 ms for the order. It is the hard side: by $ the road measured in quiet minutes on 29.12 (order about 0.6 ms) is a cell of about 5 ms, and his 3 ms one of about 6. So a keep holds on every faster road, and the $ of 2025 are said as a floor. The news of 2025 was not measured. After a fill the engine counts the news twice; this too is on the hard side and the same in every set.»

**T6. The second pass, instead of «Another delay is a second pass, only after a kept A, off by default» and of `prereg.md:3` «a pass at 4 or 8 ms runs only if ... A is kept»:** «A pass at 4 ms runs only if the 7 ms reading drops A. If A's four conditions hold at 4 ms, A is «too few to say: the road decides» and nothing is adopted; if not, the drop stands. No other mark is read at 4 ms. No 8 ms pass.» The lines on 8 ms (`clean-2025.md:167`, `prereg.md:65`) go out.

**T7. H, instead of the text of `clean-2025.md:178` and `prereg.md:53`:** «Row H and the sticks S are not read here and no number of S on these days is opened. At 7 ms the seen days split (February - July keeps H, October - December drops it), so the mark would answer the length of the road. They are read once, on these same days, when the robot's own road has been timed at the moment of a blow: one cell of that road, marks written from its seen lots before.» The seen-days line of H stays in `small-sticks.md` only.

**T8. `clean.rs`:** `judge`: B `390.0` -> `310.0`; C `50.0` -> `70.0`; D `-40.0` -> `-50.0`; A, E, F stand. Constants: `G_USD` and `G_USD_DROP` go; `G_PER_BAD: f64 = 1.10` and `G_RR: f64 = 0.10` stand. G's keep: `x.fall <= G_FALL * y.fall && x.bad <= G_BAD * y.bad && x.usd / x.bad >= G_PER_BAD * (y.usd / y.bad) && x.rr >= y.rr - G_RR`; drop: `x.fall >= y.fall || x.usd / x.bad < y.usd / y.bad`. If set 2's $ is not above zero, G is «too few to say» (a ratio of losses says nothing). A test for each word.

**T9. `srv.sh`:** `SET=0` (:27). The check at :39 - 41: the second flight is 4 only and needs a written verdict `Drop` for A, not `Keep`; a missing file still refuses.

**T10. Said first in the report, no mark:** «7 ms is the hard side: on the seen days the road measured on 29.12 earned 1.3 - 1.4 | 1.5 - 1.6 times the 7 ms row. 2025 was not read there.»

## 10. What must be checked when the 7 ms lots exist

One line for the plan: «On the seen 7 ms lots, before the word: `--widths --flights 7`; a bar of A, B, C, D or E is re-derived only where its half-width on February - July differs by a tenth or more from A 452, B 310, C 70, D 49, E 449, own $ 744; G / set 2 must lie inside the 5 - 95 % spans above; live's and the autumn's rows at 7 ms must be there (mine stand on 8 ms).»

## 11. Not checked

- Live and the autumn's choice at 7 ms: no 6 ms lots of them are stored, so A's $ over live and E rest on 8 ms (live 21.1 / 1.39 / 1 197 | 19.5 / 1.38 / 310, version 4 17.6 / 1.63 / 2 802 | 8.1 / 1.86 / 830).
- A real 7 ms lot: all 7 ms rows are the mix.
- Whether the news and the order's time are slow in the same second. If they are, the measured road is worse than 5 ms in a rush.
- The news of any day of 2025.
- A full place list with the 7 ms cell: a mix of 6 and 8 by second keeps each second whole, but not the queue between seconds.

Looks: 6 roads x 2 ranges, 5 fixed cells, 9 sets, 2 wordings of G, 3 of H; all on seen days, none of them picks a new version.

## 12. Development

1. **The order timed at a blow** (section 4): one day of 6 $ orders. It moves the $ most: from the 7 ms cell to the measured road it is +1 085 | +480 $, more than any stored lever.
2. **The stop armed by the filling print** (section 8): +285 | +132 $ at 8 ms with the brake; no new data, only the robot's design.
3. **The sticks on the measured road**: 150 against 98 $ per % of bad case; then their one clean reading on 2025.
4. **The news by day, 1 May and 1 June 2025**: two time columns, no price.

## Deviations

- srv ran out of memory at 23:22:10 UTC on 28.12. The kernel stopped a walk of the clean-2025 executor (`tk1125-clean-setseen.service`, 'oom-kill'), 18 s after my own build had been stopped at 3 983 MB free. That run must be repeated. Readers of 7 - 10 GB each were running side by side.
- My later dumps started only at 7 - 9.5 GB free and were stopped by my guard under 5 GB.
