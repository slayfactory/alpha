# I-01 approach leg (H-363): entry Z bps before an aged level, maker take at / near the level — tick era 13.12.2025 – 06.12.2026

Prereg `kb/task/TK-975.md` @ cfd938925 (Chronicle L-864), code `tools/p42/tk975/` (tests `tools/p42/tests/test_tk975.py`, 7 passed on srv), srv `/data/tk-975/` (`ev/` 257 coin npz, `rep/r.json`, `rep/r-agg.npz`). Not found on this data before; 7 200 cells = trial count. No verdict here — a Fable critic reads first.

## Critic FIX (Fable, 10.12 — `docs/research/reviews/tk975-fable-2026-12-09.md`, branch `bb/tk-975-fable-v1-thr_4fywzdjg86` @ 1180f0eee; applied, supersedes the lines below where they differ)

- **Cells**: «no money» = true − inside the tested box (entry ≤ 50 bps before, take ≤ +5 beyond, τ ≤ 300 s); open outside it (optimum on two grid edges: Z 10, take +5). «Pull real» = true +, smaller. «Pull inside the last Z bps» = false +.
- **Reach uplift, decile speed match**: 7-day 64,2 vs 51,5 % (+12,7 pp; tercile +16), 24-h 51,2 vs 43,3 % (+7,9; tercile +10), detector 41,5 vs 38,8 % (+2,7); in bps (take +5, τ 60) +2,1 / +1,4 / +0,5. Unmatched random lines lose LESS in gross (−2,4) than real levels (−2,7 … −3,2): «net − placebo» = less bad than a random line in an equally fast market.
- **Mechanism**: every 10-bps step toward an aged extreme is about equally likely (7-day 30→20 68,5 %, 20→10 68,0 %, 10→0 64,2 % within 60 s; 24-h 52,9 / 53,4 / 51,2; detector 44,4 / 44,3 / 41,5). Level-specific = the run through the level: ≥ 5 bps beyond in 90 – 96 % (7-day) vs 78 – 91 % on speed-matched random lines.
- **Entry cost**: taker entry pays +9,3 bps mean over the touch print on 7-day touches (median +1,6, p90 +19,9; 24-h +5,9; random +1,9); 14 % of 7-day touches (517 of 3 716) sweep past level + 5 inside 5 ms → no trade.
- **Maker entry = adverse selection**: fills 89 %, 73 % of fills inside 100 ms; taker trade on filled events −4,6 vs +9,5 on not filled (24-h −4,3 vs +5,7); maker gross −3,8 worse than taker −3,2 — «best line» only through the 2 vs 5 bps fee.
- **«Small losses» are a fat tail**: the 874 time-stop losses of the best line average −57 bps (median −34, q5 −167, q1 −314, worst −1 966); the worst 1 % of trades (33) = −11 521 of −12 512 bps (92 %). The tail is fast approaches (60-s move median 98 – 201 bps vs 27 – 50), 74 – 86 coins, not a few coins. Slow 40 % (post-hoc): gross −0,4 … −1,0, still below fees.
- Tighter stop worse (S 20 → none: −5,3 → −3,2), τ flat, both directions lose (7-day long / short −2,2 / −3,9).
- **Next** = V1 tag on breakout entries, V3 exits near aged extremes, V2 slow early breakout held beyond the level (card «Next»).

## Answer first

- **Money: no cell is net positive.** All 7 200 cells (3 level definitions × Z 10/20/30/50 × take offset −5…+5 × stop 20/30/50/100/none × τ 30–300 s × entry E5 / E250 / maker × PIT top-50 / ranks 51–100) are negative at VIP 0 in both eras; best of 7 200 = −6,4 bps per trade (X168, maker entry, era A). **Gross is negative everywhere** (−2 … −10 bps before fees), so no fee tier helps: the VIP 9 upper bound (taker 1,7 / maker 0) is still −4 … −5 bps on the cross-era picks; break-even round-trip fee < 0.
- **The magnet is real but small (partial hit).** Price reaches an aged level more often than a momentum-matched virtual line: 7-day extremes (X168) Z10 within 60 s 64–65 % vs placebo 47–49 % (+16 pp, both eras), Z20 46 % vs 31–33 %, Z30 35 % vs 23–24 %; 24-h extremes (X24) +3 … +10 pp; P-42 detector levels (L30) ≈ 0 (−4 … +5 pp). In bps: net − placebo +1,5 … +4 bps per trade on the X24 / X168 Z10 picks, day-bootstrap 95 % intervals above 0 (e.g. X168 E5 Z10 o+5 τ300 +3,3 [+1,8; +4,7]; X24 E5 +1,7 [+1,2; +2,2]).
- **Why it loses: high win rate, tiny R:R.** Picks win 57 – 74 % of trades, but R:R 0,15 – 0,2: a hit is + Z bps, a miss is the level holding and the price rejecting (the P-42 bounce), which costs several hits. Owner's «немного, но с высоким шансом» shape exists — the miss side is too heavy.
- **Count and capacity** (if a positive variant is found): X24 ≈ 2 000 – 2 250 touches a month on top-50 (40 – 46 per coin-month, same again on ranks 51 – 100), X168 ≈ 290 – 310, L30 ≈ 1 450 – 1 530. Exit liquidity: median 23 – 83 k$ traded through the take limit within 1 s (p10 1 – 2 k$); entry proxy median 7 – 14 k$ → size class S (≤ 10 – 50 k$), not 1,5 M$.

## Lines and cross-era picks (F0 = VIP 0; bps per trade; pick = max (net − placebo) on one era, read once on the other)

| line | pick → read | n | gross | net F0 / F2 / F3 | take % | win % | net − placebo [95 %] |
|---|---|---|---|---|---|---|---|
| X168 · top-50 · maker entry | A→B: Z10 o+5 S– τ300 | 1 455 | −6,6 | −11,4 / −9,2 / −7,0 | 73 | 73 | +0,8 [−3,4; +4,2] |
| X168 · top-50 · maker entry | B→A: Z10 o+5 S– τ30 | 1 851 | −2,0 | −7,4 / −5,0 / −2,8 | 53 | 54 | +5,0 [+3,3; +6,6] |
| X168 · top-50 · taker E5 | A→B: Z10 o+5 S– τ300 | 1 378 | −4,5 | −12,3 / −9,0 / −6,7 | 73 | 66 | +1,7 [−0,4; +3,7] |
| X168 · top-50 · taker E5 | B→A: Z10 o+5 S– τ60 | 1 821 | −2,5 | −10,7 / −7,2 / −4,9 | 60 | 51 | +3,5 [+1,9; +5,0] |
| X24 · top-50 · taker E5 | A→B: Z10 o+5 S– τ300 | 10 158 | −2,7 | −10,8 / −7,4 / −5,1 | 63 | 57 | +1,5 [+0,8; +2,3] |
| X24 · top-50 · maker entry | A→B: Z10 o+5 S– τ300 | 9 387 | −3,3 | −8,4 / −6,2 / −4,0 | 62 | 63 | +2,0 [+1,1; +3,0] |
| L30 · top-50 · maker entry | A→B: Z10 o+5 S– τ300 | 6 865 | −3,2 | −8,6 / −6,2 / −4,0 | 52 | 54 | +1,4 [+0,6; +2,3] |
| L30 · top-50 · taker E5 | A→B: Z10 o+5 S– τ300 | 7 927 | −3,1 | −11,5 / −7,9 / −5,6 | 53 | 50 | +0,4 [−0,3; +1,2] |

Every pick lands on Z 10, take 5 bps beyond the level (the edge of the grid); neighbours are all negative in net (0 of 2 – 5). Ranks 51 – 100 and the 250-ms entry are worse in every line (full tables below).

## Key metrics of the best line (X168 · top-50 · maker entry · Z10 o+5 no stop τ300, whole period)

n 3 306, win 74 %, R:R 0,17, gross −3,8, net F0 −8,6 (F2 −6,4, F3 −4,2), placebo −12,6, net − placebo +4,0 [+1,8; +6,1]; months positive 0 of 13; max days to a new high 358 (never); worst trade −1 966 bps; max losses in a row 6; max stops in a row 0.
**Stops: 0 · 0 $** (no hard stop in this cell). **Small losses (time exits < 0): 874 · −2 732 $** at 500 $ per trade. Max concurrent positions 5; 5 % of trades within 1 min of a BTC event.

| month | n | win % | gross | net F0 | net F2 | net − placebo | K5 portfolio % | small losses n · $ |
|---|---|---|---|---|---|---|---|---|
| 2025-12 | 169 | 67 | −6,0 | −11,0 | −8,7 | +3,5 | −3,70 | 55 · −152 |
| 2026-01 | 335 | 76 | −0,3 | −5,1 | −2,9 | +10,3 | −3,41 | 82 · −223 |
| 2026-02 | 219 | 76 | −2,1 | −6,8 | −4,7 | +5,7 | −2,97 | 52 · −167 |
| 2026-03 | 280 | 74 | −1,6 | −6,4 | −4,3 | +5,2 | −3,59 | 72 · −202 |
| 2026-04 | 278 | 67 | −2,7 | −7,7 | −5,4 | +6,7 | −4,27 | 90 · −207 |
| 2026-05 | 298 | 74 | +1,8 | −3,0 | −0,9 | +9,8 | −1,81 | 76 · −167 |
| 2026-06 | 272 | 78 | −2,6 | −7,3 | −5,2 | +2,7 | −3,98 | 61 · −212 |
| 2026-07 | 287 | 71 | −5,3 | −10,2 | −8,0 | +2,1 | −5,86 | 83 · −255 |
| 2026-08 | 280 | 71 | −9,0 | −13,9 | −11,7 | −3,2 | −7,78 | 80 · −301 |
| 2026-09 | 269 | 76 | −6,2 | −10,9 | −8,8 | +1,4 | −5,89 | 65 · −260 |
| 2026-10 | 322 | 75 | −6,1 | −10,9 | −8,7 | +3,4 | −7,02 | 82 · −306 |
| 2026-11 | 237 | 74 | −7,8 | −12,6 | −10,4 | −2,4 | −5,97 | 62 · −243 |
| 2026-12 | 60 | 77 | +0,4 | −4,3 | −2,2 | +8,4 | −0,52 | 14 · −38 |

K5 = capital of 5 notional units, ≤ 5 open positions across coins, % of capital per month. The magnet (net − placebo) is positive in 11 of 13 months but weaker in era B (Jul – Nov).

## What would make this a false minus (not tested here)

- **Base-filtered approaches** (P-42 density / base filters): the prior L-688 reach at Z30 within 60 s is 63 % vs 35 % here for X168 and 12 % for L30 without filters — the filters may double the hit rate. The TK-849 episode table is in cold storage (`/data/p42-tk849` gone from srv); restore it and run this kernel on it.
- **Through-the-limit take rule** is conservative on coarse-tick coins (a print at the limit does not fill). A touch-fill upper bound was not computed.
- **Larger levels** (30-day / all-time extremes) and **round numbers** — only 24 h and 7 d were run; the magnet grows from X24 to X168, so bigger levels are the natural next row.
- **Opposite side**: the losing side of this trade is the rejection at the level (misses cost ≈ 5 – 6 hits). That is the bounce / fade trade (I-05 / P-42 itself), measured elsewhere, not here.
- Exits: no maker time exit, no stop beyond 100 bps, τ > 300 s.

## Deviations from the design (D-1)

- No 2025 bar era (τ 30 – 300 s cannot be measured on minute bars); era split inside the tick era (A = 13.12.2025 – 30.06.2026, B = 01.07 – 06.12.2026).
- No base-filtered line (data moved to cold storage); no CHFT book walk (tape proxy only).
- Busy rule simplified: a line (definition × coin × direction × Z) skips touches for 311 s after the previous touch (the longest possible hold), not until the actual exit of each cell.
- Placebo match: fine groups (entry, univ, Z, direction, month, 60-s-move tercile, session) found for 957 195 of 957 213 real event-entries; 18 fell back to (…, month).
- Fees from memory of the Binance table (VIP 0 5,0 / 2,0; BNB −10 %; VIP 3 3,2 / 1,2; VIP 9 1,7 / 0); not checked on the exchange page — irrelevant here because gross < 0.

## Full tables (all lines, picks, neighbours, monthly tables of the reference cell Z30 o0 S– τ60 and of both picks per line, reach, scaling)

### Lines: grid surface and cross-era picks (F0 = VIP 0 taker 5 / maker 2; net and Δ placebo in bps per trade)

| line (def · univ · entry) | grid A: cells n ≥ 30 · net > 0 · Δpl > 0 | grid B: same | pick | read era: n · gross · net F0 / F1 / F2 / F3 · take % · win % · Δpl [95 % CI] | neighbours net F0 > 0 / n |
|---|---|---|---|---|---|
| X24 · U50 · E5 | 400 · 0 · 80 | 400 · 0 · 96 | A->B: Z10 o+5 S– τ300 | 10158 · -2,7 · -10,8 / -10,0 / -7,4 / -5,1 · 63 · 57 · +1,5 [+0,8; +2,3] | 0 / 2 |
| X24 · U50 · E5 | 400 · 0 · 80 | 400 · 0 · 96 | B->A: Z10 o+5 S100 τ300 | 13031 · -3,0 · -11,1 / -10,3 / -7,6 / -5,3 · 62 · 57 · +1,8 [+1,2; +2,3] | 0 / 3 |
| X24 · U50 · E250 | 400 · 0 · 18 | 400 · 0 · 11 | A->B: Z10 o+5 S100 τ300 | 9215 · -4,7 · -12,9 / -12,1 / -9,4 / -7,1 · 59 · 52 · +0,6 [-0,2; +1,3] | 0 / 3 |
| X24 · U50 · E250 | 400 · 0 · 18 | 400 · 0 · 11 | B->A: Z10 o+5 S100 τ300 | 11927 · -4,7 · -13,0 / -12,1 / -9,4 / -7,1 · 59 · 52 · +0,8 [+0,2; +1,4] | 0 / 3 |
| X24 · U50 · M | 400 · 0 · 123 | 400 · 0 · 69 | A->B: Z10 o+5 S– τ300 | 9387 · -3,3 · -8,4 / -7,9 / -6,2 / -4,0 · 62 · 63 · +2,0 [+1,1; +3,0] | 0 / 2 |
| X24 · U50 · M | 400 · 0 · 123 | 400 · 0 · 69 | B->A: Z10 o+5 S– τ60 | 12014 · -3,2 · -8,9 / -8,3 / -6,4 / -4,1 · 44 · 46 · +2,1 [+1,4; +2,7] | 0 / 3 |
| X24 · U100 · E5 | 400 · 0 · 23 | 400 · 0 · 31 | A->B: Z20 o+5 S100 τ300 | 10558 · -6,0 · -14,6 / -13,8 / -10,9 / -8,6 · 44 · 45 · -0,4 [-1,4; +0,5] | 0 / 3 |
| X24 · U100 · E5 | 400 · 0 · 23 | 400 · 0 · 31 | B->A: Z10 o+5 S– τ300 | 11805 · -5,3 · -13,5 / -12,7 / -10,0 / -7,7 · 61 · 54 · +0,6 [-0,2; +1,3] | 0 / 2 |
| X24 · U100 · E250 | 400 · 0 · 0 | 400 · 0 · 4 | A->B: Z20 o+5 S100 τ300 | 10119 · -7,5 · -16,2 / -15,4 / -12,5 / -10,2 · 42 · 43 · -0,9 [-1,9; -0,0] | 0 / 3 |
| X24 · U100 · E250 | 400 · 0 · 0 | 400 · 0 · 4 | B->A: Z10 o+5 S– τ300 | 10753 · -7,0 · -15,2 / -14,4 / -11,7 / -9,4 · 58 · 50 · -0,2 [-1,0; +0,6] | 0 / 2 |
| X24 · U100 · M | 400 · 0 · 138 | 400 · 0 · 11 | A->B: Z20 o+5 S100 τ300 | 8947 · -8,0 · -13,6 / -13,1 / -11,1 / -8,9 · 44 · 48 · -1,5 [-4,1; +0,2] | 0 / 3 |
| X24 · U100 · M | 400 · 0 · 138 | 400 · 0 · 11 | B->A: Z10 o+5 S– τ300 | 10936 · -6,1 · -11,3 / -10,8 / -9,0 / -6,8 · 60 · 61 · +1,1 [+0,2; +2,1] | 0 / 2 |
| X168 · U50 · E5 | 400 · 0 · 156 | 400 · 0 · 60 | A->B: Z10 o+5 S– τ300 | 1378 · -4,5 · -12,3 / -11,6 / -9,0 / -6,7 · 73 · 66 · +1,7 [-0,4; +3,7] | 0 / 2 |
| X168 · U50 · E5 | 400 · 0 · 156 | 400 · 0 · 60 | B->A: Z10 o+5 S– τ60 | 1821 · -2,5 · -10,7 / -9,9 / -7,2 / -4,9 · 60 · 51 · +3,5 [+1,9; +5,0] | 0 / 3 |
| X168 · U50 · E250 | 400 · 0 · 48 | 400 · 0 · 2 | A->B: Z10 o+5 S– τ300 | 1170 · -7,8 · -15,7 / -14,9 / -12,3 / -10,0 · 69 · 60 · -1,0 [-3,2; +1,1] | 0 / 2 |
| X168 · U50 · E250 | 400 · 0 · 48 | 400 · 0 · 2 | B->A: Z10 o+5 S50 τ120 | 1568 · -6,8 · -15,1 / -14,3 / -11,5 / -9,2 · 56 · 48 · +0,4 [-1,2; +1,9] | 0 / 5 |
| X168 · U50 · M | 400 · 0 · 260 | 400 · 0 · 29 | A->B: Z10 o+5 S– τ300 | 1455 · -6,6 · -11,4 / -10,9 / -9,2 / -7,0 · 73 · 73 · +0,8 [-3,4; +4,2] | 0 / 2 |
| X168 · U50 · M | 400 · 0 · 260 | 400 · 0 · 29 | B->A: Z10 o+5 S– τ30 | 1851 · -2,0 · -7,4 / -6,9 / -5,0 / -2,8 · 53 · 54 · +5,0 [+3,3; +6,6] | 0 / 2 |
| X168 · U100 · E5 | 400 · 0 · 51 | 400 · 0 · 77 | A->B: Z30 o+5 S– τ300 | 1551 · -7,6 · -16,2 / -15,4 / -12,6 / -10,2 · 46 · 49 · +0,7 [-2,2; +3,6] | 0 / 2 |
| X168 · U100 · E5 | 400 · 0 · 51 | 400 · 0 · 77 | B->A: Z10 o+5 S– τ300 | 1697 · -6,9 · -14,8 / -14,0 / -11,4 / -9,1 · 71 · 60 · +0,4 [-2,2; +2,9] | 0 / 2 |
| X168 · U100 · E250 | 400 · 0 · 10 | 400 · 0 · 21 | A->B: Z30 o+5 S– τ300 | 1483 · -10,5 · -19,2 / -18,3 / -15,5 / -13,2 · 44 · 46 · -0,5 [-3,6; +2,6] | 0 / 2 |
| X168 · U100 · E250 | 400 · 0 · 10 | 400 · 0 · 21 | B->A: Z10 o+5 S– τ300 | 1457 · -9,6 · -17,6 / -16,8 / -14,1 / -11,8 · 67 · 57 · -0,7 [-3,9; +2,2] | 0 / 2 |
| X168 · U100 · M | 400 · 0 · 79 | 400 · 0 · 18 | A->B: Z30 o+5 S– τ300 | 1454 · -8,6 · -14,1 / -13,6 / -11,7 / -9,5 · 47 · 52 · -0,4 [-5,3; +3,8] | 0 / 2 |
| X168 · U100 · M | 400 · 0 · 79 | 400 · 0 · 18 | B->A: Z10 o+5 S– τ300 | 1742 · -6,7 · -11,6 / -11,1 / -9,4 / -7,2 · 71 · 71 · +2,2 [-0,8; +5,0] | 0 / 2 |
| L30 · U50 · E5 | 400 · 0 · 129 | 400 · 0 · 272 | A->B: Z10 o+5 S– τ300 | 7927 · -3,1 · -11,5 / -10,7 / -7,9 / -5,6 · 53 · 50 · +0,4 [-0,3; +1,2] | 0 / 2 |
| L30 · U50 · E5 | 400 · 0 · 129 | 400 · 0 · 272 | B->A: Z50 o+5 S30 τ300 | 9735 · -4,8 · -14,5 / -13,5 / -10,4 / -8,0 · 8 · 22 · -0,4 [-1,0; +0,1] | 0 / 4 |
| L30 · U50 · E250 | 400 · 0 · 65 | 400 · 0 · 122 | A->B: Z50 o+5 S– τ30 | 8529 · -3,9 · -13,8 / -12,8 / -9,6 / -7,2 · 3 · 11 · +0,6 [+0,1; +1,1] | 0 / 2 |
| L30 · U50 · E250 | 400 · 0 · 65 | 400 · 0 · 122 | B->A: Z50 o+5 S30 τ300 | 9682 · -5,8 · -15,6 / -14,6 / -11,4 / -9,1 · 8 · 21 · -0,4 [-0,9; +0,2] | 0 / 4 |
| L30 · U50 · M | 400 · 0 · 214 | 400 · 0 · 375 | A->B: Z10 o+5 S– τ300 | 6865 · -3,2 · -8,6 / -8,1 / -6,2 / -4,0 · 52 · 54 · +1,4 [+0,6; +2,3] | 0 / 2 |
| L30 · U50 · M | 400 · 0 · 214 | 400 · 0 · 375 | B->A: Z10 o+5 S– τ30 | 7758 · -3,2 · -9,4 / -8,8 / -6,7 / -4,5 · 24 · 27 · +1,3 [+0,9; +1,8] | 0 / 2 |

### Monthly tables (whole period; F0 net; % = Σ net bps / 100 per unit of notional per trade; K5 = 5 units, ≤ 5 open)

