# TK-1125 H-617: a sign that is in time for the first part

## Best working variant (the critic's row)

**Every $ on this page stands on the engine's old post-only rule: it refuses a send by the last print, an exchange by the quote (H-621 repairs it, `kb/task/TK-1125/post-only.md`, branch `t3/tk1125-post-only`). The $ of every row will move; the order of the rows is not recounted.**

**The limit part (long half at 1.5 R, short two thirds at 2.5 %) and the rest offered post-only at the best price so far when the histogram on 100 ms bars turns, only after +2 % ours: 2 443 / 50 and 998 / 38 against 2 300 / 50 and 962 / 40; in the set 3 421 / 46 and 1 314 / 30 against 3 360 / 46 and 1 300 / 30** ($ / largest fall, 500 $ a grid, February - July and October - December; model prices on stored lots, seen days). Caveat: on October - December the gain is inside the noise, +37 [-26 .. +122], and -14 without its three best coins. A second fixed limit at half the stick, all its fills counted, does as much on February - July only: 2 461 / 50 and 938 / 38; in the set 3 447 / 46 and 1 288 / 31. On October - December it makes less than the limit part alone (962, set 1 300), inside the noise: -24 [-107 .. +55], against the row with the sign -60 [-217 .. +52].

Owner: «допустим первый выход там где 0 по гистограмме» · «попробуй потестить разные места» · «лучше макди покрути или еще какие такие идеи индикаторные» · «таймер мне совсем не нравится» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

**Thesis.** A lot that dies comes our way 2.1 - 2.2 % first and turns within half a second; the histogram's zero on 250 ms bars comes after 8 s, so a faster reading of the SAME histogram sees the turn while the price is still ours.

## Plan (written and pushed before any number)

Lots: the live list (cell 3404, fine step, all four grids, no deposit rule for the count), 1.02 - 31.07 and 1.10 - 18.12.2026. A dying lot = its stored exit is the stop; a colour lot = its stored exit is the colour. No clock is a rule anywhere; only MACD and the tape. h = the histogram, MACD 12 / 104 / 42 (bars), the engine's state; grid offsets of cell 1504 (taken modulo the bar on faster bars); h is read from the fill's bar on.

