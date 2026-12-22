# TK-1125 verifier: `t3/tk1125-site-line`, the fourth book «4 мс» (22.12.2026)

Head `63c12c488d4d0d6adf0b1fc5f966d21c27b9cbba`; own diff against the merge base 67c23d61f: 10 files, +452 −38. GC and Quality: success. No conflict with `t3/tk1125-line-late` @ 51ee35877 and 5f5cecf6e. The live page is byte for byte the branch's `index.html`. **Verdict: RETURN**, for one wrong picture (two trades), one false percentage on the three old books and one false chip (§ 1). The book itself, its money and 319 of 321 pictures are right.

No verdict on the money, that is the critic's.

## 1. To repair
1. **The stop is drawn wrong on two trades: BULLA long 27.10 10:21:06 (row 133) and BULLA short 10:21:16 (row 134).** `flight_lots.rs:49`, the key of `entry` is (phase, job, coin, pos) without the side. The engine numbers positions per side, so a long and a short share «pos 1» and their entries are averaged.

| trade | stop drawn | the engine's stop | what he sees |
|---|---|---|---|
| 133 long, entry 0.11047 | 0.109567 | **0.104946** (5 %) | 1 899 prints beyond the line, from 1.2 s after the entry; the trade stands 9.5 s more and leaves in plus |
| 134 short, entry 0.11809 | 0.118577 | **0.121411** (2.81 %) | the line stands 0.41 % from the entry, not 2.81 % |

   Seen on the live page too (picture taken on Sofia). That is the worst fault of the brief: a trade that does not obey its own stop. **Repair: `t.sd` into the key of `pos`**, then `lots.tsv` and the trade files again. The index and the $ do not move. In all four grids five position numbers are shared by both sides; no side has a position of two lots, so nothing else in `lots.tsv` changes. README «a position of two lots is two rows» describes a case this book does not have.
2. **«От 500 $» and the drawdown in % stand on the three old books as well** (`index.html:423`, `:424`, `:432`). There 500 $ is one limit, not the deposit, and up to 16, 14 and 14 limits are open at once (8 000 and 7 000 $). The page now says «Текущая» +428 %, drawdown 208 %; «Новый импульс» +463 %, 183 %; «Плюс ведём» +621 %, 186 %. **Repair: the column and both percentages only when the book is `wk-line4`.**
3. **The chip «снято до налива» counts the sends the exchange rejected** (`index.html:261`, `L.n_drops`). 55 trades have such a send, on 37 of them the robot took back nothing; on row 133 the chip says «снято до налива 1» and the chart says «отклонена биржей». **Repair: «не встало до налива», or the two counts apart.**
4. Small, not a reason alone: README line 19 still names `macd-book`, the code keeps `macd-book2`; the note «отправлена …» has a filled ground and hides the tape under it (on row 133 the low itself): put it off the price or without the ground.

## 2. The recount (item 1): equal
From `run/p0/fills.tsv` (325 lots of cell 403) and `walk-cap.tsv`, my own account of the 500 $: 321 kept, the same 321 as the index; exit moments, prices, sizes and $ equal.

| | all | long | short |
|---|---|---|---|
| trades (won) | 321 (158) | 153 (77) | 168 (81) |
| net $ | +455.76 | +321.87 | +133.90 |
| mean win / mean loss | 1.63 | 1.91 | 1.40 |
| drawdown $ | 44.82 | 27.38 | 95.19 |
| worst $ | −17.37 | −9.78 | −17.37 |
| Sharpe, page (UTC days) | 6.50 | 4.69 | 2.31 |
| Sharpe, reader (GMT+4 days) | 6.42 | 4.53 | 2.28 |

- Months: October +322.49 (156), November +53.84 (81), December +79.42 (84), the same by UTC and by GMT+4.
- **Sharpe: both are right.** The page cuts days at 00:00 UTC, the reader at 00:00 GMT+4; the same function gives me 6.503 and 6.423. The page's hint says «Все календарные дни периода (UTC)», which is what it does; README names both. Nothing to change.
- The page's own arithmetic, run in node on the served index, gives the same numbers as the table and as the picture.
- The real price by my own walk of the stored books (last book before the exit, cut at the last print, level by level): 316 known exits, page +460.58, mine **+456.88** $; per exit 0.75 bps at the median, 4 at p95, 38 at the most (row 50). The other five have no live book at the exit, the page says so and takes the worst quarter: −4.81 $.
- «Сетка 1 из 4» is not a lucky one: +456 against +451 $ a grid over the four.
- Beside, for the critic: with the cap at our own side's last print the book has about +426 $, at the next book about +436.