**X24|U50|E5 · ref Z30 o0 S- t60** — n 28223, win 25 %, take 20 %, gross -5,3, net F0 -14,7 (F1 -13,7, F2 -10,7, F3 -8,3; stop / time at the 250-ms worst print -14,9), placebo -13,6, Δpl -1,1 [-1,5; -0,6]; months + 0 of 13, monthly mean / sd -318,55 / +101,81 %, max days to a new high 358, worst trade -1332,2 bps, max losses in a row 80, max stops in a row 0, R:R +0,61; **stops 0 · +0 $**; **small losses 20946 · -25977 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 9 %; top-3 coins MYXUSDT -185, QUSDT -297, STRKUSDT -320 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 1556 | 27 | 23 | -4,3 | -13,7 | -9,7 | -1,2 | -212,59 | -42,31 | 0 · +0 | 1124 · -1401 |
| 2026-01 | 2429 | 27 | 22 | -4,5 | -13,8 | -9,9 | -0,8 | -336,36 | -66,94 | 0 · +0 | 1759 · -2183 |
| 2026-02 | 2050 | 32 | 26 | -5,1 | -14,3 | -10,4 | -0,6 | -292,99 | -58,70 | 0 · +0 | 1385 · -1972 |
| 2026-03 | 2504 | 24 | 19 | -4,5 | -14,0 | -10,0 | -0,2 | -349,91 | -69,96 | 0 · +0 | 1868 · -2190 |
| 2026-04 | 2507 | 18 | 13 | -6,3 | -15,9 | -11,8 | -1,7 | -399,00 | -79,23 | 0 · +0 | 2035 · -2306 |
| 2026-05 | 2539 | 20 | 16 | -4,5 | -14,1 | -10,0 | +0,7 | -357,32 | -70,66 | 0 · +0 | 2016 · -2152 |
| 2026-06 | 2373 | 29 | 26 | -6,8 | -16,0 | -12,1 | -2,8 | -380,03 | -75,05 | 0 · +0 | 1650 · -2426 |
| 2026-07 | 2553 | 26 | 21 | -4,9 | -14,3 | -10,3 | -0,9 | -364,64 | -72,29 | 0 · +0 | 1877 · -2308 |
| 2026-08 | 2418 | 22 | 18 | -6,6 | -16,1 | -12,1 | -2,0 | -389,33 | -77,73 | 0 · +0 | 1871 · -2322 |
| 2026-09 | 2345 | 25 | 20 | -7,9 | -17,3 | -13,3 | -3,1 | -406,07 | -80,90 | 0 · +0 | 1735 · -2466 |
| 2026-10 | 2409 | 25 | 18 | -4,8 | -14,2 | -10,2 | -1,2 | -343,26 | -68,65 | 0 · +0 | 1801 · -2149 |
| 2026-11 | 2274 | 28 | 21 | -2,9 | -12,2 | -8,2 | +0,8 | -278,14 | -54,32 | 0 · +0 | 1641 · -1880 |
| 2026-12 | 266 | 30 | 24 | -2,6 | -11,8 | -7,9 | -1,0 | -31,50 | -6,10 | 0 · +0 | 184 · -221 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 4 / 26 k$; o -2: 1 / 5 / 33 k$; o 0: 1 / 6 / 36 k$; o 2: 1 / 6 / 35 k$; o 5: 1 / 5 / 34 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 5 k$.

**X24|U50|E5 · pick A->B Z10 o5 S- t300** — n 23189, win 57 %, take 62 %, gross -2,9, net F0 -11,0 (F1 -10,2, F2 -7,5, F3 -5,2; stop / time at the 250-ms worst print -11,0), placebo -12,7, Δpl +1,7 [+1,2; +2,2]; months + 0 of 13, monthly mean / sd -195,87 / +55,45 %, max days to a new high 358, worst trade -1218,0 bps, max losses in a row 17, max stops in a row 0, R:R +0,19; **stops 0 · +0 $**; **small losses 8657 · -16777 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 9 %; top-3 coins 0GUSDT +109, AVNTUSDT +18, HEIUSDT -224 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 1328 | 58 | 63 | -3,2 | -11,3 | -7,8 | +1,8 | -150,11 | -29,57 | 0 · +0 | 491 · -984 |
| 2026-01 | 2030 | 58 | 64 | -2,6 | -10,7 | -7,2 | +2,0 | -216,88 | -43,34 | 0 · +0 | 728 · -1452 |
| 2026-02 | 1697 | 63 | 68 | -3,0 | -10,9 | -7,5 | +2,0 | -185,45 | -36,72 | 0 · +0 | 545 · -1269 |
| 2026-03 | 2017 | 59 | 64 | -2,7 | -10,8 | -7,3 | +2,7 | -217,07 | -43,43 | 0 · +0 | 724 · -1458 |
| 2026-04 | 1983 | 50 | 55 | -3,4 | -11,7 | -8,1 | +1,7 | -232,33 | -46,17 | 0 · +0 | 886 · -1471 |
| 2026-05 | 1997 | 52 | 57 | -2,6 | -10,9 | -7,4 | +2,3 | -218,20 | -43,44 | 0 · +0 | 858 · -1414 |
| 2026-06 | 1979 | 60 | 66 | -3,3 | -11,3 | -7,9 | -0,1 | -224,49 | -44,90 | 0 · +0 | 662 · -1482 |
| 2026-07 | 2110 | 56 | 62 | -2,5 | -10,7 | -7,2 | +2,6 | -224,94 | -44,94 | 0 · +0 | 791 · -1466 |
| 2026-08 | 2002 | 52 | 58 | -4,4 | -12,7 | -9,1 | -0,2 | -253,97 | -50,81 | 0 · +0 | 831 · -1566 |
| 2026-09 | 1904 | 59 | 65 | -2,9 | -11,0 | -7,5 | +1,8 | -208,89 | -41,77 | 0 · +0 | 670 · -1388 |
| 2026-10 | 2003 | 57 | 61 | -2,2 | -10,4 | -6,9 | +1,5 | -208,22 | -41,73 | 0 · +0 | 764 · -1383 |
| 2026-11 | 1916 | 63 | 67 | -0,9 | -8,9 | -5,5 | +2,6 | -171,14 | -34,25 | 0 · +0 | 627 · -1228 |
| 2026-12 | 223 | 60 | 64 | -7,4 | -15,5 | -12,1 | -2,7 | -34,63 | -6,93 | 0 · +0 | 80 · -214 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 3 / 23 k$; o -2: 1 / 5 / 33 k$; o 0: 1 / 6 / 39 k$; o 2: 1 / 6 / 36 k$; o 5: 1 / 5 / 34 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 7 k$.

**X24|U50|E5 · pick B->A Z10 o5 S100 t300** — n 23189, win 57 %, take 62 %, gross -2,9, net F0 -11,0 (F1 -10,2, F2 -7,5, F3 -5,2; stop / time at the 250-ms worst print -11,4), placebo -12,8, Δpl +1,8 [+1,3; +2,2]; months + 0 of 13, monthly mean / sd -196,64 / +57,89 %, max days to a new high 358, worst trade -271,9 bps, max losses in a row 18, max stops in a row 5, R:R +0,19; **stops 702 · -3992 $**; **small losses 8077 · -12813 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 9 %; top-3 coins AVNTUSDT +18, 0GUSDT -7, LINEAUSDT -237 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 1328 | 57 | 62 | -3,4 | -11,6 | -8,1 | +1,3 | -153,58 | -30,57 | 54 · -300 | 445 · -698 |
| 2026-01 | 2030 | 58 | 63 | -1,9 | -10,0 | -6,5 | +2,7 | -203,36 | -40,64 | 51 · -280 | 684 · -1103 |
| 2026-02 | 1697 | 63 | 67 | -2,7 | -10,7 | -7,2 | +2,0 | -180,82 | -35,73 | 59 · -330 | 490 · -914 |
| 2026-03 | 2017 | 58 | 63 | -2,9 | -11,0 | -7,5 | +2,7 | -222,31 | -44,48 | 55 · -313 | 678 · -1169 |
| 2026-04 | 1983 | 50 | 54 | -3,8 | -12,1 | -8,5 | +1,1 | -240,75 | -47,85 | 50 · -286 | 855 · -1226 |
| 2026-05 | 1997 | 52 | 56 | -3,0 | -11,3 | -7,7 | +1,8 | -225,62 | -44,93 | 37 · -215 | 829 · -1234 |
| 2026-06 | 1979 | 60 | 65 | -3,3 | -11,3 | -7,8 | +0,5 | -223,64 | -44,73 | 88 · -494 | 589 · -983 |
| 2026-07 | 2110 | 55 | 62 | -2,4 | -10,5 | -7,0 | +3,0 | -221,66 | -44,29 | 58 · -328 | 741 · -1121 |
| 2026-08 | 2002 | 51 | 58 | -4,5 | -12,8 | -9,2 | +0,1 | -256,06 | -51,22 | 75 · -447 | 772 · -1126 |
| 2026-09 | 1904 | 59 | 64 | -3,1 | -11,2 | -7,7 | +2,0 | -212,37 | -42,47 | 72 · -416 | 608 · -987 |
| 2026-10 | 2003 | 56 | 61 | -2,8 | -10,9 | -7,4 | +1,1 | -218,76 | -43,84 | 53 · -300 | 720 · -1135 |
| 2026-11 | 1916 | 63 | 66 | -0,8 | -8,8 | -5,4 | +3,0 | -168,71 | -33,77 | 43 · -244 | 593 · -971 |
| 2026-12 | 223 | 60 | 64 | -4,8 | -12,9 | -9,4 | -0,8 | -28,66 | -5,73 | 7 · -39 | 73 · -146 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 3 / 23 k$; o -2: 1 / 5 / 33 k$; o 0: 1 / 6 / 39 k$; o 2: 1 / 6 / 36 k$; o 5: 1 / 5 / 34 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 7 k$.

**X24|U50|E250 · ref Z30 o0 S- t60** — n 27389, win 22 %, take 18 %, gross -7,0, net F0 -16,5 (F1 -15,5, F2 -12,5, F3 -10,1; stop / time at the 250-ms worst print -16,7), placebo -14,7, Δpl -1,8 [-2,3; -1,3]; months + 0 of 13, monthly mean / sd -347,42 / +111,42 %, max days to a new high 358, worst trade -1330,5 bps, max losses in a row 70, max stops in a row 0, R:R +0,55; **stops 0 · +0 $**; **small losses 21031 · -26793 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 9 %; top-3 coins MYXUSDT -204, STRKUSDT -335, SOMIUSDT -339 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 1526 | 26 | 21 | -5,6 | -15,0 | -11,0 | -1,3 | -228,44 | -45,30 | 0 · +0 | 1124 · -1438 |
| 2026-01 | 2369 | 25 | 20 | -6,0 | -15,4 | -11,4 | -1,3 | -363,69 | -72,41 | 0 · +0 | 1765 · -2236 |
| 2026-02 | 1988 | 29 | 24 | -7,0 | -16,3 | -12,3 | -1,5 | -323,16 | -64,69 | 0 · +0 | 1400 · -2033 |
| 2026-03 | 2429 | 22 | 17 | -6,1 | -15,6 | -11,6 | -0,9 | -379,43 | -75,87 | 0 · +0 | 1874 · -2259 |
| 2026-04 | 2455 | 16 | 11 | -7,8 | -17,5 | -13,4 | -2,3 | -429,78 | -85,31 | 0 · +0 | 2050 · -2392 |
| 2026-05 | 2475 | 18 | 14 | -6,2 | -15,8 | -11,7 | -0,1 | -390,22 | -77,14 | 0 · +0 | 2021 · -2238 |
| 2026-06 | 2231 | 25 | 21 | -9,9 | -19,2 | -15,2 | -4,5 | -428,99 | -84,64 | 0 · +0 | 1648 · -2525 |
| 2026-07 | 2429 | 21 | 18 | -7,4 | -16,8 | -12,8 | -1,7 | -408,90 | -81,19 | 0 · +0 | 1886 · -2387 |
| 2026-08 | 2332 | 18 | 15 | -8,7 | -18,2 | -14,2 | -2,8 | -424,57 | -84,75 | 0 · +0 | 1869 · -2402 |
| 2026-09 | 2283 | 22 | 18 | -9,7 | -19,1 | -15,1 | -4,0 | -436,21 | -87,07 | 0 · +0 | 1752 · -2529 |
| 2026-10 | 2367 | 23 | 17 | -6,0 | -15,5 | -11,5 | -1,6 | -367,69 | -73,48 | 0 · +0 | 1806 · -2204 |
| 2026-11 | 2242 | 26 | 21 | -4,0 | -13,4 | -9,4 | +0,5 | -300,01 | -58,62 | 0 · +0 | 1648 · -1922 |
| 2026-12 | 263 | 28 | 23 | -4,1 | -13,4 | -9,5 | -1,7 | -35,34 | -6,85 | 0 · +0 | 188 · -227 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 4 / 26 k$; o -2: 1 / 5 / 33 k$; o 0: 1 / 6 / 36 k$; o 2: 1 / 6 / 35 k$; o 5: 1 / 5 / 34 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 5 k$.

**X24|U50|E250 · pick A->B Z10 o5 S100 t300** — n 21142, win 52 %, take 59 %, gross -4,7, net F0 -12,9 (F1 -12,1, F2 -9,4, F3 -7,1; stop / time at the 250-ms worst print -13,2), placebo -13,6, Δpl +0,7 [+0,2; +1,1]; months + 0 of 13, monthly mean / sd -210,27 / +61,85 %, max days to a new high 358, worst trade -335,0 bps, max losses in a row 18, max stops in a row 5, R:R +0,18; **stops 684 · -3912 $**; **small losses 8010 · -12858 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 9 %; top-3 coins AVNTUSDT +3, 0GUSDT -92, LINEAUSDT -259 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 1223 | 54 | 60 | -5,0 | -13,2 | -9,7 | +0,5 | -161,44 | -32,08 | 54 · -301 | 438 · -693 |
| 2026-01 | 1881 | 54 | 61 | -3,4 | -11,6 | -8,1 | +1,9 | -217,48 | -43,50 | 48 · -270 | 678 · -1110 |
| 2026-02 | 1571 | 59 | 65 | -4,3 | -12,4 | -8,9 | +1,1 | -194,40 | -38,63 | 58 · -323 | 485 · -921 |
| 2026-03 | 1840 | 54 | 60 | -4,7 | -12,9 | -9,4 | +1,5 | -237,73 | -47,59 | 56 · -315 | 670 · -1163 |
| 2026-04 | 1846 | 46 | 51 | -5,2 | -13,7 | -10,1 | +0,3 | -252,43 | -50,15 | 47 · -273 | 847 · -1229 |
| 2026-05 | 1824 | 47 | 52 | -4,7 | -13,1 | -9,5 | +0,7 | -239,65 | -47,70 | 34 · -205 | 824 · -1239 |
| 2026-06 | 1742 | 54 | 61 | -5,7 | -13,9 | -10,4 | -0,8 | -241,98 | -48,40 | 85 · -480 | 581 · -984 |
| 2026-07 | 1823 | 47 | 56 | -5,2 | -13,5 | -10,0 | +1,1 | -246,61 | -49,28 | 54 · -317 | 737 · -1139 |
| 2026-08 | 1764 | 46 | 52 | -6,9 | -15,3 | -11,7 | -1,5 | -270,11 | -54,03 | 71 · -425 | 766 · -1140 |
| 2026-09 | 1752 | 54 | 61 | -4,7 | -12,8 | -9,3 | +1,1 | -224,69 | -44,93 | 73 · -411 | 603 · -981 |
| 2026-10 | 1887 | 53 | 59 | -4,2 | -12,5 | -8,9 | +0,1 | -235,02 | -47,07 | 55 · -318 | 718 · -1142 |
| 2026-11 | 1781 | 59 | 64 | -2,1 | -10,2 | -6,7 | +2,2 | -181,27 | -36,30 | 42 · -234 | 589 · -969 |
| 2026-12 | 208 | 56 | 61 | -6,6 | -14,7 | -11,2 | -2,0 | -30,68 | -6,14 | 7 · -39 | 74 · -148 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 3 / 23 k$; o -2: 1 / 5 / 33 k$; o 0: 1 / 6 / 39 k$; o 2: 1 / 6 / 36 k$; o 5: 1 / 5 / 34 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 7 k$.

**X24|U50|E250 · pick B->A Z10 o5 S100 t300** — n 21142, win 52 %, take 59 %, gross -4,7, net F0 -12,9 (F1 -12,1, F2 -9,4, F3 -7,1; stop / time at the 250-ms worst print -13,2), placebo -13,6, Δpl +0,7 [+0,2; +1,1]; months + 0 of 13, monthly mean / sd -210,27 / +61,85 %, max days to a new high 358, worst trade -335,0 bps, max losses in a row 18, max stops in a row 5, R:R +0,18; **stops 684 · -3912 $**; **small losses 8010 · -12858 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 9 %; top-3 coins AVNTUSDT +3, 0GUSDT -92, LINEAUSDT -259 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 1223 | 54 | 60 | -5,0 | -13,2 | -9,7 | +0,5 | -161,44 | -32,08 | 54 · -301 | 438 · -693 |
| 2026-01 | 1881 | 54 | 61 | -3,4 | -11,6 | -8,1 | +1,9 | -217,48 | -43,50 | 48 · -270 | 678 · -1110 |
| 2026-02 | 1571 | 59 | 65 | -4,3 | -12,4 | -8,9 | +1,1 | -194,40 | -38,63 | 58 · -323 | 485 · -921 |
| 2026-03 | 1840 | 54 | 60 | -4,7 | -12,9 | -9,4 | +1,5 | -237,73 | -47,59 | 56 · -315 | 670 · -1163 |
| 2026-04 | 1846 | 46 | 51 | -5,2 | -13,7 | -10,1 | +0,3 | -252,43 | -50,15 | 47 · -273 | 847 · -1229 |
| 2026-05 | 1824 | 47 | 52 | -4,7 | -13,1 | -9,5 | +0,7 | -239,65 | -47,70 | 34 · -205 | 824 · -1239 |
| 2026-06 | 1742 | 54 | 61 | -5,7 | -13,9 | -10,4 | -0,8 | -241,98 | -48,40 | 85 · -480 | 581 · -984 |
| 2026-07 | 1823 | 47 | 56 | -5,2 | -13,5 | -10,0 | +1,1 | -246,61 | -49,28 | 54 · -317 | 737 · -1139 |
| 2026-08 | 1764 | 46 | 52 | -6,9 | -15,3 | -11,7 | -1,5 | -270,11 | -54,03 | 71 · -425 | 766 · -1140 |
| 2026-09 | 1752 | 54 | 61 | -4,7 | -12,8 | -9,3 | +1,1 | -224,69 | -44,93 | 73 · -411 | 603 · -981 |
| 2026-10 | 1887 | 53 | 59 | -4,2 | -12,5 | -8,9 | +0,1 | -235,02 | -47,07 | 55 · -318 | 718 · -1142 |
| 2026-11 | 1781 | 59 | 64 | -2,1 | -10,2 | -6,7 | +2,2 | -181,27 | -36,30 | 42 · -234 | 589 · -969 |
| 2026-12 | 208 | 56 | 61 | -6,6 | -14,7 | -11,2 | -2,0 | -30,68 | -6,14 | 7 · -39 | 74 · -148 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 3 / 23 k$; o -2: 1 / 5 / 33 k$; o 0: 1 / 6 / 39 k$; o 2: 1 / 6 / 36 k$; o 5: 1 / 5 / 34 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 7 k$.

**X24|U50|M · ref Z30 o0 S- t60** — n 24265, win 30 %, take 21 %, gross -5,1, net F0 -11,5 (F1 -10,9, F2 -8,7, F3 -6,5; stop / time at the 250-ms worst print -11,7), placebo -11,0, Δpl -0,5 [-1,2; +0,0]; months + 0 of 13, monthly mean / sd -214,65 / +71,03 %, max days to a new high 358, worst trade -1327,0 bps, max losses in a row 45, max stops in a row 0, R:R +0,78; **stops 0 · +0 $**; **small losses 16991 · -20894 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 9 %; top-3 coins COTIUSDT -24, STRKUSDT -106, SOMIUSDT -149 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 1315 | 30 | 22 | -5,1 | -11,5 | -8,7 | -1,7 | -151,00 | -30,19 | 0 · +0 | 922 · -1147 |
| 2026-01 | 2080 | 31 | 22 | -4,5 | -10,8 | -8,1 | -0,8 | -225,18 | -44,84 | 0 · +0 | 1434 · -1748 |
| 2026-02 | 1827 | 35 | 25 | -4,8 | -11,0 | -8,3 | +0,3 | -201,17 | -40,51 | 0 · +0 | 1179 · -1631 |
| 2026-03 | 2165 | 28 | 19 | -4,0 | -10,4 | -7,6 | +0,8 | -224,99 | -45,20 | 0 · +0 | 1547 · -1697 |
| 2026-04 | 2121 | 24 | 14 | -6,2 | -12,8 | -9,9 | -1,4 | -270,48 | -53,84 | 0 · +0 | 1602 · -1788 |
| 2026-05 | 2146 | 25 | 16 | -4,3 | -10,8 | -8,0 | +1,2 | -231,69 | -45,97 | 0 · +0 | 1613 · -1636 |
| 2026-06 | 2137 | 35 | 27 | -5,9 | -12,1 | -9,3 | -1,7 | -257,63 | -50,89 | 0 · +0 | 1396 · -2045 |
| 2026-07 | 2161 | 30 | 21 | -4,8 | -11,2 | -8,4 | -0,3 | -242,05 | -47,98 | 0 · +0 | 1512 · -1844 |
| 2026-08 | 2098 | 28 | 20 | -7,3 | -13,7 | -10,9 | -2,2 | -286,63 | -57,20 | 0 · +0 | 1519 · -1997 |
| 2026-09 | 2049 | 30 | 20 | -7,5 | -13,9 | -11,1 | -2,5 | -284,17 | -56,61 | 0 · +0 | 1443 · -1998 |
| 2026-10 | 1994 | 31 | 21 | -5,0 | -11,3 | -8,6 | -0,9 | -226,23 | -45,55 | 0 · +0 | 1374 · -1713 |
| 2026-11 | 1940 | 33 | 23 | -2,4 | -8,7 | -6,0 | +2,2 | -169,12 | -33,17 | 0 · +0 | 1296 · -1471 |
| 2026-12 | 232 | 33 | 26 | -2,4 | -8,7 | -5,9 | +0,1 | -20,08 | -3,92 | 0 · +0 | 154 · -178 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 4 / 26 k$; o -2: 1 / 5 / 33 k$; o 0: 1 / 6 / 36 k$; o 2: 1 / 6 / 35 k$; o 5: 1 / 5 / 34 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 5 k$.