**Signs** (25 rows, and the limit's reference):

| row | what | bars |
|---|---|---|
| turn | the first bar with h weaker against us after h had grown our way at least once | 250 ms; 100, 50, 25 ms with the periods in seconds (12 / 104 / 42 bars of 250 ms rescaled) and with the same periods in bars |
| zero | h crosses zero to our side | the same 7 series (at 250 ms it is the page's Z1) |
| turn, zero on event bars | the same histogram, a bar = every N prints, N = 5, 20, 80, periods 12 / 104 / 42 in bars; no time at all; the fill sits at N/4 x grid inside its bar; warm-up 520 bars | 3 series x 2 |
| give back | the price gives back a third / a half of its best move our way since the fill, standing only after the price was +1 % / +1.5 % ours | the tape, 4 rows |
| reference | the limit at +2.5 % (the take's rule: a taker's print a whole step past it, from fill + 8 ms) | |

**Count first, no $.** Per row, for dying lots and colour lots apart, long and short apart, both ranges: the share that sees the sign while the lot is open (dying: at or before the stop's trigger; colour: before today's exit bar); when (ms after the fill, quartiles); at what price the market order meets the tape (order at the sign's moment + 4 ms, not before fill + 8 ms; % from the entry our way, quartiles) and how often above the fees.

**Reading rule.** A sign passes for a side (long, short) when on BOTH ranges the share of that side's dying lots that see it is at least the share of the same side's dying lots on which the limit at +2.5 % fills. Only passing signs get $.

The rule asks only the dying lots; the sale at once passes it too. Against the same age and price no sign is told apart from zero (47 rows, critic).

**$ (only the passing ones).** The first part (a third, a half, two thirds) leaves at the sign, a market order as above, its price walked through the book, never better than our side's last print of that ms (the usual ruler); the rest on the colour. Against: no part, and the limit part of the exit split (long half at 1.5 R, short two thirds at 2.5 %). $ / fall / won / ratio of the mean plus to the mean minus / worst / months; long and short apart; the live list and the set. Bands by 3-day blocks; what is left without the three best coins; the number of rows read.

## Added after the count, before any $

- A control row, **at once**: no sign, the market order leaves at the fill (it stands at fill + 8 ms). A sign that fires in the fill's first milliseconds is worth only what it adds over this row.
- The passing signs (by the rule above, both sides give the same list): turn on 100, 50 and 25 ms bars (both kinds of periods), zero on 50 and 25 ms bars with the periods in bars, turn and zero on 5 / 20 / 80 prints, the four give-back rows: 18.

## Result (27.12, a backtest on seen days)

**No for a first part sold at the market: a sign in time exists, and selling on it does not pay.** As a post-only limit at the best price so far, after +2 % ours, the turn on 100 ms adds to the limit part: 2 443 / 50 and 998 / 38 (critic, stored lots); a plain second limit at half the stick does as much on February - July only, 2 461 / 50 and 938 / 38 (all its fills; on October - December under the limit part, inside the noise). 18 signs see the turn of as many dying lots as the limit at +2.5 % or more; every one of their 54 rows makes fewer $ than no first part, on both ranges, on the live list and in the set, and long and short apart none beats no part on both ranges. The best working variant stays the limit part: long half at 1.5 R, short two thirds at 2.5 % - **2 300 / 50 and 962 / 40** against 2 141 / 68 and 954 / 52; in the set **3 360 / 46 and 1 300 / 30** against 3 238 / 56 and 1 295 / 35.

**Why.** The colour's lots see every such sign too (80 - 100 % of them), and earlier than their exit. The part then sells at +0.1 … +0.5 % on a dying lot (the median print; the walked book takes more) where the limit sells at +2.5 %. Every fine lot, no deposit, $ a grid over the whole lot (a third at the sign; the limit rows' own shares), a side count (`early-sign/parts.py`).

A sign finds lots still alive: 20 and 19 % of them die later, 18 and 19 % at the same age and price without a sign.

| row | Feb - Jul: stopped / colour | Oct - Dec: stopped / colour |
|---|---|---|
| limit part (mix) | +787 / -651 | +278 / -315 |
| turn, 100 ms bars, periods in seconds | +315 / -370 | +105 / -219 |
| turn, 25 ms bars, periods in bars | +537 / -746 | +199 / -349 |
| give back a half after +1 % | +585 / -1 065 | +186 / -495 |
| at once (control) | +753 / -1 239 | +244 / -568 |

### $ / largest fall, 500 $ a grid (usual ruler, the part walked through the book 8 ms after the fill at the earliest)

| row (a third unless said) | live Feb - Jul | live Oct - Dec | won | mean plus / mean minus | worst lot, $ | set Feb - Jul | set Oct - Dec |
|---|---|---|---|---|---|---|---|
| no part | 2 141 / 68 | 954 / 52 | 54 / 56 % | 1.57 / 1.53 | -24 / -17 | 3 238 / 56 | 1 295 / 35 |
| limit part (mix) | 2 300 / 50 | 962 / 40 | 62 / 65 % | 1.28 / 1.18 | -24 / -17 | 3 360 / 46 | 1 300 / 30 |
| limit half at 2.5 % on both | 2 250 / 58 | 954 / 42 | 60 / 62 % | 1.35 / 1.30 | -24 / -17 | 3 307 / 46 | 1 284 / 29 |
| turn, 100 ms, seconds (the best sign) | 2 088 / 69 | 878 / 44 | 55 / 57 % | 1.58 / 1.50 | -24 / -17 | 3 186 / 47 | 1 215 / 30 |
| turn, 50 ms, seconds | 2 084 / 67 | 869 / 44 | 55 / 57 % | 1.59 / 1.50 | -24 / -17 | 3 181 / 48 | 1 204 / 30 |
| turn, 25 ms, seconds | 2 056 / 67 | 872 / 43 | 55 / 57 % | 1.57 / 1.50 | -24 / -17 | 3 183 / 48 | 1 208 / 28 |
| zero, 50 ms, bars | 2 048 / 62 | 858 / 39 | 55 / 58 % | 1.56 / 1.47 | -24 / -17 | 3 174 / 51 | 1 209 / 27 |
| turn, 25 ms, bars | 1 948 / 60 | 844 / 39 | 55 / 57 % | 1.61 / 1.52 | -24 / -17 | 3 100 / 47 | 1 190 / 28 |
| turn, 5 prints | 1 687 / 57 | 688 / 41 | 54 / 57 % | 1.61 / 1.44 | -24 / -17 | 2 887 / 47 | 1 044 / 28 |
| give back a half after +1 % | 1 687 / 62 | 701 / 43 | 55 / 57 % | 1.50 / 1.38 | -24 / -17 | 2 873 / 45 | 1 042 / 30 |
| at once (control) | 1 670 / 57 | 690 / 41 | 54 / 57 % | 1.62 / 1.44 | -24 / -17 | 2 862 / 48 | 1 038 / 28 |

- **The best sign row less no part**, 3-day bands: live -54 (-154 .. +45) and -76 (-130 .. -20); set -52 (-164 .. +47) and -80 (-124 .. -36). Less the limit part: -212 (-364 .. -63) and -83 (-209 .. +53). Without its three best coins, the gain over no part: -99 and -101.
- **Months** of that row (live): February 131, March 42, April 604, May 431, June 507, July 362, August 11; October 538, November 256, December 84.
- **Larger parts lose more** at every sign (a half: 2 063 / 72 and 832 / 41).
- **The fall.** A fast sign cuts the fall as much as the limit does in places (25 ms bars, a half: 61 and 40), and the unconditional sale cuts it too (40 - 57): mostly the size taken off: at no part's fall a third at the zero on 50 ms bars makes 2 235 and 1 148, at once 1 994 and 886, no part 2 141 and 954, the limit part 3 151 and 1 257.
- **«Give back» and the few-print signs are not a trail here.** They fire in the fill's own millisecond (median 1 ms): inside that millisecond the tape jumps several % both ways (bid and ask), from the lot's own fill print (checked on 862 lots: no print before the fill is read). They read as the at-once sale.

### The count (before any $)

| sign | dying lots that see it, % (long / short): Feb - Jul | Oct - Dec | ms after the fill, median (all dying) | price the order meets, % ours, median (all dying) | colour lots that see it, %: Feb - Jul / Oct - Dec | passes |
|---|---|---|---|---|---|---|
| turn 250ms | 17.2 / 20.9 | 16.7 / 20.0 | 2499 / 2352 | 0.31 / 0.11 | 48.5 / 53.6 | no |
| zero 250ms | 1.3 / 1.1 | 0.0 / 2.3 | 10823 / 6850 | -0.66 / 1.31 | 100.0 / 100.0 | no |
| turn 100ms sec | 21.9 / 26.2 | 26.0 / 27.3 | 1837 / 1646 | 0.29 / 0.02 | 89.1 / 89.8 | yes |
| zero 100ms sec | 1.5 / 1.4 | 0.0 / 2.3 | 7969 / 6850 | 1.59 / 1.31 | 98.2 / 99.2 | no |
| turn 100ms bars | 29.1 / 35.3 | 37.9 / 34.2 | 1117 / 1054 | 0.13 / -0.14 | 100.0 / 99.9 | yes |
| zero 100ms bars | 15.8 / 14.9 | 19.3 / 16.7 | 2927 / 3362 | 0.98 / 0.76 | 98.3 / 99.3 | no |
| turn 50ms sec | 24.9 / 29.4 | 27.9 / 30.0 | 1658 / 1610 | 0.37 / 0.18 | 94.5 / 95.3 | yes |
| zero 50ms sec | 1.7 / 1.4 | 0.0 / 2.3 | 8249 / 6888 | 1.07 / 1.19 | 98.3 / 99.1 | no |
| turn 50ms bars | 41.0 / 44.0 | 46.8 / 42.1 | 554 / 743 | 0.09 / -0.04 | 100.0 / 100.0 | yes |
| zero 50ms bars | 27.6 / 29.0 | 33.1 / 32.7 | 1515 / 1537 | 0.72 / 0.68 | 97.5 / 99.0 | yes |
| turn 25ms sec | 27.0 / 31.7 | 30.1 / 31.5 | 1518 / 1535 | 0.37 / 0.42 | 98.6 / 97.9 | yes |
| zero 25ms sec | 1.8 / 1.4 | 0.0 / 2.3 | 8249 / 6875 | 1.07 / 1.19 | 98.3 / 98.7 | no |
| turn 25ms bars | 48.6 / 50.4 | 52.4 / 45.8 | 341 / 428 | 0.11 / 0.29 | 100.0 / 100.0 | yes |
| zero 25ms bars | 36.0 / 39.7 | 41.3 / 41.0 | 789 / 671 | 0.47 / 0.57 | 100.0 / 100.0 | yes |
| turn 5 prints | 97.3 / 96.9 | 93.3 / 99.2 | 1 / 1 | 0.12 / 0.04 | 99.9 / 99.8 | yes |
| zero 5 prints | 91.4 / 93.8 | 93.7 / 95.2 | 2 / 3 | 0.21 / 0.08 | 99.7 / 99.7 | yes |
| turn 20 prints | 89.8 / 91.2 | 88.8 / 96.5 | 6 / 4 | 0.11 / 0.03 | 98.8 / 99.0 | yes |
| zero 20 prints | 58.8 / 68.8 | 67.3 / 71.9 | 29 / 17 | 0.48 / 0.30 | 97.2 / 97.6 | yes |
| turn 80 prints | 62.4 / 71.3 | 67.3 / 74.2 | 78 / 61 | 0.13 / 0.06 | 84.1 / 93.9 | yes |
| zero 80 prints | 21.1 / 27.0 | 33.5 / 30.6 | 725 / 483 | 0.86 / 0.89 | 80.3 / 91.3 | yes |
| give back a third after +1 % | 75.4 / 73.7 | 60.6 / 76.7 | 1 / 1 | 0.63 / 0.59 | 96.6 / 97.5 | yes |
| give back a third after +1.5 % | 65.6 / 63.8 | 53.2 / 66.0 | 1 / 1 | 0.82 / 0.83 | 89.2 / 91.0 | yes |
| give back a half after +1 % | 75.4 / 73.7 | 60.6 / 76.7 | 1 / 1 | 0.58 / 0.52 | 92.7 / 93.0 | yes |
| give back a half after +1.5 % | 65.6 / 63.8 | 53.2 / 66.0 | 1 / 1 | 0.77 / 0.80 | 83.4 / 83.9 | yes |
| limit +2.5 % | 18.3 / 21.3 | 21.9 / 21.5 | 39 / 64 | 2.50 / 2.50 | 75.1 / 82.2 | bar |

The histogram's zero on 250 ms bars is reached by 1.3 / 1.1 % and 0.0 / 2.3 % of the dying lots; the limit fills on 18 - 22 %: both as the critic counted.

## How, and what was not checked

- Reader `alpha-look risk-set --stage early` (`looks/src/riskset/early.rs`, `early_money.rs`); lots, prices and the charge of an exit without a book as the critic's reading (gates exact: live 2 141.19 / 68.06 and 954.16 / 52.41; set 3 238 / 56, 3 307 / 46, 3 360 / 46 and 1 295, 1 284, 1 300). Stored lots, the tick store, no engine run.
- **Books.** February - July: a store warmed at the sign moments (days before 15.09 have no snapshot); 2.3 % of the part orders had no book and are charged the walked parts' mean cost; 3 216 of 22 775 warmed moments stand on a warm-up with a break. October - December: 0.3 % without a book.
- **The set column** is the exit-split critic's composition (Python: `early-sign/set.py` over `exit-split-critic/sp.py`) on the reader's pieces; its lots' wait, size and limit at the stop come from the saw critic's reader, run again (`tools/p42/tk1125/early-sign/saw.sh`). 37 coins without minute bars are missing: every February - July number of the set is about 100 - 130 $ low; the engine's: 3 458 / 47 and 1 300 / 30 for the limit part (H-616).
- The rest after a part is priced as if it were the whole lot (the splits are a little underpaid, as on the exit split).
- Rows read: 25 counted; $ for 19 (18 signs and the control) in three shares and 3 reference rows, each both / long / short, two ranges. Full tables: `early-sign/usd-{feb,seen}.tsv`, `set-{fj,od}.tsv`.
- Read by the critic (FIX, 7 texts, in: `docs/research/reviews/tk1125-critic-2026-12-27-early-sign.md`), and by a verifier (RETURN for texts, repaired: `docs/research/reviews/tk1125-verifier-2026-12-27-exit-split.md`). At the market with the arm at +1.5 or +2 % no row beats no part or the limit part on both ranges. **Next step: two limits, the rest at half the stick.** Beside it, all its fills counted: 2 461 / 50 and 938 / 38 (set 3 447 / 46 and 1 288 / 31): February - July as much as the row with the sign (+18 [-107 .. +140]), October - December under the limit part.
- **The second limit's recount** (`early-sign-critic/g8.py`, `g8.txt`; stored lots and pieces, no run): its order is what the first part leaves (long half, short a third), every fill of it. The first count took the first print of its fill alone (`g4.py`, `fixed`): 2 437 / 50 and 973 / 39, set 3 453 / 46 and 1 311 / 31.
