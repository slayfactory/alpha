# TK-1125 / H-517, H-521 (PS-1529, amendment 1): calling the scenario off - the R step

Owner: «если кто то сильно разгружается или сильно загружается, как на power, то лучше не лезть? я бы хотел происследовать феномен power».

Page: PS-1529 with `call-off-amendment-1.md` (branch `t3/tk1125-records-5`). Blind step: `call-off/call-off-blind.md`. Reader `alpha book passport --read-r` (`passport.rs`, `passport_reading.rs`), glue `tools/p42/tk1125/passport.sh`, `passport_walk.sh`. Object: cell 1700 = 1504 of the stored run, four grids / 4, LYNUSDT out, 1 October - 18 December 2026, R at the last print of our own side, walked by the size (the mended walk) (`book walk --beyond-after`). Every set has its own 500 $ deposit: fine step 406.25 lots (201.8 R, 53 coins), every contract 1 139 (272.2 R).

**The sign of test 1 was half seen before the R step** (`memory`, made of earlier R, was printed against the others and the load stands at -0.50 with it); the test is two-sided.

## The blind line of `unload`

Rank correlation with `load` 0.21 (fine), 0.20 (every); 411 lots, 53 coins (every 1 315.75, 225); look-ahead violations 0.

## The three tests (fine step)

Slope of R on the rank of the mark inside each side, printed as upper third less lower, sides weighted by lots.

| test | short | long | both | less placebo [95 %] | p | Holm p | marked third: lots, R a lot [95 %] |
|---|---|---|---|---|---|---|---|
| 1 `load` (marked: upper) | -0.60 | +0.08 | -0.34 | -0.15 [-0.59, +0.20] | 0.40 | 0.79 | 134.5, +0.22 [-0.06, +0.50] |
| 2 `behind`, depth beside (marked: lower) | +0.78 | -0.12 | +0.45 | +0.29 [-0.15, +0.72] | 0.20 | 0.60 | 123.5, +0.25 [0.00, +0.49] |
| 3 `unload` (marked: lower) | -0.11 | +0.00 | -0.06 | +0.11 [-0.26, +0.49] | 0.60 | 0.79 | 135, +0.54 [+0.23, +0.88] |

- **All three have opposite signs on the two sides**, so by the amendment the sum gets no word. By side, less placebo: `load` short -0.34 [-0.81, +0.18], long +0.15 [-0.75, +0.82]; `behind` short +0.36 [-0.18, +0.89], long +0.13 [-0.60, +0.86]; `unload` short +0.06, long +0.24.
- No mark is a candidate by the registered rule: no Holm p under 0.05 and no marked third with a mean R under zero.

## Beside (rows, no word)

**Thirds, fine step, R a lot (low / mid / high):** `load` 0.67 / 0.59 / 0.22; `unload` 0.52 / 0.52 / 0.44; `behind` 0.29 / 0.25 / 0.85; `return` 0.53 / 0.41 / 0.55; `stranger` 0.28 / 0.57 / 0.62; `crowd` 0.61 / 0.67 / 0.20; `memory` 0.65 / 0.36 / 0.53; `age` 0.65 / 0.33 / 0.51; `storm` none / some 0.57 / 0.27; `hand` zero / above 0.59 / 0.11. Every label and set: `call-off/reading-thirds.tsv`.

**Load borders, fine step (lots, R a lot: at or over / under):**

| border | all | short | long |
|---|---|---|---|
| 1.3 | 273.5 +0.40 / 130.75 +0.67 | 158.75 +0.23 / 92.25 +0.61 | 114.75 +0.65 / 38.5 +0.84 |
| 1.5 | 232.25 +0.37 / 172 +0.66 | 139.25 +0.16 / 111.75 +0.63 | 93 +0.68 / 60.25 +0.72 |
| 2.0 | 162.25 +0.29 / 242 +0.63 | 109.25 +0.03 / 141.75 +0.63 | 53 +0.82 / 100.25 +0.63 |

The old `with` less `against` at 1.3: -0.52 R (159 lots +0.19, 114.5 lots +0.70), close to short less long.

**Controls on the slope (fine, less placebo):** day volume held -0.12 [-0.48, +0.38]; price rise since the low in place of the load -0.09 [-0.44, +0.38]; `load` beside `unload` -0.16 [-0.61, +0.18]; `unload` beside `load` +0.17 [-0.19, +0.57].

**Without a coin:** without POWERUSDT (354 lots, 195.8 R) `load` -0.13 [-0.65, +0.28]; without the best coin (369.75 lots, 162.1 R) `load` -0.02 [-0.47, +0.35], `behind` +0.10 [-0.36, +0.54]. POWERUSDT's 52 fine lots earn +6.0 R (0.12 R a lot).

**Every contract:** `behind` with the depth beside +0.48 [+0.19, +0.83], p 0.001, the same sign on both sides (long +0.36, short +0.85 before the placebo); `load` -0.13 [-0.39, +0.10]; `load` with the day volume held -0.27 [-0.52, -0.00], p 0.047; `unload` -0.11 [-0.37, +0.15]. These are not among the three tests and are not in Holm.

## What the numbers say on the owner's question

The loaded lots still earn on average: at a load of 1.3 and more +0.40 R a lot, at 2.0 and more +0.29, so dropping them without replacement would drop R. They earn less than the rest, and nearly all of that difference is in the shorts; it does not stand against the placebo, and without the best coin it is near zero. The test sees 0.56 R between the thirds (2.8 SE); a smaller harm of the load is open, not excluded.

At a load of 2.0 and more the shorts earn nothing, +0.03 R on 109 lots against +0.63 on 142; it is no loss, so by the rule it is a question of size and not of a refusal, for days not opened. The cut is seen after the fact.

## Limits

Seen days only. 53 coins on the fine step, the load lies mostly between coins (0.81 of its spread). `behind` uses books of which 593 hours of 914 were fetched from the vendor into memory.

## Run

Binary `/data/tk1125/passport/alpha-wickentry-r`, md5 `b96daf7616e7089a4725a98cf8563a54` (built on Sofia from `1fb61b140`; one lint was fixed after it), wall 628 s, 4 threads. Walk: `/data/tk1125/passport/walk-beyond.tsv` (binary of `t3/tk1125-leverage-2`; flag off equals the stored walk of the cell), wall 905 s.