**X24|U50|M · pick A->B Z10 o5 S- t300** — n 21401, win 63 %, take 62 %, gross -3,2, net F0 -8,3 (F1 -7,8, F2 -6,0, F3 -3,8; stop / time at the 250-ms worst print -8,4), placebo -10,7, Δpl +2,4 [+1,8; +2,9]; months + 0 of 13, monthly mean / sd -136,62 / +42,84 %, max days to a new high 358, worst trade -1208,2 bps, max losses in a row 12, max stops in a row 0, R:R +0,27; **stops 0 · +0 $**; **small losses 7948 · -16094 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 9 %; top-3 coins 0GUSDT +224, AVNTUSDT +87, USELESSUSDT -5 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 1195 | 62 | 61 | -3,7 | -8,9 | -6,6 | +2,0 | -106,03 | -20,82 | 0 · +0 | 455 · -925 |
| 2026-01 | 1841 | 64 | 63 | -3,5 | -8,6 | -6,4 | +2,4 | -159,19 | -31,90 | 0 · +0 | 662 · -1428 |
| 2026-02 | 1602 | 67 | 66 | -3,2 | -8,2 | -5,9 | +2,8 | -130,88 | -26,04 | 0 · +0 | 534 · -1245 |
| 2026-03 | 1878 | 63 | 62 | -2,4 | -7,6 | -5,3 | +3,5 | -142,01 | -28,48 | 0 · +0 | 695 · -1351 |
| 2026-04 | 1805 | 56 | 55 | -3,5 | -8,9 | -6,5 | +2,7 | -160,22 | -31,62 | 0 · +0 | 792 · -1340 |
| 2026-05 | 1792 | 57 | 56 | -2,4 | -7,7 | -5,3 | +3,4 | -138,26 | -27,62 | 0 · +0 | 768 · -1242 |
| 2026-06 | 1901 | 68 | 67 | -2,7 | -7,7 | -5,5 | +1,6 | -147,15 | -29,45 | 0 · +0 | 611 · -1424 |
| 2026-07 | 1918 | 62 | 61 | -2,8 | -8,0 | -5,6 | +3,5 | -152,49 | -30,48 | 0 · +0 | 721 · -1390 |
| 2026-08 | 1865 | 59 | 59 | -6,3 | -11,6 | -9,2 | -1,6 | -215,70 | -43,14 | 0 · +0 | 757 · -1667 |
| 2026-09 | 1857 | 65 | 64 | -2,8 | -7,9 | -5,6 | +3,0 | -147,08 | -29,17 | 0 · +0 | 653 · -1392 |
| 2026-10 | 1852 | 63 | 62 | -2,7 | -7,8 | -5,5 | +2,3 | -144,93 | -29,03 | 0 · +0 | 685 · -1352 |
| 2026-11 | 1694 | 68 | 67 | -1,3 | -6,3 | -4,0 | +3,5 | -106,08 | -21,24 | 0 · +0 | 539 · -1141 |
| 2026-12 | 201 | 62 | 62 | -7,8 | -13,0 | -10,7 | -1,9 | -26,05 | -5,21 | 0 · +0 | 76 · -199 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 3 / 23 k$; o -2: 1 / 5 / 33 k$; o 0: 1 / 6 / 39 k$; o 2: 1 / 6 / 36 k$; o 5: 1 / 5 / 34 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 7 k$.

**X24|U50|M · pick B->A Z10 o5 S- t60** — n 21401, win 46 %, take 44 %, gross -3,2, net F0 -8,9 (F1 -8,3, F2 -6,3, F3 -4,1; stop / time at the 250-ms worst print -9,0), placebo -10,9, Δpl +2,1 [+1,5; +2,5]; months + 0 of 13, monthly mean / sd -145,71 / +45,90 %, max days to a new high 358, worst trade -1322,8 bps, max losses in a row 20, max stops in a row 0, R:R +0,41; **stops 0 · +0 $**; **small losses 11451 · -14643 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 9 %; top-3 coins 0GUSDT -29, AVNTUSDT -55, 牛来USDT -113 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 1195 | 46 | 44 | -3,8 | -9,4 | -6,9 | +1,1 | -112,89 | -22,53 | 0 · +0 | 646 · -852 |
| 2026-01 | 1841 | 47 | 45 | -3,1 | -8,7 | -6,2 | +2,1 | -160,81 | -32,23 | 0 · +0 | 967 · -1260 |
| 2026-02 | 1602 | 50 | 47 | -3,3 | -8,9 | -6,4 | +1,7 | -142,24 | -28,45 | 0 · +0 | 804 · -1135 |
| 2026-03 | 1878 | 47 | 44 | -2,2 | -7,9 | -5,4 | +3,2 | -148,27 | -29,63 | 0 · +0 | 998 · -1196 |
| 2026-04 | 1805 | 39 | 36 | -4,6 | -10,5 | -7,9 | +1,4 | -190,28 | -37,62 | 0 · +0 | 1108 · -1305 |
| 2026-05 | 1792 | 42 | 39 | -2,3 | -8,2 | -5,6 | +3,3 | -146,69 | -29,27 | 0 · +0 | 1044 · -1122 |
| 2026-06 | 1901 | 52 | 50 | -3,2 | -8,7 | -6,3 | +1,3 | -165,87 | -33,17 | 0 · +0 | 910 · -1350 |
| 2026-07 | 1918 | 47 | 46 | -2,1 | -7,7 | -5,2 | +3,5 | -148,21 | -29,60 | 0 · +0 | 1010 · -1213 |
| 2026-08 | 1865 | 45 | 43 | -5,3 | -11,1 | -8,5 | -0,3 | -206,35 | -41,27 | 0 · +0 | 1023 · -1464 |
| 2026-09 | 1857 | 47 | 44 | -3,5 | -9,1 | -6,6 | +2,2 | -169,76 | -33,95 | 0 · +0 | 978 · -1309 |
| 2026-10 | 1852 | 46 | 42 | -3,2 | -9,0 | -6,4 | +1,6 | -165,99 | -33,20 | 0 · +0 | 1006 · -1266 |
| 2026-11 | 1694 | 50 | 48 | -1,4 | -7,0 | -4,5 | +3,5 | -118,20 | -23,64 | 0 · +0 | 842 · -1033 |
| 2026-12 | 201 | 43 | 41 | -3,5 | -9,3 | -6,7 | +0,8 | -18,68 | -3,74 | 0 · +0 | 115 · -139 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 3 / 23 k$; o -2: 1 / 5 / 33 k$; o 0: 1 / 6 / 39 k$; o 2: 1 / 6 / 36 k$; o 5: 1 / 5 / 34 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 7 k$.

**X24|U100|E5 · ref Z30 o0 S- t60** — n 25984, win 26 %, take 21 %, gross -7,0, net F0 -16,3 (F1 -15,4, F2 -12,4, F3 -10,0; stop / time at the 250-ms worst print -16,5), placebo -15,1, Δpl -1,3 [-1,7; -0,8]; months + 0 of 13, monthly mean / sd -326,64 / +112,51 %, max days to a new high 358, worst trade -790,0 bps, max losses in a row 37, max stops in a row 0, R:R +0,54; **stops 0 · +0 $**; **small losses 18998 · -26145 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 6 %; top-3 coins DOTUSDT -12, VANRYUSDT -122, TURBOUSDT -206 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 1354 | 27 | 22 | -7,3 | -16,6 | -12,6 | -1,4 | -224,79 | -44,81 | 0 · +0 | 984 · -1397 |
| 2026-01 | 2287 | 28 | 24 | -7,0 | -16,3 | -12,3 | -0,4 | -371,78 | -74,15 | 0 · +0 | 1613 · -2346 |
| 2026-02 | 1975 | 32 | 27 | -6,2 | -15,4 | -11,5 | -0,2 | -303,95 | -60,73 | 0 · +0 | 1325 · -1987 |
| 2026-03 | 2283 | 24 | 18 | -7,8 | -17,3 | -13,2 | -1,7 | -393,88 | -78,74 | 0 · +0 | 1718 · -2339 |
| 2026-04 | 2198 | 22 | 17 | -7,5 | -17,0 | -13,0 | -0,3 | -374,10 | -74,64 | 0 · +0 | 1693 · -2200 |
| 2026-05 | 2366 | 25 | 21 | -7,5 | -16,8 | -12,8 | -1,7 | -398,38 | -79,75 | 0 · +0 | 1753 · -2416 |
| 2026-06 | 2241 | 30 | 26 | -7,2 | -16,4 | -12,5 | -2,4 | -367,66 | -72,93 | 0 · +0 | 1540 · -2355 |
| 2026-07 | 2468 | 24 | 20 | -7,1 | -16,5 | -12,5 | -1,8 | -408,10 | -81,37 | 0 · +0 | 1862 · -2461 |
| 2026-08 | 2309 | 21 | 18 | -8,1 | -17,5 | -13,5 | -2,3 | -404,66 | -80,88 | 0 · +0 | 1801 · -2375 |
| 2026-09 | 2266 | 25 | 20 | -8,8 | -18,2 | -14,2 | -3,6 | -411,48 | -82,07 | 0 · +0 | 1679 · -2464 |
| 2026-10 | 2322 | 27 | 22 | -4,0 | -13,4 | -9,4 | +0,5 | -310,16 | -62,16 | 0 · +0 | 1681 · -2009 |
| 2026-11 | 1862 | 29 | 23 | -5,2 | -14,5 | -10,5 | +0,4 | -270,04 | -54,04 | 0 · +0 | 1312 · -1749 |
| 2026-12 | 53 | 28 | 26 | -4,6 | -13,8 | -9,8 | -0,9 | -7,30 | -1,46 | 0 · +0 | 37 · -46 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 1 / 4 k$; o -2: 0 / 1 / 6 k$; o 0: 0 / 1 / 6 k$; o 2: 0 / 1 / 6 k$; o 5: 0 / 1 / 6 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 0 / 1 k$.

**X24|U100|E5 · pick A->B Z20 o5 S100 t300** — n 24331, win 46 %, take 45 %, gross -5,8, net F0 -14,5 (F1 -13,6, F2 -10,8, F3 -8,5; stop / time at the 250-ms worst print -15,2), placebo -14,7, Δpl +0,2 [-0,3; +0,7]; months + 0 of 13, monthly mean / sd -270,78 / +95,68 %, max days to a new high 358, worst trade -632,4 bps, max losses in a row 24, max stops in a row 8, R:R +0,36; **stops 1237 · -7092 $**; **small losses 11442 · -18373 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 6 %; top-3 coins DOTUSDT +30, SNXUSDT -20, COAIUSDT -71 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 1235 | 47 | 46 | -4,7 | -13,4 | -9,7 | +1,7 | -165,03 | -32,81 | 65 · -366 | 571 · -882 |
| 2026-01 | 2085 | 47 | 48 | -5,2 | -13,8 | -10,1 | +2,1 | -287,88 | -57,37 | 104 · -589 | 944 · -1551 |
| 2026-02 | 1867 | 54 | 54 | -5,4 | -13,8 | -10,2 | +1,0 | -257,35 | -51,01 | 129 · -717 | 704 · -1298 |
| 2026-03 | 2161 | 44 | 43 | -6,1 | -14,8 | -11,1 | -0,4 | -320,72 | -64,05 | 102 · -583 | 1066 · -1684 |
| 2026-04 | 2060 | 41 | 40 | -7,3 | -16,1 | -12,3 | -0,2 | -330,86 | -66,19 | 99 · -554 | 1077 · -1674 |
| 2026-05 | 2239 | 46 | 45 | -5,9 | -14,5 | -10,8 | +0,1 | -325,29 | -65,19 | 100 · -583 | 1072 · -1763 |
| 2026-06 | 2126 | 51 | 51 | -5,0 | -13,5 | -9,9 | +0,8 | -286,97 | -57,35 | 124 · -692 | 873 · -1522 |
| 2026-07 | 2295 | 41 | 40 | -7,1 | -15,9 | -12,1 | -1,1 | -364,40 | -72,53 | 104 · -591 | 1205 · -1882 |
| 2026-08 | 2134 | 41 | 40 | -7,8 | -16,6 | -12,8 | -1,9 | -354,35 | -70,70 | 95 · -633 | 1131 · -1726 |
| 2026-09 | 2120 | 48 | 48 | -6,3 | -14,9 | -11,2 | -0,8 | -316,08 | -63,20 | 129 · -742 | 930 · -1540 |
| 2026-10 | 2192 | 46 | 45 | -4,2 | -12,9 | -9,2 | +0,5 | -282,11 | -56,34 | 98 · -547 | 1047 · -1582 |
| 2026-11 | 1769 | 49 | 47 | -3,8 | -12,4 | -8,7 | +1,6 | -219,81 | -44,05 | 83 · -466 | 802 · -1234 |
| 2026-12 | 48 | 48 | 44 | -10,8 | -19,5 | -15,8 | +2,2 | -9,36 | -1,87 | 5 · -28 | 20 · -34 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 1 / 4 k$; o -2: 0 / 1 / 5 k$; o 0: 0 / 1 / 5 k$; o 2: 0 / 1 / 5 k$; o 5: 0 / 1 / 5 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 0 / 1 k$.

**X24|U100|E5 · pick B->A Z10 o5 S- t300** — n 21044, win 54 %, take 61 %, gross -5,0, net F0 -13,2 (F1 -12,4, F2 -9,7, F3 -7,4; stop / time at the 250-ms worst print -13,3), placebo -14,0, Δpl +0,8 [+0,3; +1,3]; months + 0 of 13, monthly mean / sd -213,65 / +74,08 %, max days to a new high 358, worst trade -1247,3 bps, max losses in a row 16, max stops in a row 0, R:R +0,17; **stops 0 · +0 $**; **small losses 8168 · -17155 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 6 %; top-3 coins DOTUSDT +2, OPGUSDT -124, GTCUSDT -141 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 1088 | 57 | 62 | -4,4 | -12,5 | -9,0 | +1,3 | -135,94 | -27,20 | 0 · +0 | 412 · -864 |
| 2026-01 | 1782 | 55 | 62 | -4,4 | -12,5 | -9,0 | +2,4 | -223,58 | -44,73 | 0 · +0 | 675 · -1406 |
| 2026-02 | 1563 | 59 | 67 | -7,6 | -15,6 | -12,2 | -2,8 | -243,61 | -48,77 | 0 · +0 | 510 · -1491 |
| 2026-03 | 1868 | 50 | 57 | -5,9 | -14,2 | -10,6 | -0,6 | -265,15 | -52,92 | 0 · +0 | 788 · -1607 |
| 2026-04 | 1746 | 49 | 56 | -6,2 | -14,6 | -11,0 | -0,2 | -254,22 | -50,84 | 0 · +0 | 761 · -1523 |
| 2026-05 | 1920 | 54 | 61 | -4,5 | -12,6 | -9,1 | +2,1 | -242,58 | -48,53 | 0 · +0 | 738 · -1524 |
| 2026-06 | 1838 | 56 | 65 | -4,3 | -12,3 | -8,9 | +1,5 | -226,66 | -45,29 | 0 · +0 | 636 · -1438 |
| 2026-07 | 2015 | 49 | 56 | -5,9 | -14,3 | -10,7 | -0,4 | -287,28 | -57,46 | 0 · +0 | 875 · -1712 |
| 2026-08 | 1835 | 51 | 58 | -4,5 | -12,8 | -9,3 | +2,0 | -234,82 | -46,91 | 0 · +0 | 759 · -1435 |
| 2026-09 | 1871 | 54 | 63 | -5,5 | -13,6 | -10,1 | +0,1 | -253,99 | -50,82 | 0 · +0 | 683 · -1552 |
| 2026-10 | 1909 | 54 | 61 | -3,8 | -12,0 | -8,5 | +0,6 | -229,53 | -45,92 | 0 · +0 | 744 · -1437 |
| 2026-11 | 1572 | 57 | 63 | -3,2 | -11,3 | -7,8 | +3,5 | -177,26 | -35,45 | 0 · +0 | 574 · -1145 |
| 2026-12 | 37 | 62 | 65 | +0,4 | -7,7 | -4,2 | +5,7 | -2,84 | -0,57 | 0 · +0 | 13 · -21 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 0 / 3 k$; o -2: 0 / 1 / 4 k$; o 0: 0 / 1 / 5 k$; o 2: 0 / 1 / 5 k$; o 5: 0 / 1 / 5 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 0 / 1 k$.

**X24|U100|E250 · ref Z30 o0 S- t60** — n 25071, win 23 %, take 19 %, gross -8,7, net F0 -18,1 (F1 -17,2, F2 -14,1, F3 -11,8; stop / time at the 250-ms worst print -18,3), placebo -16,3, Δpl -1,8 [-2,3; -1,4]; months + 0 of 13, monthly mean / sd -349,18 / +120,80 %, max days to a new high 358, worst trade -778,8 bps, max losses in a row 55, max stops in a row 0, R:R +0,49; **stops 0 · +0 $**; **small losses 18980 · -26657 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 6 %; top-3 coins DOTUSDT -17, VANRYUSDT -122, TURBOUSDT -292 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 1315 | 24 | 20 | -8,7 | -18,1 | -14,1 | -1,7 | -238,14 | -47,44 | 0 · +0 | 984 · -1418 |
| 2026-01 | 2206 | 26 | 21 | -8,7 | -18,1 | -14,1 | -1,2 | -398,21 | -79,40 | 0 · +0 | 1613 · -2394 |
| 2026-02 | 1906 | 29 | 24 | -8,1 | -17,3 | -13,4 | -0,8 | -330,40 | -65,98 | 0 · +0 | 1326 · -2044 |
| 2026-03 | 2200 | 21 | 16 | -9,2 | -18,8 | -14,7 | -2,2 | -413,16 | -82,59 | 0 · +0 | 1717 · -2363 |
| 2026-04 | 2113 | 19 | 14 | -9,2 | -18,8 | -14,7 | -0,8 | -396,98 | -79,24 | 0 · +0 | 1688 · -2243 |
| 2026-05 | 2251 | 22 | 18 | -9,4 | -18,9 | -14,9 | -2,4 | -425,30 | -85,17 | 0 · +0 | 1743 · -2462 |
| 2026-06 | 2130 | 27 | 23 | -9,1 | -18,4 | -14,4 | -2,8 | -390,90 | -77,60 | 0 · +0 | 1537 · -2358 |
| 2026-07 | 2343 | 20 | 17 | -9,8 | -19,3 | -15,2 | -2,7 | -451,39 | -90,12 | 0 · +0 | 1860 · -2548 |
| 2026-08 | 2235 | 18 | 16 | -9,9 | -19,4 | -15,3 | -3,0 | -433,17 | -86,58 | 0 · +0 | 1802 · -2439 |
| 2026-09 | 2214 | 23 | 19 | -10,3 | -19,7 | -15,7 | -4,1 | -437,10 | -87,20 | 0 · +0 | 1682 · -2516 |
| 2026-10 | 2273 | 25 | 20 | -5,2 | -14,6 | -10,6 | +0,3 | -331,69 | -66,42 | 0 · +0 | 1677 · -2047 |
| 2026-11 | 1835 | 28 | 22 | -6,2 | -15,5 | -11,6 | +0,1 | -285,06 | -57,05 | 0 · +0 | 1313 · -1777 |
| 2026-12 | 50 | 22 | 22 | -6,4 | -15,8 | -11,8 | -1,4 | -7,89 | -1,58 | 0 · +0 | 38 · -48 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 1 / 4 k$; o -2: 0 / 1 / 6 k$; o 0: 0 / 1 / 6 k$; o 2: 0 / 1 / 6 k$; o 5: 0 / 1 / 6 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 0 / 1 k$.

