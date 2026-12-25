# TK-1125 / H-553: the exit by the MACD colour against a plain clock

Page PS-1560 with amendment PS-1563. Owner: «таймер мне совсем не нравится» · «не забывай проверять себя в спеке на хуйню». The clock is a placebo and is not proposed as a rule.

## Result
**By the page's line: the colour earns.** It is read against the 10 s clock; 8 and 12 s are not told apart from the colour.

Live less the 10 s clock, $ of four grids / 4, paired by lot, wider band of coin-days and 3-day blocks (measured on seen days, 1 October - 18 December 2026):

| price | live $ | clock 10 s $ | difference $ | R a lot | above dealt clocks |
|---|---|---|---|---|---|
| book (the word) | 950.2 | 865.1 | +85.1 [15.5; 162.2] | +0.042 [0.007; 0.083] | 200 of 200 (min 736, median 827, max 898) |
| tape | 1 309.8 | 1 231.9 | +78.0 [1.5; 158.1] | +0.038 [0.001; 0.083] | 200 of 200 (1 111, 1 192, 1 264) |

Lots that would decide a difference of this size: 0.7 times the ones read.

## The live row back
- **948.87 $** on 406.25 lots a grid: `book walk --beyond-after` and `book flight --lots` over the stored lots. The same as the critic's 948.
- **954** is `book hold`'s reading (`reject/read`). Its walk rows for cell 3404 equal mine; the 5 $ between the two readers is not traced to a line.
- **950.20** is the live way inside this pass, the reader every way out shares. Lot by lot against 948.87: the same 1 625 rows, 18 differ, all 18 with no book at the exit (`exit_known` 0), by +1.33 $ together: their charge is computed from the lots read, and the pass reads the fine lots only.
- Holding times of the 903 colour exits: 5 / 50 / 95 % = 5.2 / 10.3 / 16.4 s; 90.1 % within 5 - 16 s.

## Rows without a word (book price)
| way out | $ | won of 100 | plus / minus | fall $ | МПУ / МПП bps | Oct / Nov / Dec $ | long / short $ | live less it, $ |
|---|---|---|---|---|---|---|---|---|
| live 12/104/42 | 950 | 56.0 | 1.53 | 52 | 353 / -147 | 565 / 271 / 114 | 522 / 428 | |
| clock 8 s | 853 | 55.8 | 1.48 | 49 | 348 / -146 | 503 / 256 / 94 | 492 / 361 | +97 [-58; 230] |
| clock 10 s | 865 | 56.1 | 1.46 | 52 | 357 / -148 | 509 / 248 / 109 | 529 / 336 | +85 [15; 162] |
| clock 12 s | 909 | 54.5 | 1.58 | 58 | 366 / -151 | 547 / 217 / 146 | 547 / 363 | +41 [-87; 157] |
| his 2/39/15 | 573 | 55.7 | 1.33 | 52 | 306 / -133 | 323 / 229 / 21 | 297 / 276 | +377 [200; 571] |

- Against the 10 s clock by side: long -6.5 $ [-99; 65], short +91.6 $ [22.5; 179]. All of the margin over the 10 s clock is on shorts; against the dealt times both sides are ahead (verifier: long +51 [-3; 111], short +75 [9; 149]).
- By month, live less 10 s: October +56, November +24, December +5 $.
- Lots parted by more than 1 R (lot rows over four grids; $ of the grids / 4):

| against | colour left earlier | colour held longer | taken by one side only |
|---|---|---|---|
| clock 8 s | 30, +18 | 82, +25 | 5, -17 |
| clock 10 s | 54, +33 | 38, +1 | 5, -15 |
| clock 12 s | 86, +8 | 15, +31 | 9, +7 |
| 2/39/15 | 1, +1 | 326, +259 | 7, -14 |

His 2/39/15 less the 10 s clock is -292 $ (verifier, all fine lots: -309 [-505; -128]); it is under every dealt clock.

## How it was made
`alpha-look exit-clock make | read | look` (`looks/src/clock/`), glue `tools/p42/tk1125/exit_clock.sh`, srv `/data/tk1125/exit-clock/` (44 MB). No engine run. Prices: the stored walk and reader.
- Stop: a quarter of the blow from the entry (`rr-lots.tsv` `r_pct`), any print from the fill's on, sent not before the fill + 4 ms, flies 4 ms, first own-side print. A stop sent by the clock's send keeps the lot.
- Clock: a market order at fill + 8 / 10 / 12 s, 4 ms flight, first own-side print, the run's own slippage.
- Dealt clock (PS-1563): the time of the colour's turn after the fill, worked out for every lot as if there were no stop (no lot lacked one; median 10.8 s), shuffled within grid and side, 200 deals. Each grid is dealt by itself, so one fill gets four times; dealt once a fill the live way is above 1 985 of 2 000 (verifier).
- 2/39/15: cell 1714 of the re-check map (same fills) with the same stop and news clock.
- Histogram for drawing: `exit-clock-look.tsv`, ten lots by a hash, five won, five lost, closed 0.25 s bars of 12/104/42 and 2/39/15 from 60 s before the fill to 60 s after the way out. All five lost ones drawn left by the stop.
- Tables: `exit-clock-rows.tsv`, `exit-clock-diffs.tsv`, `exit-clock-dealt.tsv`.

## Attack
- **One clock carries the word.** The page reads 10 s. Against 12 s (909 $, above the dealt maximum 898) the same line would say «not decidable». What is shown: the colour's moment beats its own times dealt at random; not shown: that it beats the best plain clock. The 12 s clock is itself above all 200 deals, so that row alone does not show the tie; live less the mean deal does: +126 [47; 212] (verifier).
- **The colour was chosen on these days, the clock was not.** 85 $ is 9 % of the sum.
- Gates on the tape: 749 of 749 stopped lot rows re-made with the same print and price; 903 of 903 colour exits at their stored print, none with a stop filling earlier; the colour replayed from closed bars hits 903 of 903 exits (bar offsets 125 / 0 / 187 / 62 ms for grids 0 / 500 / 250 / 750).
- Last bar not closed at the way out: the clocks read no bars; the replay and the drawn table hold closed bars only (test).
- A clock ending in a stop's flight: the stop sent first keeps the lot (test). 22 of 749 stopped rows are stopped after 10 s and leave at the clock instead; none fills within 4 ms after the clock's send.
- One lot in four grids: 1 652 rows are 418 distinct fills, 183 coin-days; $ are divided by four and the bands resample coin-days and 3-day blocks with all four together.
- Three lots by hand from raw prints: AKEUSDT short, stop 0.013414, first print through at +42 ms (0.013415), exit +46 ms = buy print 0.013388 + 2 steps = 0.01339. USUSDT long, colour: +9 507 ms print 0.032935 - 2 steps = 0.032933; 10 s clock: first sell at or after +10 004 is +10 006 0.032880 - 2 steps = 0.032878. IRYSUSDT long, stop 0.296429: print 0.29641 at +320 ms, exit +326 ms.

## Not checked
- The 5 $ between `book hold` (954) and `book flight --lots` (948.87).
- МПУ / МПП: the live column is the engine's, the clocks' come from this reader, which equals the engine's on 1 551 of 1 652 stored rows.
- The share of fills and the 4 ms in the rush: unchanged, as for the live rule.
- Any day after 18 December. The verifier (LAND, `docs/research/reviews/tk1125-verifier-2026-12-25-exit-clock.md`) has read it; no critic has.
