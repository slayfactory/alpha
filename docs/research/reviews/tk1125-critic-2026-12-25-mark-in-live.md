# TK-1125 critic, 25.12: H-571, the mark at the entry of the live stick strategy - the result

**Verdict: FIX, nine texts. The figures of the page stand; the sentence over them does not.** A earns less than live. Its lead at an equal drawdown is five sixths one evening, was picked on these very lots, turns round on the contracts it was not picked on, and does not single out a stick that still flies. It stays what it was: a row for new days.

Read: `kb/task/TK-1125/mark-in-live.md`, `mark-in-live/results.md` and tables @ 5da267ebd. Own count: `kb/task/TK-1125/mark-in-live-critic/ml.rs`, outputs `fine.txt`, `all.txt`: the stored lots of 3404 / 3611 / 3613, the stored mark rows, the tape. Seen days, 1 October - 18 December 2026. No engine run, nothing tuned.

**A is my own cut** (`tk1125-critic-2026-12-25-spec-mark-calibration.md`: «the best of many cuts: a row for new days, not a filter»). I am not a neutral reader of it.

Scope vs owner words: «срезать убыток с помощью Марка» - the lots taken out are poorer (+0.12 R against +0.60) but still earn 67 $, so no loss is cut in money; «не входили с лимитками там, где палка ещё летит» - not met, 24 of 77 where chance gives 21; «верхнюю/нижнюю треть» - + 3.5 / + 1.4 points, less than the prints or the order's life of 1 s give; «запрещено пользоваться пересидкой» - kept, no lot is held longer.
Speed first: stored lots only, two passes of one to a few minutes a set; no engine turn asked for.
Drop basis: 2 conditions, 2 checked as detectors of the flying stick (A, C), 0 only label, 0 rejects: neither may drop a lot now.
False positive: 86.5 of the 110.25 lots A takes out were not stopped within 0.1 s (78 of 100); 37 of 100 won.
False negative: 53.25 of the 77 lots stopped within 0.1 s stay in (69 of 100).

$ here are the site reader's (live 949, A 882; the page's headline 954 / 888). Lots and $ a grid. «Fall» = largest drawdown.

## 1. How much is the choice

Nulls: as many lots taken out at random. The page draws them in each grid by itself, but A takes out the same lots in all four. So here whole blows go (coin, side, fills within 60 s: 409 of them, A takes 112), the same in all grids.

| as good as A, share of draws | fall 34.0 | $ at live's fall, 1 360 | R a lot taken out, +0.12 |
|---|---|---|---|
| the page's way, one cut | 0.004 | not on the page | - |
| random blows, one cut | 0.010 - 0.013 | 0.002 - 0.004 | 0.004 |
| best of 10 | 0.10 | 0.02 - 0.04 | 0.04 |
| best of 30 | 0.26 - 0.32 | 0.07 - 0.11 | 0.12 |
| **best of 150** | **0.80** | **0.28 - 0.47** | **0.49** |
| as many blows in each day and side, one cut / best of 10 / best of 30 | 0.10 / 0.66 / 0.95 | 0.02 / 0.21 / 0.52 | |

- The 150 cuts were near one another (windows, thresholds), so they are worth fewer than 150 free ones; how many is not known. Between 10 and 150 the share for $ at live's fall goes from 0.02 to 0.47. «Beats removal at random» may be said of a cut named beforehand, not of this one.
- **0.94 is not honest after the choice.** The best of 150 random cuts itself shows 0.84 - 0.86 [0.54; 0.99] typically, and 0.94 or more in 18 of 100 tries.

## 2. One episode

**Live's fall of 52.4 $ is one evening, the same in all four grids: 23.10 19:55 - 24.10 01:30, nine lots (IRYSUSDT, BIRBUSDT, AGTUSDT). Eight are out in A, -46.9 $.** The four grids are one observation here. A's own largest fall is another one: 13 - 17 October, KOMAUSDT first.