**X24|U100|E250 · pick A->B Z20 o5 S100 t300** — n 23157, win 44 %, take 43 %, gross -7,6, net F0 -16,3 (F1 -15,4, F2 -12,6, F3 -10,2; stop / time at the 250-ms worst print -16,8), placebo -15,8, Δpl -0,5 [-1,0; +0,1]; months + 0 of 13, monthly mean / sd -289,94 / +100,23 %, max days to a new high 358, worst trade -638,3 bps, max losses in a row 24, max stops in a row 8, R:R +0,34; **stops 1222 · -7102 $**; **small losses 11370 · -18450 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 6 %; top-3 coins DOTUSDT +21, SNXUSDT -20, ALPINEUSDT -104 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 1186 | 45 | 44 | -7,2 | -15,8 | -12,1 | +0,5 | -187,87 | -37,62 | 67 · -415 | 567 · -890 |
| 2026-01 | 1975 | 44 | 45 | -7,3 | -15,9 | -12,2 | +1,1 | -314,16 | -62,72 | 108 · -625 | 941 · -1549 |
| 2026-02 | 1771 | 51 | 51 | -7,3 | -15,7 | -12,1 | +0,3 | -278,22 | -55,65 | 129 · -724 | 698 · -1292 |
| 2026-03 | 2063 | 42 | 41 | -7,6 | -16,4 | -12,6 | -0,9 | -337,38 | -67,38 | 99 · -578 | 1058 · -1683 |
| 2026-04 | 1958 | 38 | 38 | -8,9 | -17,8 | -14,0 | -0,8 | -347,94 | -69,57 | 96 · -544 | 1072 · -1683 |
| 2026-05 | 2108 | 43 | 42 | -7,5 | -16,2 | -12,5 | -0,4 | -342,47 | -68,56 | 94 · -537 | 1065 · -1778 |
| 2026-06 | 1977 | 48 | 48 | -7,5 | -16,1 | -12,4 | -0,4 | -317,56 | -63,39 | 124 · -703 | 860 · -1524 |
| 2026-07 | 2142 | 38 | 37 | -9,5 | -18,4 | -14,6 | -2,1 | -393,54 | -78,39 | 103 · -582 | 1200 · -1912 |
| 2026-08 | 2033 | 39 | 38 | -9,3 | -18,2 | -14,4 | -2,5 | -370,23 | -73,86 | 92 · -620 | 1119 · -1728 |
| 2026-09 | 2047 | 46 | 46 | -7,5 | -16,1 | -12,4 | -0,9 | -330,12 | -65,99 | 126 · -715 | 922 · -1546 |
| 2026-10 | 2128 | 45 | 44 | -5,4 | -14,1 | -10,4 | +0,2 | -299,88 | -59,84 | 96 · -543 | 1047 · -1590 |
| 2026-11 | 1724 | 47 | 46 | -5,3 | -14,0 | -10,3 | +0,9 | -240,96 | -48,26 | 83 · -486 | 802 · -1246 |
| 2026-12 | 45 | 47 | 42 | -11,1 | -19,8 | -16,1 | +3,9 | -8,91 | -1,78 | 5 · -28 | 19 · -30 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 1 / 4 k$; o -2: 0 / 1 / 5 k$; o 0: 0 / 1 / 5 k$; o 2: 0 / 1 / 5 k$; o 5: 0 / 1 / 5 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 0 / 1 k$.

**X24|U100|E250 · pick B->A Z10 o5 S- t300** — n 19167, win 50 %, take 57 %, gross -6,7, net F0 -15,0 (F1 -14,1, F2 -11,4, F3 -9,1; stop / time at the 250-ms worst print -15,0), placebo -15,0, Δpl +0,0 [-0,6; +0,5]; months + 0 of 13, monthly mean / sd -220,71 / +75,40 %, max days to a new high 358, worst trade -1248,2 bps, max losses in a row 16, max stops in a row 0, R:R +0,17; **stops 0 · +0 $**; **small losses 8057 · -16978 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 7 %; top-3 coins DOTUSDT -10, IRYSUSDT -130, OPGUSDT -133 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 1006 | 53 | 59 | -6,1 | -14,3 | -10,8 | +0,2 | -144,09 | -28,82 | 0 · +0 | 409 · -868 |
| 2026-01 | 1650 | 51 | 59 | -6,0 | -14,2 | -10,6 | +1,9 | -233,98 | -46,80 | 0 · +0 | 669 · -1403 |
| 2026-02 | 1438 | 55 | 65 | -9,2 | -17,3 | -13,8 | -3,3 | -248,83 | -49,81 | 0 · +0 | 502 · -1461 |
| 2026-03 | 1724 | 48 | 54 | -7,2 | -15,6 | -12,0 | -0,9 | -268,20 | -53,53 | 0 · +0 | 779 · -1574 |
| 2026-04 | 1596 | 46 | 53 | -7,8 | -16,3 | -12,7 | -1,0 | -259,44 | -51,89 | 0 · +0 | 747 · -1503 |
| 2026-05 | 1720 | 50 | 58 | -6,0 | -14,2 | -10,7 | +1,4 | -244,93 | -49,00 | 0 · +0 | 716 · -1478 |
| 2026-06 | 1619 | 52 | 61 | -6,5 | -14,7 | -11,2 | +0,3 | -238,23 | -47,60 | 0 · +0 | 626 · -1431 |
| 2026-07 | 1747 | 44 | 50 | -8,5 | -17,0 | -13,3 | -1,9 | -296,47 | -59,29 | 0 · +0 | 856 · -1687 |
| 2026-08 | 1637 | 47 | 54 | -6,3 | -14,6 | -11,0 | +1,1 | -239,65 | -47,80 | 0 · +0 | 743 · -1410 |
| 2026-09 | 1734 | 51 | 60 | -7,0 | -15,2 | -11,6 | -0,4 | -262,81 | -52,58 | 0 · +0 | 680 · -1549 |
| 2026-10 | 1789 | 50 | 58 | -5,3 | -13,5 | -10,0 | -0,2 | -241,67 | -48,35 | 0 · +0 | 744 · -1445 |
| 2026-11 | 1472 | 53 | 60 | -4,6 | -12,8 | -9,2 | +2,9 | -187,75 | -37,55 | 0 · +0 | 573 · -1150 |
| 2026-12 | 35 | 57 | 63 | -0,8 | -8,9 | -5,4 | +5,9 | -3,12 | -0,62 | 0 · +0 | 13 · -21 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 0 / 3 k$; o -2: 0 / 1 / 4 k$; o 0: 0 / 1 / 5 k$; o 2: 0 / 1 / 5 k$; o 5: 0 / 1 / 5 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 0 / 1 k$.

**X24|U100|M · ref Z30 o0 S- t60** — n 21718, win 30 %, take 22 %, gross -7,1, net F0 -13,4 (F1 -12,8, F2 -10,7, F3 -8,4; stop / time at the 250-ms worst print -13,7), placebo -12,7, Δpl -0,8 [-1,3; -0,3]; months + 0 of 13, monthly mean / sd -224,59 / +77,54 %, max days to a new high 358, worst trade -1929,7 bps, max losses in a row 32, max stops in a row 0, R:R +0,71; **stops 0 · +0 $**; **small losses 15168 · -21037 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 6 %; top-3 coins RIVERUSDT +69, DOTUSDT +31, JCTUSDT -26 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 1089 | 30 | 22 | -7,8 | -14,1 | -11,3 | -0,7 | -153,73 | -30,80 | 0 · +0 | 757 · -1092 |
| 2026-01 | 1924 | 31 | 23 | -7,1 | -13,4 | -10,7 | +0,4 | -258,62 | -51,59 | 0 · +0 | 1321 · -1894 |
| 2026-02 | 1694 | 35 | 26 | -5,8 | -12,0 | -9,3 | +1,0 | -203,38 | -41,02 | 0 · +0 | 1101 · -1612 |
| 2026-03 | 1938 | 28 | 19 | -7,7 | -14,1 | -11,3 | -0,8 | -273,41 | -54,66 | 0 · +0 | 1389 · -1883 |
| 2026-04 | 1848 | 27 | 17 | -7,0 | -13,5 | -10,7 | +1,2 | -249,26 | -49,84 | 0 · +0 | 1350 · -1700 |
| 2026-05 | 2011 | 29 | 22 | -6,8 | -13,2 | -10,4 | -1,2 | -264,71 | -52,92 | 0 · +0 | 1422 · -1921 |
| 2026-06 | 1936 | 33 | 26 | -7,3 | -13,5 | -10,8 | -1,9 | -262,33 | -51,93 | 0 · +0 | 1291 · -1965 |
| 2026-07 | 2004 | 25 | 20 | -7,7 | -14,2 | -11,4 | -1,8 | -283,69 | -56,65 | 0 · +0 | 1490 · -1933 |
| 2026-08 | 1891 | 26 | 20 | -8,7 | -15,1 | -12,3 | -2,6 | -285,97 | -57,20 | 0 · +0 | 1400 · -1917 |
| 2026-09 | 1972 | 30 | 22 | -7,5 | -13,9 | -11,1 | -2,4 | -274,14 | -54,52 | 0 · +0 | 1377 · -1964 |
| 2026-10 | 1822 | 33 | 23 | -5,0 | -11,3 | -8,5 | +0,1 | -205,41 | -41,34 | 0 · +0 | 1220 · -1604 |
| 2026-11 | 1544 | 34 | 24 | -6,8 | -13,1 | -10,3 | -0,2 | -201,53 | -40,36 | 0 · +0 | 1022 · -1517 |
| 2026-12 | 45 | 38 | 31 | -1,7 | -7,8 | -5,1 | +3,1 | -3,51 | -0,70 | 0 · +0 | 28 · -35 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 1 / 4 k$; o -2: 0 / 1 / 6 k$; o 0: 0 / 1 / 6 k$; o 2: 0 / 1 / 6 k$; o 5: 0 / 1 / 6 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 0 / 1 k$.

**X24|U100|M · pick A->B Z20 o5 S100 t300** — n 20876, win 49 %, take 45 %, gross -6,7, net F0 -12,3 (F1 -11,8, F2 -9,8, F3 -7,6; stop / time at the 250-ms worst print -13,9), placebo -12,6, Δpl +0,2 [-1,1; +1,1]; months + 0 of 13, monthly mean / sd -198,08 / +76,46 %, max days to a new high 358, worst trade -998,1 bps, max losses in a row 16, max stops in a row 8, R:R +0,46; **stops 1409 · -8351 $**; **small losses 9256 · -14536 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 6 %; top-3 coins UBUSDT +118, IRYSUSDT +110, COAIUSDT +104 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 1023 | 50 | 46 | -5,3 | -10,9 | -8,4 | +2,6 | -111,90 | -22,46 | 68 · -378 | 445 · -682 |
| 2026-01 | 1752 | 50 | 47 | -5,4 | -11,0 | -8,6 | +2,6 | -193,55 | -38,72 | 111 · -615 | 765 · -1221 |
| 2026-02 | 1620 | 55 | 52 | -5,6 | -11,0 | -8,6 | +2,0 | -178,80 | -35,97 | 133 · -725 | 598 · -1063 |
| 2026-03 | 1884 | 48 | 44 | -6,1 | -11,8 | -9,3 | +0,6 | -222,36 | -44,39 | 118 · -688 | 865 · -1309 |
| 2026-04 | 1790 | 44 | 40 | -7,3 | -13,1 | -10,5 | +1,0 | -234,09 | -46,51 | 115 · -624 | 888 · -1306 |
| 2026-05 | 1958 | 49 | 44 | -5,9 | -11,6 | -9,1 | +0,6 | -226,42 | -45,26 | 105 · -621 | 894 · -1442 |
| 2026-06 | 1902 | 53 | 51 | -4,4 | -9,8 | -7,4 | +2,1 | -187,09 | -37,46 | 141 · -702 | 744 · -1258 |
| 2026-07 | 1941 | 43 | 39 | -7,4 | -13,2 | -10,6 | -0,8 | -255,73 | -51,06 | 110 · -615 | 986 · -1475 |
| 2026-08 | 1790 | 44 | 39 | -12,4 | -18,2 | -15,6 | -5,3 | -325,71 | -65,14 | 120 · -1019 | 887 · -1351 |
| 2026-09 | 1911 | 50 | 47 | -7,6 | -13,1 | -10,7 | -1,7 | -251,18 | -50,30 | 157 · -917 | 790 · -1287 |
| 2026-10 | 1796 | 50 | 46 | -5,9 | -11,5 | -9,0 | -0,3 | -206,93 | -41,32 | 118 · -711 | 786 · -1206 |
| 2026-11 | 1469 | 52 | 48 | -6,3 | -11,8 | -9,4 | +0,6 | -174,07 | -34,86 | 108 · -709 | 594 · -906 |
| 2026-12 | 40 | 52 | 48 | -12,4 | -18,0 | -15,5 | +6,1 | -7,19 | -1,44 | 5 · -28 | 14 · -29 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 1 / 4 k$; o -2: 0 / 1 / 5 k$; o 0: 0 / 1 / 5 k$; o 2: 0 / 1 / 5 k$; o 5: 0 / 1 / 5 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 0 / 1 k$.

**X24|U100|M · pick B->A Z10 o5 S- t300** — n 19335, win 61 %, take 60 %, gross -5,9, net F0 -11,1 (F1 -10,6, F2 -8,8, F3 -6,6; stop / time at the 250-ms worst print -11,2), placebo -12,4, Δpl +1,2 [+0,5; +1,8]; months + 0 of 13, monthly mean / sd -165,51 / +58,48 %, max days to a new high 358, worst trade -1963,5 bps, max losses in a row 19, max stops in a row 0, R:R +0,24; **stops 0 · +0 $**; **small losses 7553 · -17055 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 6 %; top-3 coins SLXUSDT +251, GTCUSDT +97, HEIUSDT +41 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 924 | 61 | 60 | -5,2 | -10,4 | -8,1 | +1,9 | -95,89 | -19,18 | 0 · +0 | 359 · -783 |
| 2026-01 | 1627 | 60 | 59 | -6,5 | -11,7 | -9,4 | +1,8 | -190,35 | -38,09 | 0 · +0 | 652 · -1484 |
| 2026-02 | 1445 | 67 | 66 | -8,2 | -13,2 | -11,0 | -1,5 | -191,15 | -38,25 | 0 · +0 | 484 · -1474 |
| 2026-03 | 1731 | 58 | 56 | -6,6 | -11,9 | -9,5 | -0,5 | -205,51 | -41,10 | 0 · +0 | 734 · -1567 |
| 2026-04 | 1662 | 56 | 55 | -6,3 | -11,6 | -9,3 | +2,0 | -193,34 | -38,46 | 0 · +0 | 725 · -1460 |
| 2026-05 | 1807 | 61 | 60 | -5,0 | -10,2 | -7,8 | +2,1 | -183,71 | -36,74 | 0 · +0 | 702 · -1515 |
| 2026-06 | 1740 | 65 | 64 | -4,9 | -10,0 | -7,7 | +2,2 | -173,60 | -34,72 | 0 · +0 | 614 · -1479 |
| 2026-07 | 1788 | 56 | 54 | -6,7 | -12,1 | -9,7 | -0,2 | -215,49 | -43,10 | 0 · +0 | 795 · -1600 |
| 2026-08 | 1634 | 58 | 57 | -6,8 | -12,1 | -9,7 | +1,2 | -197,76 | -39,38 | 0 · +0 | 677 · -1492 |
| 2026-09 | 1843 | 65 | 64 | -5,5 | -10,6 | -8,3 | +1,3 | -194,91 | -38,98 | 0 · +0 | 651 · -1603 |
| 2026-10 | 1669 | 62 | 61 | -5,0 | -10,1 | -7,8 | +1,1 | -169,37 | -33,90 | 0 · +0 | 629 · -1402 |
| 2026-11 | 1431 | 64 | 62 | -4,6 | -9,8 | -7,5 | +3,5 | -139,56 | -27,91 | 0 · +0 | 519 · -1180 |
| 2026-12 | 34 | 65 | 62 | +2,2 | -3,0 | -0,7 | +9,3 | -1,02 | -0,20 | 0 · +0 | 12 · -17 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 0 / 3 k$; o -2: 0 / 1 / 4 k$; o 0: 0 / 1 / 5 k$; o 2: 0 / 1 / 5 k$; o 5: 0 / 1 / 5 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 0 / 1 k$.

**X168|U50|E5 · ref Z30 o0 S- t60** — n 3708, win 38 %, take 35 %, gross -7,2, net F0 -16,1 (F1 -15,2, F2 -12,3, F3 -10,0; stop / time at the 250-ms worst print -16,4), placebo -15,6, Δpl -0,5 [-2,1; +0,9]; months + 0 of 13, monthly mean / sd -46,01 / +15,03 %, max days to a new high 358, worst trade -787,2 bps, max losses in a row 20, max stops in a row 0, R:R +0,46; **stops 0 · +0 $**; **small losses 2265 · -4119 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 5 %; top-3 coins ESPORTSUSDT +57, QUSDT +40, BULLAUSDT +37 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 172 | 40 | 39 | -6,9 | -15,7 | -11,9 | -2,4 | -27,03 | -5,41 | 0 · +0 | 100 · -194 |
| 2026-01 | 359 | 42 | 39 | -6,7 | -15,5 | -11,8 | +0,1 | -55,76 | -11,15 | 0 · +0 | 204 · -404 |
| 2026-02 | 237 | 39 | 37 | -5,2 | -14,1 | -10,3 | +1,3 | -33,39 | -6,68 | 0 · +0 | 141 · -243 |
| 2026-03 | 324 | 36 | 33 | -9,5 | -18,6 | -14,7 | -2,9 | -60,11 | -12,06 | 0 · +0 | 201 · -389 |
| 2026-04 | 342 | 35 | 30 | -2,8 | -11,9 | -8,0 | +3,9 | -40,62 | -8,12 | 0 · +0 | 218 · -299 |
| 2026-05 | 358 | 37 | 33 | -6,9 | -15,9 | -12,0 | +0,8 | -56,78 | -11,32 | 0 · +0 | 223 · -391 |
| 2026-06 | 303 | 39 | 37 | -9,3 | -18,2 | -14,4 | -2,8 | -55,13 | -11,03 | 0 · +0 | 179 · -369 |
| 2026-07 | 319 | 36 | 34 | -3,8 | -12,8 | -9,0 | +2,0 | -40,92 | -8,18 | 0 · +0 | 202 · -293 |
| 2026-08 | 320 | 35 | 32 | -9,2 | -18,3 | -14,4 | -2,1 | -58,40 | -11,68 | 0 · +0 | 204 · -380 |
| 2026-09 | 299 | 31 | 29 | -10,5 | -19,6 | -15,7 | -4,2 | -58,70 | -11,74 | 0 · +0 | 204 · -368 |
| 2026-10 | 351 | 42 | 43 | -7,0 | -15,7 | -12,0 | +0,9 | -55,05 | -11,01 | 0 · +0 | 194 · -396 |
| 2026-11 | 260 | 41 | 38 | -8,6 | -17,5 | -13,7 | -2,1 | -45,49 | -9,10 | 0 · +0 | 153 · -319 |
| 2026-12 | 64 | 34 | 33 | -7,7 | -16,7 | -12,9 | -5,0 | -10,72 | -2,14 | 0 · +0 | 42 · -74 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 2 / 10 / 58 k$; o -2: 2 / 11 / 69 k$; o 0: 2 / 12 / 72 k$; o 2: 2 / 12 / 69 k$; o 5: 2 / 12 / 68 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 2 / 12 k$.

**X168|U50|E5 · pick A->B Z10 o5 S- t300** — n 3199, win 65 %, take 74 %, gross -3,2, net F0 -11,0 (F1 -10,2, F2 -7,7, F3 -5,4; stop / time at the 250-ms worst print -11,1), placebo -14,3, Δpl +3,3 [+1,8; +4,7]; months + 0 of 13, monthly mean / sd -27,13 / +9,03 %, max days to a new high 358, worst trade -397,5 bps, max losses in a row 6, max stops in a row 0, R:R +0,15; **stops 0 · +0 $**; **small losses 841 · -2384 $** (500 $ per trade); max concurrent 5; within 1 min of a BTC event 5 %; top-3 coins FOLKSUSDT +39, MYXUSDT +26, BULLAUSDT +26 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 160 | 57 | 68 | -4,4 | -12,4 | -9,0 | +4,8 | -19,84 | -3,97 | 0 · +0 | 51 · -126 |
| 2026-01 | 325 | 66 | 75 | -1,6 | -9,3 | -6,0 | +6,7 | -30,30 | -6,06 | 0 · +0 | 80 · -215 |
| 2026-02 | 210 | 68 | 77 | -2,9 | -10,6 | -7,2 | +2,7 | -22,16 | -4,43 | 0 · +0 | 48 · -155 |
| 2026-03 | 274 | 65 | 74 | -2,3 | -10,1 | -6,8 | +3,9 | -27,69 | -5,54 | 0 · +0 | 71 · -193 |
| 2026-04 | 286 | 61 | 69 | -2,3 | -10,2 | -6,8 | +6,1 | -29,29 | -5,86 | 0 · +0 | 89 · -199 |
| 2026-05 | 304 | 67 | 74 | -0,0 | -7,8 | -4,4 | +6,4 | -23,64 | -4,73 | 0 · +0 | 77 · -181 |
| 2026-06 | 262 | 65 | 77 | -3,7 | -11,4 | -8,0 | -0,3 | -29,75 | -5,95 | 0 · +0 | 59 · -197 |
| 2026-07 | 280 | 64 | 71 | -2,5 | -10,4 | -7,0 | +3,8 | -29,05 | -5,81 | 0 · +0 | 80 · -198 |
| 2026-08 | 271 | 62 | 70 | -3,5 | -11,4 | -8,0 | +2,2 | -30,91 | -6,18 | 0 · +0 | 80 · -201 |
| 2026-09 | 247 | 67 | 77 | -3,6 | -11,3 | -7,9 | +2,7 | -27,82 | -5,56 | 0 · +0 | 58 · -190 |
| 2026-10 | 301 | 66 | 74 | -7,5 | -15,3 | -11,9 | +0,5 | -46,02 | -9,20 | 0 · +0 | 77 · -290 |
| 2026-11 | 220 | 67 | 73 | -6,2 | -14,1 | -10,7 | -2,0 | -30,92 | -6,18 | 0 · +0 | 58 · -199 |
| 2026-12 | 59 | 69 | 78 | -1,3 | -9,0 | -5,7 | +5,2 | -5,30 | -1,06 | 0 · +0 | 13 · -39 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 9 / 56 k$; o -2: 2 / 11 / 71 k$; o 0: 2 / 12 / 83 k$; o 2: 2 / 11 / 73 k$; o 5: 2 / 12 / 71 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 3 / 14 k$.

