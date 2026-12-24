# TK-1125 / H-535 (PS-1544): the stick against the index

Page: `spot-follow-draft.md` (branch `t3/tk1125-records-5`), steps 1 - 4 and 6 (step 5 = `wall.md`). Seen days, 1 Oct - 18 Dec 2026, LYNUSDT out. No reading here.

Code: `alpha new-highs spot` (`src/wickentry/newhighs/spot*.rs`), run `tools/p42/tk1125/spot/run.sh blind|full` on srv; lots of every contract `spot/lots.sh`; picture `spot/picture.py`; hand check `spot/hand.py`. Tables: `spot-follow/`. Lots: cell 1504, mended exits, own side's print, four grids (R and $ below are a grid = the mean of the four; lot counts in `changed` are over all four).

## 1. Data
- Orders rows 14 556, of them 1 308 never sent (send time 0); the index is known at all 13 248 sent. Lots joined: every contract 4 568 of 4 568 (1 142 a grid), fine step 1 625 of 1 625 (406).
- Stream hours missing: 0 (`wall.md`); gaps over 1.5 s: 0.003 % of the rows.
- Vendor index against the public minute index, 20 coin-days (28 800 minutes): equal in 78.5 %, over 0.01 % off in 2 883 minutes, over 0.1 % in 444 (1.5 %), largest 2.11 %. The mark on the same days: 99.976 % equal. The difference is not explained; the public close is matched best by the stream's last row of the minute (offsets of -3 ... +5 s tried).
- The index in its first row after the extreme shows a median 0.8 % of the futures' jump.
- Gate, 8 - 9 December: index part of the blow's way after 2 / 5 / 10 s = 0.16 / 0.41 / 0.56 on the 84 blows of those days (8 % and more, 23: 0.10 / 0.52 / 0.70); our recording, 75 blows: 0.17 / 0.41 / 0.58.

## 2. Who comes to whom
Gap = the extreme at the signal against the index known at the send (stamp + 95 ms). Median gap 6.1 %; at or under zero on 6.9 %. Part of the gap closed by each, median (both sides):

| orders | n (four grids) | futures 1 / 5 / 10 / 60 s | index 1 / 5 / 10 / 60 s |
|---|---|---|---|
| all | 14 556 | 0.39 / 0.44 / 0.45 / 0.51 | 0.00 / 0.38 / 0.46 / 0.44 |
| filled | 4 568 | 0.17 / 0.13 / 0.16 / 0.25 | 0.00 / 0.63 / 0.75 / 0.71 |
| not filled (1 308 never sent among them) | 9 988 | 0.49 / 0.54 / 0.56 / 0.62 | 0.00 / 0.29 / 0.35 / 0.34 |
| blows 5 - 8 % | 11 093 | 0.40 / 0.45 / 0.47 / 0.52 | 0.00 / 0.37 / 0.44 / 0.42 |
| blows 8 % and more | 3 463 | 0.35 / 0.36 / 0.38 / 0.43 | 0.00 / 0.43 / 0.50 / 0.49 |
| 8 % and more, filled | 1 143 | 0.11 / 0.06 / 0.09 / 0.17 | 0.00 / 0.71 / 0.88 / 0.82 |

Rises / falls, shares of orders closed by half or more: `spot-follow/spot-gap.tsv`. Picture, medians of the path (each line from its own level 10 s before the blow): `spot-follow/path.png`, table `spot-path.tsv`.

## 3. The two tests
Blind (read before any R, sent to the coordinator): `spot first` known on 99.7 % of the lots, `spot came` on 356 a grid (31 %); rank correlation with the blow's size 0.40 / -0.05, with the time to the fill 0.19 / 0.33; `spot-blind.tsv`.

Rank correlation of the mark with R, size and the futures' own minute held (`came` also the time to the fill); band the wider of 3-day blocks and coin-days; plus = a larger mark, a larger R.

| sample, mark | lots a grid | all [band] | Holm p | long / short | first / second half | R a lot by thirds of the mark, low / mid / high |
|---|---|---|---|---|---|---|
| every, `spot first` 10 s | 1 139 | 0.023 [-0.051; 0.088] | 0.91 | 0.072 / -0.032 | 0.036 / 0.003 | 0.32 / 0.27 / 0.20 |
| every, `spot came` | 356 | 0.041 [-0.058; 0.147] | 0.91 | 0.047 / 0.049 | 0.062 / 0.025 | 0.08 / -0.16 / 0.16 |
| fine step, `spot first` 10 s | 404 | 0.117 [0.013; 0.206] | 0.057 | 0.187 / 0.079 | 0.125 / 0.149 | 0.32 / 0.69 / 0.52 |
| fine step, `spot came` | 108 | 0.066 [-0.151; 0.279] | 0.56 | 0.222 / -0.021 | 0.078 / 0.052 | 0.29 / -0.23 / 0.25 |

