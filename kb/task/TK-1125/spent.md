# TK-1125 / H-541: does the size of the push add to the money before our stop

Owner: «как взять палку ближе к ее концу, иссяканию ее инерции» · «надо как то придумать чтобы не втыкаться посередине палки если она еще летит» · «возможно это работает алгос и нужно что то поискать в стакане».

Executor, 24.12.2026. Page: `eat-time-draft.md`. Reader `alpha-look spent` (`looks/src/spent.rs`, `looks/src/spent/stick.rs`, `looks/src/spent/stats.rs`), glue `tools/p42/tk1125/spent.sh`. Tables `spent/` (from srv `/data/tk1125/spent/out`). Seen days: 1 October - 18 December 2026.

## Result
**Not decidable on these days** (the page's reading 3, second half). Our stop is hit within 1 s more often in the upper third of `spent` ($ the stick has spent by our send) than in the lower: **7.4 points less placebo [-5.1, 18.2]** (3-day blocks, the wider; 9.0 before the placebo, its mean 1.6, sd 4.8; p 0.13), 1 530 lots a grid, 37.0 % stopped. The band holds zero and its upper end is over 12.5, so neither «the size of the push adds» nor «adds less than 12.5 points». A and B have the same sign (6.1 and 6.4). The R row is not run (reading 1 is not met), no size is changed.

## The sticks
The critic's rows (`/data/tk1125/critic-small/tape.tsv`) were rebuilt from the raw tape by this reader: 30 lots of A, 30 of B and then all 6 639 rows - no difference in start, first and last print, number of prints or $ (over 1 $), none missing (`spent/rebuild.tsv`). The test reads our sticks, which are his.

| blind | A | B | main |
|---|---|---|---|
| lots a grid | 498 | 1 161.75 | 1 530 |
| start to the send, ms, median | 8 | 82 | 29 |
| stick of 1 ms, % | 11.2 | 6.0 | 7.4 |
| rank corr. of `spent` with `behind` / depth 2 % | 0.79 / 0.69 | 0.83 / 0.69 | 0.83 / 0.68 |
| share of its spread left with both held | 0.36 | 0.29 | 0.30 |

## The test and the rows beside
Stop hit within 1 s after the fill, upper third less lower third of the rank of `spent`, less placebo, points. Thirds and ranks are taken inside month and side; the page does not name the place. Over all lots the difference is 11.7 [-2.3, 23.6], inside the side 12.0 [-1.7, 23.5]: the same word (verifier).

| row | lots | stopped % | difference | band |
|---|---|---|---|---|
| **main (the test)** | 1530 | 37.0 | 7.4 | -5.1 .. 18.2 |
| A / B | 498 / 1032 | 48.2 / 31.6 | 6.1 / 6.4 | -13.3 .. 24.8 / -5.9 .. 14.7 |
| fine / rough | 543.5 / 986.5 | 37.3 / 36.8 | 5.8 / 10.9 | -7.9 .. 21.0 / -0.6 .. 21.6 |
| long / short | 802.5 / 727.5 | 37.4 / 36.6 | 6.8 / 8.5 | -7.6 .. 21.7 / -12.1 .. 24.1 |
| Oct / Nov / Dec | 585 / 391.75 / 553.25 | 36.7 / 36.9 / 37.4 | 13.8 / -12.1 / 19.4 | -0.0 .. 28.0 / -35.9 .. 9.4 / -7.2 .. 41.2 |
| without LIGHT, HANA, MAGMA (every / fine) | 1492.25 / 522.5 | 37.1 / 38.0 | 8.0 / 5.1 | -4.7 .. 19.2 / -11.2 .. 22.7 |
| stop within 0.1 s / 10 s | 1530 | 25.5 / 52.2 | 3.4 / 6.3 | -6.0 .. 12.4 / -7.0 .. 19.4 |
| `pace` in place of `spent` | 1530 | 37.0 | 8.0 | 0.2 .. 16.4 (coin-days) |
| length of the stick, ms | 1530 | 37.0 | -4.2 | -11.7 .. 2.1 |
| `spent` over the way in % | 1530 | 37.0 | 5.9 | -6.7 .. 15.6 |

Outside the main set (`spent/outside.tsv`): 129.75 lots a grid of B within 60 s after a lot of A, stopped 26.2 %, +0.74 R a lot; 156 live lots without `behind`, 25.0 %, +0.10 R; main set +0.195 R.

## Hand check, 5 lots (`spent/hand.txt`)
STARUSDT short (A), LISTAUSDT short (B), 哈基米USDT long (A), SIRENUSDT long (B), APRUSDT long (A): from raw prints, the last quiet print, the number and $ of the stick's prints (equal to the reader's in all five), and whether a print went beyond the stop within 1 s after the fill (3 yes, 2 no; equal to the walk in all five).

## What contradicts it
- Without any control the thirds of `spent` go the other way: stopped 40.5 / 37.2 / 33.3 % from low to high, R -0.05 / +0.26 / +0.38 a lot (median $ 24 207 / 143 512 / 428 741; `spent/thirds.tsv`). The sign of the test comes from holding `behind` and the depth. It is `behind` that turns it: -8.5 with the groups alone, +10.1 with `behind` held, -4.5 with the depth held. Much spent before little money is 10.5 lots a grid, little spent before much money 20.
- November is the other sign (-12.1), October and December carry the difference; each month's band holds zero or touches it.
- At 0.1 s the difference is 3.4.
- The `pace` row's band is off zero (8.0 [0.2, 16.4]). The page gives it no word: held `behind` and depth, `pace` is in large part the stick's length (rank corr. -0.69 / -0.89, the page's blind).
- By the band the test got (standard error 5.9 points) it sees 16.6 points in 80 of 100, 12.5 in 56, a true 7.4 in 24. The critic's 12.5 fits the narrower band. A smaller addition is not refused.

## Not checked
- The R row (reading 1 not met).
- `behind`, the depth and the walk are the stored ones (H-540, PS-1529), not recomputed here.
- New days. Verified: `docs/research/reviews/tk1125-verifier-2026-12-24-spent.md`.
- Seen days, the third question to the same lots: at most a candidate either way.