**X168|U50|E5 · pick B->A Z10 o5 S- t60** — n 3199, win 52 %, take 60 %, gross -3,2, net F0 -11,4 (F1 -10,6, F2 -7,9, F3 -5,6; stop / time at the 250-ms worst print -11,6), placebo -14,4, Δpl +2,9 [+1,7; +4,1]; months + 0 of 13, monthly mean / sd -28,14 / +9,64 %, max days to a new high 358, worst trade -501,0 bps, max losses in a row 12, max stops in a row 0, R:R +0,20; **stops 0 · +0 $**; **small losses 1269 · -2315 $** (500 $ per trade); max concurrent 4; within 1 min of a BTC event 5 %; top-3 coins FOLKSUSDT +39, MYXUSDT +26, BULLAUSDT +26 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 160 | 49 | 58 | -5,2 | -13,5 | -9,9 | +0,5 | -21,58 | -4,32 | 0 · +0 | 67 · -131 |
| 2026-01 | 325 | 55 | 65 | -1,7 | -9,7 | -6,3 | +5,5 | -31,61 | -6,32 | 0 · +0 | 114 · -210 |
| 2026-02 | 210 | 55 | 63 | -1,5 | -9,6 | -6,1 | +3,3 | -20,22 | -4,04 | 0 · +0 | 77 · -134 |
| 2026-03 | 274 | 51 | 59 | -2,3 | -10,5 | -7,0 | +3,5 | -28,80 | -5,76 | 0 · +0 | 111 · -186 |
| 2026-04 | 286 | 47 | 53 | -3,4 | -11,8 | -8,2 | +3,7 | -33,75 | -6,75 | 0 · +0 | 133 · -206 |
| 2026-05 | 304 | 51 | 59 | -1,2 | -9,5 | -5,9 | +5,5 | -28,81 | -5,76 | 0 · +0 | 125 · -192 |
| 2026-06 | 262 | 52 | 63 | -3,5 | -11,7 | -8,2 | +0,3 | -30,54 | -6,11 | 0 · +0 | 97 · -190 |
| 2026-07 | 280 | 52 | 59 | -1,3 | -9,6 | -6,0 | +4,8 | -26,74 | -5,35 | 0 · +0 | 115 · -177 |
| 2026-08 | 271 | 50 | 58 | -4,4 | -12,6 | -9,1 | +1,5 | -34,22 | -6,84 | 0 · +0 | 114 · -207 |
| 2026-09 | 247 | 51 | 58 | -4,4 | -12,7 | -9,1 | +1,0 | -31,28 | -6,26 | 0 · +0 | 101 · -193 |
| 2026-10 | 301 | 56 | 62 | -7,4 | -15,6 | -12,1 | +1,6 | -46,82 | -9,36 | 0 · +0 | 113 · -284 |
| 2026-11 | 220 | 56 | 62 | -4,2 | -12,3 | -8,8 | +0,8 | -27,03 | -5,41 | 0 · +0 | 82 · -172 |
| 2026-12 | 59 | 58 | 66 | +0,5 | -7,5 | -4,1 | +7,8 | -4,45 | -0,89 | 0 · +0 | 20 · -33 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 9 / 56 k$; o -2: 2 / 11 / 71 k$; o 0: 2 / 12 / 83 k$; o 2: 2 / 11 / 73 k$; o 5: 2 / 12 / 71 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 3 / 14 k$.

**X168|U50|E250 · ref Z30 o0 S- t60** — n 3462, win 32 %, take 31 %, gross -10,8, net F0 -19,9 (F1 -19,0, F2 -16,0, F3 -13,7; stop / time at the 250-ms worst print -20,2), placebo -17,2, Δpl -2,7 [-4,3; -1,1]; months + 0 of 13, monthly mean / sd -52,91 / +17,03 %, max days to a new high 358, worst trade -774,6 bps, max losses in a row 20, max stops in a row 0, R:R +0,41; **stops 0 · +0 $**; **small losses 2284 · -4272 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 5 %; top-3 coins PLAYUSDT +48, ESPORTSUSDT +35, AVNTUSDT +26 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 160 | 36 | 34 | -10,2 | -19,2 | -15,4 | -4,4 | -30,70 | -6,14 | 0 · +0 | 101 · -199 |
| 2026-01 | 339 | 37 | 35 | -9,9 | -18,9 | -15,1 | -2,1 | -64,01 | -12,80 | 0 · +0 | 205 · -416 |
| 2026-02 | 221 | 36 | 32 | -8,7 | -17,8 | -13,9 | -0,9 | -39,28 | -7,86 | 0 · +0 | 141 · -258 |
| 2026-03 | 302 | 31 | 28 | -12,9 | -22,1 | -18,2 | -5,2 | -66,61 | -13,37 | 0 · +0 | 204 · -395 |
| 2026-04 | 322 | 30 | 27 | -5,9 | -15,1 | -11,2 | +1,9 | -48,60 | -9,72 | 0 · +0 | 221 · -316 |
| 2026-05 | 338 | 33 | 30 | -10,3 | -19,4 | -15,5 | -1,2 | -65,65 | -13,09 | 0 · +0 | 222 · -404 |
| 2026-06 | 284 | 34 | 33 | -12,8 | -21,8 | -18,0 | -3,7 | -61,96 | -12,39 | 0 · +0 | 182 · -381 |
| 2026-07 | 287 | 26 | 27 | -8,1 | -17,3 | -13,4 | +0,0 | -49,64 | -9,93 | 0 · +0 | 206 · -306 |
| 2026-08 | 289 | 28 | 26 | -14,3 | -23,5 | -19,6 | -5,3 | -68,00 | -13,60 | 0 · +0 | 206 · -395 |
| 2026-09 | 283 | 25 | 25 | -14,4 | -23,7 | -19,7 | -6,9 | -66,97 | -13,39 | 0 · +0 | 206 · -388 |
| 2026-10 | 327 | 37 | 39 | -10,4 | -19,2 | -15,4 | -1,3 | -62,81 | -12,56 | 0 · +0 | 195 · -406 |
| 2026-11 | 248 | 38 | 35 | -12,0 | -20,9 | -17,1 | -4,0 | -51,90 | -10,38 | 0 · +0 | 153 · -332 |
| 2026-12 | 62 | 32 | 31 | -9,9 | -19,0 | -15,1 | -5,4 | -11,76 | -2,35 | 0 · +0 | 42 · -76 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 2 / 10 / 58 k$; o -2: 2 / 11 / 69 k$; o 0: 2 / 12 / 72 k$; o 2: 2 / 12 / 69 k$; o 5: 2 / 12 / 68 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 2 / 12 k$.

**X168|U50|E250 · pick A->B Z10 o5 S- t300** — n 2738, win 59 %, take 70 %, gross -6,1, net F0 -14,0 (F1 -13,2, F2 -10,6, F3 -8,3; stop / time at the 250-ms worst print -14,1), placebo -15,4, Δpl +1,3 [-0,3; +2,9]; months + 0 of 13, monthly mean / sd -29,56 / +9,67 %, max days to a new high 358, worst trade -397,5 bps, max losses in a row 13, max stops in a row 0, R:R +0,13; **stops 0 · +0 $**; **small losses 829 · -2354 $** (500 $ per trade); max concurrent 5; within 1 min of a BTC event 5 %; top-3 coins MYXUSDT +25, SYNUSDT +21, BULLAUSDT +20 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 140 | 52 | 64 | -7,4 | -15,5 | -12,0 | +4,4 | -21,66 | -4,33 | 0 · +0 | 51 · -127 |
| 2026-01 | 277 | 59 | 71 | -4,6 | -12,4 | -9,0 | +5,0 | -34,42 | -6,88 | 0 · +0 | 79 · -214 |
| 2026-02 | 181 | 64 | 74 | -5,1 | -12,9 | -9,5 | +1,5 | -23,34 | -4,67 | 0 · +0 | 47 · -150 |
| 2026-03 | 234 | 59 | 70 | -5,4 | -13,3 | -9,9 | +1,8 | -31,11 | -6,22 | 0 · +0 | 70 · -194 |
| 2026-04 | 249 | 58 | 65 | -4,4 | -12,4 | -9,0 | +4,2 | -30,98 | -6,19 | 0 · +0 | 87 · -193 |
| 2026-05 | 262 | 60 | 71 | -1,8 | -9,7 | -6,3 | +5,8 | -25,31 | -5,06 | 0 · +0 | 74 · -170 |
| 2026-06 | 225 | 56 | 74 | -7,1 | -14,9 | -11,6 | -2,0 | -33,61 | -6,72 | 0 · +0 | 59 · -201 |
| 2026-07 | 234 | 54 | 66 | -6,8 | -14,8 | -11,4 | +0,5 | -34,72 | -6,94 | 0 · +0 | 79 · -203 |
| 2026-08 | 214 | 53 | 63 | -8,4 | -16,5 | -13,0 | -2,0 | -35,31 | -7,06 | 0 · +0 | 80 · -205 |
| 2026-09 | 216 | 67 | 74 | -4,7 | -12,5 | -9,1 | +2,5 | -26,89 | -5,38 | 0 · +0 | 57 · -175 |
| 2026-10 | 252 | 62 | 70 | -10,9 | -18,8 | -15,4 | -3,1 | -47,39 | -9,48 | 0 · +0 | 75 · -280 |
| 2026-11 | 199 | 63 | 70 | -9,0 | -16,9 | -13,5 | -3,8 | -33,64 | -6,73 | 0 · +0 | 58 · -202 |
| 2026-12 | 55 | 67 | 76 | -3,1 | -10,8 | -7,5 | +2,9 | -5,96 | -1,19 | 0 · +0 | 13 · -40 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 9 / 56 k$; o -2: 2 / 11 / 71 k$; o 0: 2 / 12 / 83 k$; o 2: 2 / 11 / 73 k$; o 5: 2 / 12 / 71 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 3 / 14 k$.

**X168|U50|E250 · pick B->A Z10 o5 S50 t120** — n 2738, win 49 %, take 57 %, gross -6,8, net F0 -15,1 (F1 -14,3, F2 -11,6, F3 -9,3; stop / time at the 250-ms worst print -16,0), placebo -15,4, Δpl +0,3 [-0,8; +1,4]; months + 0 of 13, monthly mean / sd -31,87 / +9,97 %, max days to a new high 358, worst trade -389,3 bps, max losses in a row 13, max stops in a row 6, R:R +0,16; **stops 443 · -1460 $**; **small losses 729 · -967 $** (500 $ per trade); max concurrent 4; within 1 min of a BTC event 5 %; top-3 coins MYXUSDT +25, FOLKSUSDT +16, PIEVERSEUSDT +13 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 140 | 46 | 55 | -8,4 | -16,7 | -13,1 | -0,6 | -23,41 | -4,68 | 24 · -74 | 39 · -59 |
| 2026-01 | 277 | 48 | 56 | -8,1 | -16,4 | -12,8 | -0,8 | -45,32 | -9,06 | 54 · -173 | 66 · -89 |
| 2026-02 | 181 | 55 | 61 | -7,7 | -15,9 | -12,4 | -1,8 | -28,81 | -5,76 | 33 · -117 | 36 · -55 |
| 2026-03 | 234 | 48 | 57 | -5,1 | -13,4 | -9,9 | +1,2 | -31,43 | -6,29 | 27 · -85 | 73 · -103 |
| 2026-04 | 249 | 44 | 49 | -6,3 | -14,8 | -11,1 | +1,2 | -36,84 | -7,37 | 26 · -86 | 99 · -127 |
| 2026-05 | 262 | 49 | 58 | -3,8 | -12,0 | -8,5 | +5,0 | -31,54 | -6,31 | 29 · -96 | 80 · -99 |
| 2026-06 | 225 | 45 | 59 | -9,3 | -17,5 | -14,0 | -2,9 | -39,45 | -7,89 | 45 · -157 | 48 · -66 |
| 2026-07 | 234 | 45 | 55 | -6,3 | -14,7 | -11,1 | +1,1 | -34,34 | -6,87 | 31 · -98 | 75 · -97 |
| 2026-08 | 214 | 43 | 51 | -8,4 | -16,9 | -13,3 | -1,9 | -36,15 | -7,23 | 37 · -123 | 67 · -81 |
| 2026-09 | 216 | 54 | 59 | -7,4 | -15,6 | -12,1 | -0,6 | -33,68 | -6,74 | 43 · -144 | 44 · -57 |
| 2026-10 | 252 | 54 | 60 | -8,2 | -16,4 | -12,9 | -0,6 | -41,45 | -8,29 | 54 · -183 | 47 · -61 |
| 2026-11 | 199 | 55 | 61 | -5,1 | -13,3 | -9,8 | +1,5 | -26,48 | -5,30 | 33 · -103 | 44 · -58 |
| 2026-12 | 55 | 58 | 67 | -1,8 | -9,8 | -6,4 | +5,3 | -5,40 | -1,08 | 7 · -21 | 11 · -14 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 9 / 56 k$; o -2: 2 / 11 / 71 k$; o 0: 2 / 12 / 83 k$; o 2: 2 / 11 / 73 k$; o 5: 2 / 12 / 71 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 3 / 14 k$.

**X168|U50|M · ref Z30 o0 S- t60** — n 3540, win 42 %, take 36 %, gross -5,9, net F0 -11,9 (F1 -11,3, F2 -9,3, F3 -7,0; stop / time at the 250-ms worst print -12,2), placebo -12,3, Δpl +0,5 [-1,3; +2,2]; months + 0 of 13, monthly mean / sd -32,30 / +12,00 %, max days to a new high 358, worst trade -905,6 bps, max losses in a row 20, max stops in a row 0, R:R +0,61; **stops 0 · +0 $**; **small losses 2060 · -3740 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 5 %; top-3 coins BULLAUSDT +185, ESPORTSUSDT +160, JELLYJELLYUSDT +119 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 165 | 44 | 39 | -5,3 | -11,1 | -8,5 | -1,2 | -18,31 | -3,66 | 0 · +0 | 93 · -175 |
| 2026-01 | 333 | 43 | 39 | -5,0 | -10,8 | -8,2 | +0,7 | -35,90 | -7,18 | 0 · +0 | 190 · -347 |
| 2026-02 | 229 | 45 | 39 | -2,4 | -8,2 | -5,7 | +4,1 | -18,87 | -3,77 | 0 · +0 | 123 · -207 |
| 2026-03 | 313 | 41 | 33 | -8,4 | -14,4 | -11,7 | -2,0 | -45,03 | -9,01 | 0 · +0 | 186 · -359 |
| 2026-04 | 319 | 39 | 33 | -1,1 | -7,2 | -4,5 | +5,0 | -22,86 | -4,57 | 0 · +0 | 192 · -253 |
| 2026-05 | 341 | 39 | 34 | -5,1 | -11,1 | -8,4 | +2,6 | -37,70 | -7,52 | 0 · +0 | 207 · -337 |
| 2026-06 | 290 | 45 | 37 | -9,0 | -14,9 | -12,3 | -3,0 | -43,18 | -8,64 | 0 · +0 | 158 · -353 |
| 2026-07 | 300 | 40 | 34 | -4,0 | -9,9 | -7,3 | +1,8 | -29,82 | -5,96 | 0 · +0 | 180 · -280 |
| 2026-08 | 304 | 41 | 36 | -6,1 | -12,0 | -9,4 | +1,1 | -36,46 | -7,29 | 0 · +0 | 180 · -320 |
| 2026-09 | 292 | 38 | 32 | -9,9 | -16,0 | -13,3 | -2,8 | -46,59 | -9,32 | 0 · +0 | 182 · -355 |
| 2026-10 | 339 | 46 | 43 | -6,5 | -12,2 | -9,7 | +0,5 | -41,35 | -8,27 | 0 · +0 | 183 · -390 |
| 2026-11 | 253 | 42 | 38 | -8,5 | -14,3 | -11,8 | -1,6 | -36,29 | -7,26 | 0 · +0 | 147 · -302 |
| 2026-12 | 62 | 37 | 34 | -6,1 | -12,1 | -9,5 | -2,9 | -7,52 | -1,50 | 0 · +0 | 39 · -65 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 2 / 10 / 58 k$; o -2: 2 / 11 / 69 k$; o 0: 2 / 12 / 72 k$; o 2: 2 / 12 / 69 k$; o 5: 2 / 12 / 68 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 2 / 12 k$.

**X168|U50|M · pick A->B Z10 o5 S- t300** — n 3306, win 74 %, take 73 %, gross -3,8, net F0 -8,6 (F1 -8,1, F2 -6,4, F3 -4,2; stop / time at the 250-ms worst print -8,6), placebo -12,6, Δpl +4,0 [+1,8; +6,1]; months + 0 of 13, monthly mean / sd -21,84 / +10,34 %, max days to a new high 358, worst trade -1965,6 bps, max losses in a row 6, max stops in a row 0, R:R +0,17; **stops 0 · +0 $**; **small losses 874 · -2732 $** (500 $ per trade); max concurrent 5; within 1 min of a BTC event 5 %; top-3 coins ZECUSDT +238, AKEUSDT +150, SIRENUSDT +134 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 169 | 67 | 67 | -6,0 | -11,0 | -8,7 | +3,5 | -18,52 | -3,70 | 0 · +0 | 55 · -152 |
| 2026-01 | 335 | 76 | 75 | -0,3 | -5,1 | -2,9 | +10,3 | -17,04 | -3,41 | 0 · +0 | 82 · -223 |
| 2026-02 | 219 | 76 | 76 | -2,1 | -6,8 | -4,7 | +5,7 | -14,86 | -2,97 | 0 · +0 | 52 · -167 |
| 2026-03 | 280 | 74 | 74 | -1,6 | -6,4 | -4,3 | +5,2 | -17,94 | -3,59 | 0 · +0 | 72 · -202 |
| 2026-04 | 278 | 67 | 67 | -2,7 | -7,7 | -5,4 | +6,7 | -21,36 | -4,27 | 0 · +0 | 90 · -207 |
| 2026-05 | 298 | 74 | 74 | +1,8 | -3,0 | -0,9 | +9,8 | -9,04 | -1,81 | 0 · +0 | 76 · -167 |
| 2026-06 | 272 | 78 | 78 | -2,6 | -7,3 | -5,2 | +2,7 | -19,90 | -3,98 | 0 · +0 | 61 · -212 |
| 2026-07 | 287 | 71 | 71 | -5,3 | -10,2 | -8,0 | +2,1 | -29,32 | -5,86 | 0 · +0 | 83 · -255 |
| 2026-08 | 280 | 71 | 71 | -9,0 | -13,9 | -11,7 | -3,2 | -38,92 | -7,78 | 0 · +0 | 80 · -301 |
| 2026-09 | 269 | 76 | 76 | -6,2 | -10,9 | -8,8 | +1,4 | -29,44 | -5,89 | 0 · +0 | 65 · -260 |
| 2026-10 | 322 | 75 | 75 | -6,1 | -10,9 | -8,7 | +3,4 | -35,08 | -7,02 | 0 · +0 | 82 · -306 |
| 2026-11 | 237 | 74 | 73 | -7,8 | -12,6 | -10,4 | -2,4 | -29,88 | -5,97 | 0 · +0 | 62 · -243 |
| 2026-12 | 60 | 77 | 77 | +0,4 | -4,3 | -2,2 | +8,4 | -2,59 | -0,52 | 0 · +0 | 14 · -38 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 9 / 56 k$; o -2: 2 / 11 / 71 k$; o 0: 2 / 12 / 83 k$; o 2: 2 / 11 / 73 k$; o 5: 2 / 12 / 71 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 3 / 14 k$.

**X168|U50|M · pick B->A Z10 o5 S- t30** — n 3306, win 55 %, take 53 %, gross -3,6, net F0 -9,0 (F1 -8,5, F2 -6,6, F3 -4,4; stop / time at the 250-ms worst print -9,2), placebo -12,5, Δpl +3,5 [+1,7; +5,2]; months + 0 of 13, monthly mean / sd -22,89 / +11,00 %, max days to a new high 358, worst trade -2042,0 bps, max losses in a row 12, max stops in a row 0, R:R +0,32; **stops 0 · +0 $**; **small losses 1494 · -2447 $** (500 $ per trade); max concurrent 5; within 1 min of a BTC event 5 %; top-3 coins AKEUSDT +86, BSBUSDT +64, ZECUSDT +61 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 169 | 54 | 51 | -4,8 | -10,3 | -7,8 | +0,8 | -17,34 | -3,47 | 0 · +0 | 78 · -133 |
| 2026-01 | 335 | 61 | 59 | -0,3 | -5,5 | -3,2 | +7,9 | -18,43 | -3,69 | 0 · +0 | 132 · -200 |
| 2026-02 | 219 | 57 | 56 | -0,4 | -5,7 | -3,3 | +5,0 | -12,44 | -2,49 | 0 · +0 | 94 · -129 |
| 2026-03 | 280 | 54 | 52 | -1,6 | -7,0 | -4,6 | +5,9 | -19,60 | -3,92 | 0 · +0 | 129 · -177 |
| 2026-04 | 278 | 46 | 45 | -3,8 | -9,4 | -6,9 | +4,0 | -26,21 | -5,24 | 0 · +0 | 150 · -199 |
| 2026-05 | 298 | 54 | 53 | +0,2 | -5,3 | -2,9 | +8,0 | -15,66 | -3,13 | 0 · +0 | 137 · -166 |
| 2026-06 | 272 | 55 | 54 | -4,8 | -10,2 | -7,8 | +0,9 | -27,76 | -5,55 | 0 · +0 | 122 · -218 |
| 2026-07 | 287 | 54 | 53 | -1,1 | -6,6 | -4,1 | +5,7 | -18,80 | -3,76 | 0 · +0 | 132 · -175 |
| 2026-08 | 280 | 56 | 54 | -9,1 | -14,5 | -12,1 | -3,1 | -40,66 | -8,13 | 0 · +0 | 124 · -283 |
| 2026-09 | 269 | 51 | 48 | -7,9 | -13,4 | -11,0 | -0,8 | -36,10 | -7,22 | 0 · +0 | 132 · -254 |
| 2026-10 | 322 | 58 | 57 | -7,2 | -12,5 | -10,1 | +2,3 | -40,16 | -8,03 | 0 · +0 | 136 · -301 |
| 2026-11 | 237 | 57 | 56 | -3,6 | -8,9 | -6,6 | +2,7 | -21,14 | -4,23 | 0 · +0 | 101 · -177 |
| 2026-12 | 60 | 55 | 55 | -0,0 | -5,4 | -3,0 | +8,0 | -3,23 | -0,65 | 0 · +0 | 27 · -34 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 9 / 56 k$; o -2: 2 / 11 / 71 k$; o 0: 2 / 12 / 83 k$; o 2: 2 / 11 / 73 k$; o 5: 2 / 12 / 71 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 3 / 14 k$.

