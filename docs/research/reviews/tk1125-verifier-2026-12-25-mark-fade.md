# TK-1125 / H-548, verifier: against the mark's wave, the closed half

Branch `t3/tk1125-mark-fade` @ 96b201b02ea235f062072da4efffd94fe6229db9. Page PS-1555, amendment PS-1556. 25.12.2026.

**RETURN.** The lots, prices and bands are right to the lot. Two readings are not:
1. **Rule 2's word «given back» rests on a zero picked with hindsight.** With the zero the page writes, the closed half gives +0.033 [-0.030; +0.106]: not decidable, sees 0.10 %.
2. **The row «a live lot of ours beside, -1.052» is made by live lots that came after our way in.**

Rule 1's word stands: not decidable, sees 0.35 %.

- Scope vs owner words: «оч сильно изучи марк. поверхностные выводы ложно положителные ложноотрицательные не нужны» - the branch does what the page says and no more; point 1 is a false positive of that kind. «проверь еще с ебаным шагом цены монеты» - the step is there, both halves, recounted in § 4.
- Speed first: no engine run. Own reader over every mark row and its tape 3 min on 3 cores, the comparison and the zeros 53 s, a second pass over the big rows about 4 min on 2 cores beside a 1.5-core job (3.5 cores for about a minute, over the 3 allowed). Scratch was in `/dev/shm`, removed.

## 1. The lots, by an own reader
Own Rust program, no code of `alpha` linked: `.tk` days decoded, both mark stores merged, rows, conditions, fills, one lot a coin, step.

| | mine | the branch's | equal |
|---|---|---|---|
| rule 1, open / closed | 3 774 / 4 034 | 3 774 / 4 034 | all |
| rule 2, open / closed | 14 223 / 15 901 | 14 223 / 15 901 | all 30 124 (23 of them after I mended my own midnight guard) |

- Every closed block has the same count; block 22: 939 lots of rule 1, 3 583 of rule 2.
- The fine-step label is equal on every lot. The branch's zero is reproduced lot by lot for rule 1 (all 7 808).
- 15 lots drawn by a hash equal to the fourth decimal, five of them from 4 December 22 h: PEOPLEUSDT +2.2897, ONUSDT -3.9570, SCRUSDT +1.1227, SAGAUSDT +3.8804, CGPTUSDT without 500 $ in both. The others: IRYSUSDT (two), ORDERUSDT, BLESSUSDT, BIRBUSDT, FIGHTUSDT, SFPUSDT, GOATUSDT, AGTUSDT, FOLKSUSDT.
- Bands by an own bootstrap: rule 1 [-0.109; +0.389] by blocks, [+0.031; +0.267] by coin-days; rule 2 with the branch's zero [+0.068; +0.210]. The wider one is taken, as the page says.
- The journal of srv shows one run of `--stage read`, 21:12:36 UTC, after the amendment (20:59 UTC).

## 2. The zero looks into the future (blocks the landing)
**The page:** «the five nearest seconds with a row under 0.05 %». The amendment: «quiet seconds of any coin in the same half». Neither says that only some seconds are asked.

**The code:** a quiet second enters the pool only if it lies (a) within 45 s **before or after** a row of 1 % (or of 0.3 % of debt), or (b) inside a 5 % blow of a list made afterwards (`fade/rec.rs:110` and `:131`, `fade.rs:213`; the same in the critic's `ext.rs`). A second taken because a row of 1 % came some seconds later is a second after which the price went on.

Quiet seconds of rule 2, closed half, against their 10-s way, no fee:

| quiet seconds | mean | n |
|---|---|---|
| the branch's pool | -0.133 | 46 407 |
| of it, a row of 1 % within 45 s ahead | **-0.299** | 25 424 |
| of it, none ahead | +0.067 | 20 983 |
| every quiet second of the store | -0.029 | 264 118 |

The lot less its zero, five nearest by the same five things, only the pool changed:

| | the branch's pool | every quiet second (the page's words) |
|---|---|---|
| rule 2, closed | +0.135 [+0.066; +0.217] | **+0.033 [-0.030; +0.106]** |
| rule 2, open | +0.221 [+0.184; +0.263] | +0.120 [+0.089; +0.156] |
| rule 1, closed | +0.409 [+0.190; +0.629] | +0.257 [+0.036; +0.477] |
| rule 1, open | +0.514 [+0.430; +0.622] | +0.338 [+0.261; +0.430] |

