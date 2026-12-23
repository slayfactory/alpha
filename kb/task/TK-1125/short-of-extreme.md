# TK-1125: the order short of the extreme (PS-1515, H-508)

Owner: «пока продолжай покать перекапывать» · «500 одна лимитка» · «проверь еще с ебаным шагом цены монеты» · «запрещено пользоваться пересидкой как взломом системы».

## The word (by the letter of PS-1515): 0.1 % short of the extreme is «not told apart»
Fine step, one 500 $ deposit, a grid, 1 Oct - 18 Dec 2026 (measured; bands = 3-day blocks, 4 000 draws, seed 1): base 1 000.45 $ (1 000.70 in the frozen book: 0.25 $ is the charge for lots without a book, here taken from cell 1504), the cell 1 062 $. **D = +61 $ [-45..+165]**, 2.8 SE = 151 $, D = 1.1 SE (the bar of trial 33 is 3.2). No change of the frozen book, no second pass with another X on these days.
Every contract (not the word): 1 333 -> 1 596 $, D = +263 $ [+64..+449], 2.7 SE, under the bar too.

| D, $ [band] | 0.1 (main) | 0.3 | 0.5 | 1.0 |
|---|---|---|---|---|
| fine step | +61 [-45..165] | -96 [-299..87] | -349 [-667..-55] below | -707 [-1082..-350] below |
| every contract | +263 [64..449] | +134 [-163..393] | -481 [-904..-84] | -867 [-1493..-243] |
| coarser steps | +244 [80..412] | +298 [91..493] | -14 [-328..281] | -123 [-589..372] |

| books, fine step | $ / % | drawdown $ | Sharpe | trades | won | plus / minus | worst $ | МПП / МПУ, R | Oct / Nov / Dec $ | long / short $ | no BTWUSDT | worst price $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| base | 1000 / 200 | 52 | 10.4 | 406 | 57 % | 1.53 | -18 | 2.09 / -0.87 | 615 / 277 / 108 | 545 / 456 | 802 | 800 |
| 0.1 % | 1062 / 212 | 53 | 11.2 | 430 | 57 % | 1.55 | -18 | 2.08 / -0.86 | 703 / 267 / 91 | 552 / 509 | 818 | 858 |

- **November and December do not improve**: all of D is October (+88 $; Nov -10, Dec -16). Every contract: +102 / +130 / +32.
- R a lot, fine step, 0.1 %: kept 408 lots 209 -> 186 R (price given up -22 R); new 30.75 lots +38.5 R (no evidence alone, as the protocol says); lost 5 lots +2.9 R.
- Stops hit before the price reached the stop measured from the extreme: 41.5 lots, -177 $ (every contract 105, -446 $); base 0.
- $ cut to what traded beyond our price, base -> 0.1 %: ms of the fill 950 -> 966; next 100 ms 986 -> 1 046. Every contract, D: +105 $ [-167..347] in the ms of the fill, +255 $ [18..472] in 100 ms (verifier's count).
- Fills only by a print two steps and 0.02 % beyond, same window: every contract 994 -> 1 530 $ (base falls from 1 333; coarser steps 333 -> 69); fine 947 -> 1 049. **No reading of the queue, and it leans to the cell by construction** (verifier): it drops lots by what the price did after the fill, and 198 of the 272 $ it adds to D are pairs where only the nearer order passes and both earn the same. No ground for a row on new days. What it says is of the base: on coarse steps 333 $ fall to 69 $ without 44 lots a grid; a matter for Test 0.
- **Filled within 4 ms of the order's arrival: 194 lots, +151.8 R (base 184, +150.7 R): two thirds of all R (67 %, base 71 %).** Every contract: 423 lots, +179.5 R (base 386, +147.7). Over 20 ms, fine step: 214.75 lots, +58.9 R (base 202, +44.8). (The first text gave the lots of exactly 4 ms, 10 of them; corrected by the verifier's count.)

## Not checked
- Verifier: `docs/research/reviews/tk1125-verifier-2026-12-23-short-of-extreme.md` (code, blind gate, D and the word counted again, equal). The queue at our price (Test 0): a fill is a print beyond it.
- The window of the two-step row (the fill's ms and 100 ms after) is the executor's reading; the protocol names none.
- Lots of the 0.1 % cell without a book (charged the worst quarter): every contract 1.3 %, fine step 1.0 %, coarser steps 1.4 %. Tables: `short-of-extreme/`.

## Blind first (written and pushed before any $ was opened)
Run `tools/p42/tk1125/short/run.sh` on srv, binary `86e118ae` (commit `8cbdf80ab`), four grids, every contract without LYNUSDT, 1 Oct - 18 Dec 2026, step of the day before. Cell 1504 = `thin-window/run-db` byte for byte on 4 of 4 grids (1 325 / 1 317 / 1 323 / 1 318 lots). All numbers a grid (measured).

| fine step | base 0 | 0.1 (main) | 0.3 | 0.5 | 1.0 |
|---|---|---|---|---|---|
| orders live | 879.5 | 879.5 | 880.5 | 881.5 | 879.5 |
| filled / never filled | 413 / 466.5 | 438.75 / 440.75 | 463 / 417.5 | 491.5 / 390 | 579 / 300.5 |
| post-only sends refused | 117 | 255 | 266 | 282 | 385 |
| lots kept / new / lost | 413 / - / - | 408 / 30.75 / 5 | 407 / 56 / 6 | 404 / 87.5 / 9 | 390 / 189 / 23 |
| new less lost (gate) | - | **25.75** (>= 10; break-even 13) | **50** (>= 31; 38) | 78.5 | 166 |
| new in Oct / Nov / Dec | - | 20.75 / 4 / 6 | 36.25 / 8.25 / 11.5 | 53 / 16.75 / 17.75 | 100.5 / 44.75 / 43.75 |
| lots with no room in 500 $ (new ones) | 6.75 | 8.75 (1) | 9 (1) | 7 (1) | 10.5 (2.5) |

- **Gate passed for 1731 and 1732**: the $ are opened.
- Every contract: 1 320.75 lots; 0.1 % adds 122.25 and loses 12 (new in Nov 28.25, Dec 51.5); the price does not move after rounding in 249.25 of 3 311 orders (7.5 %), fine step none.
- How far short of the extreme the 466.5 unfilled fine-step orders of the base turned: a third within 0.75 %, two thirds within 1.59 % (other steps 0.89 / 1.80 %); under 0.1 / 0.3 / 0.5 / 1.0 %: 44.75 / 75.25 / 105.25 / 209.
- All tables: `short-of-extreme/short-blind-*.tsv`.