**X168|U100|E5 · ref Z30 o0 S- t60** — n 3569, win 37 %, take 34 %, gross -7,7, net F0 -16,7 (F1 -15,8, F2 -12,8, F3 -10,5; stop / time at the 250-ms worst print -17,0), placebo -17,0, Δpl +0,4 [-1,1; +1,7]; months + 0 of 13, monthly mean / sd -45,75 / +17,32 %, max days to a new high 358, worst trade -577,0 bps, max losses in a row 19, max stops in a row 0, R:R +0,44; **stops 0 · +0 $**; **small losses 2214 · -4011 $** (500 $ per trade); max concurrent 5; within 1 min of a BTC event 3 %; top-3 coins KAITOUSDT +125, POWERUSDT +109, CAPUSDT +73 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 183 | 36 | 34 | -11,4 | -20,3 | -16,5 | -4,0 | -37,23 | -7,45 | 0 · +0 | 115 · -240 |
| 2026-01 | 348 | 40 | 38 | -7,9 | -16,7 | -12,9 | +0,8 | -58,20 | -11,64 | 0 · +0 | 205 · -402 |
| 2026-02 | 256 | 43 | 39 | -3,0 | -11,8 | -8,1 | +5,4 | -30,30 | -6,06 | 0 · +0 | 144 · -236 |
| 2026-03 | 300 | 31 | 27 | -7,6 | -16,7 | -12,8 | +0,2 | -50,25 | -10,05 | 0 · +0 | 202 · -320 |
| 2026-04 | 291 | 31 | 27 | -9,7 | -18,8 | -14,9 | +0,2 | -54,84 | -10,97 | 0 · +0 | 201 · -337 |
| 2026-05 | 349 | 35 | 31 | -9,4 | -18,4 | -14,6 | -1,2 | -64,38 | -12,88 | 0 · +0 | 223 · -415 |
| 2026-06 | 319 | 45 | 45 | -7,1 | -15,8 | -12,1 | -0,5 | -50,38 | -10,08 | 0 · +0 | 170 · -368 |
| 2026-07 | 331 | 31 | 28 | -8,5 | -17,7 | -13,7 | -2,0 | -58,42 | -11,68 | 0 · +0 | 226 · -368 |
| 2026-08 | 300 | 34 | 32 | -10,1 | -19,1 | -15,2 | -1,0 | -57,31 | -11,46 | 0 · +0 | 197 · -369 |
| 2026-09 | 291 | 35 | 31 | -11,4 | -20,5 | -16,6 | -5,2 | -59,66 | -11,93 | 0 · +0 | 186 · -375 |
| 2026-10 | 335 | 44 | 43 | -3,0 | -11,7 | -8,0 | +6,1 | -39,12 | -7,82 | 0 · +0 | 185 · -322 |
| 2026-11 | 255 | 39 | 38 | -4,2 | -13,1 | -9,3 | +4,9 | -33,42 | -6,68 | 0 · +0 | 154 · -248 |
| 2026-12 | 11 | 45 | 45 | -3,0 | -11,7 | -8,0 | +2,3 | -1,28 | -0,26 | 0 · +0 | 6 · -11 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 2 / 9 k$; o -2: 0 / 2 / 10 k$; o 0: 0 / 2 / 10 k$; o 2: 0 / 3 / 10 k$; o 5: 0 / 2 / 11 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 0 / 2 k$.

**X168|U100|E5 · pick A->B Z30 o5 S- t300** — n 3646, win 50 %, take 48 %, gross -7,2, net F0 -15,7 (F1 -14,9, F2 -12,1, F3 -9,8; stop / time at the 250-ms worst print -15,8), placebo -17,1, Δpl +1,3 [-0,9; +3,5]; months + 0 of 13, monthly mean / sd -44,15 / +19,44 %, max days to a new high 358, worst trade -775,7 bps, max losses in a row 11, max stops in a row 0, R:R +0,41; **stops 0 · +0 $**; **small losses 1781 · -4870 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 3 %; top-3 coins EVAAUSDT +213, DUSKUSDT +183, GALAUSDT +148 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 185 | 46 | 45 | -17,6 | -26,3 | -22,6 | -10,8 | -48,61 | -9,77 | 0 · +0 | 98 · -344 |
| 2026-01 | 355 | 55 | 54 | -2,2 | -10,6 | -7,0 | +7,0 | -37,52 | -7,50 | 0 · +0 | 155 · -409 |
| 2026-02 | 261 | 61 | 59 | +3,2 | -5,1 | -1,5 | +13,6 | -13,20 | -2,64 | 0 · +0 | 99 · -247 |
| 2026-03 | 308 | 44 | 43 | -7,4 | -16,1 | -12,3 | +1,0 | -49,49 | -9,90 | 0 · +0 | 168 · -401 |
| 2026-04 | 300 | 44 | 43 | -10,0 | -18,7 | -14,9 | +1,4 | -55,96 | -11,19 | 0 · +0 | 158 · -421 |
| 2026-05 | 357 | 46 | 45 | -8,8 | -17,5 | -13,8 | -1,0 | -62,34 | -12,47 | 0 · +0 | 185 · -489 |
| 2026-06 | 329 | 57 | 57 | -8,4 | -16,7 | -13,1 | -1,7 | -54,84 | -10,97 | 0 · +0 | 137 · -483 |
| 2026-07 | 334 | 40 | 37 | -10,3 | -19,2 | -15,4 | -3,3 | -64,21 | -12,84 | 0 · +0 | 200 · -460 |
| 2026-08 | 306 | 45 | 42 | -8,6 | -17,3 | -13,6 | +2,5 | -53,07 | -10,61 | 0 · +0 | 166 · -411 |
| 2026-09 | 297 | 47 | 45 | -12,4 | -21,0 | -17,3 | -5,6 | -62,46 | -12,49 | 0 · +0 | 153 · -461 |
| 2026-10 | 342 | 59 | 57 | +0,1 | -8,2 | -4,7 | +8,3 | -28,09 | -5,62 | 0 · +0 | 136 · -365 |
| 2026-11 | 261 | 52 | 50 | -7,9 | -16,4 | -12,7 | +1,3 | -42,74 | -8,55 | 0 · +0 | 122 · -363 |
| 2026-12 | 11 | 64 | 55 | -4,7 | -13,1 | -9,5 | -9,8 | -1,44 | -0,29 | 0 · +0 | 4 · -15 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 2 / 9 k$; o -2: 0 / 2 / 10 k$; o 0: 0 / 2 / 10 k$; o 2: 0 / 3 / 10 k$; o 5: 0 / 2 / 11 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 0 / 2 k$.

**X168|U100|E5 · pick B->A Z10 o5 S- t300** — n 2979, win 60 %, take 70 %, gross -6,0, net F0 -13,9 (F1 -13,1, F2 -10,5, F3 -8,2; stop / time at the 250-ms worst print -14,0), placebo -15,5, Δpl +1,5 [-0,4; +3,4]; months + 0 of 13, monthly mean / sd -31,92 / +14,71 %, max days to a new high 358, worst trade -775,7 bps, max losses in a row 9, max stops in a row 0, R:R +0,13; **stops 0 · +0 $**; **small losses 874 · -2577 $** (500 $ per trade); max concurrent 4; within 1 min of a BTC event 3 %; top-3 coins BLESSUSDT +71, TRUSTUSDT +63, REUSDT +33 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 147 | 59 | 68 | -14,8 | -22,7 | -19,3 | -7,2 | -33,43 | -6,69 | 0 · +0 | 47 · -191 |
| 2026-01 | 278 | 69 | 78 | -1,3 | -9,0 | -5,7 | +6,9 | -24,96 | -4,99 | 0 · +0 | 59 · -181 |
| 2026-02 | 208 | 69 | 82 | +1,8 | -5,7 | -2,5 | +7,9 | -11,89 | -2,38 | 0 · +0 | 38 · -101 |
| 2026-03 | 256 | 56 | 67 | -6,4 | -14,4 | -11,0 | -0,7 | -36,89 | -7,38 | 0 · +0 | 83 · -225 |
| 2026-04 | 241 | 56 | 66 | -6,7 | -14,8 | -11,3 | +0,6 | -35,60 | -7,12 | 0 · +0 | 83 · -217 |
| 2026-05 | 300 | 52 | 64 | -13,9 | -22,0 | -18,5 | -4,7 | -66,00 | -13,20 | 0 · +0 | 107 · -372 |
| 2026-06 | 267 | 61 | 74 | -7,9 | -15,6 | -12,3 | -1,2 | -41,78 | -8,36 | 0 · +0 | 69 · -254 |
| 2026-07 | 283 | 60 | 68 | -2,0 | -9,9 | -6,5 | +4,3 | -28,09 | -5,62 | 0 · +0 | 89 · -189 |
| 2026-08 | 243 | 58 | 68 | -3,5 | -11,5 | -8,1 | +5,8 | -27,96 | -5,59 | 0 · +0 | 77 · -179 |
| 2026-09 | 251 | 58 | 67 | -7,0 | -15,0 | -11,6 | -0,8 | -37,68 | -7,54 | 0 · +0 | 83 · -226 |
| 2026-10 | 282 | 67 | 76 | -2,6 | -10,3 | -7,0 | +6,4 | -29,17 | -5,83 | 0 · +0 | 67 · -196 |
| 2026-11 | 215 | 62 | 68 | -9,2 | -17,2 | -13,8 | -0,3 | -36,93 | -7,39 | 0 · +0 | 68 · -224 |
| 2026-12 | 8 | 50 | 50 | -48,2 | -56,7 | -53,0 | -45,6 | -4,53 | -0,91 | 0 · +0 | 4 · -24 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 1 / 6 k$; o -2: 0 / 2 / 8 k$; o 0: 0 / 2 / 8 k$; o 2: 0 / 2 / 8 k$; o 5: 0 / 2 / 8 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 2 k$.

**X168|U100|E250 · ref Z30 o0 S- t60** — n 3372, win 33 %, take 31 %, gross -10,3, net F0 -19,4 (F1 -18,5, F2 -15,5, F3 -13,2; stop / time at the 250-ms worst print -19,7), placebo -18,7, Δpl -0,6 [-2,2; +0,9]; months + 0 of 13, monthly mean / sd -50,28 / +18,36 %, max days to a new high 358, worst trade -575,5 bps, max losses in a row 19, max stops in a row 0, R:R +0,40; **stops 0 · +0 $**; **small losses 2198 · -4075 $** (500 $ per trade); max concurrent 4; within 1 min of a BTC event 3 %; top-3 coins POWERUSDT +109, CAPUSDT +63, ESPORTSUSDT +60 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 174 | 32 | 31 | -14,3 | -23,3 | -19,5 | -5,1 | -40,61 | -8,12 | 0 · +0 | 116 · -245 |
| 2026-01 | 331 | 37 | 36 | -10,0 | -19,0 | -15,2 | +0,2 | -62,80 | -12,56 | 0 · +0 | 202 · -403 |
| 2026-02 | 241 | 38 | 37 | -5,8 | -14,7 | -10,9 | +4,3 | -35,38 | -7,08 | 0 · +0 | 143 · -241 |
| 2026-03 | 286 | 29 | 24 | -9,8 | -19,1 | -15,1 | -0,9 | -54,49 | -10,90 | 0 · +0 | 201 · -327 |
| 2026-04 | 275 | 26 | 24 | -12,1 | -21,4 | -17,4 | -0,6 | -58,74 | -11,75 | 0 · +0 | 199 · -345 |
| 2026-05 | 322 | 29 | 27 | -12,5 | -21,7 | -17,8 | -2,8 | -69,89 | -13,98 | 0 · +0 | 221 · -417 |
| 2026-06 | 293 | 39 | 40 | -10,9 | -19,7 | -16,0 | -2,1 | -57,82 | -11,56 | 0 · +0 | 169 · -375 |
| 2026-07 | 307 | 27 | 23 | -11,7 | -21,0 | -17,1 | -3,2 | -64,57 | -12,91 | 0 · +0 | 224 · -377 |
| 2026-08 | 281 | 31 | 28 | -12,7 | -21,8 | -17,9 | -2,0 | -61,38 | -12,28 | 0 · +0 | 194 · -374 |
| 2026-09 | 283 | 31 | 30 | -13,2 | -22,3 | -18,4 | -5,4 | -63,09 | -12,62 | 0 · +0 | 186 · -375 |
| 2026-10 | 323 | 42 | 41 | -5,2 | -14,0 | -10,2 | +5,4 | -45,16 | -9,03 | 0 · +0 | 184 · -328 |
| 2026-11 | 246 | 36 | 36 | -6,6 | -15,5 | -11,7 | +3,5 | -38,16 | -7,63 | 0 · +0 | 153 · -256 |
| 2026-12 | 10 | 40 | 40 | -6,3 | -15,1 | -11,3 | +0,3 | -1,51 | -0,30 | 0 · +0 | 6 · -11 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 2 / 9 k$; o -2: 0 / 2 / 10 k$; o 0: 0 / 2 / 10 k$; o 2: 0 / 3 / 10 k$; o 5: 0 / 2 / 11 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 0 / 2 k$.

**X168|U100|E250 · pick A->B Z30 o5 S- t300** — n 3467, win 47 %, take 46 %, gross -10,0, net F0 -18,7 (F1 -17,8, F2 -15,0, F3 -12,7; stop / time at the 250-ms worst print -18,8), placebo -18,9, Δpl +0,2 [-2,1; +2,6]; months + 0 of 13, monthly mean / sd -49,77 / +20,43 %, max days to a new high 358, worst trade -775,7 bps, max losses in a row 17, max stops in a row 0, R:R +0,38; **stops 0 · +0 $**; **small losses 1778 · -4926 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 3 %; top-3 coins EVAAUSDT +213, DUSKUSDT +152, POWERUSDT +143 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 178 | 43 | 43 | -20,6 | -29,3 | -25,6 | -12,0 | -52,17 | -10,48 | 0 · +0 | 99 · -348 |
| 2026-01 | 342 | 53 | 52 | -4,7 | -13,2 | -9,5 | +6,3 | -44,98 | -9,00 | 0 · +0 | 156 · -418 |
| 2026-02 | 249 | 58 | 57 | +0,2 | -8,1 | -4,6 | +12,3 | -20,18 | -4,04 | 0 · +0 | 99 · -253 |
| 2026-03 | 294 | 42 | 41 | -9,2 | -18,0 | -14,2 | +0,3 | -52,82 | -10,56 | 0 · +0 | 168 · -397 |
| 2026-04 | 285 | 41 | 40 | -12,9 | -21,6 | -17,9 | +0,1 | -61,68 | -12,34 | 0 · +0 | 158 · -430 |
| 2026-05 | 332 | 44 | 41 | -12,7 | -21,5 | -17,7 | -3,1 | -71,36 | -14,27 | 0 · +0 | 183 · -502 |
| 2026-06 | 304 | 55 | 54 | -11,2 | -19,5 | -15,9 | -2,1 | -59,37 | -11,87 | 0 · +0 | 132 · -466 |
| 2026-07 | 314 | 35 | 33 | -14,1 | -23,1 | -19,3 | -4,8 | -72,62 | -14,52 | 0 · +0 | 199 · -471 |
| 2026-08 | 287 | 41 | 39 | -11,4 | -20,3 | -16,5 | +1,4 | -58,16 | -11,63 | 0 · +0 | 167 · -414 |
| 2026-09 | 288 | 45 | 44 | -14,7 | -23,4 | -19,7 | -6,5 | -67,50 | -13,50 | 0 · +0 | 153 · -466 |
| 2026-10 | 331 | 57 | 56 | -2,7 | -11,0 | -7,4 | +7,3 | -36,45 | -7,29 | 0 · +0 | 137 · -374 |
| 2026-11 | 253 | 50 | 49 | -10,4 | -19,0 | -15,3 | -0,1 | -48,04 | -9,61 | 0 · +0 | 123 · -372 |
| 2026-12 | 10 | 60 | 50 | -8,8 | -17,3 | -13,7 | -13,2 | -1,73 | -0,35 | 0 · +0 | 4 · -15 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 2 / 9 k$; o -2: 0 / 2 / 10 k$; o 0: 0 / 2 / 10 k$; o 2: 0 / 3 / 10 k$; o 5: 0 / 2 / 11 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 0 / 2 k$.

**X168|U100|E250 · pick B->A Z10 o5 S- t300** — n 2570, win 56 %, take 67 %, gross -8,5, net F0 -16,5 (F1 -15,7, F2 -13,1, F3 -10,8; stop / time at the 250-ms worst print -16,6), placebo -16,9, Δpl +0,4 [-1,7; +2,4]; months + 0 of 13, monthly mean / sd -32,70 / +15,25 %, max days to a new high 358, worst trade -775,7 bps, max losses in a row 10, max stops in a row 0, R:R +0,13; **stops 0 · +0 $**; **small losses 851 · -2510 $** (500 $ per trade); max concurrent 4; within 1 min of a BTC event 4 %; top-3 coins TRUSTUSDT +54, BLESSUSDT +42, COAIUSDT +27 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 123 | 56 | 63 | -19,8 | -27,9 | -24,4 | -11,3 | -34,35 | -6,87 | 0 · +0 | 46 · -190 |
| 2026-01 | 251 | 67 | 77 | -2,3 | -10,0 | -6,7 | +7,8 | -25,05 | -5,01 | 0 · +0 | 56 · -171 |
| 2026-02 | 178 | 66 | 79 | -0,4 | -8,1 | -4,8 | +7,1 | -14,37 | -2,87 | 0 · +0 | 38 · -104 |
| 2026-03 | 225 | 53 | 63 | -8,7 | -16,8 | -13,4 | -2,0 | -37,89 | -7,58 | 0 · +0 | 83 · -222 |
| 2026-04 | 205 | 52 | 61 | -9,9 | -18,1 | -14,6 | -1,9 | -37,02 | -7,40 | 0 · +0 | 80 · -216 |
| 2026-05 | 257 | 49 | 59 | -18,0 | -26,3 | -22,7 | -6,7 | -67,47 | -13,49 | 0 · +0 | 106 · -372 |
| 2026-06 | 218 | 56 | 71 | -10,3 | -18,1 | -14,8 | -1,4 | -39,56 | -7,91 | 0 · +0 | 64 · -227 |
| 2026-07 | 226 | 53 | 62 | -5,0 | -13,2 | -9,7 | +3,0 | -29,76 | -5,95 | 0 · +0 | 86 · -183 |
| 2026-08 | 211 | 54 | 66 | -4,9 | -12,9 | -9,5 | +5,6 | -27,32 | -5,46 | 0 · +0 | 72 · -166 |
| 2026-09 | 224 | 54 | 63 | -9,3 | -17,4 | -13,9 | -2,2 | -38,87 | -7,77 | 0 · +0 | 82 · -223 |
| 2026-10 | 254 | 59 | 73 | -5,3 | -13,1 | -9,8 | +4,3 | -33,40 | -6,68 | 0 · +0 | 68 · -204 |
| 2026-11 | 192 | 58 | 65 | -12,1 | -20,1 | -16,7 | -2,0 | -38,67 | -7,73 | 0 · +0 | 67 · -224 |
| 2026-12 | 6 | 33 | 50 | -15,1 | -23,6 | -19,9 | -7,7 | -1,41 | -0,28 | 0 · +0 | 3 · -8 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 1 / 6 k$; o -2: 0 / 2 / 8 k$; o 0: 0 / 2 / 8 k$; o 2: 0 / 2 / 8 k$; o 5: 0 / 2 / 8 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 2 k$.

**X168|U100|M · ref Z30 o0 S- t60** — n 3396, win 41 %, take 35 %, gross -8,0, net F0 -13,9 (F1 -13,3, F2 -11,3, F3 -9,1; stop / time at the 250-ms worst print -14,3), placebo -14,2, Δpl +0,2 [-1,8; +2,1]; months + 0 of 13, monthly mean / sd -36,40 / +14,84 %, max days to a new high 358, worst trade -1412,1 bps, max losses in a row 14, max stops in a row 0, R:R +0,57; **stops 0 · +0 $**; **small losses 2009 · -3895 $** (500 $ per trade); max concurrent 4; within 1 min of a BTC event 3 %; top-3 coins POWERUSDT +176, ARCUSDT +171, KAITOUSDT +158 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 172 | 36 | 32 | -12,0 | -18,1 | -15,4 | -4,1 | -31,09 | -6,22 | 0 · +0 | 110 · -225 |
| 2026-01 | 324 | 44 | 38 | -6,7 | -12,6 | -10,0 | +2,1 | -40,72 | -8,14 | 0 · +0 | 181 · -358 |
| 2026-02 | 244 | 45 | 40 | -3,8 | -9,6 | -7,1 | +5,0 | -23,48 | -4,70 | 0 · +0 | 134 · -238 |
| 2026-03 | 279 | 35 | 30 | -5,3 | -11,4 | -8,7 | +3,3 | -31,85 | -6,37 | 0 · +0 | 179 · -267 |
| 2026-04 | 280 | 37 | 29 | -8,8 | -15,0 | -12,3 | +1,5 | -41,94 | -8,39 | 0 · +0 | 177 · -313 |
| 2026-05 | 338 | 38 | 33 | -8,0 | -14,1 | -11,4 | -0,8 | -47,52 | -9,50 | 0 · +0 | 208 · -383 |
| 2026-06 | 305 | 47 | 44 | -8,3 | -14,0 | -11,5 | -0,9 | -42,74 | -8,55 | 0 · +0 | 160 · -381 |
| 2026-07 | 306 | 33 | 27 | -8,7 | -14,9 | -12,2 | -1,8 | -45,71 | -9,14 | 0 · +0 | 206 · -336 |
| 2026-08 | 289 | 39 | 36 | -8,3 | -14,3 | -11,7 | +0,5 | -41,24 | -8,25 | 0 · +0 | 176 · -333 |
| 2026-09 | 285 | 41 | 34 | -16,6 | -22,5 | -19,9 | -10,1 | -64,22 | -12,84 | 0 · +0 | 167 · -448 |
| 2026-10 | 315 | 49 | 43 | -2,8 | -8,4 | -5,9 | +5,7 | -26,61 | -5,32 | 0 · +0 | 160 · -308 |
| 2026-11 | 247 | 42 | 37 | -8,2 | -14,1 | -11,5 | +1,3 | -34,74 | -6,95 | 0 · +0 | 144 · -291 |
| 2026-12 | 12 | 42 | 42 | -5,3 | -11,0 | -8,5 | -4,8 | -1,32 | -0,26 | 0 · +0 | 7 · -13 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 2 / 9 k$; o -2: 0 / 2 / 10 k$; o 0: 0 / 2 / 10 k$; o 2: 0 / 3 / 10 k$; o 5: 0 / 2 / 11 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 0 / 2 k$.