I attacked this finding:
- **Match.** The twins stand as near the lots in the large pool as in the small one (all five things within 0.09 of a standard deviation).
- **Only what is known at the stamp.** Quiet seconds with a row of 1 % in the 45 s before: rule 2 closed +0.023 [-0.037; +0.095]. Quiet seconds more than 5 s after such a row: +0.042 [-0.037; +0.135]. Both without the largest coin.
- **One coin or one day.** With every quiet second: +0.032 without the largest coin, +0.026 without the largest day, both bands over 0. 11 of 13 blocks are above zero, blocks 4 and 22 below.
- **The other way.** A pool with no row of 1 % ahead would be hindsight too (it turns the sign, -0.127), so I do not use it.

So on the closed half the word of rule 2 is **«not decidable, sees 0.10 %»**; on the open half it still comes back. It is no «no»: the sign is the same on both halves. This is no new variant of the rule, the lots are untouched.

**The critic's record uses quiet seconds from the same reader** (his +0.520 and -0.170 for rule 1, +0.220 for rule 2, and the push itself, +0.270 at + 250 ms and +0.010 at + 5 s). The first three are recounted above on the open half. The push's own numbers are not checked and need it.

## 3. The code against the page
Agree: rows and resets; the last print before the stamp against the one 10 s earlier; the push at + 200 ms; 500 $ from + 250 ms and from + 10 000 ms; 0.07 off; one lot a coin by the rows that pass both conditions; halves by blocks of 3 days; LYNUSDT and the last half hour out; Holm; the leave-outs; lots without a price counted. No look ahead in the lot itself.

Hindsight in the rows beside:
- the zero, § 2;
- «a live lot of the same side within 10 s» takes 10 s **either side** of the stamp (`fade/report/table.rs:270`), § 4;
- «inside a blow, none before» is by the list, from 8 s before the blow's start: not known at the stamp.

CI of the head SHA: GC and Quality both success. The lints of `mark-event` (d72ec80de, 0f2bdeb92) are an unused field, two type names and an `allow`: no computing line. The critic's folder and record equal 7e8b053b8.

**The branch does not merge clean** into master 15a81024b: `kb/task/TK-1125.md` and `looks/src/main.rs`. The merge makes a new head, so CI has to be read again.

## 4. The rows without a word
**The step.** It is the day before's, known at the time (no closed lot without a day before, one open).

| rule 1, after 0.07 | closed | open |
|---|---|---|
| fine step | +0.438 [+0.284; +0.582], 1 294 lots, 59 coins | +0.551 [+0.443; +0.689], 1 407 lots, 72 coins |
| the rest | +0.022 [-0.267; +0.355], 2 719 | +0.231 [+0.119; +0.340], 2 353 |

- Fine step without the largest coin: +0.407 closed, +0.549 open. 12 of 13 closed blocks above zero.
- Part of the distance to the rest is one minute: 190 of the 193 lots of 4 December 22:47 are «the rest». Without that minute (seen after the read, not a word) the rest makes +0.143 [-0.043; +0.362], the fine step +0.444.

**A live lot beside.** Split by when the live lot came:

| rule 1, after 0.07 | closed | open |
|---|---|---|
| live lot there by our way in | -0.061 [-0.755; +0.741], 344 | +0.656 [+0.294; +0.985], 316 |
| live lot only after our way in | **-4.359 [-5.662; -2.620], 103** | **-2.443 [-3.366; -1.317], 95** |
| none | +0.308, 3 566 | +0.401, 3 349 |

The live rule enters when the price has gone further against us: the row tells what happened after, not whom to avoid. «No live lot beside, +0.308» is cleaned by the same hindsight.

**Late in and long out**, own count: in at + 500 ms +0.038 closed, +0.220 [+0.147; +0.304] open; out at 60 s +0.368 closed [+0.170; +0.589], +0.334 open. Equal to the note.