## 3. The pictures (item 2): all 321 replayed from the tick store, not ten
My own code from the raw prints: the blow, the running extreme, the 2 % bounce, the send, the arrival 4 ms later, rejection or cancel, the next send, the fill by the first print beyond, the stop, MACD 12 / 104 / 42 on 250-ms bars, the exit.

| what | equal |
|---|---|
| blow of 5 % in 1 s, its reference price | 321 of 321 |
| send, arrival, price, extreme | 321 |
| the dropped sends: number, kind, moments, prices | 321 (171 cancelled on 153 trades, 66 rejected on 55) |
| fill moment and price | 321 |
| moment of the MACD break; the drawn histogram | 321; within 0.006 % of its height |
| the drawn stop against the engine's | **319** |
| kind and moment of the exit under the drawn stop | **319** (rows 133 and 134) |
| prints of the served tape file against the store | 11 of 11 |

Ten of them by hand, GMT+4:

| row | trade | dropped before | sent → filled | entry, stop | break → exit | exit drawn (mine) |
|---|---|---|---|---|---|---|
| 110 | IRYS long 24.10 | cancelled 46.525 at 0.09906 | 05:55:46.529 → 47.172 | 0.09854, 0.09695 | 58.875 → 58.888 | 0.102350 (0.102358) |
| 224 | PORTAL short 28.11 | cancelled 15.299 at 0.02119 | 06:57:15.303 → 15.810 | 0.02125, 0.02179 | 19.625 → 19.641 | 0.020706 (0.020710) |
| 254 | TAKE short 05.12 | cancelled 46.847 at 0.06013 | 06:11:46.851 → 47.308 | 0.06023, 0.06124 | 56.625 → 56.635 | 0.060486 (0.060491) |
| 193 | AKE short 13.11, stop | none | 10:14:32.139 → 32.164 | 0.003474, 0.0035195 | stop → 32.291 | 0.0035135 (0.0035140) |
| 221 | PORTAL short 28.11, stop | none | 06:30:49.996 → 50.001 | 0.0450, 0.045603 | stop → 50.007 | 0.045201 (0.045206) |
| 305 | POWER short 16.12, stop | none | 16:19:59.615 → 59.620 | 0.1700, 0.172176 | stop → 20:00.153 | 0.174024 (0.174020) |
| 13 | AIN short 03.10, stop | rejected 35.732 at 0.05107 | 21:30:35.736 → 35.741 | 0.0520, 0.053034 | stop → 39.180 | 0.052949 (0.052939) |
| 52 | Q short 17.10 | rejected 20.772 at 0.13358 | 20:49:20.776 → 20.781 | 0.1350, 0.137074 | 30.875 → 30.881 | 0.129322 (0.129313) |
| 4 | BOB long 01.10 | none | 18:30:21.506 → 25.373 | 0.01368, 0.013265 | 38.625 → 38.903 | 0.0138886 (0.0138900) |
| 50 | AGT long 17.10, stop | rejected 19.856 at 0.071863 | 19:47:19.860 → 19.865 | 0.070808, 0.069500 | stop → 19.882 | 0.069939 (0.069674) |

- He may ask about six stops that end in plus (+21.6 $; rows 51, 214, 248, 280, 292, 304). They are by the rule: the price touches the stop and is back beyond the entry 4 ms later, when the order gets there (all six).
- «Стоп четверть выноса» is a quarter of the way from the reference price to the extreme, 5 % at the most; the limit holds on one trade (row 133).

## 4. The old books and the words (items 3, 4)
- The indexes of `wk-macd-p` / `-n` / `-s` are of 21.12 23:20, 22.12 03:17 and 03:43 UTC, md5 8f5e0e16…, 0f943f37…, 7038fc83…; no file in the three directories is newer than 03:44. 317 tick files were added at 19:03 – 19:05, none under a name an old book uses; none of theirs is missing. The switch, the periods 6 / 52 / 21 and their own marks are kept; only § 1.2 changes what they show.
- The line under the title is true: grid 0 of 4, exits at the real book cut at the last print, 4 ms in and out.
- Neither the page, the index nor README says the cancel earns anything.

Not checked: the choice of the 25 coins at the moment of the blow; the dark theme and a phone's width; the page's gear with other periods.

Scope vs owner words: «выгрузи пока сделки на сайт и эквити» - done, 321 trades and the curve; «просадки нет. почему метрики не написал основные?» - drawdown, Sharpe, wins, worst, months are there and right for this book.
Speed first: stored runs, books and ticks, scripts of 1 - 30 s, no engine, no build.

RETURN t3/tk1125-site-line 63c12c488d4d0d6adf0b1fc5f966d21c27b9cbba