**X168|U100|M · pick A->B Z30 o5 S- t300** — n 3396, win 53 %, take 49 %, gross -6,6, net F0 -12,2 (F1 -11,6, F2 -9,7, F3 -7,5; stop / time at the 250-ms worst print -12,3), placebo -14,1, Δpl +2,0 [-0,8; +4,6]; months + 0 of 13, monthly mean / sd -31,78 / +19,85 %, max days to a new high 358, worst trade -1534,1 bps, max losses in a row 12, max stops in a row 0, R:R +0,49; **stops 0 · +0 $**; **small losses 1596 · -4666 $** (500 $ per trade); max concurrent 5; within 1 min of a BTC event 3 %; top-3 coins EVAAUSDT +314, GIGGLEUSDT +297, HUSDT +260 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 172 | 44 | 42 | -20,7 | -26,4 | -23,9 | -13,7 | -45,44 | -9,09 | 0 · +0 | 96 · -341 |
| 2026-01 | 324 | 58 | 54 | -0,0 | -5,4 | -3,0 | +8,9 | -17,58 | -3,51 | 0 · +0 | 135 · -364 |
| 2026-02 | 244 | 64 | 59 | +4,4 | -0,9 | +1,5 | +15,1 | -2,10 | -0,42 | 0 · +0 | 87 · -239 |
| 2026-03 | 279 | 48 | 45 | -2,7 | -8,4 | -5,9 | +6,6 | -23,38 | -4,68 | 0 · +0 | 146 · -313 |
| 2026-04 | 280 | 48 | 43 | -9,3 | -15,0 | -12,5 | +2,0 | -42,11 | -8,42 | 0 · +0 | 145 · -404 |
| 2026-05 | 338 | 50 | 45 | -6,3 | -12,0 | -9,5 | +0,8 | -40,41 | -8,08 | 0 · +0 | 169 · -445 |
| 2026-06 | 305 | 59 | 56 | -6,6 | -11,9 | -9,6 | +1,3 | -36,41 | -7,28 | 0 · +0 | 123 · -450 |
| 2026-07 | 306 | 41 | 36 | -11,1 | -17,0 | -14,4 | -3,9 | -52,13 | -10,43 | 0 · +0 | 180 · -434 |
| 2026-08 | 289 | 50 | 45 | -6,6 | -12,3 | -9,8 | +3,9 | -35,48 | -7,10 | 0 · +0 | 144 · -379 |
| 2026-09 | 285 | 53 | 48 | -17,7 | -23,3 | -20,8 | -10,3 | -66,28 | -13,26 | 0 · +0 | 133 · -548 |
| 2026-10 | 315 | 62 | 57 | +2,7 | -2,6 | -0,3 | +10,0 | -8,19 | -1,64 | 0 · +0 | 121 · -323 |
| 2026-11 | 247 | 55 | 51 | -11,5 | -17,0 | -14,5 | -2,6 | -41,92 | -8,38 | 0 · +0 | 112 · -408 |
| 2026-12 | 12 | 58 | 50 | -8,5 | -14,0 | -11,5 | -13,3 | -1,68 | -0,34 | 0 · +0 | 5 · -18 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 2 / 9 k$; o -2: 0 / 2 / 10 k$; o 0: 0 / 2 / 10 k$; o 2: 0 / 3 / 10 k$; o 5: 0 / 2 / 11 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 0 / 2 k$.

**X168|U100|M · pick B->A Z10 o5 S- t300** — n 3114, win 71 %, take 70 %, gross -7,1, net F0 -12,0 (F1 -11,5, F2 -9,8, F3 -7,6; stop / time at the 250-ms worst print -12,0), placebo -13,9, Δpl +1,9 [-0,6; +4,3]; months + 0 of 13, monthly mean / sd -28,66 / +16,79 %, max days to a new high 358, worst trade -1550,3 bps, max losses in a row 7, max stops in a row 0, R:R +0,16; **stops 0 · +0 $**; **small losses 913 · -3041 $** (500 $ per trade); max concurrent 4; within 1 min of a BTC event 3 %; top-3 coins BLESSUSDT +193, GIGGLEUSDT +143, KITEUSDT +136 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-12 | 143 | 67 | 67 | -22,7 | -27,6 | -25,4 | -14,6 | -39,53 | -7,91 | 0 · +0 | 47 · -250 |
| 2026-01 | 280 | 78 | 77 | -0,3 | -5,0 | -2,9 | +9,6 | -13,95 | -2,79 | 0 · +0 | 62 · -189 |
| 2026-02 | 211 | 82 | 82 | +2,7 | -1,9 | +0,2 | +11,9 | -3,92 | -0,79 | 0 · +0 | 38 · -113 |
| 2026-03 | 270 | 67 | 66 | -5,4 | -10,4 | -8,1 | +1,1 | -28,06 | -5,61 | 0 · +0 | 90 · -237 |
| 2026-04 | 250 | 66 | 65 | -5,6 | -10,7 | -8,4 | +3,7 | -26,69 | -5,34 | 0 · +0 | 86 · -220 |
| 2026-05 | 308 | 66 | 65 | -12,5 | -17,5 | -15,3 | -2,3 | -53,98 | -10,80 | 0 · +0 | 104 · -380 |
| 2026-06 | 280 | 73 | 73 | -7,9 | -12,7 | -10,5 | +0,6 | -35,53 | -7,11 | 0 · +0 | 75 · -285 |
| 2026-07 | 291 | 67 | 66 | -2,9 | -7,9 | -5,7 | +4,2 | -23,06 | -4,61 | 0 · +0 | 96 · -219 |
| 2026-08 | 264 | 69 | 69 | -4,9 | -9,9 | -7,7 | +5,5 | -26,10 | -5,22 | 0 · +0 | 81 · -228 |
| 2026-09 | 268 | 68 | 67 | -17,2 | -22,2 | -19,9 | -9,6 | -59,37 | -11,87 | 0 · +0 | 87 · -391 |
| 2026-10 | 299 | 76 | 75 | -1,4 | -6,2 | -4,1 | +10,3 | -18,51 | -3,70 | 0 · +0 | 71 · -215 |
| 2026-11 | 241 | 71 | 70 | -11,2 | -16,1 | -13,9 | -2,0 | -38,86 | -7,77 | 0 · +0 | 71 · -285 |
| 2026-12 | 9 | 44 | 44 | -50,7 | -56,4 | -53,8 | -48,1 | -5,07 | -1,01 | 0 · +0 | 5 · -28 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 0 / 1 / 6 k$; o -2: 0 / 2 / 8 k$; o 0: 0 / 2 / 8 k$; o 2: 0 / 2 / 8 k$; o 5: 0 / 2 / 8 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 2 k$.

**L30|U50|E5 · ref Z30 o0 S- t60** — n 18159, win 19 %, take 12 %, gross -3,6, net F0 -13,3 (F1 -12,3, F2 -9,2, F3 -6,8; stop / time at the 250-ms worst print -13,4), placebo -13,0, Δpl -0,3 [-0,6; +0,1]; months + 0 of 13, monthly mean / sd -185,15 / +80,43 %, max days to a new high 358, worst trade -538,2 bps, max losses in a row 56, max stops in a row 0, R:R +0,70; **stops 0 · +0 $**; **small losses 14590 · -14425 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 7 %; top-3 coins TRXUSDT -354, RAVEUSDT -1490, BTWUSDT -1562 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-01 | 1535 | 20 | 13 | -3,5 | -13,1 | -9,0 | -0,6 | -200,64 | -40,10 | 0 · +0 | 1216 · -1221 |
| 2026-02 | 1364 | 22 | 14 | -4,4 | -14,0 | -9,9 | -1,0 | -190,33 | -37,90 | 0 · +0 | 1062 · -1154 |
| 2026-03 | 1792 | 21 | 14 | -2,8 | -12,4 | -8,3 | +1,0 | -221,76 | -44,31 | 0 · +0 | 1405 · -1367 |
| 2026-04 | 1758 | 15 | 9 | -5,0 | -14,7 | -10,6 | -1,0 | -258,85 | -51,61 | 0 · +0 | 1495 · -1464 |
| 2026-05 | 1754 | 16 | 9 | -4,3 | -14,0 | -9,9 | +0,0 | -245,85 | -48,77 | 0 · +0 | 1480 · -1411 |
| 2026-06 | 1457 | 21 | 15 | -4,2 | -13,7 | -9,6 | -1,0 | -199,68 | -39,94 | 0 · +0 | 1145 · -1218 |
| 2026-07 | 1952 | 18 | 11 | -3,4 | -13,1 | -9,0 | -0,2 | -255,49 | -51,09 | 0 · +0 | 1591 · -1512 |
| 2026-08 | 1558 | 16 | 9 | -5,0 | -14,7 | -10,6 | -1,5 | -229,37 | -45,74 | 0 · +0 | 1300 · -1300 |
| 2026-09 | 1454 | 23 | 15 | -3,6 | -13,2 | -9,1 | +0,2 | -191,83 | -38,37 | 0 · +0 | 1119 · -1183 |
| 2026-10 | 1631 | 20 | 13 | -2,2 | -11,8 | -7,7 | +0,5 | -191,97 | -38,39 | 0 · +0 | 1291 · -1188 |
| 2026-11 | 1683 | 21 | 13 | -2,0 | -11,6 | -7,5 | +0,3 | -195,17 | -39,16 | 0 · +0 | 1321 · -1235 |
| 2026-12 | 221 | 24 | 17 | -2,3 | -11,8 | -7,7 | -0,9 | -26,05 | -5,21 | 0 · +0 | 165 · -171 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 5 / 26 k$; o -2: 1 / 6 / 35 k$; o 0: 1 / 7 / 39 k$; o 2: 2 / 8 / 44 k$; o 5: 2 / 9 / 47 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 7 k$.

**L30|U50|E5 · pick A->B Z10 o5 S- t300** — n 16710, win 50 %, take 53 %, gross -3,1, net F0 -11,5 (F1 -10,7, F2 -7,9, F3 -5,6; stop / time at the 250-ms worst print -11,6), placebo -12,2, Δpl +0,7 [+0,2; +1,2]; months + 0 of 13, monthly mean / sd -148,00 / +64,50 %, max days to a new high 358, worst trade -1163,9 bps, max losses in a row 17, max stops in a row 0, R:R +0,22; **stops 0 · +0 $**; **small losses 7808 · -12329 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 8 %; top-3 coins TRXUSDT -313, LABUSDT -960, RAVEUSDT -1154 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-01 | 1448 | 51 | 54 | -3,5 | -11,9 | -8,3 | -0,0 | -172,55 | -34,54 | 0 · +0 | 659 · -1095 |
| 2026-02 | 1258 | 55 | 58 | -3,3 | -11,6 | -8,0 | +0,7 | -145,58 | -29,12 | 0 · +0 | 523 · -960 |
| 2026-03 | 1605 | 52 | 55 | -2,0 | -10,4 | -6,8 | +2,6 | -166,52 | -33,29 | 0 · +0 | 722 · -1106 |
| 2026-04 | 1576 | 45 | 46 | -3,7 | -12,3 | -8,6 | +0,8 | -193,36 | -38,57 | 0 · +0 | 836 · -1198 |
| 2026-05 | 1577 | 46 | 48 | -3,3 | -11,8 | -8,2 | +1,3 | -186,56 | -37,06 | 0 · +0 | 810 · -1174 |
| 2026-06 | 1319 | 53 | 56 | -2,9 | -11,2 | -7,6 | +0,0 | -147,44 | -29,49 | 0 · +0 | 572 · -965 |
| 2026-07 | 1812 | 48 | 51 | -3,1 | -11,6 | -8,0 | +1,0 | -210,34 | -41,96 | 0 · +0 | 875 · -1323 |
| 2026-08 | 1472 | 45 | 49 | -4,6 | -13,2 | -9,5 | -1,0 | -193,62 | -38,72 | 0 · +0 | 746 · -1167 |
| 2026-09 | 1336 | 54 | 57 | -2,3 | -10,6 | -7,0 | +1,6 | -141,03 | -28,21 | 0 · +0 | 568 · -935 |
| 2026-10 | 1516 | 50 | 53 | -3,2 | -11,6 | -8,0 | -0,1 | -175,68 | -35,14 | 0 · +0 | 711 · -1127 |
| 2026-11 | 1589 | 53 | 55 | -2,4 | -10,7 | -7,2 | +0,6 | -170,77 | -34,15 | 0 · +0 | 714 · -1132 |
| 2026-12 | 202 | 64 | 64 | -2,1 | -10,2 | -6,7 | +1,5 | -20,61 | -4,12 | 0 · +0 | 72 · -146 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 3 / 19 k$; o -2: 1 / 5 / 28 k$; o 0: 1 / 6 / 34 k$; o 2: 1 / 7 / 37 k$; o 5: 1 / 7 / 41 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 2 / 9 k$.

**L30|U50|E5 · pick B->A Z50 o5 S30 t300** — n 18308, win 23 %, take 9 %, gross -3,9, net F0 -13,7 (F1 -12,7, F2 -9,5, F3 -7,2; stop / time at the 250-ms worst print -14,6), placebo -13,8, Δpl +0,2 [-0,3; +0,6]; months + 0 of 13, monthly mean / sd -192,41 / +85,27 %, max days to a new high 358, worst trade -266,3 bps, max losses in a row 42, max stops in a row 14, R:R +0,94; **stops 4913 · -10332 $**; **small losses 9104 · -7188 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 5 %; top-3 coins TRXUSDT -748, BTWUSDT -1178, LITUSDT -1674 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-01 | 1536 | 22 | 9 | -4,1 | -13,8 | -9,7 | -0,0 | -212,13 | -42,32 | 417 · -873 | 771 · -594 |
| 2026-02 | 1352 | 24 | 11 | -5,5 | -15,2 | -11,1 | -1,5 | -205,36 | -40,36 | 475 · -1000 | 548 · -452 |
| 2026-03 | 1806 | 23 | 9 | -5,1 | -14,8 | -10,7 | -1,1 | -267,35 | -53,49 | 532 · -1120 | 856 · -710 |
| 2026-04 | 1759 | 20 | 6 | -4,8 | -14,7 | -10,5 | +0,0 | -258,01 | -51,29 | 401 · -854 | 1005 · -790 |
| 2026-05 | 1766 | 21 | 6 | -4,6 | -14,4 | -10,2 | +1,0 | -253,70 | -50,45 | 402 · -861 | 988 · -794 |
| 2026-06 | 1516 | 24 | 11 | -4,5 | -14,2 | -10,1 | -1,1 | -215,24 | -42,57 | 481 · -1027 | 669 · -537 |
| 2026-07 | 1984 | 21 | 7 | -4,7 | -14,4 | -10,3 | -0,8 | -286,52 | -57,14 | 490 · -1022 | 1073 · -852 |
| 2026-08 | 1583 | 21 | 6 | -3,9 | -13,7 | -9,5 | +0,3 | -216,61 | -43,32 | 361 · -761 | 880 · -681 |
| 2026-09 | 1463 | 27 | 11 | -2,7 | -12,4 | -8,3 | +1,8 | -181,25 | -36,25 | 449 · -953 | 614 · -467 |
| 2026-10 | 1640 | 26 | 10 | -2,1 | -11,9 | -7,7 | +1,1 | -194,37 | -38,87 | 412 · -849 | 806 · -638 |
| 2026-11 | 1689 | 27 | 10 | -0,9 | -10,6 | -6,5 | +2,4 | -178,69 | -35,69 | 411 · -843 | 812 · -610 |
| 2026-12 | 214 | 23 | 12 | -5,3 | -15,0 | -10,9 | -2,6 | -32,06 | -6,33 | 82 · -170 | 82 · -62 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 6 / 31 k$; o -2: 2 / 8 / 41 k$; o 0: 2 / 9 / 45 k$; o 2: 2 / 9 / 49 k$; o 5: 2 / 10 / 50 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 5 k$.

**L30|U50|E250 · ref Z30 o0 S- t60** — n 17929, win 18 %, take 11 %, gross -4,8, net F0 -14,5 (F1 -13,5, F2 -10,4, F3 -8,0; stop / time at the 250-ms worst print -14,7), placebo -13,9, Δpl -0,6 [-0,9; -0,3]; months + 0 of 13, monthly mean / sd -199,80 / +86,62 %, max days to a new high 358, worst trade -550,9 bps, max losses in a row 56, max stops in a row 0, R:R +0,62; **stops 0 · +0 $**; **small losses 14698 · -14967 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 6 %; top-3 coins TRXUSDT -377, BTWUSDT -1616, LABUSDT -1689 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-01 | 1522 | 18 | 12 | -4,6 | -14,3 | -10,2 | -1,0 | -217,05 | -43,38 | 0 · +0 | 1230 · -1264 |
| 2026-02 | 1343 | 20 | 13 | -5,6 | -15,2 | -11,2 | -1,4 | -204,66 | -40,87 | 0 · +0 | 1072 · -1192 |
| 2026-03 | 1764 | 19 | 13 | -4,0 | -13,6 | -9,5 | +0,6 | -240,45 | -48,04 | 0 · +0 | 1419 · -1417 |
| 2026-04 | 1743 | 13 | 8 | -5,9 | -15,6 | -11,5 | -1,1 | -272,60 | -54,32 | 0 · +0 | 1503 · -1506 |
| 2026-05 | 1740 | 14 | 9 | -5,5 | -15,2 | -11,1 | -0,4 | -264,77 | -52,66 | 0 · +0 | 1492 · -1473 |
| 2026-06 | 1428 | 19 | 13 | -5,6 | -15,2 | -11,1 | -1,2 | -216,52 | -43,30 | 0 · +0 | 1153 · -1259 |
| 2026-07 | 1918 | 16 | 10 | -4,9 | -14,6 | -10,5 | -0,5 | -280,86 | -56,17 | 0 · +0 | 1606 · -1585 |
| 2026-08 | 1531 | 15 | 8 | -6,4 | -16,2 | -12,1 | -1,8 | -248,02 | -49,46 | 0 · +0 | 1301 · -1360 |
| 2026-09 | 1439 | 21 | 14 | -4,9 | -14,5 | -10,4 | -0,4 | -208,30 | -41,66 | 0 · +0 | 1126 · -1228 |
| 2026-10 | 1610 | 19 | 12 | -3,1 | -12,8 | -8,7 | +0,2 | -205,53 | -41,11 | 0 · +0 | 1303 · -1226 |
| 2026-11 | 1672 | 20 | 13 | -2,9 | -12,5 | -8,5 | +0,0 | -209,79 | -42,06 | 0 · +0 | 1327 · -1276 |
| 2026-12 | 219 | 24 | 16 | -3,6 | -13,2 | -9,1 | -1,4 | -28,82 | -5,76 | 0 · +0 | 166 · -179 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 5 / 26 k$; o -2: 1 / 6 / 35 k$; o 0: 1 / 7 / 39 k$; o 2: 2 / 8 / 44 k$; o 5: 2 / 9 / 47 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 7 k$.