## 5. 4 and 5 December: real prints, two events
- 845 lots, -441 % summed. **One minute, 4 December 22:47 UTC: 193 lots in 122 coins, -309 %. One coin, BULLAUSDT, 5 December 05:59 - 06:02: 14 lots, -132 %.** The other 638 lots sum to about 0.
- **Not a hole.** The tape's minute equals the exchange's own candle in high, low, close and dollars (BULLAUSDT within 7 $: one print at the minute's edge): ONUSDT 191 410 $, SAGAUSDT 356 701 $, JCTUSDT 1 191 677 $, BULLAUSDT 4 432 117 and 2 779 068 $. The longest silence within 10 s of a lot is 4.0 s, the median of the minute 0.7 s.
- **Not a stale mark.** At most 5 rows of an unmoved mark before a row of that minute.
- **Not one lot counted twice**, but one event counted in 122 coins: BTCUSDT went from 46 994 to 45 000 in three minutes, 172 of the 193 lots bought, 60 made money. The band by 3-day blocks holds it as one; the band by coin-days does not.

## 6. Texts for `mark-fade.md`, ready to paste
1. Line 11, after the zero is mended in the code (every quiet second of the half): «| 2, «the push is the row's and is given back», less its zero, no fee | **not decidable, sees 0.10 %** | **+0.033 [-0.030; +0.106]** | 15 900 |». Line 10: «+0.257 [+0.036; +0.477]». The «less zero» column, the row «the zero itself» and the card's paragraph follow from the same run.
2. Under the table: «The first reading of 24.12 took its quiet seconds only from 45 s round a row of 1 % and from inside 5 % blows, a choice made with hindsight: +0.135 [+0.068; +0.210] for rule 2 and +0.409 for rule 1. The verifier found it; the lots did not change.»
3. Line 13: «Rule 1: the page's word is «not decidable», not «no»: the mean after fees is above 0, its band crosses 0 (p 0.26; the largest p of the six bands is 0.40). Against a quiet second the lot is +0.26 better.»
4. Line 43: «a live lot of the same side there by our way in | +0.656 (316) | -0.061 [-0.755; +0.741] (344)» and «a live lot only after our way in (hindsight) | -2.443 (95) | -4.359 (103)». Line 44, add «(hindsight: none within 10 s after either)».
5. Line 46: «inside a blow by the list (known after), none before».
6. «What stands against it», first point: «The mean clears the two fees (+0.156 after them), its band does not. The loss of 4 and 5 December (845 lots, -441 %) is two events: the minute 4.12 22:47 UTC (193 lots in 122 coins, -309 %) and BULLAUSDT 5.12 05:59 - 06:02 (14 lots, -132 %). Real prints, equal to the exchange's candles.»
7. The same, second point, for «Late kills it»: «Late costs 0.12 - 0.13 by + 500 ms: +0.038 [-0.195; +0.245] closed, +0.220 [+0.153; +0.302] open.»
8. After the $ table, for «by these days the form as it stands loses the deposit once»: «A fall of 894 $ from the peak is more than the 500 $ deposit: begun on 4 December, the form loses the deposit; begun earlier, it gives back what it had made.»
9. Under the step table, add: «190 of the 193 lots of the minute 4.12 22:47 are coins of the rest; without it (seen after the read) the rest makes +0.143 [-0.043; +0.362].»
10. «Not checked», last point: «The critic's +0.270 and +0.010 for the push use quiet seconds from the same reader: to be recounted.»

## 7. What works, what next
Rule 1 is above its zero on both halves with the wider zero too. 12 of 13 closed blocks are above zero after fees. The fine step holds on both halves. The open question for the page of the traded form is the market-wide minute: many coins at once is known at the stamp. That is a row for the open half and new days, not for this closed half.

## 8. Not checked
Our own 500 $ on the book; when the row and the prints reach us; the mark rows against the exchange (one store only); the other rows without a word beyond § 4 (read against `read.txt`, not recounted); the critic's push numbers with every quiet second; which commit the binary on srv was built from (its lots equal mine).
