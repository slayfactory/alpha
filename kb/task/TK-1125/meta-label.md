# TK-1125 H-492: the second model over the blows (meta-label)

Owner: «а че ты концепции лопеса де прадо и прочих ивент дривенов не разбираешь? они на последок отложены?» · «не только де прадо возьми». Protocol PS-1498, amended by PS-1499, PS-1501, PS-1502. Days seen, 1 Oct - 18 Dec 2026.

## What ran
- Pool: fills of cell 421 (blow 4 % in 1 s, bounce 2 %, limit at the extreme, 4 ms) over four grids, one event = coin, side, blow second: **2 447** (1 144 rises = our shorts, 1 303 falls = our longs), 288 coins.
- $ = real book (`walk4.tsv`, capped), sum over the grids / 4; 87 unknown exits = model price less the walked mean cost (1.26 / 0.86 / 0.61 $ a lot by size 4-5 / 5-7 / 7+ %). Every fill; no deposit limit on the number of positions.
- Rust: `book meta features | ahead | model` (`src/wickentry/book/meta*`). Eleven features, only prints before the send. Ridge on ranks, three folds by month, the best third taken. Seeds: chance 1125, planted 4925, band 3211, overshoot 7311.
- Gate, before any money: 0 events without features; feature 1 equals the engine's `max1s_pct` on all 2 447 (largest gap 0.0005). 268 orders resent after a rejection, 48 sent at no bounce print (features end before that ms).
- Against the critic's reader, 2 447 matched: f2, f7, f9 equal; f10 theirs is one higher on 1 854 (it counts the own coin: numeric id against symbol); f4 93 (its step comes from whole days); f1 rounding of its source; f5 / f11 37 / 33 (48 no-bounce orders, same-ms prints before the blow print); f3 2, f6 2, f8 6 (missing data).

## The planted check (printed before the result)
Share of 200 draws; the share meeting every condition of «Candidate» equals the share with p < 0.025.

| gap between the halves of feature 5 | rises p<0.05 / p<0.025 | falls p<0.05 / p<0.025 |
|---|---|---|
| 0.5 R | 66 % / 56 % | 70 % / 57 % |
| 0.6 R | 80 % / 74 % | 92 % / 86 % |
| 0.75 R | 94 % / 90 % | 100 % / 100 % |

Seen in 80 % of the draws at Holm's first step: about 0.75 R on rises, 0.6 R on falls.

## The reading, by the rule; three unseen months together, 500 $ deposit

| set | events | sum $ (% of 500) | $ a trade | wins | avg win / loss $ | worst $ | drawdown | Sharpe | Oct / Nov / Dec $ |
|---|---|---|---|---|---|---|---|---|---|
| rises, all | 1 144 | +269 (54 %) | 0.24 | 45 % | 7.42 / -5.73 | -118 | 80 % | 1.6 | +22 / +265 / -18 |
| rises, taken | 388 | **+496 (99 %)** | 1.28 | 51 % | 7.41 / -5.18 | -20 | 17 % | 6.4 | +296 / +265 / -65 |
| rises, rest | 756 | -227 (-45 %) | -0.30 | 42 % | 7.42 / -5.97 | -118 | 77 % | -1.6 | -275 / 0 / +48 |
| rises, third by size alone | 383 | +281 (56 %) | 0.73 | 49 % | 6.77 / -5.02 | -19 | 22 % | 4.1 | +129 / +113 / +40 |
| falls, all | 1 303 | +241 (48 %) | 0.19 | 44 % | 7.92 / -5.81 | -40 | 105 % | 1.2 | +569 / +114 / -442 |
| falls, taken | 548 | +46 (9 %) | 0.08 | 45 % | 7.52 / -6.07 | -38 | 61 % | 0.4 | +214 / +56 / -224 |
| falls, rest | 755 | +195 (39 %) | 0.26 | 43 % | 8.22 / -5.63 | -40 | 58 % | 1.4 | +355 / +58 / -218 |
| falls, third by size alone | 432 | +228 (46 %) | 0.53 | 47 % | 7.22 / -5.30 | -29 | 27 % | 3.3 | +156 / +147 / -76 |