**L30|U50|E250 · pick A->B Z50 o5 S- t30** — n 18211, win 11 %, take 3 %, gross -4,2, net F0 -14,2 (F1 -13,2, F2 -9,9, F3 -7,6; stop / time at the 250-ms worst print -14,4), placebo -14,6, Δpl +0,5 [+0,2; +0,8]; months + 0 of 13, monthly mean / sd -198,28 / +87,78 %, max days to a new high 358, worst trade -564,6 bps, max losses in a row 159, max stops in a row 0, R:R +0,85; **stops 0 · +0 $**; **small losses 16251 · -14326 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 5 %; top-3 coins TRXUSDT -651, LITUSDT -1602, RAVEUSDT -1742 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-01 | 1526 | 11 | 3 | -3,4 | -13,3 | -9,1 | +0,8 | -202,80 | -40,56 | 0 · +0 | 1353 · -1146 |
| 2026-02 | 1346 | 15 | 3 | -3,5 | -13,4 | -9,2 | +1,3 | -180,73 | -36,04 | 0 · +0 | 1146 · -1042 |
| 2026-03 | 1799 | 11 | 3 | -4,3 | -14,2 | -10,0 | +0,6 | -255,21 | -51,04 | 0 · +0 | 1590 · -1439 |
| 2026-04 | 1755 | 7 | 1 | -5,7 | -15,6 | -11,4 | -0,1 | -274,51 | -54,80 | 0 · +0 | 1630 · -1455 |
| 2026-05 | 1758 | 8 | 1 | -5,0 | -15,0 | -10,8 | +0,3 | -263,83 | -52,77 | 0 · +0 | 1618 · -1402 |
| 2026-06 | 1498 | 12 | 3 | -4,9 | -14,8 | -10,6 | -0,3 | -222,44 | -44,41 | 0 · +0 | 1311 · -1255 |
| 2026-07 | 1970 | 9 | 2 | -4,9 | -14,8 | -10,6 | -0,1 | -291,46 | -58,21 | 0 · +0 | 1786 · -1588 |
| 2026-08 | 1572 | 7 | 2 | -5,2 | -15,2 | -10,9 | +0,4 | -238,20 | -47,64 | 0 · +0 | 1457 · -1275 |
| 2026-09 | 1451 | 12 | 3 | -4,4 | -14,3 | -10,1 | +0,8 | -207,86 | -41,57 | 0 · +0 | 1279 · -1165 |
| 2026-10 | 1636 | 12 | 3 | -2,6 | -12,6 | -8,3 | +0,9 | -205,41 | -41,08 | 0 · +0 | 1434 · -1174 |
| 2026-11 | 1687 | 13 | 3 | -2,3 | -12,2 | -8,0 | +1,3 | -205,54 | -41,35 | 0 · +0 | 1461 · -1217 |
| 2026-12 | 213 | 13 | 2 | -4,0 | -13,9 | -9,7 | -0,6 | -29,69 | -5,89 | 0 · +0 | 186 · -167 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 6 / 31 k$; o -2: 2 / 8 / 41 k$; o 0: 2 / 9 / 45 k$; o 2: 2 / 9 / 49 k$; o 5: 2 / 10 / 50 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 5 k$.

**L30|U50|E250 · pick B->A Z50 o5 S30 t300** — n 18211, win 22 %, take 8 %, gross -4,9, net F0 -14,7 (F1 -13,7, F2 -10,5, F3 -8,2; stop / time at the 250-ms worst print -15,4), placebo -14,9, Δpl +0,2 [-0,2; +0,7]; months + 0 of 13, monthly mean / sd -205,79 / +92,09 %, max days to a new high 358, worst trade -243,3 bps, max losses in a row 42, max stops in a row 14, R:R +0,90; **stops 5083 · -10795 $**; **small losses 9046 · -7207 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 5 %; top-3 coins TRXUSDT -736, BTWUSDT -1078, LITUSDT -1763 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-01 | 1526 | 21 | 8 | -5,0 | -14,8 | -10,6 | -0,0 | -225,31 | -44,95 | 426 · -903 | 774 · -598 |
| 2026-02 | 1346 | 23 | 10 | -6,5 | -16,2 | -12,0 | -1,4 | -217,50 | -42,79 | 486 · -1023 | 545 · -452 |
| 2026-03 | 1799 | 22 | 9 | -6,2 | -15,9 | -11,8 | -1,1 | -286,00 | -57,12 | 552 · -1183 | 847 · -710 |
| 2026-04 | 1755 | 19 | 5 | -6,0 | -15,8 | -11,7 | -0,1 | -278,11 | -55,31 | 431 · -935 | 991 · -788 |
| 2026-05 | 1758 | 20 | 6 | -5,4 | -15,2 | -11,1 | +1,1 | -268,10 | -53,30 | 414 · -891 | 986 · -804 |
| 2026-06 | 1498 | 22 | 10 | -5,8 | -15,5 | -11,3 | -0,8 | -231,59 | -45,92 | 493 · -1051 | 666 · -539 |
| 2026-07 | 1970 | 20 | 7 | -6,2 | -16,0 | -11,8 | -0,8 | -314,64 | -62,77 | 513 · -1100 | 1071 · -862 |
| 2026-08 | 1572 | 20 | 6 | -5,0 | -14,8 | -10,6 | +0,5 | -232,57 | -46,51 | 376 · -808 | 871 · -679 |
| 2026-09 | 1451 | 26 | 11 | -3,4 | -13,1 | -9,0 | +2,0 | -190,35 | -38,07 | 460 · -972 | 606 · -461 |
| 2026-10 | 1636 | 25 | 9 | -3,0 | -12,7 | -8,6 | +0,9 | -208,17 | -41,63 | 430 · -890 | 794 · -636 |
| 2026-11 | 1687 | 27 | 10 | -1,5 | -11,2 | -7,1 | +2,5 | -189,20 | -37,86 | 419 · -867 | 813 · -614 |
| 2026-12 | 213 | 23 | 11 | -6,2 | -15,8 | -11,7 | -2,5 | -33,72 | -6,66 | 83 · -171 | 82 · -63 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 6 / 31 k$; o -2: 2 / 8 / 41 k$; o 0: 2 / 9 / 45 k$; o 2: 2 / 9 / 49 k$; o 5: 2 / 10 / 50 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 5 k$.

**L30|U50|M · ref Z30 o0 S- t60** — n 15025, win 24 %, take 13 %, gross -3,6, net F0 -10,2 (F1 -9,5, F2 -7,3, F3 -5,1; stop / time at the 250-ms worst print -10,4), placebo -10,5, Δpl +0,4 [-0,0; +0,7]; months + 0 of 13, monthly mean / sd -117,74 / +51,68 %, max days to a new high 358, worst trade -535,2 bps, max losses in a row 41, max stops in a row 0, R:R +0,88; **stops 0 · +0 $**; **small losses 11442 · -10518 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 7 %; top-3 coins TRXUSDT -319, LABUSDT -662, RAVEUSDT -755 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-01 | 1270 | 24 | 14 | -4,0 | -10,5 | -7,7 | -0,7 | -133,91 | -26,78 | 0 · +0 | 962 · -931 |
| 2026-02 | 1140 | 26 | 14 | -4,5 | -11,1 | -8,2 | -0,2 | -126,22 | -25,24 | 0 · +0 | 848 · -866 |
| 2026-03 | 1500 | 25 | 14 | -2,5 | -9,1 | -6,2 | +1,9 | -136,45 | -27,25 | 0 · +0 | 1116 · -993 |
| 2026-04 | 1466 | 20 | 9 | -5,0 | -11,7 | -8,8 | -0,6 | -171,66 | -34,28 | 0 · +0 | 1167 · -1062 |
| 2026-05 | 1446 | 20 | 10 | -4,1 | -10,8 | -7,9 | +0,6 | -156,54 | -31,08 | 0 · +0 | 1161 · -1005 |
| 2026-06 | 1219 | 25 | 16 | -4,0 | -10,6 | -7,7 | -0,3 | -128,68 | -25,74 | 0 · +0 | 911 · -910 |
| 2026-07 | 1623 | 22 | 12 | -3,3 | -9,9 | -7,0 | +0,5 | -160,80 | -32,16 | 0 · +0 | 1266 · -1093 |
| 2026-08 | 1295 | 19 | 10 | -4,8 | -11,5 | -8,6 | -0,7 | -149,11 | -29,70 | 0 · +0 | 1045 · -941 |
| 2026-09 | 1241 | 28 | 15 | -3,2 | -9,8 | -6,9 | +1,0 | -121,29 | -24,26 | 0 · +0 | 890 · -883 |
| 2026-10 | 1296 | 26 | 14 | -2,0 | -8,6 | -5,7 | +1,1 | -111,69 | -22,34 | 0 · +0 | 958 · -829 |
| 2026-11 | 1340 | 27 | 14 | -2,1 | -8,7 | -5,9 | +1,3 | -117,00 | -23,55 | 0 · +0 | 982 · -875 |
| 2026-12 | 189 | 28 | 15 | -2,6 | -9,2 | -6,3 | -0,3 | -17,34 | -3,47 | 0 · +0 | 136 · -130 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 5 / 26 k$; o -2: 1 / 6 / 35 k$; o 0: 1 / 7 / 39 k$; o 2: 2 / 8 / 44 k$; o 5: 2 / 9 / 47 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 1 / 7 k$.

**L30|U50|M · pick A->B Z10 o5 S- t300** — n 14623, win 53 %, take 52 %, gross -3,2, net F0 -8,7 (F1 -8,1, F2 -6,2, F3 -4,0; stop / time at the 250-ms worst print -8,7), placebo -10,3, Δpl +1,6 [+1,1; +2,2]; months + 0 of 13, monthly mean / sd -97,38 / +42,83 %, max days to a new high 358, worst trade -1165,9 bps, max losses in a row 16, max stops in a row 0, R:R +0,35; **stops 0 · +0 $**; **small losses 6841 · -10453 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 8 %; top-3 coins TRXUSDT -324, RAVEUSDT -428, LABUSDT -446 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-01 | 1284 | 54 | 53 | -4,1 | -9,5 | -7,1 | +0,4 | -122,31 | -24,48 | 0 · +0 | 587 · -978 |
| 2026-02 | 1140 | 57 | 55 | -3,5 | -8,9 | -6,5 | +1,6 | -101,09 | -20,22 | 0 · +0 | 488 · -857 |
| 2026-03 | 1401 | 54 | 53 | -2,1 | -7,5 | -5,1 | +3,4 | -105,03 | -21,01 | 0 · +0 | 640 · -930 |
| 2026-04 | 1368 | 48 | 45 | -3,7 | -9,4 | -6,9 | +1,8 | -128,03 | -25,52 | 0 · +0 | 718 · -981 |
| 2026-05 | 1369 | 49 | 47 | -3,0 | -8,6 | -6,1 | +2,4 | -117,29 | -23,51 | 0 · +0 | 701 · -946 |
| 2026-06 | 1196 | 57 | 55 | -3,1 | -8,4 | -6,0 | +0,9 | -100,70 | -20,14 | 0 · +0 | 519 · -859 |
| 2026-07 | 1570 | 51 | 49 | -3,5 | -9,0 | -6,6 | +1,8 | -141,95 | -28,31 | 0 · +0 | 767 · -1124 |
| 2026-08 | 1280 | 49 | 47 | -4,8 | -10,4 | -7,9 | -0,5 | -133,43 | -26,69 | 0 · +0 | 650 · -991 |
| 2026-09 | 1224 | 58 | 57 | -1,8 | -7,1 | -4,7 | +2,9 | -86,56 | -17,31 | 0 · +0 | 508 · -820 |
| 2026-10 | 1291 | 54 | 53 | -2,9 | -8,3 | -5,9 | +1,2 | -106,81 | -21,36 | 0 · +0 | 594 · -910 |
| 2026-11 | 1328 | 54 | 53 | -2,7 | -8,2 | -5,8 | +1,6 | -108,34 | -21,67 | 0 · +0 | 607 · -925 |
| 2026-12 | 172 | 64 | 63 | -3,3 | -8,4 | -6,1 | +1,8 | -14,45 | -2,89 | 0 · +0 | 62 · -132 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 3 / 19 k$; o -2: 1 / 5 / 28 k$; o 0: 1 / 6 / 34 k$; o 2: 1 / 7 / 37 k$; o 5: 1 / 7 / 41 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 2 / 9 k$.

**L30|U50|M · pick B->A Z10 o5 S- t30** — n 14623, win 27 %, take 24 %, gross -2,9, net F0 -9,2 (F1 -8,5, F2 -6,4, F3 -4,2; stop / time at the 250-ms worst print -9,3), placebo -10,6, Δpl +1,4 [+1,1; +1,8]; months + 0 of 13, monthly mean / sd -102,95 / +44,84 %, max days to a new high 358, worst trade -934,8 bps, max losses in a row 62, max stops in a row 0, R:R +0,60; **stops 0 · +0 $**; **small losses 10617 · -8655 $** (500 $ per trade); max concurrent 6; within 1 min of a BTC event 8 %; top-3 coins TRXUSDT -335, AKEUSDT -678, RAVEUSDT -868 bps.

| month | n | win % | take % | gross | net F0 | net F2 | Δpl | % F0 | K5 % | stops n · $ | small n · $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-01 | 1284 | 28 | 25 | -3,4 | -9,6 | -6,9 | +0,6 | -123,63 | -24,73 | 0 · +0 | 918 · -797 |
| 2026-02 | 1140 | 30 | 26 | -2,8 | -9,0 | -6,3 | +1,3 | -102,98 | -20,60 | 0 · +0 | 801 · -683 |
| 2026-03 | 1401 | 28 | 25 | -2,7 | -8,9 | -6,2 | +2,2 | -125,03 | -25,01 | 0 · +0 | 1002 · -821 |
| 2026-04 | 1368 | 22 | 19 | -3,4 | -9,8 | -7,0 | +1,7 | -134,73 | -26,95 | 0 · +0 | 1065 · -820 |
| 2026-05 | 1369 | 23 | 20 | -3,5 | -9,8 | -7,1 | +1,4 | -134,84 | -26,76 | 0 · +0 | 1048 · -834 |
| 2026-06 | 1196 | 30 | 27 | -3,1 | -9,3 | -6,6 | +0,7 | -111,58 | -22,32 | 0 · +0 | 839 · -734 |
| 2026-07 | 1570 | 27 | 24 | -2,6 | -8,9 | -6,2 | +1,8 | -140,13 | -27,96 | 0 · +0 | 1142 · -904 |
| 2026-08 | 1280 | 24 | 21 | -4,2 | -10,5 | -7,7 | -0,1 | -134,74 | -26,95 | 0 · +0 | 977 · -820 |
| 2026-09 | 1224 | 30 | 27 | -1,9 | -8,1 | -5,4 | +2,5 | -99,47 | -19,89 | 0 · +0 | 852 · -684 |
| 2026-10 | 1291 | 29 | 25 | -1,7 | -8,0 | -5,3 | +2,0 | -103,24 | -20,65 | 0 · +0 | 919 · -699 |
| 2026-11 | 1328 | 28 | 25 | -2,3 | -8,6 | -5,9 | +1,7 | -114,29 | -22,86 | 0 · +0 | 950 · -756 |
| 2026-12 | 172 | 40 | 35 | -2,0 | -7,9 | -5,3 | +1,8 | -13,62 | -2,72 | 0 · +0 | 104 · -103 |

Exit capacity, $ traded ≥ 1 tick through the take limit in the 1 s after the first through print (p10 / p25 / median): o -5: 1 / 3 / 19 k$; o -2: 1 / 5 / 28 k$; o 0: 1 / 6 / 34 k$; o 2: 1 / 7 / 37 k$; o 5: 1 / 7 / 41 k$. Entry proxy (own-side aggressor $ within + 2 bps in 1 s, p25 / median): 2 / 9 k$.

### Reach: P(take at the level, o 0) real vs matched placebo — E5, U50, no stop

| def | Z | τ s | era | n | take % real | take % placebo | gross | net F0 | Δpl |
|---|---|---|---|---|---|---|---|---|---|
| X24 | 10 | 60 | A | 12057 | 51 | 41 | -4,0 | -12,4 | +0,2 |
| X24 | 10 | 60 | B | 9412 | 51 | 42 | -3,1 | -11,6 | +0,7 |
| X24 | 10 | 300 | A | 12057 | 68 | 63 | -4,0 | -11,9 | +0,6 |
| X24 | 10 | 300 | B | 9412 | 68 | 65 | -3,6 | -11,5 | +0,5 |
| X24 | 20 | 60 | A | 14612 | 31 | 24 | -4,9 | -14,0 | -0,6 |
| X24 | 20 | 60 | B | 11304 | 31 | 25 | -4,3 | -13,4 | -0,3 |
| X24 | 20 | 300 | A | 14612 | 50 | 45 | -5,2 | -13,8 | -0,5 |
| X24 | 20 | 300 | B | 11304 | 50 | 47 | -4,6 | -13,1 | -0,4 |
| X24 | 30 | 60 | A | 15958 | 20 | 15 | -5,2 | -14,6 | -0,9 |
| X24 | 30 | 60 | B | 12265 | 20 | 16 | -5,4 | -14,8 | -1,3 |
| X24 | 30 | 300 | A | 15958 | 36 | 33 | -5,6 | -14,5 | -1,2 |
| X24 | 30 | 300 | B | 12265 | 37 | 35 | -5,2 | -14,1 | -0,5 |
| X24 | 50 | 60 | A | 17983 | 10 | 7 | -5,5 | -15,2 | -1,1 |
| X24 | 50 | 60 | B | 13813 | 10 | 8 | -5,8 | -15,5 | -1,5 |
| X24 | 50 | 300 | A | 17983 | 21 | 19 | -5,8 | -15,2 | -1,0 |
| X24 | 50 | 300 | B | 13813 | 21 | 20 | -6,1 | -15,5 | -1,5 |
| X168 | 10 | 60 | A | 1627 | 64 | 47 | -4,3 | -12,4 | +1,2 |
| X168 | 10 | 60 | B | 1260 | 65 | 49 | -4,8 | -12,8 | +1,3 |
| X168 | 10 | 300 | A | 1627 | 77 | 67 | -4,5 | -12,2 | +1,7 |
| X168 | 10 | 300 | B | 1260 | 76 | 69 | -6,1 | -13,8 | -0,1 |
| X168 | 20 | 60 | A | 1957 | 46 | 31 | -5,6 | -14,3 | +0,7 |
| X168 | 20 | 60 | B | 1501 | 46 | 33 | -7,0 | -15,6 | -0,8 |
| X168 | 20 | 300 | A | 1957 | 63 | 51 | -5,2 | -13,3 | +2,1 |
| X168 | 20 | 300 | B | 1501 | 62 | 54 | -9,0 | -17,1 | -2,9 |
| X168 | 30 | 60 | A | 2095 | 35 | 23 | -6,7 | -15,7 | -0,1 |
| X168 | 30 | 60 | B | 1613 | 35 | 24 | -7,8 | -16,7 | -1,1 |
| X168 | 30 | 300 | A | 2095 | 52 | 42 | -5,5 | -14,0 | +1,1 |
| X168 | 30 | 300 | B | 1613 | 52 | 44 | -8,5 | -16,9 | -0,8 |
| X168 | 50 | 60 | A | 2259 | 20 | 13 | -7,8 | -17,2 | -0,7 |
| X168 | 50 | 60 | B | 1772 | 22 | 14 | -8,8 | -18,2 | -2,1 |
| X168 | 50 | 300 | A | 2259 | 35 | 27 | -7,1 | -16,1 | +0,3 |
| X168 | 50 | 300 | B | 1772 | 36 | 30 | -9,0 | -17,9 | -2,1 |
| L30 | 10 | 60 | A | 8387 | 42 | 37 | -3,3 | -12,1 | +0,4 |
| L30 | 10 | 60 | B | 7630 | 41 | 38 | -3,2 | -11,9 | -0,1 |
| L30 | 10 | 300 | A | 8387 | 62 | 60 | -3,7 | -11,9 | +0,4 |
| L30 | 10 | 300 | B | 7630 | 62 | 62 | -3,7 | -11,8 | -0,2 |
| L30 | 20 | 60 | A | 9390 | 22 | 20 | -4,0 | -13,3 | -0,4 |
| L30 | 20 | 60 | B | 8299 | 21 | 21 | -3,2 | -12,6 | -0,1 |
| L30 | 20 | 300 | A | 9390 | 41 | 42 | -4,6 | -13,3 | -0,5 |
| L30 | 20 | 300 | B | 8299 | 41 | 43 | -4,3 | -13,1 | -1,0 |
| L30 | 30 | 60 | A | 9660 | 12 | 12 | -4,0 | -13,6 | -0,4 |
| L30 | 30 | 60 | B | 8499 | 12 | 12 | -3,2 | -12,8 | -0,2 |
| L30 | 30 | 300 | A | 9660 | 27 | 29 | -4,8 | -14,0 | -0,9 |
| L30 | 30 | 300 | B | 8499 | 27 | 30 | -4,1 | -13,3 | -0,6 |
| L30 | 50 | 60 | A | 9725 | 5 | 5 | -3,7 | -13,6 | +0,1 |
| L30 | 50 | 60 | B | 8569 | 5 | 6 | -2,8 | -12,7 | +0,5 |
| L30 | 50 | 300 | A | 9725 | 12 | 16 | -4,5 | -14,2 | -0,4 |
| L30 | 50 | 300 | B | 8569 | 13 | 16 | -3,4 | -13,0 | +0,2 |

### Scaling by count (E5 trades)

| def · univ · Z | events / month | coins / month | per coin-month |
|---|---|---|---|
| L30|U100|Z10 | 291 | 8 | 37.6 |
| L30|U100|Z20 | 303 | 8 | 38.7 |
| L30|U100|Z30 | 307 | 8 | 39.1 |
| L30|U100|Z50 | 306 | 8 | 39.1 |
| L30|U50|Z10 | 1449 | 36 | 39.8 |
| L30|U50|Z20 | 1516 | 37 | 41.2 |
| L30|U50|Z30 | 1533 | 37 | 41.6 |
| L30|U50|Z50 | 1532 | 37 | 41.6 |
| X168|U100|Z10 | 279 | 45 | 6.2 |
| X168|U100|Z20 | 294 | 46 | 6.4 |
| X168|U100|Z30 | 301 | 46 | 6.5 |
| X168|U100|Z50 | 314 | 46 | 6.8 |
| X168|U50|Z10 | 286 | 48 | 5.9 |
| X168|U50|Z20 | 300 | 49 | 6.2 |
| X168|U50|Z30 | 306 | 49 | 6.3 |
| X168|U50|Z50 | 320 | 49 | 6.6 |
| X24|U100|Z10 | 1843 | 46 | 40.5 |
| X24|U100|Z20 | 1996 | 46 | 43.5 |
| X24|U100|Z30 | 2105 | 46 | 45.7 |
| X24|U100|Z50 | 2299 | 46 | 49.7 |
| X24|U50|Z10 | 1951 | 48 | 40.3 |
| X24|U50|Z20 | 2129 | 49 | 43.7 |
| X24|U50|Z30 | 2251 | 49 | 46.2 |
| X24|U50|Z50 | 2483 | 49 | 50.9 |
