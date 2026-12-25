# TK-1125 / H-555 = PS-1569: not at a row held at 3 % — not decidable: a held row may pay as the others or 1.4 $ less

Page: `wave-backed-draft.md`. Table: `mark-fade/held.txt`. Code: `alpha-look mark-fade-trade --what held`; glue `tools/p42/tk1125/mark-fade-held.sh`. Every row's values: srv `/data/tk1125/mark-fade/held/rows.tsv`. Open half only, $ of a 500 $ deposit, fine step, stop 1 push, O1, after fees. All numbers measured.

## Result

**The word: not decidable.** Held less others, every row of rule 1, each lot alone:

| price | held | others | held less others, $ a lot |
|---|---|---|---|
| ours | 174 lots, +0.578 | 1 774 lots, +0.518 | **+0.060 [-1.369; +0.986]** |
| the verifier's | 174, +0.581 | 1 773, +0.452 | +0.129 [-1.310; +1.096] |

- The page asked for a difference below 0 with its band. It is above 0 by a hair.
- Blind, before the $, 1.28 $ (by signs dealt at random; by the band that came out about 1.8) was told as seen at 80 of 100; that counted coin-days alone (standard error 0.46). By the 3-day blocks, which make the wider band here, it is 0.63, so **about 1.8 $**. The band still allows held lots worse by up to 1.37 $: this is no proof that a held row is as good.
- **The thesis is neither shown nor refuted.** Without 23 - 24 October the difference is -0.50, the way the thesis says; the 56 held lots of that night (+1.39 against -0.17) bring it to zero.
- The four conditions (ours; the verifier's): none holds.

| condition | ours | verifier's |
|---|---|---|
| (a) without 23 - 24 October | -0.504 [-1.612; +0.782] | -0.459 [-1.572; +0.824] |
| (b) without IRYSUSDT | -0.092 [-1.405; +1.271] | -0.042 [-1.359; +1.361] |
| (c) inside fifths of the futures' 60 s way | -0.084 | +0.032 |
| (d) without the 13 sticks' coin-days | +0.193 [-1.130; +1.005] | +0.262 [-1.054; +1.114] |

- **The rule was not run** (the page: only if yes). Its code and the draw by coin-hours are in, with a test of the draw. The walk of the rule itself has never run on a lot and has no test.

## 1. Counts before the $

All as the page told them, from our own lots: held 142 of 1 620, 31 coins, 64 coin-days, October / November / December 111 / 16 / 15, top / lowest fifth of the 60 s way 62 / 12, spot tapes on 1 054 lots, under 0.8 of the way 164. The word's set (every row, each alone): 1 948 rows, 174 held, 33 coins, 66 coin-days. The verifier's price lacks 1 row.

## 3. Long / short, months (ours, step (f))

| group | lots | $ a lot | $ in all | % of 500 | furthest fall $ | won of 100 |
|---|---|---|---|---|---|---|
| held, all | 174 | +0.58 | +101 | +20 | -78 | 61 |
| held, long / short | 93 / 81 | +1.03 / +0.06 | +96 / +5 | +19 / +1 | -29 / -68 | 63 / 58 |
| held, Oct / Nov / Dec | 138 / 20 / 16 | +0.40 / +1.25 / +1.31 | +55 / +25 / +21 | +11 / +5 / +4 | -78 / -16 / -8 | 59 / 70 / 69 |
| others, all | 1 774 | +0.52 | +919 | +184 | -247 | 61 |
| others, long / short | 741 / 1 033 | +0.48 / +0.54 | +358 / +561 | +72 / +112 | -125 / -152 | 59 / 62 |
| others, Oct / Nov / Dec | 1 268 / 310 / 196 | +0.52 / +0.50 / +0.53 | +663 / +153 / +103 | +133 / +31 / +21 | -247 / -44 / -70 | 61 / 61 / 60 |

Bands and the 36 cells by side x month: `mark-fade/held.txt` § 3.

## 4. Rows without a word

**The first row after a held one** (not held, same coin and way, within 10 s): 77 of 174 held rows have one, 63 rows, stood against at their own + 346 ms.

| price | lots | $ a lot | $ in all | % of 500 | fall $ | won |
|---|---|---|---|---|---|---|
| own price, stop, limit of the first book after the arrival | 61 | **+1.80 [+0.18; +3.03]** | +110 | +22 | -33 | 72 |
| the same rows, stop and limit as registered | 63 | +1.85 [+0.43; +2.86] | +116 | +23 | -28 | 73 |
| the same rows, the verifier's price | 63 | +1.62 | | | | |

- Medians: entry to stop 2.37 %, limit 2.49 % from the entry, size 202 $. The window of 60 s: 76 rows, +1.06 [+0.05; +2.50] on 74.
- 2 rows had no book within 1 s of the arrival and have no price of their own (with the older book they were +1.67 on 63; the older book is not a price).
- 20 coins; AGTUSDT 15, IRYSUSDT 10; without 23 - 24 October 46 lots, +61 $; without the five best +1.45.
- 29 of the 63 are the row right after, with the debt paid at it; 34 are 2 - 10 s later or owed nothing the run's way (the critic of H-560).
- **Against the other rows of rule 1 it is not above zero:** +1.74 $ a lot [+0.07; +2.96] on the 61 by the verifier's price, over the other rows **+1.32 [-0.48; +2.58]** (by ours +1.32 [-0.43; +2.58]); 100 ms later +1.71 [+0.13; +2.92]; without IRYSUSDT +0.91 [-0.60; +2.33]; without 23 - 24 October +0.64 [-0.94; +2.21]. The next row after a row that was not held also pays more than the rest (+0.36 [-0.03; +1.17]). The best of ten such looks reaches this by luck in 22 of 100. **A lead, not told apart from luck.** No word.

Other rows:

| row | result |
|---|---|
| spot under 0.8 of the way / 0.8 and over (ours) | -0.09 [-0.70; +0.78] on 198 / +0.48 [+0.19; +0.88] on 1 127 |
| the same without 23 - 24 October | +0.20 [-0.78; +1.12] on 54 / +0.55 [+0.17; +0.98] on 883 |
| the index's step in the row, thirds | +0.50 / +0.31 / +0.76 on 650 each; 26 / 5 / 143 held rows |
| stop 2 pushes, held less others | ours +0.29 [-0.91; +1.07]; verifier's +0.34 [-0.69; +1.03] |
| coarse step alone, stored books | +0.13 [-0.84; +1.15] (161 held) |
| every contract | -0.01 [-0.64; +0.60] (335 held) |
| rows of the live strategy (its lot of this coin and side open or coming in 10 s) | 171 rows, 35 held: -1.39 against -0.01, [-5.30; +2.47] |
| named lots of one deposit (step (g)) | +0.11 [-1.21; +1.08] |

«Held rows among the live strategy's lots» is read as the wave's rows that a live lot stands beside.

## 6. Attack

- **A bigger run only?** No difference to explain. By fifths of the 60 s way: +1.11, +0.13, -0.74, +0.27, -0.34, every band over ±1 $ wide; no slope to read.
- **One coin, one night.** Without one coin the difference is -0.09 … +0.42; without one coin-day -0.14 … +0.21; without one 3-day block -0.49 … +0.40. **Inside 23 - 24 October alone held rows did better: +1.39 against -0.17** (56 / 364 lots, [+0.65; +5.43], two days): the night that made the fall is not one the sign would have skipped.
- **A false yes here** would have been (a) and (b) without (c): held rows sit in larger runs and in October. No yes was given.
- **A false no:** a true gap of about 1 $ is inside the band; 174 held rows in 74 coin-half-days. The closed half is no blind check (the lead was read on it).
- **The row after a held one is the look to distrust:** one of about ten rows without a word, chosen among rows that still pushed 0.3 % at + 200 ms, 61 lots; its difference against all other rows is +1.32 [-0.48; +2.58].
- **Checked by hand (srv glue):** our $ of the 1 620 named lots equals the stored `lots.tsv` to the last digit; the verifier's $ equals his `perlot.tsv` on 1 619; the held flag re-read from the mark store on all 1 948 rows: 0 mismatches; the held / others means recounted: +0.060.
- **Not checked:** our server's lag; the rows of the closed half; index weights of each day (24 December's); the verifier's levels (his file); the verifier's reading is `docs/research/reviews/tk1125-verifier-2026-12-25-wave-held.md` (every number right; the texts here are his).

## What for

By the page: a held row is not shown worse, so the size stays the only lever (half the risk, or 2 pushes); the skip does not go to new days. The row after a held one was asked as a page (H-560) and stopped blind: too few rows. To try next: the run that had turned before the row.