| side | chance p | diff taken - rest $ a trade | band over coins | band over 3-day blocks | by the rule |
|---|---|---|---|---|---|
| rises | 0.009 | +1.58 | 0.28 .. 2.93 | 0.55 .. 2.59 | «Candidate» |
| falls | 0.56 | -0.17 | -1.30 .. 0.88 | -1.14 .. 0.90 | «Not seen» |

- Rises, taken: without the best coin +357 $, without the ten best trades +271 $ (rest -312 / -618); halves of the price step 1.28 and 1.28 $ a trade (330 and 58 events: the model mostly takes the small-step half).
- Falls: a difference under about 0.6 R between the halves of one feature, or a larger one shared by several, these fills cannot show.
- **Honest order** (November by October, December by both), taken against rest: rises 138 events +106 $ (0.77 a trade) against 579 +141 $ (0.24); December -65 $. Falls 236 -238 $ (-1.01) against 541 -90 $ (-0.17).
- The worst rise, LIGHTUSDT -118 $, is in the rest (not taken).
- The site's rule today (5 % and more, coin list, cell 401) on the same events: rises 121, +94 $ (0.77 a trade); falls 114, +69 $ (0.61).

## «Short spike or slow blow» (no word in the rule)
Extreme to send up to 4 ms against longer; 2.8 SE of the difference beside.

| side | kind | events | sum $ | $ a trade | wins | avg win / loss $ | held, median s | difference |
|---|---|---|---|---|---|---|---|---|
| rises | 0-4 ms | 798 | +127 | 0.16 | 47 % | 7.01 / -5.98 | 3.8 | -0.25 ± 1.65 |
| rises | longer | 346 | +142 | 0.41 | 41 % | 8.51 / -5.22 | 5.1 | |
| falls | 0-4 ms | 973 | +374 | 0.38 | 46 % | 7.85 / -5.86 | 4.3 | +0.79 ± 1.55 |
| falls | longer | 330 | -133 | -0.40 | 38 % | 8.15 / -5.68 | 2.9 | |

By month (rises Oct -0.65, Nov -1.31, Dec +0.16; falls +0.23, -0.09, +1.32) nothing beyond noise.

## Looks ahead, labels only
A blow of the same coin and side 1.25 times larger within 60 s: rises 424 events -1 265 $ against 720 +1 534 $; falls 494 -1 987 $ against 809 +2 229 $. All the money of the pool sits in blows that do not come back bigger.

## Overshoot after the 2 % bounce (shares of 2 %; random walk: mean 1, median 0.69, 37 % above 1, 14 % above 2)

| side | what | n | mean | median | above 1 | above 2 |
|---|---|---|---|---|---|---|
| rises | our events | 1 144 | 0.55 | 0.24 | 19 % | 5 % |
| rises | after a smaller blow 2.5-4 % (bar) | 1 144 | 0.75 | 0.48 | 27 % | 8 % |
| rises | random turns of the day (no bar) | 1 144 | 0.86 | 0.56 | 30 % | 10 % |
| falls | our events | 1 303 | 0.80 | 0.47 | 26 % | 8 % |
| falls | after a smaller blow (bar) | 1 303 | 0.82 | 0.51 | 27 % | 10 % |
| falls | random turns of the day | 1 303 | 0.93 | 0.60 | 31 % | 11 % |

By size: 4-5 % rises 0.37, falls 0.57; 5-7 % 0.60, 0.80; 7 % and more 1.10, 1.93.

## Features
Features 2, 5, 6 and 11 are one mark, how long the extreme lasted (11 carries that name); 4 is the coin, 10 the hour of the market. Each alone in thirds: `macd-exit/meta-thirds.tsv` (no word).

## Not checked
- No critic has read this reading. No engine run with the model, no limit of the deposit on positions at once; days after 18 December closed.
- October is read by a model of November and December; the honest order is far weaker.
- Which features carry the rises (coefficients not printed); the shuffle does not keep the likeness of one coin's results.
- Trials: two tests (Holm), the rows above carry no word.

Tables: `macd-exit/meta-{gate-*,cost,planted,test,verdict,reading,thirds,spike,events,overshoot}.tsv`; srv `/data/tk1125/meta/` (21 MB, `features.tsv`).