| fine step | live $ / fall | A $ / fall | A at live's fall | better, of resamples |
|---|---|---|---|---|
| all | 949 / 52.4 | 882 / 34.0 | 1 360 (+411) | 0.94 |
| without that evening | 997 / 40.8 | 887 / 34.0 | 1 064 (+67) | 0.73 |
| without 24.10 | 974 / 40.8 | 882 / 34.0 | 1 057 (+83) | 0.82 |
| without the three days it saves most on | 991 / 40.8 | 864 / 34.0 | 1 036 (+45) | |
| without the three coins it saves most on | 863 / 39.9 | 731 / 34.0 | 859 (-4) | |
| without IRYSUSDT | 876 / 40.8 | 863 / 34.0 | 1 035 (+159) | |

- By month (at live's fall of the month): 772 against 564, 328 against 271, 183 against 114. By side: longs 691 against 522, shorts 749 against 427. All lean one way.
- By what is taken out: longs +0.46 R a lot (A gives money away there), shorts -0.14 R. October +0.17, November +0.25, December -0.19.
- **What holds without the evening:** the lots kept are better than the lots taken out by +0.41 R [+0.07; +0.83] (with it +0.49 [+0.16; +0.84]). That is the finding, before the choice is counted.

Steadier words than the largest fall, against random blows:

| $ | live | A | C | random | as good as A |
|---|---|---|---|---|---|
| mean fall below the top | 6.6 | 3.3 | 2.9 | 6.2 | 0.01 (0.03 without the evening) |
| all losing days | -214 | -152 | -140 | -193 | 0.07 (0.16) |
| downside deviation of a day | 7.1 | 5.8 | 5.2 | 6.2 | 0.29 |
| five worst days | -121 | -102 | -91 | -102 | 0.51 |
| worst day | -28.8 | -28.8 | -28.6 | -28.6 | 0.73 |

So the five worst days and a day's downside are no better than after any cut of a quarter of the lots; the way between them is shallower. Use the mean fall below the top beside the largest fall. These shares too are before the choice.

## 3. What the mark adds to the prints

**On the fine step the mark never speaks alone: all 110.25 lots of A are among C's 172.75.**

| | fine: lots, R a lot, won | every contract |
|---|---|---|
| both take out | 110.25, +0.12, 37 | 354.5, +0.15, 42 |
| only the mark | 0 | 6.5, +0.03 |
| only the prints | 62.5, +0.53, 57 | 188, +0.24, 47 |
| neither | 233.5, +0.61, 65 | 593, +0.26, 53 |

The prints with as many lots as A (a look after the fact; the border is set by the count of lots, not by the money):

| fine | $ | fall | at live's fall | R a lot taken out |
|---|---|---|---|---|
| A | 882 | 34.0 | 1 360 | +0.12 |
| prints, 2.13 % in a second | 932 | 37.4 | 1 305 | +0.03 |
| prints, 1 % within the last 5 s | 787 | 33.7 | 1 223 | +0.29 |

Where A and the 2.13 % disagree, 23 lots each way: those only A takes out earned +0.84 R a lot, those only the prints take out +0.41. On every contract the 2.11 % gives 1 176 $ / 89.0 against 985 / 102.3; only A's +0.72 R, only the prints' +0.24. **The mark adds nothing seen here to a jump of 2 % in our own tape.** My reading: it is a coarse border on the same jump.

## 4. The delay

| known after, ms | 95 | 250 | 500 | 1 000 | 2 000 |
|---|---|---|---|---|---|
| lots taken out, fine | 113.2 | 110.2 | 109.2 | 105.2 | 96.8 |
| lots decided otherwise than at 250 | 3.0 | 0 | 1.0 | 5.0 | 13.5 |
| $ / fall | 880 / 33.2 | 882 / 34.0 | 875 / 34.0 | 886 / 32.5 | 896 / 32.5 |

Every contract: 8 / 0 / 7.2 / 17.5 / 36 lots decided otherwise. The delay of the row is not the weak place. (Live's own sends; a new queue is not counted.) The order's flight is another matter: all this is at 4 ms, and at 5 / 6 / 8 ms live itself makes 163 / 130 / 105 % instead of 191 (H-574's rows). A was not run there.

## 5. Fine step and every contract

A was picked on the fine step. The other contracts are the only lots it was not picked on:

| | live $ / fall | A $ / fall | better, of resamples | taken out | kept | kept less taken out |
|---|---|---|---|---|---|---|
| fine step | 949 / 52.4 | 882 / 34.0 | 0.94 | +0.12 R | +0.60 R | +0.49 [+0.16; +0.84] |
| **off the fine step** (744 lots, 251 out) | 310 / 150.4 | 99 / 136.6 | **0.09** | **+0.17 R** | **+0.04 R** | -0.13 [-0.33; +0.12] |
| every contract | 1 259 / 143.2 | 985 / 102.3 | 0.36 | +0.15 R | +0.25 R | +0.10 [-0.07; +0.31] |

(From stored lots; the engine's A on every contract has 15.75 lots more a grid: 998 $, 92.7, 0.39.)

- Fine step: «the lots after a big mark row were poorer on the days the rule was picked on».
- Every contract: «not told from removal at random» (fall 0.34, $ at live's fall 0.22). The 1 541 $ must not be shown without the 0.39.
- Off the fine step: A takes out the better lots there; band across zero, so no word the other way either. A cause that lives in the mark should not care about the step of the price. That is the strongest sign against A.

## 6. Is it «not in where the stick still flies»

No.
- A takes out 27 of 100 of all lots, 31 of 100 of those stopped within 0.1 s (23.75 of 77; chance gives 21), 36 of 100 of those stopped within 1 s (39.5 of 109.75; chance 30). On every contract: 32 of 100 of all lots, 26 and 32 of 100 of the two, so no more than chance.
- Where the wave still runs at the send (the last known row itself big): 25 lots, -0.10 R, 16 of 100 stopped within 0.1 s, against 19 of 100 of live. Taking out only them: 962 $, fall 45.0.
- Nine of the ten largest lots taken out had won.
- The last third: A + 3.5 / + 1.4 points by the two tips, the prints + 7.8 / + 4.9, the order's life of 1 s + 5 / + 4 (H-574's rows).

One idea counted, after the fact: **does the index itself go the stick's way in the 60 s before the send** (a real move) or not (our futures alone). Thirds of live's lots, fine: +0.20 / +0.60 / +0.60 R, stopped within 0.1 s 18 / 19 / 20 of 100; off the fine step +0.04 / +0.04 / +0.17, 11 / 24 / 15. It does not show the flying stick either. A row a second does not see what is decided in 0.1 s; the object must come from the tape or the book of the last second.

## 7. Beside the order's life of 1 s

| fine, lots of live | lots | $ | R a lot |
|---|---|---|---|
| out by both | 57.25 | -34 | -0.12 |
| only by A | 53 | +101 | +0.38 |
| only by the life | 65 | +106 | +0.33 |
| in both | 231 | 776 | +0.67 |

| fine | $ | fall | at live's fall |
|---|---|---|---|
| A | 882 | 34.0 | 1 360 |
| the life of 1 s | 876 | 41.1 | 1 117 |
| both | 776 | 40.4 | 1 006 |

Both together are worse than either one. Against the life alone at an equal drawdown: 0.52 of resamples, on every contract 0.08. **A cell with both is not worth an engine run.** (The life's lots were matched to live's: 284 of 288 found on the fine step, 738 of 853 on every contract, so the second is rough. The file `/dev/shm/tk1125-life-flight/` was removed by its owner after my first pass; section 7 of the output cannot be run again without it.)

## Ready texts for `results.md`

1. First lines → «A earns less than live: 888 $ against 954 (-67 [-257; +99]), 296 lots against 406. Its drawdown is 34 $ against 52, but live's 52 is one evening (23.10 19:55 - 24.10 01:30, nine lots, eight out in A). Without it: 34 against 41, and at an equal drawdown 1 064 against 997 $. A label, not a filter.»
2. The column «$ at live's drawdown» → add «Live's largest fall is the same nine lots in all four grids: one observation. Read it with the row without that evening.»
3. «Share of resamples» → add «0.94 is before the choice: the best of 150 random cuts of the same size shows 0.84 - 0.86 typically and 0.94 or more in 18 of 100 tries.»
4. Random control → add «Drawn in each grid by itself; A takes out the same lots in all four. With whole blows drawn once for all grids the drawdown share is 0.01 for one cut, 0.10 for as many blows in each day and side, 0.80 for the best of 150.»
5. Every contract → «Not told from removal at random. Off the fine step, where A was not picked, it takes out the better lots: +0.17 R against +0.04 kept, 99 $ against 310, better in 0.09 of resamples.»
6. Attack, the line on C → «The mark never speaks alone on the fine step: A's lots are all among C's. The prints at 2.13 % in a second (as many lots as A, a look after the fact) give 932 $ at a fall of 37.4, 1 305 at live's: the mark adds nothing seen here to our own tape.»
7. Scoreboard 1 → «A is not «not in where the stick still flies»: 31 of 100 of the lots stopped within 0.1 s go, and 27 of 100 of all lots.»
8. Not checked, the delay → «From stored rows: known after 95 / 500 / 1 000 ms the decision turns on 3 / 1 / 5 lots a grid of 406, 875 - 886 $. At a flight of 5 - 8 ms A was not run.»
9. What to try next → «No engine run of A with the order's life of 1 s: 776 $ at a fall of 40.4, worse than either one.» And in `new-days-freeze.md`, the row «The mark's state before the order» → add «Read first: R a lot kept less taken out, fine step and off it apart (seen +0.49 [+0.16; +0.84] and -0.13 [-0.33; +0.12]); beside, the prints at 2.13 % in a second, fixed now; the mean fall below the top beside the largest one. Error of the difference about 0.17 R in 79 days: a true +0.49 is seen at 80 of 100, a true +0.25 is not.»

## One sentence for the owner

«Запрет входа на 60 секунд после скачка марка от 1 %: денег меньше (888 $ против 954), просадка 34 $ против 52, но две трети этой разницы дал один вечер 23 октября, а летящую палку он не отличает (убрал 24 из 77) — ждём новых дней.»

## Not checked

- The code of the gate (the verifier's part); that the rows give A's own lots was seen: 441 of 441 on the fine step, 1 425 of 1 444 on every contract; the tape's seconds give C's: 691 of 691, 2 163 of 2 170.
- How many free cuts the 150 are worth.
- B. A at a flight of 5 - 8 ms. The size of an order against the book.
- The queue after another delay or another border: counts are on live's stored lots.

## Development

1. **What works, for new days:** the difference kept less taken out, fine step, with the off-step row beside it as the test of the cause. If the sign off the step stays turned, the mark is not the reason.
2. **One jump, one word:** the prints at 2 % in a second do the same from our own tape, with no wait for a row. If one of the two is to be kept, compare them on new days by the 23 lots each way where they disagree.
3. **Shorts only.** The lots A takes out lose on shorts (-0.14 R, 63 lots) and earn on longs (+0.46 R, 47 lots). A look after the fact; a line of the same new-days row, no new cell.
4. **The flying stick needs the last second, not the last minute.** 77 lots cost 337 $; live has 19 of them in 100 lots, A leaves 18, the order's life of 1 s 22, the thirds by the index 18 - 20. The object to look at next: the pace of prints and the book in the 100 - 1 000 ms before the fill, read as a detector (how many of the 77 are named, how many good lots go with them) before any rule.