With the own futures left in the index, and `spot first` over 60 s: `spot-tests.tsv`. The page's rule asks Holm p under 0.05 on every contract; its words for a band this wide: «smaller ones are not excluded».

Rows (labels, no test), R a lot, every contract: venues of spot in today's index 0 / 1 / 2 / 3 and more: -0.12 (10 lots over four grids) / -0.35 (80) / -0.06 (414) / 0.33 (3 961); weight of Binance Alpha 0 / under 0.3 / 0.3 and more: 0.24 / 0.36 / 0.23; premium before the blow, thirds: 0.33 / 0.20 / 0.26; extreme before the wall under 0.5 / 0.5 - 2 / 2 - 5 / over 5 %: 0.28 / 0.47 / 0.15 / 0.27. Fine step: `spot-rows.tsv`. 0 and 1 are one coin each, 2 is 11 coins; 103 lots (3 coins) have no known composition: -0.25.

## 4. The open lot, the waiting order, the target
Paired change of R against the live exit, a grid [band]; "minus" / "plus" = lots that are in minus / plus at the live exit (В-363: only minus counts).

| rule, every contract | lots changed (four grids) | minus lots, R | plus lots, R | sum R [band] | sum $ | drawdown $ live -> rule |
|---|---|---|---|---|---|---|
| leave at half of the way | 2 547 | +224 | -332 | -108 [-174; -36] | -497 | 151 -> 157 |
| leave at 3/4 | 2 075 | +164 | -258 | -94 [-143; -43] | -443 | 151 -> 151 |
| leave at the whole way | 1 428 | +99 | -158 | -59 [-97; -17] | -293 | 151 -> 146 |
| target at the index | 2 153 | +182 | -243 | -61 [-134; +4] | -321 | 151 -> 81 |
| take the waiting order back at half | 651 | +79 | -100 | -20 [-51; +10] | -79 | 151 -> 134 |

| rule, fine step | changed | minus, R | plus, R | sum R [band] | sum $ | drawdown $ |
|---|---|---|---|---|---|---|
| half | 1 033 | +87 | -163 | -76 [-121; -34] | -370 | 52 -> 50 |
| 3/4 | 819 | +58 | -125 | -67 [-101; -35] | -325 | 52 -> 44 |
| whole | 522 | +34 | -73 | -38 [-62; -14] | -183 | 52 -> 47 |
| target | 818 | +41 | -92 | -51 [-104; -11] | -258 | 52 -> 54 |
| taken back | 258 | +35 | -44 | -8 [-29; +12] | -42 | 52 -> 41 |

The target's 81 $ against 151 is the episode of 5 - 11 December: without 3 - 11 December 947 $ at 76 $ against the live 1 279 $ at 73 $.

Ceiling of the minus side (hand count on `lots.tsv`, open over 2 s after the fill, in minus): 212 lots a grid with -210 R (every), 55 with -60 R (fine). The row `open_2s_after_the_blow` of `spot-open.tsv` is all lots open then, plus and minus together.

## 6. Five lots by hand
`spot-follow/hand.txt`: public aggTrades zips (not our tick store) and the raw rows of the stream; R, the send-time index and `spot first` recomputed. All five give the reader's R to 5 decimals and `spot first` within 0.0002. POWERUSDT 11 Dec 14:25:24.772 (GMT+4), short: index 0.16394 at the send, 0.16400 at +0.23 s, 0.17241 at +2.23 s, 0.17707 at +5.23 s; filled +6 ms, stopped +10 ms, R -2.79 - no row of the stream arrived in between.

The reader's gap takes the extreme of the signal print (the order's own), not one re-read at the send 4 ms later: on POWERUSDT 6.7 % against 9.7 % from the tape at the send, on FIGHTUSDT 8.34 % against 8.51 %, on the other three equal.

## Limits
Today's index composition and weights (label only; 0.4 where unknown). Coverage is by month (`spot-data.tsv`), no coin x day table.
