# TK-1125 / H-542 (PS-1552): is the money before our stop still there when the price comes back

Owner: «возможно это работает алгос и нужно что то поискать в стакане» · «я думаю что есть смысл порассуждать над отменой сценария» · «таймер мне совсем не нравится».

Executor, 24.12.2026. Page: `pulled-draft.md` (PS-1552). Reader `alpha-look pulled` (`looks/src/pulled.rs`, `looks/src/pulled/`), the books by `Stored::band_states`, glue `tools/p42/tk1125/pulled.sh`. Tables `pulled/` (from srv `/data/tk1125/pulled/out`; the rows of the lots `rows.tsv` stay there). Seen days: 1 October - 18 December 2026.

## Result
**Not decidable on these days** (the page's reading 3, second half). Our stop is hit within 1 s more often in the third of lots where the money behind has gone than in the third where it stands: **10.9 points less placebo [-5.8, 24.0]** (3-day blocks, the wider; 11.0 before the placebo), 757.25 lots a grid, 27.1 % stopped. The band holds zero and reaches past 12, so neither «the money pulled says the second wave» nor «moves the stop by less than 12 points». The difference is outside the band of no knowledge (-8.2 .. 9.5 by marks dealt by whole coins, p 0.014. That deal takes the coins as separate witnesses, and in one hour 98 of them fell together; dealt by 3-day blocks p is 0.06 (verifier). The 3-day band is the one for a sentence about other days), but the page asks the bootstrap band off zero too. Reading 2 is not run; no rule, no money line.

## Blind, before any stop or R stood beside `left` (`pulled/blind.tsv`, committed first)
| | every | fine step | the stored 285 |
|---|---|---|---|
| late lots a grid / with a book after the send | 761.75 / 757.25 | 190 / 189.25 | 285 / 285 |
| books between, 10 / 50 / 90 of 100 | 2 / 29 / 132 | 7 / 40 / 145 | 3 / 34 / 158 |
| age of the last one, ms | 2 / 14 / 25 | 1 / 13 / 22 | 1 / 12 / 24 |
| `left`, 10 / 25 / 50 / 75 / 90 | 0.39 / 0.58 / 0.84 / 1.01 / 1.23 | 0.40 / 0.57 / 0.82 / 0.99 / 1.13 | 0.40 / 0.57 / 0.83 / 1.01 / 1.18 |
| `left` under 0.5 / over 2, % | 18.4 / 2.4 | 19.2 / 0.5 | 18.9 / 1.6 |
| the lowest under 0.5, % | 26.2 | 24.7 | 27.5 |
| the same band a minute earlier, under 0.5, % | 0.9 | 0.0 | 0.9 |
| depth within 2 %, what is left, 25 / 50 / 75 | 0.63 / 0.98 / 1.48 | 0.73 / 1.02 / 1.66 | 0.70 / 0.98 / 1.47 |
| rank corr. of `left`: `before` / depth's own change / time to fill / bounce | -0.20 / 0.23 / -0.08 / 0.03 | -0.24 / 0.34 / -0.06 / 0.10 | -0.24 / 0.19 / -0.05 / 0.01 |
| 2.8 SE of the test, points | 12.7 | 26.8 | 21.9 |

- **Gate met:** the stored 285 lots a grid give the critic's numbers back (`left` 0.40 / 0.57 / 0.83 / 1.01 / 1.18, under 0.5 18.9 %, lowest 27.5 %). The book at send - 1 read here equals the stored `behind` in every lot.
- Books: 542 coin-hours, 188 from the store, 354 fetched into memory (4.4 GB), 0 absent; nothing written to the store or to disk but the rows.
- 2.8 SE is the critic's way: the exits stand beside marks dealt by whole coins only. It holds for a link that is the same on every day. By the band the test got (standard error 7.6) it sees 21 points in 80 of 100, 12 in 35.

## The test and the rows beside it
Stop hit within 1 s after the fill, lower third of `left` less the upper, less placebo, points (`pulled/test.tsv`).

| row | lots | stopped % | difference | band |
|---|---|---|---|---|
| **all (the test)** | 757.25 | 27.1 | 10.9 | -5.8 .. 24.0 |
| long / short | 391.75 / 365.5 | 28.8 / 25.3 | 14.4 / 7.4 | -7.2 .. 31.0 / -7.5 .. 18.9 |
| Oct / Nov / Dec | 257.5 / 159.25 / 340.5 | 24.5 / 26.1 / 29.6 | -5.0 / 8.1 / 22.2 | -19.1 .. 11.9 / -9.4 .. 24.6 / -10.4 .. 32.7 |
| fine / rough | 189.25 / 568 | 26.9 / 27.2 | 4.0 / 12.0 | -14.7 .. 26.2 / -7.9 .. 23.4 |
| no print at or beyond the extreme | 462.5 | 29.2 | 11.4 | -7.6 .. 23.1 |
| without the three best coins (AGT, IRYS, JCT) | 657.25 | 27.7 | 11.0 | -8.9 .. 24.6 |
| stop within 10 s | 757.25 | 50.3 | 10.0 | -4.7 .. 19.9 |

Raw thirds of `left`, nothing held (`pulled/thirds.tsv`; stopped within 1 s % / R a lot):

| set | low (`left` median) | mid | high |
|---|---|---|---|
| all | 30.9 / -0.09 (0.48) | 26.4 / +0.27 (0.84) | 24.1 / +0.23 (1.08) |
| long | 32.5 / -0.01 | 29.1 / +0.32 | 24.7 / +0.35 |
| short | 29.1 / -0.19 | 23.4 / +0.21 | 23.4 / +0.10 |
| October | 20.9 / +0.05 | 29.2 / +0.31 | 23.3 / +0.22 |
| November | 27.2 / -0.04 | 25.5 / +0.16 | 25.5 / -0.07 |
| December | 41.0 / -0.10 | 23.6 / +0.24 | 24.2 / +0.29 |
| fine step | 28.5 / +0.13 | 31.0 / +0.17 | 21.4 / +0.39 |

Not tested (`pulled/outside.tsv`): filled within 24 ms, 400 lots a grid, 38.2 % stopped, +0.44 R; without `behind`, 156, 25.0 %, +0.10 R (86 of them late: 25.6 %, -0.00 R); late with no book after the send, 4.5, 33.3 %, +0.64 R; every live lot 1 317.75, 30.3 %, +0.22 R.

## Hand check, 10 lots (`pulled/hand.txt`)
Five with `left` under 0.5 (PUMPBTC, IRYS, ONU, ESPORTS, STARU) and five others (BTR, QUSDT, ACE, AIA, POWER): the book at send - 1 (equal to the stored mark in all ten), the last look, the prints between, the fill, the stop. The walk's «stop within 1 s» agrees with the prints in nine. AIAUSDT: the price crossed the stop 917 ms after the fill, the exit filled at 1 489 ms, so it is counted as not stopped within 1 s. The outcome is the exit's fill, as in H-540 and H-541.

## What contradicts it
- One hour carries the number: 4 December 22:40 - 23:15 UTC, 167 of the 757 lots a grid, 98 coins. In it alone 37 points, without it 2.7 [-6.1, 13.0], raw thirds 25.9 / 28.3 / 25.4 % (verifier, a look after the numbers).
- October has the other sign (-5.0); December carries the most (22.2; raw 41.0 against 24.2). December without 3 - 5 December: 2.1.
- On the fine step 4.0 [-14.7, 26.2]; short alone 7.4.
- Every row's band holds zero.

## Not checked
- Reading 2 (the money line, taking back once on the lowest `left`): reading 1 is not met.
- How often an order would be taken back unfilled: not seen on filled lots.
- When the vendor's messages reached a robot (only the exchange's stamp is stored).
- A critic and a verifier of this reading; new days. Seen days, at most a candidate either way.
