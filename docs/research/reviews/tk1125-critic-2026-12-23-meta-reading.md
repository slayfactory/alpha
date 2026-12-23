# TK-1125 critic: the reading of the second model, the meta-label (23.12.2026)

Object: `kb/task/TK-1125/meta-label.md` on `origin/t3/tk1125-meta` @ d0ef97f77, protocols PS-1498, 1499, 1501, 1502. My own fit, shuffles and joins over the stored tables (`/data/tk1125/meta/`, `/data/tk1125/new-highs/run/wide.tsv`, the walks of cells 401 / 421): `/data/tk1125/critic-high/src/mst.rs`, outputs `mst*.txt` beside it. 1 Oct - 18 Dec 2026, seen days, 2 447 events, one 500 $ deposit, R = 5 $, bands of 4 000 draws. «Fine» = price step under 0.01 % of the price.

**Verdict: FIX, 8 edits (§ 6). The model is the price step under another name: 320 of its 388 rises have a fine step, and once the step is held still it does no better than chance (p 0.14). The plain rule «step under 0.01 %» makes +510 $ on rises and +476 $ on falls, where the model finds +46 $. The word goes to the step, not to the model.**

Scope vs owner words: «проверь еще с ебаным шагом цены монеты» - § 2, the step carries the model; «опять взлом системы за счет риска» - every row of § 2 also at a drawdown of 50 $; «а че ты концепции лопеса де прадо и прочих ивент дривенов не разбираешь?» - § 1 and § 3, what the method gave: one mark confirmed, one new.
Speed first: every count 1 - 40 s on 3 threads or fewer from stored tables; no engine run, no tape, no lock.
Drop basis: 14 conditions, 13 checked as detectors, 1 only label (a larger blow within 60 s looks ahead).
False positive: the border of 0.01 % was found on these same days (request 31, about 20 groupings); the calm mark of § 3 is the largest of 20 looks, chance 0.026.
False negative: inside the fine step a gap under about 1.9 $ a trade (0.4 R) between taken and rest is not seen; in the honest order under 1.9 - 2.3 $.

## 1. «Candidate» or the honest order
- **The recount is exact:** the same 388 and 548 events, the same sums, seed 1125 gives the same p 0.0090.
- **0.009 is a lucky seed.** Twelve seeds of 1 000 shuffles give 0.008 - 0.034, together **0.018** (12 000 draws). Holm's first step is 0.025: the word is met by the letter, not by far.
- **The honest order shows nothing.** November by October, December by both: +108 $ on 137 events; the same fit on shuffled $ makes +119 $ on average, p 0.53. Taken less rest +0.55 $ [-0.89..+1.79]: it holds both 0 and the +1.58 of the three folds, so it does not refute either.
- 296 of the 496 $ come from October, which is read by a model of November and December.
- **Which one is the result:** the honest order for the question «can I trade the model», and its answer is «not shown». The three folds answer «is there a mark in the features», and the mark is the step.

## 2. Is it the step? Yes
| set | events | $ | $ a trade | win / loss | drawdown | $ at a drawdown of 50 | Oct / Nov / Dec |
|---|---|---|---|---|---|---|---|
| rises, the model | 388 | +496 | 1.28 | 1.43 | 84 | 294 | +296 / +265 / -65 |
| rises, **fine step** | 540 | **+510** | 0.94 | 1.33 | 130 | 196 | +294 / +290 / -75 |
| rises, the 388 finest, nothing fitted | 388 | +479 | 1.23 | 1.39 | 102 | 234 | +281 / +277 / -79 |
| rises, the rest of the steps | 604 | -240 | -0.40 | 1.28 | 384 | - | -273 / -25 / +58 |
| falls, the model | 548 | +46 | 0.08 | 1.24 | 304 | 8 | +214 / +56 / -224 |
| falls, **fine step** | 497 | **+476** | 0.96 | 1.55 | 113 | 211 | +312 / +177 / -12 |
| falls, the rest of the steps | 806 | -235 | -0.29 | 1.26 | 533 | - | +258 / -63 / -429 |
| both sides, the model | 936 | +543 | 0.58 | 1.31 | 299 | 91 | +511 / +321 / -289 |
| both sides, **fine step** | 1 037 | **+986** | 0.95 | 1.43 | 139 | **354** | +606 / +467 / -87 |

**The model inside the step (taken against rest).**

| rises | taken | rest | difference $ a trade, 3-day blocks |
|---|---|---|---|
| step under 0.01 % | 320: +407 (1.27) | 220: +103 (0.47) | +0.80 [-0.50..+2.21] |
| 0.01 % and more | 68: +89 (1.31) | 536: -330 (-0.62) | +1.93 [+0.16..+3.87], by coins [-0.15..+3.95] |

| refit on rises | taken | $ | mean of the shuffles | p |
|---|---|---|---|---|
| eleven features, shuffle inside month x size (the note's) | 388 | +496 | +178 | 0.018 |
| **the same, shuffle also inside the step** | 388 | +496 | +351 | **0.138** |
| ten features, without the step | 374 | +402 | +182 | 0.077 |
| the step alone | 373 | +522 | +126 | 0.005 |
| size and step | 368 | +624 | +258 | 0.001 |
| ten features, only events with a fine step | 172 | +167 | +215 | 0.70 |

- On falls the model takes 209 events with a coarse step: -335 $. That is where the step's +476 $ is lost: ten features of noise outvote one that works.
- **Fine less coarse:** rises +1.34 $ a trade [0.23..2.57], falls +1.25 [0.10..2.22], both +1.29 [0.47..2.00], by coins [0.40..2.16]. Blows of 4 - 5 %: +1.30 [0.19..2.21]; 5 % and more: +1.33 [0.42..2.27]. November and December alone, nothing fitted: +1.18 [0.32..1.96], by coins [-0.02..2.39].
- **This is not a second proof.** Same days as the finding, and the blows of 5 % are the same blows. New here: the plain order, and blows of 4 - 5 %.
- **Feature 4 is not the exchange's step on every event.** It is the smallest step seen among the prints of 24 hours; on 443 of 2 447 events (17 coins) it is finer than the exchange's, on 407 of them about ten times. By the exchange's step 765 events are fine: +807 $ (1.05 a trade), fine less coarse +1.23 [0.34..2.07]; the answer is the same. A robot must use the exchange's.

## 3. What the ten other features add inside the fine step
20 looks (ten features, two sides), shuffled inside month x size; three with p under 0.05, one is expected.

| feature inside the fine step | side | p | $ by thirds, low / middle / high |
|---|---|---|---|
| 6, range of the ten minutes before | falls | 0.002 | +253 / +254 / **-31** |
| 3, $ of the blow second against the usual | falls | 0.004 | -36 / +122 / +390 |
| 2, share of the blow's $ in its densest 50 ms | falls | 0.012 | -83 / +355 / +204 |
| 6, the same | rises | 0.10 | +326 / +128 / +55 |
| the other sixteen | both | 0.10 - 1.00 | no order |

- The largest of 20 is as large by chance in 2.6 %. Features 3 and 6 are partly one mark (rank likeness -0.53): **the blow does not come out of a market that is already running wild.** The sign is the same on rises.
- As one rule on both sides, the calmer two thirds (range of the ten minutes under 14.6 %): **690 events, +986 $, drawdown 78, 630 $ at a drawdown of 50**; the wild third 346 events, **-4 $**. Difference +1.44 $ a trade [0.53..2.16], by coins [0.63..2.37].
- The border taken only from months already gone (16.8 %, then 14.7 %): November and December +492 $ on 402 events against -112 $ on 144; +2.01 [0.86..2.95]. The feature itself was chosen after seeing all three months.
- Against it: with a coarse step the sign turns (calmer -571 $, wild +86). So it is a mark of this pool, not a law of blows.
- With a coarse step 20 more looks give nothing (largest z 1.85, chance 0.70).

## 4. «A rise after a bounce» and the step: two marks, one of them firm
Not the same lots: an earlier smaller blow had already bounced in 35 % of the rises with a fine step and in 36 % of the others.

| rises of the pool | after a bounce | one run |
|---|---|---|
| fine step | 188 events, +275 $, +0.29 R | 255, +209 $, +0.16 R |
| coarse step | 218, +94 $, +0.09 R | 338, -308 $, **-0.18 R** |

Lots of the walk at the real price, four grids, exchange's step, R a lot, after a bounce less one run:

| | rises, fine | rises, coarse | falls, fine | falls, coarse |
|---|---|---|---|---|
| blows of 5 % and more | +0.34 [-0.09..0.80], 500 / 388 lots | +0.12 [-0.24..0.47], 772 / 930 | +0.51 [-0.19..1.13], 343 / 268 | -0.04 [-0.31..0.24], 1 062 / 980 |
| blows of 4 - 5 % | -0.13 [-0.52..0.27], 450 / 278 | +0.71 [0.13..1.34], 552 / 578 | -0.01 [-0.59..0.58], 350 / 260 | -0.18 [-0.52..0.15], 982 / 795 |

- **The step keeps its sign in four cells of four** (fine less coarse +0.26, +0.39, +0.05, +0.40 R; three bands off zero). The bounce changes its sign between cells; one band of eight is off zero.
- My candidate of the new-highs record does not become a rule. What stays of it: blows of 5 % with a fine step after a bounce, both sides, 843 lots, +0.56 R [0.31..0.79] against +0.15 for one run; but October gives 525 of its 591 $.

## 5. The overshoot row reads the way of choosing, not the market
- **The pool is FILLED orders.** 2 405 of the 5 661 sent orders fill (42 %), three of four within a second. An order fills only when the price is back at the extreme, so a deep return is thrown out before it is measured. The random turns and the smaller blows are not cut this way.
- A pure walk whose order lives so long that 43 % come back (model): mean **0.46**, median 0.32, 11 % above 1, 1 % above 2; with the life cut by a distance in place of time 0.30 (model). Ours: rises 0.55 / 0.24 / 19 % / 5 %, falls 0.80 / 0.47 / 26 % / 8 %. **Against a walk chosen the same way our events run on as far or further, not less.**
- Like for like in the stored list (deepest price before the fill, filled orders only, shares of 2 % beyond the line): after 4 % and more 0.88 rises and 1.08 falls, after 2.5 - 4 % 0.34 and 0.35. Orders not filled: 2.11 and 2.34. The note's bar compares filled with all.
- **What does stand: the return scales with the blow, not with 2 %.** Given back within two minutes or up to the fill, median of all orders: 94 % of the blow at 4 - 5 %, 81 % at 5 - 7 %, 78 % at 7 % and more (falls 87 / 76 / 75). The rows «by size» 0.37 -> 1.10 are mostly this ruler: 2 % is half of a blow of 4 % and a quarter of one of 8 %.

## 6. Edits (replacement text)
1. The rises row of the word → "Rises: «Candidate» by the letter (p 0.018 over twelve seeds of 1 000 shuffles; the 0.009 of the registered seed is its lucky end; Holm's step 0.025). What the model picks is the price step: 320 of 388 taken events have a step under 0.01 %; with the shuffle also inside the step p is 0.138."
2. «Honest order» → "Honest order, the row to quote for trading the model: rises 138 events +106 $, exactly what the same fit makes on shuffled $ (+119, p 0.53); difference +0.55 $ a trade [-0.89..+1.79]. Not shown, not refuted. Falls -238 $."
3. New row under the reading → "Plain rule, step under 0.01 %, nothing fitted: rises 540 events +510 $ (0.94 a trade), falls 497 events +476 $ (0.96), both +986 $ with a drawdown of 139 against +543 and 299 for the model; at a drawdown of 50 $ 354 against 91. Same days as the finding of the border: a candidate, not a proof."
4. Falls → "Falls: the model sees nothing (+46 $, p 0.54) although the step is there (+476 against -235 $): it takes 209 events with a coarse step, -335 $."
5. «halves of the price step 1.28 and 1.28» → "Under 0.01 %: 320 taken, 1.27 $ a trade, against 0.47 for the 220 not taken, +0.80 [-0.50..+2.21]; 0.01 % and more: 68 taken, 1.31."
6. Features, «4 is the coin» → "4 is the smallest step among the prints of 24 hours; on 443 of 2 447 events (17 coins) it is finer than the exchange's step, on 407 about ten times. By the exchange's step the answer is the same (765 events, +807 $)."
7. Overshoot, the reading → "The events are filled orders (42 % of those sent), and an order fills only when the price is back at the extreme, so deep returns are cut out of our rows and not out of the bars. A pure walk cut the same way has a mean of about 0.3 - 0.46 (model), ours are 0.55 and 0.80: «less than chance» does not follow. No word on the market from this row."
8. Overshoot by size → "By size the row measures its ruler: 2 % is half of a blow of 4 % and a quarter of one of 8 %. In shares of the blow the return is 94 / 81 / 78 % on rises, 87 / 76 / 75 % on falls (all sent orders, two minutes or up to the fill)."

## Development
1. **Best working variant:** the fine step, taken as a plain rule, no model: +986 $ in this pool, and in the `whole` robot 1 031 $ with a drawdown of 42 (record of request 31). The one caveat: the border comes from these days. The model does not go to the engine.
2. **Next to try, small and cheap:** fine step and no wild ten minutes before (range up to `ref` under about 15 %). It keeps the whole sum on two thirds of the trades. The test costs nothing: the same split over the stored lots of cell 1504 (`whole`), exchange's step, wins over losses and $ at equal drawdown; one test, written before the look. Then forward from 19 December together with the step.
3. **Why the ridge lost to one column (my reasoning, not counted):** the weight is spread over eleven ranks, and some 800 noisy results cannot tell one good column from ten empty ones. If a second model is wanted again: two columns (step, size; +624 $ on rises, p 0.001, chosen after the look) and the honest order as the rule.
4. **The orders that do not fill** (58 %) are those whose price gives back the whole blow (median 96 - 100 % on rises, 85 - 98 % on falls). This return lies before our entry, so it is no target for our exit; it is what the entry at the extreme misses. Not counted in $.
5. Not checked here: the engine with these choices, days after 18 December (closed), the reason why a fine step pays (book depth at the extreme against the size of a step).
