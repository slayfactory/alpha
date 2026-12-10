# TK-979 event pass — read (read_ev.py): rows E1–E4 × triggers T0–T3

**Period correction (critic review 15 E2, Chronicle L-898):** the event records end on 25.11.2026 (last burst 25.11 03:42 GMT+4; the minute-bar store ends 24.11.2026 UTC) — the read period is 01.07 – 25.11.2026, 148 days with bursts, 5 calendar months, not «01.07 – 06.12.2026, 159 days» as the earlier text of L-895 / L-896 / L-897 said. Numbers unchanged (nothing exists after 25.11); the day-cluster bootstrap drew from 159 day slots, 11 of them empty — not re-run. Labels below are corrected in place.

Source `/data/tk979/ev`: coins 592; read period 01.07 – 25.11.2026 GMT+4 (burst time t0; 148 days with bursts, 5 months), earlier = context. Fresh = not a TK-977 coin-day. Money 2 500 $ a trade, VIP 3: taker 3,5 / maker 1,4 bps. Print = gross − fees (taker in for EVERY row: the IOC limit of E3 / E4 lifts the resting order, review 10 X1; maker take; taker market exits); book = minus the G1 bias of the same latency by event type (entry bias on taker entries only, exit bias on market exits; W5 floors 100 moments / 20 coin-days) — measured. One position per coin inside each cell's own stream (M6). Intervals: day-cluster bootstrap (calendar day GMT+4), 2000 draws; shift null 1000 draws.
Readings of the spec (stated, not assumed): T3 needs ≥ 3 finished E1 4-ms trades of the coin · side inside 60 min (exit < t0 − 4 ms) — fewer → off; the race-cell outcome of a paper trade counts as «paid» at t0 only if its race cell resolved at fill + race_t < t0 − 4 ms (and the trade exit < t0 − 4 ms; a cell that resolves later is not known at t0 → not paid; review 10 X2); an episode = a run of consecutive T-on bursts of one coin · side with gaps ≤ 15 min; the null statistic is on the print model; «кандидат» needs print AND book Σ > 0 with the lower bound > 0 on both, W5 floors, adjusted shift-null p < 0,05, Σ > 0 without the best episode / coin / day on both models, the last 3 months > 0; «кандидат (гонка)» when the 50-ms row of the same cell is not above zero on both models; E3 / E4 never above «лид (fill model)» (K1: the tape fill is a model; the truth-fill check on TK-956 book days is not part of this reader).
T3 gate (reviews 9 / 10): 972505 burst queries, 220025 with ≥ 3 finished trades; 660075 trades used, 0 with exit ≥ t0 − 4 ms (or older than 60 min / another coin · side / a paid cell resolved ≥ t0 − 4 ms) — asserted for every query; 48221 used trades reached the race cell but resolved only at / after t0 − 4 ms (read as not paid); brute-force re-computation of 400 sampled queries: 0 mismatches.

## 0. Verdicts

**(1) E1 / E2 «taker after the eaten burst», 4 ms: не работает (every E1 / E2 cell ≤ 0 on both fill models; the race from the fill is not above the pool) · scope: absolute X* = 12 500 $, tape fills + G1 book bias, the read period 01.07 – 25.11.2026; a coin-relative X, the opposite direction, other stop widths, Bybit tape not tested; wording (review 13): «thresholds with a story» — event-shaped, but no forced payer is observed and the wall itself is never seen**

**(2) E3 / E4 «entry into the wall» (IOC at P* after the half trigger): не ясно (fill model: the tape fill selects by later flow (K1); the race from the fill is above the base, Δ +7.5 [+4.8; +10.0] of 100, about the size the fill selection produces; money ≤ 0 on both fill models with both filed exits; most IOC orders unfilled, see § 0b) — not closed; wording (review 13): «event in design, not evaluable on the tape»**

E3 / E4 IOC orders unfilled (kind −4, read period): 36956 of 41529 half-trigger records — the trades are the filled ones only.

**(3) H-368: не решено: the branch «after the wall is eaten» is closed on the tape; the branch «into / before the wall» is open — it needs book-truth fills (book run) and the head starts.** Every line below is «найдено на этих данных» unless it carries its own gate.

M1 family null (min-p over the 12 T1–T3 cells at 4 ms, shift 1000 draws): best cell E2 × T3 (own p 0.364; 347 episodes on 96 coins — K8 met), family p = **0.980** (≥ 0,05); a cell is judged by its own adjusted p — a screen only: the day-bootstrap bound carries the variance, so every shift p is read beside the Σ [95 %] bounds (critic review 10). Shift offsets: F: 264 of 612 shift groups (coin · side) have an offset moving every label ≥ 6 h, 234 use the largest-move fallback, 114 have one burst (no shift possible); H: 338 of 733 shift groups (coin · side) have an offset moving every label ≥ 6 h, 317 use the largest-move fallback, 78 have one burst (no shift possible).

| cell (4 ms, read period) | reading | trades | Σ net $ print | Σ net $ book | Σ $ print [95 %] | Σ $ book [95 %] | episodes · coins | own shift p | adjusted p (M1) — a screen: the day-bootstrap bound carries the variance |
|---|---|---|---|---|---|---|---|---|---|
| E1 × T0 | base only (T0, K3) | 11706 | -79,859 | -46,649 | [-89,086; -71,494] | [-66,291; -26,547] | 7498 · 346 | — | — |
| E1 × T1 | ≤ 0 on both fill models (K7: absolute X* = 12 500 $ only) | 9991 | -71,974 | -43,652 | [-80,133; -63,866] | [-60,438; -25,865] | 6770 · 335 | 0.999 | 1.000 |
| E1 × T2 | ≤ 0 on both fill models (K7: absolute X* = 12 500 $ only) | 4860 | -38,047 | -24,240 | [-43,824; -32,277] | [-33,857; -14,807] | 3230 · 338 | 1.000 | 1.000 |
| E1 × T3 | ≤ 0 on both fill models (K7: absolute X* = 12 500 $ only) | 471 | -2,789 | -1,454 | [-3,702; -1,691] | [-2,548; -218] | 346 · 96 | 0.478 | 0.996 |
| E2 × T0 | base only (T0, K3) | 11905 | -73,970 | -41,332 | [-80,966; -66,853] | [-61,760; -19,948] | 7518 · 346 | — | — |
| E2 × T1 | ≤ 0 on both fill models (K7: absolute X* = 12 500 $ only) | 10101 | -65,825 | -38,133 | [-73,058; -59,374] | [-55,570; -19,868] | 6780 · 335 | 1.000 | 1.000 |
| E2 × T2 | ≤ 0 on both fill models (K7: absolute X* = 12 500 $ only) | 4922 | -36,834 | -23,340 | [-42,208; -31,910] | [-32,756; -14,405] | 3234 · 338 | 1.000 | 1.000 |
| E2 × T3 | ≤ 0 on both fill models (K7: absolute X* = 12 500 $ only) | 477 | -2,269 | -961 | [-2,941; -1,598] | [-1,943; -12] | 347 · 96 | 0.364 | 0.980 |
| E3 × T0 | base only (T0, K3) | 3547 | -13,994 | -15,887 | [-17,161; -10,883] | [-20,545; -11,619] | 2665 · 277 | — | — |
| E3 × T1 | ≤ 0 on both fill models (K7: absolute X* = 12 500 $ only) | 3074 | -12,262 | -13,906 | [-15,085; -9,452] | [-17,840; -10,224] | 2455 · 266 | 0.776 | 1.000 |
| E3 × T2 | ≤ 0 on both fill models (K7: absolute X* = 12 500 $ only) | 1604 | -7,551 | -8,401 | [-9,995; -5,123] | [-11,240; -5,655] | 1193 · 264 | 1.000 | 1.000 |
| E3 × T3 | ≤ 0 on both fill models (K7: absolute X* = 12 500 $ only) | 183 | -896 | -996 | [-1,434; -349] | [-1,580; -428] | 157 · 63 | 0.993 | 1.000 |
| E4 × T0 | base only (T0, K3) | 3638 | -11,446 | -13,964 | [-14,439; -8,630] | [-18,883; -9,507] | 2666 · 277 | — | — |
| E4 × T1 | ≤ 0 on both fill models (K7: absolute X* = 12 500 $ only) | 3142 | -10,375 | -12,550 | [-12,906; -7,978] | [-17,062; -8,588] | 2456 · 266 | 0.980 | 1.000 |
| E4 × T2 | ≤ 0 on both fill models (K7: absolute X* = 12 500 $ only) | 1654 | -6,440 | -7,585 | [-8,616; -4,036] | [-10,675; -4,829] | 1194 · 264 | 1.000 | 1.000 |
| E4 × T3 | ≤ 0 on both fill models (K7: absolute X* = 12 500 $ only) | 186 | -952 | -1,081 | [-1,469; -422] | [-1,646; -532] | 157 · 63 | 0.998 | 1.000 |


**Race table from the fill against the same coin's pool moments (M7; of 100 reaching +0,5 N before −0,5 N, coin-mix weighted, day-bootstrap):**

- E1 / E2 bursts (taker 4 ms) · T0 every burst — vs pool (no burst): burst 45.5 − pool 47.2 = Δ -1.7 [-3.3; -0.2] of 100 (n 14223 / 133139) → **not above the pool**
- E1 / E2 bursts (taker 4 ms) · T1 разгон (t1 ≥ 1 N) — vs pool (no burst): burst 45.1 − pool 47.2 = Δ -2.1 [-3.9; -0.8] of 100 (n 12065 / 133139) → **not above the pool**
- E1 / E2 bursts (taker 4 ms) · T2 толпа (t2 ≥ 5) — vs pool (no burst): burst 44.7 − pool 46.4 = Δ -1.7 [-4.1; +0.3] of 100 (n 5966 / 133139) → **not above the pool**
- E1 / E2 bursts (taker 4 ms) · T3 табло (≥ 2 of 3 paid) — vs pool (no burst): burst 44.8 − pool 48.5 = Δ -3.7 [-8.8; +1.4] of 100 (n 632 / 133139) → **проверка слепа** (half-width 5.1 > 5)
- E3 / E4 bursts (IOC at P*; not like-for-like — a different entry) · T0 every burst — vs pool (no burst): burst 54.5 − pool 46.9 = Δ +7.5 [+4.8; +10.0] of 100 (n 4572 / 133139) → **above the pool**
- E3 / E4 bursts (IOC at P*; not like-for-like — a different entry) · T1 разгон (t1 ≥ 1 N) — vs pool (no burst): burst 54.5 − pool 47.0 = Δ +7.5 [+4.4; +10.1] of 100 (n 3976 / 133139) → **above the pool**
- E3 / E4 bursts (IOC at P*; not like-for-like — a different entry) · T2 толпа (t2 ≥ 5) — vs pool (no burst): burst 52.7 − pool 45.9 = Δ +6.8 [+2.7; +10.9] of 100 (n 2198 / 133139) → **above the pool**
- E3 / E4 bursts (IOC at P*; not like-for-like — a different entry) · T3 табло (≥ 2 of 3 paid) — vs pool (no burst): burst 44.0 − pool 48.0 = Δ -4.0 [-10.9; +3.7] of 100 (n 259 / 133139) → **проверка слепа** (half-width 7.3 > 5)

**Review 12 F2 — E1 / E2 bursts (T0, taker 4 ms) minus the pool moments of the same coins in ALL 9 race cells (of 100: Δ of «+a before −b» [95 %], coin-mix weighted, day-bootstrap):**

| a \ b | b 0,25 N | b 0,5 N | b 1 N |
|---|---|---|---|
| +0.25 N | -4.6 [-6.0; -3.3] | -2.9 [-4.5; -1.6] | -1.5 [-2.8; -0.2] |
| +0.5 N | -2.6 [-3.9; -1.5] | -1.7 [-3.4; -0.3] | -0.4 [-2.0; +1.1] |
| +1 N | -2.2 [-3.4; -1.2] | -2.1 [-3.7; -0.7] | -1.1 [-2.7; +0.3] |

Largest Δ over the 9 cells: **-0.4 [-2.0; +1.1]** at +0.5 N before −1 N; cells with a lower bound > 0: 0 of 9.

K9 (by rule): cells ≤ 0 on both fill models while the race table from the fill is above the pool → «выходы плохие, не "идеи нет"»: E3 × T0, E3 × T1, E3 × T2, E4 × T0, E4 × T1, E4 × T2 — K1 caveat: the tape fill of the IOC is selected by the later flow and a race edge of this size at ±0,5 N is about the size of the fill selection (and about two taker fees at face value), so «выходы плохие» is a reading, not a finding
K7: any negative verdict above is for «absolute X* = 12 500 $ only; a coin-relative X not tested».

## 0b. Lost events — a selection by LATER ACTIVITY (critic reviews 9 / 10)

An event is lost when its tape ends before entry + 30 min + 5 s (`short`, kind −2), when no own-side print follows the entry (`noentry`, kind −3), or when a record has no exit-side print after the exit trigger (kind −1): all three need the coin to keep trading afterwards, so the surviving trades are conditioned on later activity. Since ev.py @ b5f56ce2c the lost events are records, so the share is exact: kind −1 / −2 / −3 records over all records of the row. E3 / E4 unfilled (kind −4) is a fill outcome of the IOC, shown apart (counted in the bound row, never closed). Shares are given over ALL days and over the read period; a row above 1 % in either gets a bound row.

| event type | latency | row | records of the row (all days / period) | kind −1 n (period) | short −2 n (period) | noentry −3 n (period) | unfilled −4 n (period) | lost share % all / period | > 1 % |
|---|---|---|---|---|---|---|---|---|---|
| tape burst, full trigger X* (E1 / E2) | 4 ms | E1 | 78544 / 14224 | 0 (0) | 2 (1) | 0 (0) | 0 (0) | 0.00 / 0.01 | no |
| tape burst, full trigger X* (E1 / E2) | 4 ms | E2 | 78544 / 14224 | 0 (0) | 2 (1) | 0 (0) | 0 (0) | 0.00 / 0.01 | no |
| tape burst, full trigger X* (E1 / E2) | 50 ms | E1 | 78544 / 14224 | 0 (0) | 2 (1) | 0 (0) | 0 (0) | 0.00 / 0.01 | no |
| tape burst, full trigger X* (E1 / E2) | 50 ms | E2 | 78544 / 14224 | 0 (0) | 2 (1) | 0 (0) | 0 (0) | 0.00 / 0.01 | no |
| tape burst, full trigger X* (E1 / E2) | 250 ms | E1 | 78544 / 14224 | 0 (0) | 2 (1) | 0 (0) | 0 (0) | 0.00 / 0.01 | no |
| tape burst, full trigger X* (E1 / E2) | 250 ms | E2 | 78544 / 14224 | 0 (0) | 2 (1) | 0 (0) | 0 (0) | 0.00 / 0.01 | no |
| tape burst, half trigger (E3 / E4) | 4 ms | E3 | 204519 / 41529 | 0 (0) | 1 (1) | 0 (0) | 171542 (36956) | 0.00 / 0.00 | no |
| tape burst, half trigger (E3 / E4) | 4 ms | E4 | 204519 / 41529 | 0 (0) | 1 (1) | 0 (0) | 171542 (36956) | 0.00 / 0.00 | no |
| pool moment (E1 / E2 base) | 4 ms | E1 | 532354 / 139555 | 1 (0) | 215 (83) | 0 (0) | 0 (0) | 0.04 / 0.06 | no |
| pool moment (E1 / E2 base) | 4 ms | E2 | 532354 / 139555 | 0 (0) | 215 (83) | 0 (0) | 0 (0) | 0.04 / 0.06 | no |

Engine losses before the evaluation (counts, all days): {"2:outzone": 764477, "2:jump": 80477, "2:short:4": 215, "1:short:4": 2, "1:short:50": 2, "1:short:250": 2, "1:short:e3": 1, "2:tick": 8}.

## 1. The 16 cells (read period, 4 ms) — money lines, per fill model

Wins = net > 0; stops = the stop rule (net ≤ 0); small minuses = flow / stall / 30-min exits with net ≤ 0; other = the rest (so the lines add to Σ). Win rate needed = L / (W + L) with W the mean win and L the mean non-win.

**E1 / E2 — full trigger, taker 4 ms — print fills**

| cell | trades | Σ net $ | wins n · $ (avg) | stops n · $ (avg) | small minuses n · $ | other minuses n · $ | win rate needed / actual % | top 1 % of trades, share of the win $ |
|---|---|---|---|---|---|---|---|---|
| E1 × T0 | 11706 | -79,859 | 1682 · +52,672 (+31.3) | 10024 · -132,532 (-13.2) | 0 · +0 | 0 · +0 | 30 / 14 | 42 % |
| E1 × T1 | 9991 | -71,974 | 1405 · +44,582 (+31.7) | 8586 · -116,555 (-13.6) | 0 · +0 | 0 · +0 | 30 / 14 | 42 % |
| E1 × T2 | 4860 | -38,047 | 723 · +23,871 (+33.0) | 4137 · -61,919 (-15.0) | 0 · +0 | 0 · +0 | 31 / 15 | 40 % |
| E1 × T3 | 471 | -2,789 | 66 · +1,683 (+25.5) | 405 · -4,473 (-11.0) | 0 · +0 | 0 · +0 | 30 / 14 | 35 % |
| E2 × T0 | 11905 | -73,970 | 2259 · +34,626 (+15.3) | 6959 · -95,425 (-13.7) | 2687 · -13,170 | 0 · +0 | 42 / 19 | 30 % |
| E2 × T1 | 10101 | -65,825 | 1885 · +30,255 (+16.1) | 6070 · -85,190 (-14.0) | 2146 · -10,890 | 0 · +0 | 42 / 19 | 30 % |
| E2 × T2 | 4922 | -36,834 | 910 · +14,784 (+16.2) | 2935 · -46,004 (-15.7) | 1077 · -5,615 | 0 · +0 | 44 / 18 | 30 % |
| E2 × T3 | 477 | -2,269 | 91 · +1,430 (+15.7) | 298 · -3,314 (-11.1) | 88 · -385 | 0 · +0 | 38 / 19 | 26 % |

**E1 / E2 — full trigger, taker 4 ms — book fills (G1)**

| cell | trades | Σ net $ | wins n · $ (avg) | stops n · $ (avg) | small minuses n · $ | other minuses n · $ | win rate needed / actual % | top 1 % of trades, share of the win $ |
|---|---|---|---|---|---|---|---|---|
| E1 × T0 | 11706 | -46,649 | 1682 · +58,401 (+34.7) | 10024 · -105,051 (-10.5) | 0 · +0 | 0 · +0 | 23 / 14 | 38 % |
| E1 × T1 | 9991 | -43,652 | 1405 · +49,365 (+35.1) | 8586 · -93,017 (-10.8) | 0 · +0 | 0 · +0 | 24 / 14 | 39 % |
| E1 × T2 | 4860 | -24,240 | 723 · +26,337 (+36.4) | 4137 · -50,577 (-12.2) | 0 · +0 | 0 · +0 | 25 / 15 | 37 % |
| E1 × T3 | 471 | -1,454 | 66 · +1,908 (+28.9) | 405 · -3,362 (-8.3) | 0 · +0 | 0 · +0 | 22 / 14 | 32 % |
| E2 × T0 | 11905 | -41,332 | 3155 · +41,940 (+13.3) | 6959 · -76,347 (-11.0) | 1791 · -6,925 | 0 · +0 | 42 / 27 | 26 % |
| E2 × T1 | 10101 | -38,133 | 2589 · +36,296 (+14.0) | 6070 · -68,549 (-11.3) | 1442 · -5,880 | 0 · +0 | 41 / 26 | 26 % |
| E2 × T2 | 4922 | -23,340 | 1257 · +17,729 (+14.1) | 2935 · -37,957 (-12.9) | 730 · -3,112 | 0 · +0 | 44 / 26 | 25 % |
| E2 × T3 | 477 | -961 | 121 · +1,718 (+14.2) | 298 · -2,497 (-8.4) | 58 · -182 | 0 · +0 | 35 / 25 | 22 % |

Bursts in the period: 14224; T-on bursts / not trades / skipped because a position of the cell was open (M6) / unfilled (E3 / E4) per cell:

| cell | T-on bursts | not trades (by record kind) | T-on trades skipped (position open, M6) | taken | take_fb trades n · Σ $ (M5) | episodes (opened / with trades) |
|---|---|---|---|---|---|---|
| E1 × T0 | 14224 | 1 (no exit print −1: 0, short −2: 1, noentry −3: 0) | 2517 | 11706 | 2019 (17 %) · -19,242 | 7519 / 7498 |
| E1 × T1 | 12066 | 1 (no exit print −1: 0, short −2: 1, noentry −3: 0) | 2074 | 9991 | 1816 (18 %) · -17,736 | 6781 / 6770 |
| E1 × T2 | 5966 | 0 (no exit print −1: 0, short −2: 0, noentry −3: 0) | 1106 | 4860 | 1341 (28 %) · -13,775 | 3234 / 3230 |
| E1 × T3 | 632 | 0 (no exit print −1: 0, short −2: 0, noentry −3: 0) | 161 | 471 | 119 (25 %) · -856 | 347 / 346 |
| E2 × T0 | 14224 | 1 (no exit print −1: 0, short −2: 1, noentry −3: 0) | 2318 | 11905 | — | 7519 / 7518 |
| E2 × T1 | 12066 | 1 (no exit print −1: 0, short −2: 1, noentry −3: 0) | 1964 | 10101 | — | 6781 / 6780 |
| E2 × T2 | 5966 | 0 (no exit print −1: 0, short −2: 0, noentry −3: 0) | 1044 | 4922 | — | 3234 / 3234 |
| E2 × T3 | 632 | 0 (no exit print −1: 0, short −2: 0, noentry −3: 0) | 155 | 477 | — | 347 / 347 |

**МПП (owner 10.12: the alpha apart from the exit rule; gross bps from the fill, Σ in $ at 2 500 $) — until the exit and until the idea is cancelled**

| cell | МПП until exit: Σ $ · mean bps · best bps | of 100 saw ≥ +0,25 / 0,5 / 1 N | МПП until cancel: Σ $ · mean bps · best bps | of 100 saw ≥ +0,25 / 0,5 / 1 N | adverse move before the МПП, mean bps |
|---|---|---|---|---|---|
| E1 × T0 | +153,123 · +52.3 · +5496.7 | 36 / 18 / 7 | +273,528 · +93.5 · +9969.0 | 34 / 22 / 14 | -19.2 |
| E1 × T1 | +133,025 · +53.3 · +5496.7 | 36 / 18 / 7 | +235,093 · +94.1 · +9969.0 | 34 / 22 / 13 | -20.3 |
| E1 × T2 | +66,683 · +54.9 · +5496.7 | 36 / 18 / 7 | +122,315 · +100.7 · +9969.0 | 33 / 23 / 13 | -22.5 |
| E1 × T3 | +5,676 · +48.2 · +1821.6 | 34 / 16 / 6 | +9,669 · +82.1 · +2314.0 | 32 / 21 / 12 | -14.9 |
| E2 × T0 | +122,746 · +41.2 · +2650.6 | 29 / 15 / 6 | +275,090 · +92.4 · +9969.0 | 34 / 22 / 14 | -17.7 |
| E2 × T1 | +107,502 · +42.6 · +2650.6 | 30 / 16 / 7 | +234,239 · +92.8 · +9969.0 | 33 / 22 / 13 | -18.9 |
| E2 × T2 | +53,840 · +43.8 · +1405.7 | 29 / 16 / 6 | +120,855 · +98.2 · +9969.0 | 33 / 22 / 13 | -20.9 |
| E2 × T3 | +5,164 · +43.3 · +665.3 | 30 / 15 / 5 | +9,676 · +81.1 · +2314.0 | 32 / 21 / 11 | -13.6 |

**E3 / E4 — half trigger, IOC at P* (tape fill = «модель», K1) — print fills**

| cell | trades | Σ net $ | wins n · $ (avg) | stops n · $ (avg) | small minuses n · $ | other minuses n · $ | win rate needed / actual % | top 1 % of trades, share of the win $ |
|---|---|---|---|---|---|---|---|---|
| E3 × T0 | 3547 | -13,994 | 992 · +22,319 (+22.5) | 2288 · -34,112 (-14.9) | 267 · -2,201 | 0 · +0 | 39 / 28 | 18 % |
| E3 × T1 | 3074 | -12,262 | 852 · +19,661 (+23.1) | 2002 · -30,067 (-15.0) | 220 · -1,856 | 0 · +0 | 38 / 28 | 18 % |
| E3 × T2 | 1604 | -7,551 | 439 · +10,305 (+23.5) | 1024 · -16,648 (-16.3) | 141 · -1,209 | 0 · +0 | 40 / 27 | 18 % |
| E3 × T3 | 183 | -896 | 46 · +1,093 (+23.8) | 123 · -1,804 (-14.7) | 14 · -185 | 0 · +0 | 38 / 25 | 16 % |
| E4 × T0 | 3638 | -11,446 | 958 · +15,896 (+16.6) | 1232 · -20,007 (-16.2) | 1448 · -7,334 | 0 · +0 | 38 / 26 | 24 % |
| E4 × T1 | 3142 | -10,375 | 830 · +13,887 (+16.7) | 1129 · -18,206 (-16.1) | 1183 · -6,057 | 0 · +0 | 39 / 26 | 23 % |
| E4 × T2 | 1654 | -6,440 | 432 · +7,343 (+17.0) | 573 · -10,448 (-18.2) | 649 · -3,335 | 0 · +0 | 40 / 26 | 25 % |
| E4 × T3 | 186 | -952 | 37 · +596 (+16.1) | 68 · -1,068 (-15.7) | 81 · -480 | 0 · +0 | 39 / 20 | 28 % |

**E3 / E4 — half trigger, IOC at P* (tape fill = «модель», K1) — book fills (G1)**

| cell | trades | Σ net $ | wins n · $ (avg) | stops n · $ (avg) | small minuses n · $ | other minuses n · $ | win rate needed / actual % | top 1 % of trades, share of the win $ |
|---|---|---|---|---|---|---|---|---|
| E3 × T0 | 3547 | -15,887 | 986 · +22,196 (+22.5) | 2288 · -35,695 (-15.6) | 273 · -2,388 | 0 · +0 | 40 / 28 | 18 % |
| E3 × T1 | 3074 | -13,906 | 847 · +19,557 (+23.1) | 2002 · -31,452 (-15.7) | 225 · -2,011 | 0 · +0 | 39 / 28 | 18 % |
| E3 × T2 | 1604 | -8,401 | 435 · +10,263 (+23.6) | 1024 · -17,357 (-17.0) | 145 · -1,308 | 0 · +0 | 40 / 27 | 18 % |
| E3 × T3 | 183 | -996 | 46 · +1,089 (+23.7) | 123 · -1,890 (-15.4) | 14 · -195 | 0 · +0 | 39 / 25 | 15 % |
| E4 × T0 | 3638 | -13,964 | 879 · +15,260 (+17.4) | 1232 · -20,860 (-16.9) | 1527 · -8,364 | 0 · +0 | 38 / 24 | 25 % |
| E4 × T1 | 3142 | -12,550 | 757 · +13,337 (+17.6) | 1129 · -18,987 (-16.8) | 1256 · -6,900 | 0 · +0 | 38 / 24 | 24 % |
| E4 × T2 | 1654 | -7,585 | 396 · +7,056 (+17.8) | 573 · -10,844 (-18.9) | 685 · -3,797 | 0 · +0 | 40 / 24 | 26 % |
| E4 × T3 | 186 | -1,081 | 36 · +571 (+15.9) | 68 · -1,116 (-16.4) | 82 · -536 | 0 · +0 | 41 / 19 | 28 % |

Bursts in the period: 41529; T-on bursts / not trades / skipped because a position of the cell was open (M6) / unfilled (E3 / E4) per cell:

| cell | T-on bursts | not trades (by record kind) | T-on trades skipped (position open, M6) | taken | take_fb trades n · Σ $ (M5) | episodes (opened / with trades) |
|---|---|---|---|---|---|---|
| E3 × T0 | 41529 | 36957 (no exit print −1: 0, short −2: 1, noentry −3: 0, unfilled −4: 36956) | 1025 | 3547 | 578 (16 %) · -2,178 | 13392 / 2665 |
| E3 × T1 | 35039 | 31063 (no exit print −1: 0, short −2: 1, noentry −3: 0, unfilled −4: 31062) | 902 | 3074 | 531 (17 %) · -1,983 | 12700 / 2455 |
| E3 × T2 | 17682 | 15484 (no exit print −1: 0, short −2: 0, noentry −3: 0, unfilled −4: 15484) | 594 | 1604 | 357 (22 %) · -1,217 | 6017 / 1193 |
| E3 × T3 | 1559 | 1300 (no exit print −1: 0, short −2: 0, noentry −3: 0, unfilled −4: 1300) | 76 | 183 | 48 (26 %) · -205 | 430 / 157 |
| E4 × T0 | 41529 | 36957 (no exit print −1: 0, short −2: 1, noentry −3: 0, unfilled −4: 36956) | 934 | 3638 | — | 13392 / 2666 |
| E4 × T1 | 35039 | 31063 (no exit print −1: 0, short −2: 1, noentry −3: 0, unfilled −4: 31062) | 834 | 3142 | — | 12700 / 2456 |
| E4 × T2 | 17682 | 15484 (no exit print −1: 0, short −2: 0, noentry −3: 0, unfilled −4: 15484) | 544 | 1654 | — | 6017 / 1194 |
| E4 × T3 | 1559 | 1300 (no exit print −1: 0, short −2: 0, noentry −3: 0, unfilled −4: 1300) | 73 | 186 | — | 430 / 157 |

**МПП (owner 10.12: the alpha apart from the exit rule; gross bps from the fill, Σ in $ at 2 500 $) — until the exit and until the idea is cancelled**

| cell | МПП until exit: Σ $ · mean bps · best bps | of 100 saw ≥ +0,25 / 0,5 / 1 N | МПП until cancel: Σ $ · mean bps · best bps | of 100 saw ≥ +0,25 / 0,5 / 1 N | adverse move before the МПП, mean bps |
|---|---|---|---|---|---|
| E3 × T0 | +57,661 · +65.0 · +2044.9 | 54 / 27 / 8 | +141,664 · +159.8 · +9976.7 | 53 / 36 / 22 | -19.2 |
| E3 × T1 | +50,846 · +66.2 · +2044.9 | 55 / 27 / 9 | +122,601 · +159.5 · +9976.7 | 53 / 36 / 22 | -19.8 |
| E3 × T2 | +26,935 · +67.2 · +1441.7 | 53 / 27 / 8 | +64,717 · +161.4 · +9976.7 | 52 / 36 / 21 | -21.6 |
| E3 × T3 | +2,706 · +59.2 · +505.0 | 50 / 22 / 9 | +5,790 · +126.5 · +2263.4 | 50 / 30 / 20 | -19.9 |
| E4 × T0 | +54,671 · +60.1 · +1279.3 | 42 / 23 / 10 | +147,446 · +162.1 · +9976.7 | 53 / 37 / 22 | -16.3 |
| E4 × T1 | +48,144 · +61.3 · +1279.3 | 43 / 24 / 10 | +127,252 · +162.0 · +9976.7 | 53 / 37 / 22 | -17.0 |
| E4 × T2 | +25,603 · +61.9 · +1279.3 | 41 / 22 / 9 | +67,117 · +162.3 · +9976.7 | 52 / 36 / 22 | -18.5 |
| E4 × T3 | +2,548 · +54.8 · +665.3 | 41 / 19 / 6 | +5,984 · +128.7 · +2263.4 | 50 / 31 / 20 | -17.6 |

## 2. Owner wording — «из 100 сигналов: N до цели, N стоп, N мелкий минус» (print fills; the base rate beside)

N до цели = trades with net > 0; N стоп = the stop rule; N мелкий минус = flow / stall / 30-min exits with net ≤ 0 (the rest of the 100 = other minuses). Base = T0 of the same row and, for E1 / E2, the pool moments of the same coin with a taker 4-ms entry and the same exits (no burst in the last 10 s; every pool moment a sample, no one-position).

**pool rows E1 / E2: the stop is behind the decision print, not behind a wall.**

| cell | из 100 сигналов (T-on): до цели / стоп / мелкий минус | T0 base | pool base (E1 / E2) |
|---|---|---|---|
| E1 × T0 | 14 / 86 / 0 (n 11706) | 14 / 86 / 0 | 14 / 86 / 0 (n 133139) |
| E1 × T1 | 14 / 86 / 0 (n 9991) | 14 / 86 / 0 |  |
| E1 × T2 | 15 / 85 / 0 (n 4860) | 14 / 86 / 0 |  |
| E1 × T3 | 14 / 86 / 0 (n 471) | 14 / 86 / 0 |  |
| E2 × T0 | 19 / 58 / 23 (n 11905) | 19 / 58 / 23 | 16 / 38 / 46 (n 133139) |
| E2 × T1 | 19 / 60 / 21 (n 10101) | 19 / 58 / 23 |  |
| E2 × T2 | 18 / 60 / 22 (n 4922) | 19 / 58 / 23 |  |
| E2 × T3 | 19 / 62 / 18 (n 477) | 19 / 58 / 23 |  |
| E3 × T0 | 28 / 65 / 8 (n 3547) | 28 / 65 / 8 | — |
| E3 × T1 | 28 / 65 / 7 (n 3074) | 28 / 65 / 8 |  |
| E3 × T2 | 27 / 64 / 9 (n 1604) | 28 / 65 / 8 |  |
| E3 × T3 | 25 / 67 / 8 (n 183) | 28 / 65 / 8 |  |
| E4 × T0 | 26 / 34 / 40 (n 3638) | 26 / 34 / 40 | — |
| E4 × T1 | 26 / 36 / 38 (n 3142) | 26 / 34 / 40 |  |
| E4 × T2 | 26 / 35 / 39 (n 1654) | 26 / 34 / 40 |  |
| E4 × T3 | 20 / 37 / 44 (n 186) | 26 / 34 / 40 |  |

## 3. Gate table (4 ms, read period): in-episode Σ without the best episode / coin / day, in vs out, the last 3 months, the shift null

| cell | episodes · coins · months | Σ print (print / book): without the best episode | without the best coin | without the best day | in vs out inside the coin (of N coins with both, K better inside) | out-of-episode trades n · Σ $ (print) | last 3 months Σ $ print / book (n) | shift p · adj. p (a screen; the day-bootstrap bound carries the variance) · Σ − n_in·μ_out | capacity: T-on bursts / trades a month · Σ $ a month (book) |
|---|---|---|---|---|---|---|---|---|---|
| E1 × T0 | 7498 · 346 · 5 | -81,098 / -47,895 | -80,234 / -47,323 | -80,146 / -47,183 | of 0 coins with both, 0 better inside | 0 · +0 | -48,267 / -32,126 (5695) | — | 2723 / 2241 · -8,930 |
| E1 × T1 | 6770 · 335 · 5 | -73,213 / -44,897 | -72,377 / -44,330 | -72,338 / -44,210 | of 218 coins with both, 97 better inside | 1827 · -8,659 | -43,777 / -29,863 (4913) | 0.999 · 1.000 · -25,743 | 2310 / 1913 · -8,356 |
| E1 × T2 | 3230 · 338 · 5 | -39,286 / -25,485 | -39,023 / -25,325 | -38,522 / -24,868 | of 196 coins with both, 95 better inside | 6867 · -42,045 | -25,086 / -17,673 (2610) | 1.000 · 1.000 · -7,281 | 1142 / 930 · -4,640 |
| E1 × T3 | 346 · 96 · 5 | -3,119 / -1,787 | -3,106 / -1,785 | -3,110 / -1,780 | of 96 coins with both, 40 better inside | 11260 · -77,190 | -1,260 / -735 (184) | 0.478 · 0.996 · -68 | 121 / 90 · -278 |
| E2 × T0 | 7518 · 346 · 5 | -74,362 / -41,727 | -74,221 / -41,786 | -74,153 / -41,759 | of 0 coins with both, 0 better inside | 0 · +0 | -47,871 / -32,014 (5784) | — | 2723 / 2279 · -7,912 |
| E2 × T1 | 6780 · 335 · 5 | -66,217 / -38,528 | -65,988 / -38,491 | -66,029 / -38,562 | of 218 coins with both, 91 better inside | 1876 · -8,587 | -43,251 / -29,634 (4967) | 1.000 · 1.000 · -23,001 | 2310 / 1934 · -7,300 |
| E2 × T2 | 3234 · 338 · 5 | -37,093 / -23,602 | -36,963 / -23,497 | -36,936 / -23,506 | of 196 coins with both, 84 better inside | 7002 · -37,321 | -25,565 / -18,342 (2635) | 1.000 · 1.000 · -11,734 | 1142 / 942 · -4,468 |
| E2 × T3 | 347 · 96 · 5 | -2,371 / -1,069 | -2,319 / -1,045 | -2,371 / -1,069 | of 96 coins with both, 52 better inside | 11443 · -71,812 | -1,147 / -638 (186) | 0.364 · 0.980 · +231 | 121 / 91 · -184 |
| E3 × T0 | 2665 · 277 · 5 | -14,390 / -16,282 | -14,265 / -16,146 | -14,309 / -16,183 | of 0 coins with both, 0 better inside | 0 · +0 | -5,870 / -6,599 (1398) | — | 7950 / 679 · -3,041 |
| E3 × T1 | 2455 · 266 · 5 | -12,658 / -14,301 | -12,572 / -14,207 | -12,501 / -14,130 | of 135 coins with both, 61 better inside | 490 · -1,614 | -5,254 / -5,892 (1215) | 0.776 · 1.000 · -2,219 | 6708 / 588 · -2,662 |
| E3 × T2 | 1193 · 264 · 5 | -7,711 / -8,560 | -7,798 / -8,637 | -7,897 / -8,740 | of 134 coins with both, 60 better inside | 1949 · -6,412 | -3,772 / -4,157 (733) | 1.000 · 1.000 · -2,765 | 3385 / 307 · -1,608 |
| E3 × T3 | 157 · 63 · 5 | -985 / -1,084 | -985 / -1,084 | -985 / -1,084 | of 63 coins with both, 25 better inside | 3378 · -13,031 | -401 / -443 (77) | 0.993 · 1.000 · -297 | 298 / 35 · -191 |
| E4 × T0 | 2666 · 277 · 5 | -11,688 / -14,205 | -11,656 / -14,163 | -11,637 / -14,135 | of 0 coins with both, 0 better inside | 0 · +0 | -5,332 / -6,325 (1435) | — | 7950 / 696 · -2,673 |
| E4 × T1 | 2456 · 266 · 5 | -10,617 / -12,791 | -10,585 / -12,749 | -10,557 / -12,697 | of 135 coins with both, 59 better inside | 503 · -1,047 | -4,888 / -5,749 (1245) | 0.980 · 1.000 · -3,789 | 6708 / 601 · -2,402 |
| E4 × T2 | 1194 · 264 · 5 | -6,682 / -7,826 | -6,680 / -7,820 | -6,641 / -7,778 | of 134 coins with both, 62 better inside | 1990 · -5,032 | -3,601 / -4,121 (752) | 1.000 · 1.000 · -2,819 | 3385 / 317 · -1,452 |
| E4 × T3 | 157 · 63 · 5 | -1,073 / -1,200 | -1,017 / -1,138 | -1,073 / -1,200 | of 63 coins with both, 25 better inside | 3459 · -10,537 | -426 / -480 (78) | 0.998 · 1.000 · -408 | 298 / 36 · -207 |

## 4. Latency table E1 / E2 — the same events at taker 4 / 50 / 250 ms (read period; each (row, latency, trigger) stream sequenced on its own exits)

| cell | latency | trades | slip vs the decision print mean / median bps | Σ net $ print | Σ net $ book | Σ $ print [95 %] | Σ $ book [95 %] |
|---|---|---|---|---|---|---|---|
| E1 × T0 | 4 ms | 11706 | +16.8 / +6.7 | -79,859 | -46,649 | [-89,086; -71,494] | [-66,291; -26,547] |
| E1 × T0 | 50 ms | 11573 | +39.5 / +14.5 | -119,054 | -83,154 | [-129,896; -107,859] | [-103,421; -61,623] |
| E1 × T0 | 250 ms | 11523 | +45.4 / +18.2 | -137,790 | -81,688 | [-149,974; -125,480] | [-105,249; -57,527] |
| E1 × T1 | 4 ms | 9991 | +17.5 / +6.9 | -71,974 | -43,652 | [-80,133; -63,866] | [-60,438; -25,865] |
| E1 × T1 | 50 ms | 9870 | +41.8 / +15.1 | -107,066 | -76,431 | [-117,224; -97,128] | [-93,805; -58,507] |
| E1 × T1 | 250 ms | 9821 | +48.1 / +19.2 | -124,065 | -76,248 | [-135,699; -112,211] | [-95,921; -56,006] |
| E1 × T2 | 4 ms | 4860 | +18.9 / +7.2 | -38,047 | -24,240 | [-43,824; -32,277] | [-33,857; -14,807] |
| E1 × T2 | 50 ms | 4796 | +43.4 / +14.9 | -51,589 | -36,740 | [-58,551; -44,992] | [-46,631; -26,886] |
| E1 × T2 | 250 ms | 4774 | +49.7 / +19.0 | -60,426 | -37,184 | [-68,299; -52,892] | [-48,308; -25,798] |
| E1 × T3 | 4 ms | 471 | +11.7 / +5.3 | -2,789 | -1,454 | [-3,702; -1,691] | [-2,548; -218] |
| E1 × T3 | 50 ms | 462 | +34.0 / +11.7 | -4,806 | -3,374 | [-6,170; -3,350] | [-4,802; -1,894] |
| E1 × T3 | 250 ms | 464 | +40.7 / +15.5 | -6,005 | -3,746 | [-7,631; -4,355] | [-5,459; -2,021] |
| E2 × T0 | 4 ms | 11905 | +16.3 / +6.4 | -73,970 | -41,332 | [-80,966; -66,853] | [-61,760; -19,948] |
| E2 × T0 | 50 ms | 11797 | +38.1 / +13.8 | -110,334 | -72,960 | [-120,193; -101,216] | [-93,571; -51,521] |
| E2 × T0 | 250 ms | 11759 | +43.9 / +17.5 | -128,647 | -71,362 | [-138,835; -117,716] | [-94,455; -48,714] |
| E2 × T1 | 4 ms | 10101 | +17.0 / +6.7 | -65,825 | -38,133 | [-73,058; -59,374] | [-55,570; -19,868] |
| E2 × T1 | 50 ms | 10002 | +40.5 / +14.5 | -98,510 | -66,823 | [-107,118; -90,189] | [-84,311; -48,772] |
| E2 × T1 | 250 ms | 9967 | +46.7 / +18.5 | -114,942 | -66,386 | [-124,948; -105,478] | [-85,483; -46,975] |
| E2 × T2 | 4 ms | 4922 | +18.3 / +6.8 | -36,834 | -23,340 | [-42,208; -31,910] | [-32,756; -14,405] |
| E2 × T2 | 50 ms | 4869 | +41.9 / +14.2 | -50,132 | -34,707 | [-56,185; -44,419] | [-44,217; -24,717] |
| E2 × T2 | 250 ms | 4846 | +48.2 / +18.2 | -58,239 | -34,631 | [-65,146; -51,878] | [-45,111; -24,546] |
| E2 × T3 | 4 ms | 477 | +11.4 / +5.0 | -2,269 | -961 | [-2,941; -1,598] | [-1,943; -12] |
| E2 × T3 | 50 ms | 468 | +32.2 / +11.5 | -4,175 | -2,693 | [-5,174; -3,265] | [-3,856; -1,625] |
| E2 × T3 | 250 ms | 469 | +39.6 / +14.7 | -5,144 | -2,859 | [-6,308; -4,056] | [-4,180; -1,646] |

## 5. Race table from the fill (3 × 3, of 100: +a before −b / −b first / neither within 30 min) and the pool base, split by T on / off (M3)

**Pool moments of the same coins, taker 4 ms, no burst in the last 10 s (n 133139)** — pool rows E1 / E2: the stop is behind the decision print, not behind a wall. All:

| a \ b | b 0,25 N | b 0,5 N | b 1 N |
|---|---|---|---|
| +0.25 N | 45 / 55 / 0 | 62 / 38 / 0 | 76 / 24 / 0 |
| +0.5 N | 31 / 69 / 0 | 47 / 53 / 0 | 63 / 36 / 0 |
| +1 N | 19 / 81 / 0 | 32 / 68 / 0 | 48 / 51 / 1 |

Pool · T1 разгон (t1 ≥ 1 N) ON (n 100493):

| a \ b | b 0,25 N | b 0,5 N | b 1 N |
|---|---|---|---|
| +0.25 N | 45 / 55 / 0 | 62 / 38 / 0 | 76 / 24 / 0 |
| +0.5 N | 31 / 69 / 0 | 47 / 53 / 0 | 64 / 36 / 0 |
| +1 N | 19 / 81 / 0 | 32 / 68 / 0 | 48 / 51 / 1 |

Pool · T1 разгон (t1 ≥ 1 N) OFF (n 32646):

| a \ b | b 0,25 N | b 0,5 N | b 1 N |
|---|---|---|---|
| +0.25 N | 44 / 56 / 0 | 60 / 40 / 0 | 75 / 25 / 0 |
| +0.5 N | 30 / 70 / 0 | 46 / 54 / 0 | 62 / 37 / 1 |
| +1 N | 19 / 81 / 0 | 31 / 68 / 1 | 47 / 52 / 2 |

Pool · T2 толпа (t2 ≥ 5) ON (n 55657):

| a \ b | b 0,25 N | b 0,5 N | b 1 N |
|---|---|---|---|
| +0.25 N | 44 / 56 / 0 | 61 / 39 / 0 | 75 / 24 / 0 |
| +0.5 N | 30 / 70 / 0 | 46 / 54 / 0 | 63 / 37 / 1 |
| +1 N | 18 / 81 / 0 | 31 / 68 / 0 | 47 / 51 / 2 |

Pool · T2 толпа (t2 ≥ 5) OFF (n 77482):

| a \ b | b 0,25 N | b 0,5 N | b 1 N |
|---|---|---|---|
| +0.25 N | 45 / 55 / 0 | 62 / 38 / 0 | 76 / 24 / 0 |
| +0.5 N | 31 / 69 / 0 | 47 / 52 / 0 | 64 / 36 / 0 |
| +1 N | 20 / 80 / 0 | 33 / 67 / 0 | 48 / 51 / 1 |

Pool · T3 табло (≥ 2 of 3 paid) ON (n 1361):

| a \ b | b 0,25 N | b 0,5 N | b 1 N |
|---|---|---|---|
| +0.25 N | 46 / 54 / 0 | 64 / 36 / 0 | 78 / 22 / 0 |
| +0.5 N | 31 / 69 / 0 | 48 / 52 / 0 | 64 / 36 / 0 |
| +1 N | 20 / 80 / 0 | 34 / 66 / 0 | 50 / 50 / 0 |

Pool · T3 табло (≥ 2 of 3 paid) OFF (n 131778):

| a \ b | b 0,25 N | b 0,5 N | b 1 N |
|---|---|---|---|
| +0.25 N | 45 / 55 / 0 | 62 / 38 / 0 | 76 / 24 / 0 |
| +0.5 N | 31 / 69 / 0 | 47 / 53 / 0 | 63 / 36 / 0 |
| +1 N | 19 / 81 / 0 | 32 / 68 / 0 | 48 / 51 / 1 |

E1 / E2 bursts (taker 4 ms) · T0 every burst (n 14223):

| a \ b | b 0,25 N | b 0,5 N | b 1 N |
|---|---|---|---|
| +0.25 N | 40 / 60 / 0 | 59 / 41 / 0 | 75 / 25 / 0 |
| +0.5 N | 28 / 72 / 0 | 45 / 55 / 0 | 64 / 36 / 0 |
| +1 N | 17 / 83 / 0 | 30 / 70 / 0 | 48 / 52 / 0 |

E1 / E2 bursts (taker 4 ms) · T1 разгон (t1 ≥ 1 N) (n 12065):

| a \ b | b 0,25 N | b 0,5 N | b 1 N |
|---|---|---|---|
| +0.25 N | 40 / 60 / 0 | 58 / 42 / 0 | 74 / 26 / 0 |
| +0.5 N | 28 / 72 / 0 | 45 / 55 / 0 | 63 / 37 / 0 |
| +1 N | 17 / 83 / 0 | 30 / 70 / 0 | 47 / 53 / 0 |

M3: no race edge at T-on pool moments (+0.4 [-0.9; +1.6] of 100): the edge, if any, is not T alone (burst vs T-on pool -2.1 [-3.8; -0.7]).
- pool T-on minus pool T-off (a = b = 0,5 N): T-on pool 47.1 − T-off pool 46.7 = Δ +0.4 [-0.9; +1.6] of 100 (n 100493 / 32646) → **not above the pool**
- bursts T-on minus pool T-on: burst 45.1 − pool 47.1 = Δ -2.1 [-3.8; -0.7] of 100 (n 12065 / 100493) → **not above the pool**

E1 / E2 bursts (taker 4 ms) · T2 толпа (t2 ≥ 5) (n 5966):

| a \ b | b 0,25 N | b 0,5 N | b 1 N |
|---|---|---|---|
| +0.25 N | 39 / 61 / 0 | 58 / 42 / 0 | 74 / 26 / 0 |
| +0.5 N | 28 / 72 / 0 | 45 / 55 / 0 | 63 / 37 / 0 |
| +1 N | 17 / 83 / 0 | 29 / 71 / 0 | 46 / 53 / 0 |

M3: no race edge at T-on pool moments (-2.1 [-3.5; -0.1] of 100): the edge, if any, is not T alone (burst vs T-on pool -1.2 [-3.7; +0.8]).
- pool T-on minus pool T-off (a = b = 0,5 N): T-on pool 45.9 − T-off pool 47.9 = Δ -2.1 [-3.5; -0.1] of 100 (n 55657 / 77482) → **not above the pool**
- bursts T-on minus pool T-on: burst 44.7 − pool 45.9 = Δ -1.2 [-3.7; +0.8] of 100 (n 5966 / 55657) → **not above the pool**

E1 / E2 bursts (taker 4 ms) · T3 табло (≥ 2 of 3 paid) (n 632):

| a \ b | b 0,25 N | b 0,5 N | b 1 N |
|---|---|---|---|
| +0.25 N | 38 / 62 / 0 | 59 / 41 / 0 | 75 / 25 / 0 |
| +0.5 N | 26 / 74 / 0 | 45 / 55 / 0 | 63 / 37 / 0 |
| +1 N | 16 / 84 / 0 | 30 / 70 / 0 | 47 / 53 / 0 |

M3: no race edge at T-on pool moments (-0.3 [-5.2; +4.8] of 100): the edge, if any, is not T alone (burst vs T-on pool -7.2 [-14.2; +0.8]).
- pool T-on minus pool T-off (a = b = 0,5 N): T-on pool 47.9 − T-off pool 48.2 = Δ -0.3 [-5.2; +4.8] of 100 (n 1361 / 131778) → **not above the pool**
- bursts T-on minus pool T-on: burst 44.2 − pool 51.4 = Δ -7.2 [-14.2; +0.8] of 100 (n 632 / 1361) → **проверка слепа** (half-width 7.5 > 5)

E3 / E4 bursts (IOC at P*) · T0 every burst (n 4572):

| a \ b | b 0,25 N | b 0,5 N | b 1 N |
|---|---|---|---|
| +0.25 N | 53 / 47 / 0 | 70 / 30 / 0 | 82 / 18 / 0 |
| +0.5 N | 37 / 63 / 0 | 54 / 46 / 0 | 70 / 30 / 0 |
| +1 N | 22 / 78 / 0 | 36 / 64 / 0 | 52 / 48 / 0 |

E3 / E4 bursts (IOC at P*) · T1 разгон (t1 ≥ 1 N) (n 3976):

| a \ b | b 0,25 N | b 0,5 N | b 1 N |
|---|---|---|---|
| +0.25 N | 54 / 46 / 0 | 70 / 30 / 0 | 82 / 18 / 0 |
| +0.5 N | 37 / 63 / 0 | 55 / 45 / 0 | 70 / 30 / 0 |
| +1 N | 22 / 78 / 0 | 36 / 64 / 0 | 52 / 48 / 0 |

M3: no race edge at T-on pool moments (+0.4 [-0.8; +1.6] of 100): the edge, if any, is not T alone (burst vs T-on pool +7.6 [+4.4; +10.2]).
- pool T-on minus pool T-off (a = b = 0,5 N): T-on pool 47.1 − T-off pool 46.7 = Δ +0.4 [-0.8; +1.6] of 100 (n 100493 / 32646) → **not above the pool**
- bursts T-on minus pool T-on: burst 54.5 − pool 46.9 = Δ +7.6 [+4.4; +10.2] of 100 (n 3976 / 100493) → **above the pool**

E3 / E4 bursts (IOC at P*) · T2 толпа (t2 ≥ 5) (n 2198):

| a \ b | b 0,25 N | b 0,5 N | b 1 N |
|---|---|---|---|
| +0.25 N | 52 / 48 / 0 | 68 / 32 / 0 | 80 / 20 / 0 |
| +0.5 N | 36 / 64 / 0 | 53 / 47 / 0 | 69 / 31 / 0 |
| +1 N | 22 / 78 / 0 | 35 / 65 / 0 | 50 / 49 / 0 |

M3: no race edge at T-on pool moments (-2.1 [-3.5; -0.1] of 100): the edge, if any, is not T alone (burst vs T-on pool +7.1 [+3.0; +11.4]).
- pool T-on minus pool T-off (a = b = 0,5 N): T-on pool 45.9 − T-off pool 47.9 = Δ -2.1 [-3.5; -0.1] of 100 (n 55657 / 77482) → **not above the pool**
- bursts T-on minus pool T-on: burst 52.7 − pool 45.6 = Δ +7.1 [+3.0; +11.4] of 100 (n 2198 / 55657) → **above the pool**

E3 / E4 bursts (IOC at P*) · T3 табло (≥ 2 of 3 paid) (n 259):

| a \ b | b 0,25 N | b 0,5 N | b 1 N |
|---|---|---|---|
| +0.25 N | 48 / 52 / 0 | 63 / 37 / 0 | 78 / 22 / 0 |
| +0.5 N | 30 / 70 / 0 | 44 / 56 / 0 | 63 / 37 / 0 |
| +1 N | 20 / 80 / 0 | 32 / 68 / 0 | 48 / 52 / 0 |

M3: проверка слепа (pool T-on vs T-off half-width 5.0 > 5 of 100): T cannot be separated from the wall.
- pool T-on minus pool T-off (a = b = 0,5 N): T-on pool 47.9 − T-off pool 48.2 = Δ -0.3 [-5.3; +4.7] of 100 (n 1361 / 131778) → **проверка слепа** (half-width 5.0 > 5)
- bursts T-on minus pool T-on: burst 42.9 − pool 49.0 = Δ -6.2 [-15.1; +3.4] of 100 (n 259 / 1361) → **проверка слепа** (half-width 9.3 > 5)

## 6. Context — before 01.07.2026 (28.06.2025 – 30.06.2026; does not count, «найдено на этих данных»)

| cell | trades | Σ net $ print | Σ net $ book | episodes · coins |
|---|---|---|---|---|
| E1 × T0 | 43818 | -232,421 | -107,588 | 23363 · 534 |
| E1 × T1 | 37310 | -190,178 | -83,897 | 21333 · 527 |
| E1 × T2 | 18058 | -114,512 | -63,078 | 10237 · 531 |
| E1 × T3 | 2921 | -11,858 | -3,530 | 2046 · 289 |
| E2 × T0 | 45468 | -208,553 | -83,902 | 23420 · 534 |
| E2 × T1 | 38457 | -168,729 | -63,298 | 21366 · 527 |
| E2 × T2 | 18542 | -101,797 | -50,964 | 10258 · 531 |
| E2 × T3 | 2963 | -11,924 | -3,801 | 2047 · 289 |
| E3 × T0 | 16897 | -56,269 | -65,322 | 10814 · 498 |
| E3 × T1 | 14729 | -46,488 | -54,343 | 10276 · 487 |
| E3 × T2 | 7601 | -29,767 | -33,868 | 4979 · 487 |
| E3 × T3 | 1320 | -1,673 | -2,333 | 1135 · 227 |
| E4 × T0 | 17924 | -48,465 | -60,870 | 10814 · 498 |
| E4 × T1 | 15518 | -40,622 | -51,362 | 10280 · 487 |
| E4 × T2 | 8037 | -25,317 | -30,879 | 4980 · 487 |
| E4 × T3 | 1369 | -1,595 | -2,542 | 1137 · 227 |

Review 12 F3 — sign of the context period for the four every-burst rows (T0): E1 × T0: context -232,421 / -107,588 (print / book) vs read period -79,859 / -46,649; E2 × T0: context -208,553 / -83,902 (print / book) vs read period -73,970 / -41,332; E3 × T0: context -56,269 / -65,322 (print / book) vs read period -13,994 / -15,887; E4 × T0: context -48,465 / -60,870 (print / book) vs read period -11,446 / -13,964. Never positive on either fill model in the context period: not «было, сейчас нет».

## 7. Inside the coin — per coin, per coin × month, per coin × episode (read period, 4 ms; full tables in the csv beside this file)


### E1 × T0

Coins with Σ $ > 0: 59 of 346; Σ $ of the positive +3,562, of the negative -83,421. Coin × months with Σ $ > 0: 108 of 639.

| coin | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ | episodes | out-of-episode bursts n · trades · Σ $ |
|---|---|---|---|---|---|---|---|---|
| IRYSUSDT | 105 | +375 | +673 | 15 · +1,708 | 90 · -1,333 | 0 · +0 | 61 | 0 · 0 · +0 |
| GUAUSDT | 13 | +337 | +375 | 4 · +502 | 9 · -165 | 0 · +0 | 13 | 0 · 0 · +0 |
| SAGAUSDT | 21 | +322 | +382 | 4 · +655 | 17 · -333 | 0 · +0 | 16 | 0 · 0 · +0 |
| EDGEUSDT | 16 | +290 | +334 | 2 · +418 | 14 · -128 | 0 · +0 | 14 | 0 · 0 · +0 |
| DYDXUSDT | 16 | +267 | +314 | 4 · +378 | 12 · -111 | 0 · +0 | 7 | 0 · 0 · +0 |
| VANRYUSDT | 64 | +205 | +392 | 17 · +637 | 47 · -432 | 0 · +0 | 44 | 0 · 0 · +0 |
| SIRENUSDT | 11 | +184 | +215 | 2 · +279 | 9 · -95 | 0 · +0 | 8 | 0 · 0 · +0 |
| PORTALUSDT | 25 | +157 | +228 | 4 · +357 | 21 · -200 | 0 · +0 | 18 | 0 · 0 · +0 |
| MITOUSDT | 1 | +114 | +117 | 1 · +114 | 0 · +0 | 0 · +0 | 1 | 0 · 0 · +0 |
| ALLOUSDT | 14 | +108 | +149 | 5 · +190 | 9 · -82 | 0 · +0 | 12 | 0 · 0 · +0 |
| THEUSDT | 6 | +93 | +112 | 3 · +114 | 3 · -21 | 0 · +0 | 5 | 0 · 0 · +0 |
| GRVTUSDT | 4 | +81 | +93 | 1 · +116 | 3 · -35 | 0 · +0 | 4 | 0 · 0 · +0 |
| JCTUSDT | 283 | -2,458 | -1,662 | 31 · +1,207 | 252 · -3,665 | 0 · +0 | 191 | 0 · 0 · +0 |
| 龙虾USDT | 306 | -2,872 | -2,006 | 42 · +1,256 | 264 · -4,128 | 0 · +0 | 208 | 0 · 0 · +0 |
| BTWUSDT | 250 | -3,258 | -2,553 | 29 · +754 | 221 · -4,012 | 0 · +0 | 172 | 0 · 0 · +0 |
| AKEUSDT | 823 | -8,040 | -5,729 | 84 · +2,505 | 739 · -10,545 | 0 · +0 | 513 | 0 · 0 · +0 |

| coin · month | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ |
|---|---|---|---|---|---|---|
| MMTUSDT · 2026-07 | 13 | +518 | +556 | 5 · +580 | 8 · -62 | 0 · +0 |
| IRYSUSDT · 2026-10 | 103 | +392 | +685 | 15 · +1,708 | 88 · -1,316 | 0 · +0 |
| GUAUSDT · 2026-08 | 4 | +337 | +348 | 2 · +397 | 2 · -61 | 0 · +0 |
| SAGAUSDT · 2026-09 | 20 | +330 | +387 | 4 · +655 | 16 · -325 | 0 · +0 |
| BLESSUSDT · 2026-11 | 46 | +323 | +456 | 10 · +799 | 36 · -476 | 0 · +0 |
| EDGEUSDT · 2026-07 | 9 | +314 | +339 | 1 · +369 | 8 · -55 | 0 · +0 |
| VELVETUSDT · 2026-07 | 24 | +307 | +376 | 6 · +624 | 18 · -317 | 0 · +0 |
| DYDXUSDT · 2026-07 | 16 | +267 | +314 | 4 · +378 | 12 · -111 | 0 · +0 |
| VANRYUSDT · 2026-07 | 64 | +205 | +392 | 17 · +637 | 47 · -432 | 0 · +0 |
| SIRENUSDT · 2026-10 | 11 | +184 | +215 | 2 · +279 | 9 · -95 | 0 · +0 |
| PORTALUSDT · 2026-08 | 25 | +157 | +228 | 4 · +357 | 21 · -200 | 0 · +0 |
| BRUSDT · 2026-10 | 35 | +156 | +258 | 9 · +481 | 26 · -325 | 0 · +0 |
| LSKUSDT · 2026-09 | 239 | -2,054 | -1,378 | 34 · +1,312 | 205 · -3,366 | 0 · +0 |
| TUTUSDT · 2026-08 | 288 | -2,278 | -1,460 | 42 · +1,102 | 246 · -3,380 | 0 · +0 |
| AKEUSDT · 2026-07 | 292 | -2,596 | -1,781 | 22 · +382 | 270 · -2,978 | 0 · +0 |
| AKEUSDT · 2026-09 | 248 | -3,127 | -2,430 | 26 · +405 | 222 · -3,532 | 0 · +0 |

Episodes with trades 7498 on 346 coins; of 100 episodes 17 positive; Σ $ -79,859; Σ without the best episode -81,098, without the best coin -80,234; months with ≥ 1 episode: 5. Episode table: coin groups by Σ $, episodes in time order; full table → csv.

| coin / episode start GMT+4 | length min | trigger value | trades | Σ $ print | wins n · $ | stops n · $ | small minuses n · $ | МПП Σ $ · best bps | stops in a row |
|---|---|---|---|---|---|---|---|---|---|
| **IRYSUSDT**: 61 episodes, 9 positive, Σ $ +375; out-of-episode bursts 0 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-10-21 18:01 | 0 | 4.28 | 1 | -6 | 0 · +0 | 1 · -6 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-10-22 00:32 | 1 | 2.00 | 2 | +8 | 1 · +20 | 1 · -12 | 0 · +0 | +25 · +91.1 | 1 |
| 2026-10-22 05:37 | 21 | 3.56 | 4 | +17 | 2 · +31 | 2 · -14 | 0 · +0 | +35 · +73.3 | 2 |
| 2026-10-22 08:35 | 0 | 7.78 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +8 · +33.3 | 1 |
| 2026-10-22 09:15 | 0 | 9.22 | 1 | -15 | 0 · +0 | 1 · -15 | 0 · +0 | +68 · +271.8 | 1 |
| 2026-10-22 09:32 | 0 | 6.81 | 1 | -12 | 0 · +0 | 1 · -12 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-10-22 10:22 | 0 | 4.05 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-10-22 21:38 | 0 | 7.24 | 2 | -12 | 0 · +0 | 2 · -12 | 0 · +0 | +25 · +71.1 | 2 |
| 2026-10-23 06:35 | 0 | 3.09 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +24 · +94.9 | 1 |
| 2026-10-23 07:22 | 0 | 2.34 | 1 | -6 | 0 · +0 | 1 · -6 | 0 · +0 | +6 · +23.2 | 1 |
| 2026-10-23 10:57 | 0 | 4.87 | 1 | -5 | 0 · +0 | 1 · -5 | 0 · +0 | +1 · +3.5 | 1 |
| 2026-10-23 11:54 | 7 | 7.82 | 4 | -47 | 0 · +0 | 4 · -47 | 0 · +0 | +37 · +86.1 | 4 |
| 2026-10-23 12:33 | 0 | 12.76 | 2 | +29 | 1 · +36 | 1 · -7 | 0 · +0 | +37 · +148.9 | 1 |
| 2026-10-23 13:00 | 13 | 20.64 | 3 | -34 | 0 · +0 | 3 · -34 | 0 · +0 | +13 · +51.9 | 3 |
| 2026-10-23 13:49 | 0 | 18.34 | 3 | +28 | 2 · +40 | 1 · -11 | 0 · +0 | +43 · +109.1 | 1 |
| 2026-10-23 14:15 | 0 | 31.14 | 3 | -36 | 0 · +0 | 3 · -36 | 0 · +0 | +6 · +18.5 | 3 |
| 2026-10-23 14:35 | 11 | 41.88 | 3 | -61 | 0 · +0 | 3 · -61 | 0 · +0 | +24 · +79.1 | 3 |
| 2026-10-23 16:09 | 0 | 22.02 | 3 | -5 | 1 · +8 | 2 · -12 | 0 · +0 | +33 · +83.3 | 2 |
| 2026-10-23 16:33 | 0 | 14.41 | 1 | -18 | 0 · +0 | 1 · -18 | 0 · +0 | +4 · +16.4 | 1 |
| 2026-10-23 16:49 | 0 | 33.98 | 1 | -22 | 0 · +0 | 1 · -22 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-10-23 17:10 | 21 | 26.04 | 7 | -44 | 1 · +30 | 6 · -74 | 0 · +0 | +60 · +127.4 | 5 |
| 2026-10-23 18:29 | 0 | 20.14 | 1 | +8 | 1 · +8 | 0 · +0 | 0 · +0 | +10 · +38.3 | 0 |
| 2026-10-23 18:45 | 44 | 4.61 | 9 | -44 | 2 · +48 | 7 · -92 | 0 · +0 | +93 · +131.9 | 6 |
| 2026-10-23 20:20 | 14 | 94.95 | 4 | +23 | 1 · +76 | 3 · -53 | 0 · +0 | +134 · +307.2 | 3 |
| 2026-10-23 20:57 | 0 | 80.70 | 1 | -41 | 0 · +0 | 1 · -41 | 0 · +0 | +21 · +84.0 | 1 |
| 2026-10-23 21:24 | 0 | 139.12 | 1 | -32 | 0 · +0 | 1 · -32 | 0 · +0 | +58 · +233.1 | 1 |
| 2026-10-23 23:09 | 0 | 58.79 | 1 | -18 | 0 · +0 | 1 · -18 | 0 · +0 | +17 · +66.9 | 1 |
| 2026-10-23 23:56 | 0 | 65.24 | 2 | +1,239 | 1 · +1,373 | 1 · -134 | 0 · +0 | +1,379 · +5496.7 | 1 |
| 2026-10-24 01:52 | 0 | 5.84 | 1 | -14 | 0 · +0 | 1 · -14 | 0 · +0 | +156 · +624.1 | 1 |
| 2026-10-24 02:20 | 8 | 23.44 | 2 | -25 | 0 · +0 | 2 · -25 | 0 · +0 | +5 · +12.0 | 2 |
| … 7468 more episodes in the csv | | | | | | | | | |

**best episode 1 — IRYSUSDT 2026-10-23 23:56, 2 trades, Σ $ print +1,239**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-23 23:56:26 | short | stop | -527.9 | -534.9 | +20.6 · 0 | -134 |
| 2026-10-23 23:56:43 | short | take | +5495.9 | +5491.0 | +5496.7 · 1719930 | +1,373 |

**best episode 2 — LABUSDT 2026-07-09 05:11, 2 trades, Σ $ print +657**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-09 05:11:32 | long | stop | -33.9 | -40.9 | +33.9 · 1 | -10 |
| 2026-07-09 05:11:37 | long | cap 30 min | +2673.9 | +2666.9 | +3051.1 · 1543151 | +667 |

**best episode 3 — BLESSUSDT 2026-11-17 07:38, 1 trades, Σ $ print +598**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-11-17 07:38:22 | short | cap 30 min | +2398.6 | +2391.6 | +2476.2 · 1757875 | +598 |

**best episode 4 — SAGAUSDT 2026-09-25 06:25, 2 trades, Σ $ print +555**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-25 06:25:23 | short | stop | -163.3 | -170.3 | +58.6 · 4163 | -43 |
| 2026-09-25 06:37:26 | short | take | +2395.3 | +2390.4 | +2397.2 · 1668616 | +598 |

**best episode 5 — EVAAUSDT 2026-11-14 22:14, 1 trades, Σ $ print +447**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-11-14 22:14:32 | short | cap 30 min | +1793.6 | +1786.6 | +2053.7 · 1550604 | +447 |

**worst episode 1 — ICNTUSDT 2026-08-03 11:59, 2 trades, Σ $ print -483**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-03 11:59:42 | short | stop | -1176.5 | -1183.5 | +11.8 · 3 | -296 |
| 2026-08-03 11:59:42 | short | stop | -742.5 | -749.5 | +200.4 · 3 | -187 |

**worst episode 2 — BTWUSDT 2026-10-04 02:35, 1 trades, Σ $ print -379**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-04 02:35:02 | short | stop | -1507.2 | -1514.2 | +108.0 · 19 | -379 |

**worst episode 3 — TRUMPUSDT 2026-08-22 09:10, 2 trades, Σ $ print -331**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-22 09:10:56 | short | stop | -803.8 | -810.8 | +0.0 · 0 | -203 |
| 2026-08-22 09:10:56 | short | stop | -505.8 | -512.8 | +0.0 · 0 | -128 |

**worst episode 4 — STBLUSDT 2026-10-16 05:24, 1 trades, Σ $ print -274**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-16 05:24:51 | short | stop | -1089.4 | -1096.4 | +101.1 · 2 | -274 |

**worst episode 5 — HAEDALUSDT 2026-10-27 19:36, 1 trades, Σ $ print -273**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-27 19:36:32 | short | stop | -1083.2 | -1090.2 | +431.0 · 3 | -273 |

### E1 × T1

Coins with Σ $ > 0: 57 of 335; Σ $ of the positive +3,458, of the negative -75,432. Coin × months with Σ $ > 0: 107 of 612.

| coin | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ | episodes | out-of-episode bursts n · trades · Σ $ |
|---|---|---|---|---|---|---|---|---|
| IRYSUSDT | 97 | +403 | +678 | 13 · +1,677 | 84 · -1,274 | 0 · +0 | 62 | 12 · 11 · -53 |
| SAGAUSDT | 18 | +358 | +411 | 4 · +655 | 14 · -296 | 0 · +0 | 14 | 3 · 3 · -37 |
| GUAUSDT | 12 | +351 | +386 | 4 · +502 | 8 · -151 | 0 · +0 | 12 | 1 · 1 · -14 |
| VANRYUSDT | 45 | +340 | +473 | 16 · +626 | 29 · -286 | 0 · +0 | 33 | 19 · 19 · -134 |
| EDGEUSDT | 14 | +303 | +341 | 2 · +418 | 12 · -116 | 0 · +0 | 12 | 2 · 2 · -12 |
| DYDXUSDT | 14 | +268 | +308 | 3 · +363 | 11 · -96 | 0 · +0 | 6 | 3 · 2 · +0 |
| SIRENUSDT | 10 | +198 | +227 | 2 · +279 | 8 · -81 | 0 · +0 | 8 | 1 · 1 · -14 |
| MITOUSDT | 1 | +114 | +117 | 1 · +114 | 0 · +0 | 0 · +0 | 1 | 0 · 0 · +0 |
| THEUSDT | 6 | +93 | +112 | 3 · +114 | 3 · -21 | 0 · +0 | 5 | 0 · 0 · +0 |
| SANTOSUSDT | 1 | +73 | +76 | 1 · +73 | 0 · +0 | 0 · +0 | 1 | 0 · 0 · +0 |
| COLLECTUSDT | 8 | +64 | +87 | 2 · +131 | 6 · -67 | 0 · +0 | 7 | 0 · 0 · +0 |
| BANANAS31USDT | 1 | +56 | +59 | 1 · +56 | 0 · +0 | 0 · +0 | 1 | 0 · 0 · +0 |
| AGTUSDT | 86 | -2,310 | -2,071 | 5 · +131 | 81 · -2,441 | 0 · +0 | 64 | 9 · 9 · -61 |
| BTWUSDT | 211 | -2,951 | -2,356 | 25 · +683 | 186 · -3,634 | 0 · +0 | 152 | 44 · 39 · -307 |
| 龙虾USDT | 257 | -2,979 | -2,251 | 35 · +631 | 222 · -3,610 | 0 · +0 | 184 | 56 · 50 · +100 |
| AKEUSDT | 675 | -6,861 | -4,967 | 68 · +2,191 | 607 · -9,052 | 0 · +0 | 465 | 201 · 157 · -1,269 |

| coin · month | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ |
|---|---|---|---|---|---|---|
| IRYSUSDT · 2026-10 | 95 | +420 | +690 | 13 · +1,677 | 82 · -1,257 | 0 · +0 |
| SAGAUSDT · 2026-09 | 17 | +366 | +416 | 4 · +655 | 13 · -288 | 0 · +0 |
| VANRYUSDT · 2026-07 | 45 | +340 | +473 | 16 · +626 | 29 · -286 | 0 · +0 |
| GUAUSDT · 2026-08 | 4 | +337 | +348 | 2 · +397 | 2 · -61 | 0 · +0 |
| BLESSUSDT · 2026-11 | 42 | +326 | +447 | 9 · +782 | 33 · -456 | 0 · +0 |
| EDGEUSDT · 2026-07 | 7 | +326 | +345 | 1 · +369 | 6 · -43 | 0 · +0 |
| VELVETUSDT · 2026-07 | 24 | +307 | +376 | 6 · +624 | 18 · -317 | 0 · +0 |
| DYDXUSDT · 2026-07 | 14 | +268 | +308 | 3 · +363 | 11 · -96 | 0 · +0 |
| SIRENUSDT · 2026-10 | 10 | +198 | +227 | 2 · +279 | 8 · -81 | 0 · +0 |
| MMTUSDT · 2026-07 | 10 | +175 | +204 | 3 · +229 | 7 · -54 | 0 · +0 |
| AKEUSDT · 2026-10 | 19 | +132 | +186 | 4 · +352 | 15 · -221 | 0 · +0 |
| COLLECTUSDT · 2026-09 | 3 | +120 | +129 | 2 · +131 | 1 · -12 | 0 · +0 |
| LSKUSDT · 2026-09 | 217 | -2,092 | -1,480 | 28 · +1,062 | 189 · -3,154 | 0 · +0 |
| AKEUSDT · 2026-07 | 243 | -2,116 | -1,436 | 20 · +358 | 223 · -2,475 | 0 · +0 |
| TUTUSDT · 2026-08 | 242 | -2,148 | -1,461 | 34 · +872 | 208 · -3,020 | 0 · +0 |
| AKEUSDT · 2026-09 | 194 | -2,679 | -2,134 | 20 · +307 | 174 · -2,987 | 0 · +0 |

Episodes with trades 6770 on 335 coins; of 100 episodes 16 positive; Σ $ -71,974; Σ without the best episode -73,213, without the best coin -72,377; months with ≥ 1 episode: 5. Episode table: coin groups by Σ $, episodes in time order; full table → csv.

| coin / episode start GMT+4 | length min | trigger value | trades | Σ $ print | wins n · $ | stops n · $ | small minuses n · $ | МПП Σ $ · best bps | stops in a row |
|---|---|---|---|---|---|---|---|---|---|
| **IRYSUSDT**: 62 episodes, 8 positive, Σ $ +403; out-of-episode bursts 12 · trades 11 · Σ $ -53 | | | | | | | | | |
| 2026-10-21 18:01 | 0 | 2.08 | 1 | -6 | 0 · +0 | 1 · -6 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-10-22 00:32 | 1 | 1.96 | 2 | +8 | 1 · +20 | 1 · -12 | 0 · +0 | +25 · +91.1 | 1 |
| 2026-10-22 05:51 | 0 | 1.26 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-10-22 05:59 | 0 | 1.19 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +2 · +9.1 | 1 |
| 2026-10-22 08:35 | 0 | 2.05 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +8 · +33.3 | 1 |
| 2026-10-22 09:15 | 0 | 1.08 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-10-22 09:32 | 0 | 2.52 | 1 | -12 | 0 · +0 | 1 · -12 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-10-22 10:22 | 0 | 3.64 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-10-22 21:38 | 0 | 2.09 | 2 | -12 | 0 · +0 | 2 · -12 | 0 · +0 | +25 · +71.1 | 2 |
| 2026-10-23 06:35 | 0 | 1.34 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +24 · +94.9 | 1 |
| 2026-10-23 07:22 | 0 | 2.92 | 1 | -6 | 0 · +0 | 1 · -6 | 0 · +0 | +6 · +23.2 | 1 |
| 2026-10-23 10:57 | 0 | 3.82 | 1 | -5 | 0 · +0 | 1 · -5 | 0 · +0 | +1 · +3.5 | 1 |
| 2026-10-23 11:54 | 6 | 5.31 | 3 | -39 | 0 · +0 | 3 · -39 | 0 · +0 | +22 · +86.1 | 3 |
| 2026-10-23 12:33 | 0 | 1.19 | 2 | +29 | 1 · +36 | 1 · -7 | 0 · +0 | +37 · +148.9 | 1 |
| 2026-10-23 13:01 | 11 | 1.20 | 2 | -24 | 0 · +0 | 2 · -24 | 0 · +0 | +13 · +51.9 | 2 |
| 2026-10-23 13:49 | 0 | 2.62 | 3 | +28 | 2 · +40 | 1 · -11 | 0 · +0 | +43 · +109.1 | 1 |
| 2026-10-23 14:15 | 0 | 3.41 | 3 | -36 | 0 · +0 | 3 · -36 | 0 · +0 | +6 · +18.5 | 3 |
| 2026-10-23 14:35 | 11 | 2.50 | 3 | -61 | 0 · +0 | 3 · -61 | 0 · +0 | +24 · +79.1 | 3 |
| 2026-10-23 16:09 | 0 | 2.27 | 3 | -5 | 1 · +8 | 2 · -12 | 0 · +0 | +33 · +83.3 | 2 |
| 2026-10-23 16:33 | 0 | 2.49 | 1 | -18 | 0 · +0 | 1 · -18 | 0 · +0 | +4 · +16.4 | 1 |
| 2026-10-23 16:49 | 0 | 2.83 | 1 | -22 | 0 · +0 | 1 · -22 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-10-23 17:10 | 21 | 4.09 | 7 | -44 | 1 · +30 | 6 · -74 | 0 · +0 | +60 · +127.4 | 5 |
| 2026-10-23 18:29 | 0 | 3.77 | 1 | +8 | 1 · +8 | 0 · +0 | 0 · +0 | +10 · +38.3 | 0 |
| 2026-10-23 18:45 | 4 | 2.29 | 3 | -24 | 0 · +0 | 3 · -24 | 0 · +0 | +25 · +79.4 | 3 |
| 2026-10-23 19:00 | 0 | 1.43 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +1 · +2.3 | 1 |
| 2026-10-23 19:15 | 14 | 4.97 | 4 | -4 | 2 · +48 | 2 · -52 | 0 · +0 | +52 · +131.9 | 1 |
| 2026-10-23 20:20 | 14 | 4.47 | 4 | +23 | 1 · +76 | 3 · -53 | 0 · +0 | +134 · +307.2 | 3 |
| 2026-10-23 20:57 | 0 | 1.80 | 1 | -41 | 0 · +0 | 1 · -41 | 0 · +0 | +21 · +84.0 | 1 |
| 2026-10-23 21:24 | 0 | 2.28 | 1 | -32 | 0 · +0 | 1 · -32 | 0 · +0 | +58 · +233.1 | 1 |
| 2026-10-23 23:09 | 0 | 2.21 | 1 | -18 | 0 · +0 | 1 · -18 | 0 · +0 | +17 · +66.9 | 1 |
| … 6740 more episodes in the csv | | | | | | | | | |

**best episode 1 — IRYSUSDT 2026-10-23 23:56, 2 trades, Σ $ print +1,239**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-23 23:56:26 | short | stop | -527.9 | -534.9 | +20.6 · 0 | -134 |
| 2026-10-23 23:56:43 | short | take | +5495.9 | +5491.0 | +5496.7 · 1719930 | +1,373 |

**best episode 2 — LABUSDT 2026-07-09 05:11, 2 trades, Σ $ print +657**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-09 05:11:32 | long | stop | -33.9 | -40.9 | +33.9 · 1 | -10 |
| 2026-07-09 05:11:37 | long | cap 30 min | +2673.9 | +2666.9 | +3051.1 · 1543151 | +667 |

**best episode 3 — BLESSUSDT 2026-11-17 07:38, 1 trades, Σ $ print +598**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-11-17 07:38:22 | short | cap 30 min | +2398.6 | +2391.6 | +2476.2 · 1757875 | +598 |

**best episode 4 — SAGAUSDT 2026-09-25 06:25, 2 trades, Σ $ print +555**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-25 06:25:23 | short | stop | -163.3 | -170.3 | +58.6 · 4163 | -43 |
| 2026-09-25 06:37:26 | short | take | +2395.3 | +2390.4 | +2397.2 · 1668616 | +598 |

**best episode 5 — EVAAUSDT 2026-11-14 22:14, 1 trades, Σ $ print +447**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-11-14 22:14:32 | short | cap 30 min | +1793.6 | +1786.6 | +2053.7 · 1550604 | +447 |

**worst episode 1 — ICNTUSDT 2026-08-03 11:59, 2 trades, Σ $ print -483**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-03 11:59:42 | short | stop | -1176.5 | -1183.5 | +11.8 · 3 | -296 |
| 2026-08-03 11:59:42 | short | stop | -742.5 | -749.5 | +200.4 · 3 | -187 |

**worst episode 2 — BTWUSDT 2026-10-04 02:35, 1 trades, Σ $ print -379**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-04 02:35:02 | short | stop | -1507.2 | -1514.2 | +108.0 · 19 | -379 |

**worst episode 3 — TRUMPUSDT 2026-08-22 09:10, 2 trades, Σ $ print -331**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-22 09:10:56 | short | stop | -803.8 | -810.8 | +0.0 · 0 | -203 |
| 2026-08-22 09:10:56 | short | stop | -505.8 | -512.8 | +0.0 · 0 | -128 |

**worst episode 4 — STBLUSDT 2026-10-16 05:24, 1 trades, Σ $ print -274**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-16 05:24:51 | short | stop | -1089.4 | -1096.4 | +101.1 · 2 | -274 |

**worst episode 5 — HAEDALUSDT 2026-10-27 19:36, 1 trades, Σ $ print -273**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-27 19:36:32 | short | stop | -1083.2 | -1090.2 | +431.0 · 3 | -273 |

### E1 × T2

Coins with Σ $ > 0: 64 of 338; Σ $ of the positive +4,168, of the negative -42,215. Coin × months with Σ $ > 0: 115 of 607.

| coin | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ | episodes | out-of-episode bursts n · trades · Σ $ |
|---|---|---|---|---|---|---|---|---|
| IRYSUSDT | 38 | +976 | +1,085 | 8 · +1,578 | 30 · -602 | 0 · +0 | 19 | 80 · 68 · -608 |
| EDGEUSDT | 7 | +366 | +386 | 2 · +418 | 5 · -52 | 0 · +0 | 6 | 10 · 9 · -76 |
| SAGAUSDT | 21 | +322 | +382 | 4 · +655 | 17 · -333 | 0 · +0 | 16 | 0 · 0 · +0 |
| DYDXUSDT | 16 | +267 | +314 | 4 · +378 | 12 · -111 | 0 · +0 | 7 | 0 · 0 · +0 |
| VELVETUSDT | 35 | +180 | +278 | 4 · +591 | 31 · -411 | 0 · +0 | 28 | 22 · 20 · -228 |
| MMTUSDT | 44 | +117 | +242 | 8 · +691 | 36 · -574 | 0 · +0 | 26 | 101 · 84 · -480 |
| MITOUSDT | 1 | +114 | +117 | 1 · +114 | 0 · +0 | 0 · +0 | 1 | 0 · 0 · +0 |
| ALLOUSDT | 11 | +114 | +146 | 4 · +182 | 7 · -69 | 0 · +0 | 9 | 3 · 3 · -6 |
| EVAAUSDT | 85 | +110 | +350 | 12 · +1,155 | 73 · -1,044 | 0 · +0 | 53 | 309 · 273 · -1,415 |
| ALTUSDT | 3 | +104 | +113 | 2 · +113 | 1 · -9 | 0 · +0 | 2 | 1 · 1 · -34 |
| THEUSDT | 6 | +93 | +112 | 3 · +114 | 3 · -21 | 0 · +0 | 5 | 0 · 0 · +0 |
| GRVTUSDT | 3 | +90 | +99 | 1 · +116 | 2 · -26 | 0 · +0 | 3 | 1 · 1 · -9 |
| AINUSDT | 53 | -1,235 | -1,086 | 5 · +115 | 48 · -1,350 | 0 · +0 | 41 | 71 · 64 · -874 |
| 龙虾USDT | 99 | -1,366 | -1,087 | 10 · +258 | 89 · -1,624 | 0 · +0 | 74 | 244 · 207 · -1,507 |
| BTWUSDT | 99 | -1,957 | -1,677 | 12 · +291 | 87 · -2,248 | 0 · +0 | 65 | 161 · 151 · -1,301 |
| AKEUSDT | 276 | -3,497 | -2,723 | 27 · +930 | 249 · -4,427 | 0 · +0 | 165 | 643 · 548 · -4,551 |

| coin · month | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ |
|---|---|---|---|---|---|---|
| IRYSUSDT · 2026-10 | 36 | +993 | +1,097 | 8 · +1,578 | 28 · -585 | 0 · +0 |
| MMTUSDT · 2026-07 | 7 | +506 | +527 | 3 · +542 | 4 · -36 | 0 · +0 |
| VELVETUSDT · 2026-07 | 15 | +462 | +504 | 3 · +582 | 12 · -120 | 0 · +0 |
| EDGEUSDT · 2026-07 | 3 | +358 | +366 | 1 · +369 | 2 · -11 | 0 · +0 |
| SAGAUSDT · 2026-09 | 20 | +330 | +387 | 4 · +655 | 16 · -325 | 0 · +0 |
| DYDXUSDT · 2026-07 | 16 | +267 | +314 | 4 · +378 | 12 · -111 | 0 · +0 |
| BRUSDT · 2026-10 | 18 | +254 | +307 | 5 · +403 | 13 · -149 | 0 · +0 |
| TACUSDT · 2026-08 | 4 | +176 | +188 | 1 · +202 | 3 · -26 | 0 · +0 |
| ALLOUSDT · 2026-07 | 9 | +145 | +172 | 4 · +182 | 5 · -37 | 0 · +0 |
| COLLECTUSDT · 2026-09 | 2 | +131 | +137 | 2 · +131 | 0 · +0 | 0 · +0 |
| PROMUSDT · 2026-10 | 3 | +118 | +127 | 3 · +118 | 0 · +0 | 0 · +0 |
| MITOUSDT · 2026-08 | 1 | +114 | +117 | 1 · +114 | 0 · +0 | 0 · +0 |
| AINUSDT · 2026-10 | 42 | -865 | -747 | 4 · +87 | 38 · -952 | 0 · +0 |
| QUSDT · 2026-10 | 39 | -947 | -838 | 3 · +147 | 36 · -1,094 | 0 · +0 |
| BTWUSDT · 2026-10 | 35 | -1,360 | -1,264 | 1 · +16 | 34 · -1,376 | 0 · +0 |
| AKEUSDT · 2026-09 | 107 | -1,555 | -1,255 | 11 · +213 | 96 · -1,768 | 0 · +0 |

Episodes with trades 3230 on 338 coins; of 100 episodes 17 positive; Σ $ -38,047; Σ without the best episode -39,286, without the best coin -39,023; months with ≥ 1 episode: 5. Episode table: coin groups by Σ $, episodes in time order; full table → csv.

| coin / episode start GMT+4 | length min | trigger value | trades | Σ $ print | wins n · $ | stops n · $ | small minuses n · $ | МПП Σ $ · best bps | stops in a row |
|---|---|---|---|---|---|---|---|---|---|
| **IRYSUSDT**: 19 episodes, 4 positive, Σ $ +976; out-of-episode bursts 80 · trades 68 · Σ $ -608 | | | | | | | | | |
| 2026-10-21 18:01 | 0 | 191.94 | 1 | -6 | 0 · +0 | 1 · -6 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-10-23 12:00 | 0 | 6.34 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +15 · +58.8 | 1 |
| 2026-10-23 13:01 | 0 | 5.17 | 1 | -16 | 0 · +0 | 1 · -16 | 0 · +0 | +13 · +51.9 | 1 |
| 2026-10-23 13:49 | 0 | 5.04 | 1 | +26 | 1 · +26 | 0 · +0 | 0 · +0 | +27 · +109.1 | 0 |
| 2026-10-23 14:15 | 0 | 5.28 | 3 | -36 | 0 · +0 | 3 · -36 | 0 · +0 | +6 · +18.5 | 3 |
| 2026-10-23 14:35 | 11 | 5.94 | 3 | -61 | 0 · +0 | 3 · -61 | 0 · +0 | +24 · +79.1 | 3 |
| 2026-10-23 16:09 | 0 | 5.19 | 3 | -6 | 1 · +8 | 2 · -14 | 0 · +0 | +22 · +83.3 | 2 |
| 2026-10-23 16:33 | 0 | 5.13 | 1 | -18 | 0 · +0 | 1 · -18 | 0 · +0 | +4 · +16.4 | 1 |
| 2026-10-23 16:49 | 0 | 5.15 | 1 | -22 | 0 · +0 | 1 · -22 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-10-23 17:10 | 21 | 8.86 | 7 | -44 | 1 · +30 | 6 · -74 | 0 · +0 | +60 · +127.4 | 5 |
| 2026-10-23 19:15 | 14 | 5.30 | 4 | -4 | 2 · +48 | 2 · -52 | 0 · +0 | +52 · +131.9 | 1 |
| 2026-10-23 20:20 | 14 | 21.57 | 4 | +23 | 1 · +76 | 3 · -53 | 0 · +0 | +134 · +307.2 | 3 |
| 2026-10-23 20:57 | 0 | 22.42 | 1 | -41 | 0 · +0 | 1 · -41 | 0 · +0 | +21 · +84.0 | 1 |
| 2026-10-23 21:24 | 0 | 20.87 | 1 | -32 | 0 · +0 | 1 · -32 | 0 · +0 | +58 · +233.1 | 1 |
| 2026-10-23 23:09 | 0 | 6.57 | 1 | -18 | 0 · +0 | 1 · -18 | 0 · +0 | +17 · +66.9 | 1 |
| 2026-10-23 23:56 | 0 | 12.01 | 2 | +1,239 | 1 · +1,373 | 1 · -134 | 0 · +0 | +1,379 · +5496.7 | 1 |
| 2026-10-29 08:08 | 0 | 6.47 | 1 | +18 | 1 · +18 | 0 · +0 | 0 · +0 | +20 · +80.1 | 0 |
| 2026-11-03 08:51 | 0 | 20.33 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +5 · +21.8 | 1 |
| 2026-11-20 04:31 | 0 | 6.77 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +20 · +78.1 | 1 |
| **EDGEUSDT**: 6 episodes, 2 positive, Σ $ +366; out-of-episode bursts 10 · trades 9 · Σ $ -76 | | | | | | | | | |
| 2026-07-08 12:48 | 0 | 7.90 | 1 | -5 | 0 · +0 | 1 · -5 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-08 14:50 | 0 | 5.17 | 1 | -6 | 0 · +0 | 1 · -6 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-08 18:38 | 14 | 8.74 | 1 | +369 | 1 · +369 | 0 · +0 | 0 · +0 | +641 · +2565.5 | 0 |
| 2026-09-03 12:03 | 2 | 21.95 | 2 | -13 | 0 · +0 | 2 · -13 | 0 · +0 | +19 · +61.8 | 2 |
| 2026-11-09 20:24 | 0 | 85.92 | 1 | -28 | 0 · +0 | 1 · -28 | 0 · +0 | +14 · +55.3 | 1 |
| 2026-11-09 21:19 | 0 | 128.49 | 1 | +49 | 1 · +49 | 0 · +0 | 0 · +0 | +184 · +736.1 | 0 |
| **SAGAUSDT**: 16 episodes, 3 positive, Σ $ +322; out-of-episode bursts 0 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-08-09 11:19 | 0 | 11.53 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-09-10 20:19 | 0 | 89.93 | 2 | -15 | 0 · +0 | 2 · -15 | 0 · +0 | +30 · +86.7 | 2 |
| 2026-09-10 21:09 | 0 | 119.12 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-09-10 21:48 | 0 | 193.45 | 2 | -20 | 1 · +13 | 1 · -33 | 0 · +0 | +16 · +64.4 | 1 |
| 2026-09-15 14:14 | 0 | 21.22 | 1 | +31 | 1 · +31 | 0 · +0 | 0 · +0 | +33 · +132.7 | 0 |
| 2026-09-20 20:52 | 0 | 18.27 | 1 | -45 | 0 · +0 | 1 · -45 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-09-20 23:57 | 0 | 11.54 | 1 | -5 | 0 · +0 | 1 · -5 | 0 · +0 | +2 · +7.7 | 1 |
| 2026-09-21 00:32 | 0 | 9.63 | 1 | +13 | 1 · +13 | 0 · +0 | 0 · +0 | +15 · +59.0 | 0 |
| 2026-09-23 19:47 | 0 | 12.48 | 1 | -23 | 0 · +0 | 1 · -23 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-09-25 01:36 | 0 | 29.03 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-09-25 02:20 | 0 | 24.90 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +22 · +88.0 | 1 |
| 2026-09-25 03:11 | 6 | 22.59 | 2 | -58 | 0 · +0 | 2 · -58 | 0 · +0 | +8 · +24.6 | 2 |
| 2026-09-25 03:35 | 1 | 19.04 | 2 | -28 | 0 · +0 | 2 · -28 | 0 · +0 | +6 · +24.6 | 2 |
| 2026-09-25 04:44 | 0 | 28.89 | 1 | -23 | 0 · +0 | 1 · -23 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-09-25 06:25 | 12 | 19.78 | 2 | +555 | 1 · +598 | 1 · -43 | 0 · +0 | +614 · +2397.2 | 1 |
| 2026-09-27 10:18 | 0 | 15.10 | 1 | -25 | 0 · +0 | 1 · -25 | 0 · +0 | +0 · +0.0 | 1 |
| **DYDXUSDT**: 7 episodes, 2 positive, Σ $ +267; out-of-episode bursts 0 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-07-01 08:17 | 11 | 71.31 | 4 | -7 | 1 · +15 | 3 · -22 | 0 · +0 | +41 · +69.9 | 3 |
| 2026-07-01 08:53 | 6 | 70.70 | 3 | +26 | 1 · +40 | 2 · -14 | 0 · +0 | +67 · +168.6 | 2 |
| 2026-07-01 09:31 | 1 | 42.12 | 3 | -33 | 0 · +0 | 3 · -33 | 0 · +0 | +7 · +17.9 | 3 |
| 2026-07-01 10:09 | 0 | 37.99 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-01 11:00 | 1 | 21.35 | 2 | +302 | 1 · +308 | 1 · -6 | 0 · +0 | +313 · +1242.9 | 1 |
| 2026-07-01 13:31 | 1 | 9.53 | 2 | +0 | 1 · +15 | 1 · -15 | 0 · +0 | +76 · +233.3 | 1 |
| 2026-07-01 21:48 | 0 | 12.71 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +0 · +0.0 | 1 |
| **VELVETUSDT**: 28 episodes, 4 positive, Σ $ +180; out-of-episode bursts 22 · trades 20 · Σ $ -228 | | | | | | | | | |
| 2026-07-02 11:46 | 0 | 10.59 | 1 | +188 | 1 · +188 | 0 · +0 | 0 · +0 | +189 · +757.4 | 0 |
| 2026-07-02 12:15 | 0 | 8.85 | 1 | -19 | 0 · +0 | 1 · -19 | 0 · +0 | +7 · +28.9 | 1 |
| 2026-07-10 12:09 | 0 | 5.99 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +2 · +9.1 | 1 |
| 2026-07-10 13:05 | 7 | 10.47 | 2 | -19 | 0 · +0 | 2 · -19 | 0 · +0 | +9 · +34.4 | 2 |
| 2026-07-10 14:51 | 1 | 13.98 | 2 | +371 | 1 · +381 | 1 · -10 | 0 · +0 | +547 · +2163.4 | 1 |
| 2026-07-10 16:48 | 0 | 5.85 | 1 | +13 | 1 · +13 | 0 · +0 | 0 · +0 | +15 · +58.2 | 0 |
| 2026-07-10 17:11 | 0 | 6.30 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +5 · +20.0 | 1 |
| 2026-07-12 19:35 | 10 | 37.71 | 2 | -26 | 0 · +0 | 2 · -26 | 0 · +0 | +14 · +54.3 | 2 |
| 2026-07-12 20:22 | 0 | 24.99 | 1 | -5 | 0 · +0 | 1 · -5 | 0 · +0 | +4 · +14.2 | 1 |
| 2026-07-12 20:59 | 1 | 17.91 | 2 | -16 | 0 · +0 | 2 · -16 | 0 · +0 | +25 · +100.1 | 2 |
| 2026-07-13 12:44 | 0 | 5.58 | 1 | -6 | 0 · +0 | 1 · -6 | 0 · +0 | +4 · +15.8 | 1 |
| 2026-08-11 16:15 | 0 | 513.13 | 1 | -17 | 0 · +0 | 1 · -17 | 0 · +0 | +25 · +101.6 | 1 |
| 2026-08-11 17:00 | 0 | 334.19 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +14 · +55.5 | 1 |
| 2026-08-11 17:47 | 0 | 362.52 | 2 | +3 | 1 · +9 | 1 · -7 | 0 · +0 | +19 · +42.9 | 1 |
| 2026-08-11 18:25 | 0 | 198.96 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +8 · +33.8 | 1 |
| 2026-08-14 10:43 | 0 | 15.54 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +23 · +93.0 | 1 |
| 2026-08-14 12:27 | 0 | 18.61 | 1 | -15 | 0 · +0 | 1 · -15 | 0 · +0 | +8 · +32.3 | 1 |
| 2026-08-15 19:37 | 0 | 9.19 | 1 | -14 | 0 · +0 | 1 · -14 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-08-18 17:37 | 0 | 5.52 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +26 · +105.0 | 1 |
| 2026-08-21 14:48 | 0 | 10.10 | 1 | -5 | 0 · +0 | 1 · -5 | 0 · +0 | +11 · +44.5 | 1 |
| 2026-08-24 14:00 | 8 | 296.18 | 2 | -29 | 0 · +0 | 2 · -29 | 0 · +0 | +16 · +53.3 | 2 |
| 2026-08-24 20:02 | 0 | 63.23 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-08-25 00:05 | 0 | 10.50 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-09-04 10:52 | 0 | 36.12 | 1 | -12 | 0 · +0 | 1 · -12 | 0 · +0 | +3 · +13.7 | 1 |
| 2026-10-03 01:46 | 0 | 14.08 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +4 · +17.1 | 1 |
| 2026-10-03 04:15 | 0 | 40.05 | 1 | -86 | 0 · +0 | 1 · -86 | 0 · +0 | +37 · +146.2 | 1 |
| 2026-10-03 09:20 | 0 | 6.01 | 2 | -25 | 0 · +0 | 2 · -25 | 0 · +0 | +31 · +116.1 | 2 |
| 2026-11-19 15:21 | 0 | 14.70 | 1 | -23 | 0 · +0 | 1 · -23 | 0 · +0 | +49 · +194.6 | 1 |
| **MMTUSDT**: 26 episodes, 6 positive, Σ $ +117; out-of-episode bursts 101 · trades 84 · Σ $ -480 | | | | | | | | | |
| 2026-07-30 21:22 | 0 | 11.22 | 2 | +17 | 1 · +25 | 1 · -8 | 0 · +0 | +27 · +108.2 | 1 |
| 2026-07-30 22:11 | 13 | 43.80 | 2 | -11 | 0 · +0 | 2 · -11 | 0 · +0 | +4 · +16.8 | 2 |
| 2026-07-31 15:06 | 9 | 10.94 | 2 | +170 | 1 · +187 | 1 · -17 | 0 · +0 | +226 · +756.5 | 1 |
| 2026-07-31 15:41 | 0 | 6.96 | 1 | +330 | 1 · +330 | 0 · +0 | 0 · +0 | +455 · +1821.6 | 0 |
| 2026-08-08 10:55 | 0 | 29.41 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-08-08 11:53 | 1 | 28.63 | 2 | -14 | 0 · +0 | 2 · -14 | 0 · +0 | +0 · +0.0 | 2 |
| 2026-08-08 12:21 | 11 | 16.09 | 2 | -16 | 0 · +0 | 2 · -16 | 0 · +0 | +3 · +12.7 | 2 |
| 2026-08-08 13:04 | 1 | 18.12 | 2 | -23 | 0 · +0 | 2 · -23 | 0 · +0 | +12 · +26.9 | 2 |
| 2026-11-17 16:55 | 3 | 25.32 | 3 | -27 | 0 · +0 | 3 · -27 | 0 · +0 | +4 · +17.6 | 3 |
| 2026-11-17 21:18 | 0 | 44.02 | 1 | +49 | 1 · +49 | 0 · +0 | 0 · +0 | +52 · +209.5 | 0 |
| 2026-11-17 22:24 | 0 | 55.38 | 2 | -1 | 1 · +12 | 1 · -14 | 0 · +0 | +15 · +60.6 | 1 |
| 2026-11-18 09:50 | 0 | 8.48 | 1 | -186 | 0 · +0 | 1 · -186 | 0 · +0 | +20 · +81.5 | 1 |
| 2026-11-18 10:17 | 6 | 13.12 | 2 | -32 | 0 · +0 | 2 · -32 | 0 · +0 | +0 · +0.0 | 2 |
| 2026-11-18 10:48 | 0 | 10.63 | 2 | -27 | 0 · +0 | 2 · -27 | 0 · +0 | +2 · +8.6 | 2 |
| 2026-11-18 12:59 | 0 | 5.19 | 1 | -12 | 0 · +0 | 1 · -12 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-11-18 15:19 | 0 | 6.75 | 3 | -10 | 1 · +17 | 2 · -27 | 0 · +0 | +19 · +76.9 | 1 |
| 2026-11-18 16:46 | 0 | 5.92 | 2 | -13 | 0 · +0 | 2 · -13 | 0 · +0 | +2 · +8.0 | 2 |
| 2026-11-18 16:47 | 0 | 5.11 | 2 | -16 | 0 · +0 | 2 · -16 | 0 · +0 | +0 · +0.0 | 2 |
| 2026-11-18 17:34 | 6 | 5.09 | 2 | -39 | 0 · +0 | 2 · -39 | 0 · +0 | +9 · +34.2 | 2 |
| 2026-11-18 19:17 | 0 | 5.31 | 3 | -26 | 0 · +0 | 3 · -26 | 0 · +0 | +5 · +20.3 | 3 |
| 2026-11-18 21:05 | 0 | 5.67 | 1 | -32 | 0 · +0 | 1 · -32 | 0 · +0 | +2 · +8.4 | 1 |
| 2026-11-19 19:34 | 0 | 6.36 | 1 | +55 | 1 · +55 | 0 · +0 | 0 · +0 | +57 · +229.3 | 0 |
| 2026-11-21 06:33 | 0 | 6.05 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-11-22 14:29 | 0 | 5.58 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +26 · +105.2 | 1 |
| 2026-11-24 10:19 | 0 | 5.53 | 1 | +15 | 1 · +15 | 0 · +0 | 0 · +0 | +17 · +69.2 | 0 |
| 2026-11-24 10:42 | 0 | 5.01 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +0 · +0.0 | 1 |
| **MITOUSDT**: 1 episodes, 1 positive, Σ $ +114; out-of-episode bursts 0 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-08-11 17:27 | 0 | 98.15 | 1 | +114 | 1 · +114 | 0 · +0 | 0 · +0 | +178 · +711.9 | 0 |
| **ALLOUSDT**: 9 episodes, 4 positive, Σ $ +114; out-of-episode bursts 3 · trades 3 · Σ $ -6 | | | | | | | | | |
| 2026-07-02 17:33 | 0 | 11.25 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +1 · +3.3 | 1 |
| 2026-07-06 21:46 | 0 | 12.42 | 1 | +15 | 1 · +15 | 0 · +0 | 0 · +0 | +16 · +64.7 | 0 |
| 2026-07-09 19:49 | 0 | 11.58 | 1 | +12 | 1 · +12 | 0 · +0 | 0 · +0 | +13 · +54.0 | 0 |
| 2026-07-13 23:01 | 10 | 40.28 | 3 | +1 | 1 · +18 | 2 · -17 | 0 · +0 | +42 · +77.3 | 1 |
| 2026-07-14 00:03 | 0 | 17.32 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +4 · +17.6 | 1 |
| 2026-07-14 00:46 | 0 | 14.49 | 1 | +137 | 1 · +137 | 0 · +0 | 0 · +0 | +160 · +641.1 | 0 |
| 2026-07-15 20:29 | 0 | 7.28 | 1 | -5 | 0 · +0 | 1 · -5 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-09-20 15:40 | 0 | 6.17 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +2 · +9.3 | 1 |
| 2026-09-23 20:30 | 0 | 5.53 | 1 | -23 | 0 · +0 | 1 · -23 | 0 · +0 | +0 · +0.0 | 1 |
| **EVAAUSDT**: 53 episodes, 10 positive, Σ $ +110; out-of-episode bursts 309 · trades 273 · Σ $ -1,415 | | | | | | | | | |
| 2026-07-07 09:07 | 0 | 15.97 | 1 | -6 | 0 · +0 | 1 · -6 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-07 14:14 | 15 | 35.82 | 2 | +66 | 2 · +66 | 0 · +0 | 0 · +0 | +69 · +218.0 | 0 |
| 2026-07-07 15:12 | 0 | 56.55 | 1 | -14 | 0 · +0 | 1 · -14 | 0 · +0 | +1 · +2.6 | 1 |
| 2026-07-07 15:36 | 0 | 37.52 | 2 | +2 | 1 · +8 | 1 · -7 | 0 · +0 | +12 · +46.4 | 1 |
| 2026-07-07 15:44 | 0 | 56.44 | 2 | -14 | 0 · +0 | 2 · -14 | 0 · +0 | +6 · +14.5 | 2 |
| 2026-07-07 17:12 | 28 | 41.26 | 5 | -41 | 0 · +0 | 5 · -41 | 0 · +0 | +11 · +35.7 | 5 |
| 2026-07-07 18:03 | 7 | 79.35 | 4 | -37 | 0 · +0 | 4 · -37 | 0 · +0 | +39 · +101.8 | 4 |
| 2026-07-07 18:45 | 11 | 41.93 | 3 | -23 | 0 · +0 | 3 · -23 | 0 · +0 | +34 · +81.5 | 3 |
| … 3110 more episodes in the csv | | | | | | | | | |

**best episode 1 — IRYSUSDT 2026-10-23 23:56, 2 trades, Σ $ print +1,239**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-23 23:56:26 | short | stop | -527.9 | -534.9 | +20.6 · 0 | -134 |
| 2026-10-23 23:56:43 | short | take | +5495.9 | +5491.0 | +5496.7 · 1719930 | +1,373 |

**best episode 2 — SAGAUSDT 2026-09-25 06:25, 2 trades, Σ $ print +555**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-25 06:25:23 | short | stop | -163.3 | -170.3 | +58.6 · 4163 | -43 |
| 2026-09-25 06:37:26 | short | take | +2395.3 | +2390.4 | +2397.2 · 1668616 | +598 |

**best episode 3 — EVAAUSDT 2026-11-14 22:14, 1 trades, Σ $ print +447**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-11-14 22:14:32 | short | cap 30 min | +1793.6 | +1786.6 | +2053.7 · 1550604 | +447 |

**best episode 4 — EVAAUSDT 2026-07-12 07:00, 1 trades, Σ $ print +436**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-12 07:00:10 | long | cap 30 min | +1750.9 | +1743.9 | +3578.2 · 1249256 | +436 |

**best episode 5 — VELVETUSDT 2026-07-10 14:51, 2 trades, Σ $ print +371**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-10 14:51:04 | short | stop | -34.6 | -41.6 | +24.1 · 4 | -10 |
| 2026-07-10 14:52:10 | short | cap 30 min | +1531.5 | +1524.5 | +2163.4 · 1525283 | +381 |

**worst episode 1 — ICNTUSDT 2026-08-03 11:59, 2 trades, Σ $ print -483**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-03 11:59:42 | short | stop | -1176.5 | -1183.5 | +11.8 · 3 | -296 |
| 2026-08-03 11:59:42 | short | stop | -742.5 | -749.5 | +200.4 · 3 | -187 |

**worst episode 2 — BTWUSDT 2026-10-04 02:35, 1 trades, Σ $ print -379**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-04 02:35:02 | short | stop | -1507.2 | -1514.2 | +108.0 · 19 | -379 |

**worst episode 3 — TRUMPUSDT 2026-08-22 09:10, 2 trades, Σ $ print -331**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-22 09:10:56 | short | stop | -803.8 | -810.8 | +0.0 · 0 | -203 |
| 2026-08-22 09:10:56 | short | stop | -505.8 | -512.8 | +0.0 · 0 | -128 |

**worst episode 4 — STBLUSDT 2026-10-16 05:24, 1 trades, Σ $ print -274**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-16 05:24:51 | short | stop | -1089.4 | -1096.4 | +101.1 · 2 | -274 |

**worst episode 5 — HAEDALUSDT 2026-10-27 19:36, 1 trades, Σ $ print -273**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-27 19:36:32 | short | stop | -1083.2 | -1090.2 | +431.0 · 3 | -273 |

### E1 × T3

Coins with Σ $ > 0: 14 of 96; Σ $ of the positive +551, of the negative -3,341. Coin × months with Σ $ > 0: 16 of 111.

| coin | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ | episodes | out-of-episode bursts n · trades · Σ $ |
|---|---|---|---|---|---|---|---|---|
| MMTUSDT | 5 | +316 | +331 | 2 · +341 | 3 · -25 | 0 · +0 | 4 | 152 · 121 · -664 |
| YFIUSDT | 2 | +50 | +56 | 2 · +50 | 0 · +0 | 0 · +0 | 1 | 9 · 9 · -32 |
| ZORAUSDT | 2 | +34 | +40 | 1 · +41 | 1 · -7 | 0 · +0 | 2 | 15 · 13 · -105 |
| SXTUSDT | 1 | +31 | +35 | 1 · +31 | 0 · +0 | 0 · +0 | 1 | 13 · 12 · -92 |
| NMRUSDT | 1 | +26 | +30 | 1 · +26 | 0 · +0 | 0 · +0 | 1 | 25 · 17 · -99 |
| ACEUSDT | 13 | +17 | +56 | 4 · +120 | 9 · -103 | 0 · +0 | 9 | 169 · 154 · -661 |
| ONUSDT | 1 | +16 | +19 | 1 · +16 | 0 · +0 | 0 · +0 | 1 | 90 · 83 · -1,179 |
| SOPHUSDT | 1 | +15 | +18 | 1 · +15 | 0 · +0 | 0 · +0 | 1 | 87 · 73 · -486 |
| GUSDT | 4 | +11 | +24 | 2 · +39 | 2 · -28 | 0 · +0 | 2 | 76 · 70 · -667 |
| LYNUSDT | 1 | +11 | +15 | 1 · +11 | 0 · +0 | 0 · +0 | 1 | 30 · 25 · -398 |
| 1000PEPEUSDT | 1 | +10 | +13 | 1 · +10 | 0 · +0 | 0 · +0 | 1 | 84 · 29 · -226 |
| 牛来USDT | 5 | +7 | +21 | 1 · +38 | 4 · -31 | 0 · +0 | 4 | 149 · 129 · -1,294 |
| JCTUSDT | 9 | -181 | -157 | 0 · +0 | 9 · -181 | 0 · +0 | 5 | 318 · 274 · -2,277 |
| TUTUSDT | 16 | -233 | -188 | 1 · +6 | 15 · -239 | 0 · +0 | 12 | 315 · 274 · -2,059 |
| BANKUSDT | 54 | -281 | -130 | 5 · +123 | 49 · -405 | 0 · +0 | 36 | 574 · 454 · -1,165 |
| AKEUSDT | 37 | -295 | -191 | 4 · +45 | 33 · -340 | 0 · +0 | 26 | 935 · 789 · -7,763 |

| coin · month | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ |
|---|---|---|---|---|---|---|
| MMTUSDT · 2026-07 | 1 | +330 | +333 | 1 · +330 | 0 · +0 | 0 · +0 |
| YFIUSDT · 2026-07 | 2 | +50 | +56 | 2 · +50 | 0 · +0 | 0 · +0 |
| ZORAUSDT · 2026-08 | 2 | +34 | +40 | 1 · +41 | 1 · -7 | 0 · +0 |
| SXTUSDT · 2026-07 | 1 | +31 | +35 | 1 · +31 | 0 · +0 | 0 · +0 |
| NMRUSDT · 2026-10 | 1 | +26 | +30 | 1 · +26 | 0 · +0 | 0 · +0 |
| ACEUSDT · 2026-08 | 13 | +17 | +56 | 4 · +120 | 9 · -103 | 0 · +0 |
| ONUSDT · 2026-10 | 1 | +16 | +19 | 1 · +16 | 0 · +0 | 0 · +0 |
| SOPHUSDT · 2026-09 | 1 | +15 | +18 | 1 · +15 | 0 · +0 | 0 · +0 |
| EVAAUSDT · 2026-11 | 4 | +14 | +26 | 2 · +25 | 2 · -11 | 0 · +0 |
| GUSDT · 2026-09 | 4 | +11 | +24 | 2 · +39 | 2 · -28 | 0 · +0 |
| LYNUSDT · 2026-10 | 1 | +11 | +15 | 1 · +11 | 0 · +0 | 0 · +0 |
| 1000PEPEUSDT · 2026-09 | 1 | +10 | +13 | 1 · +10 | 0 · +0 | 0 · +0 |
| LABUSDT · 2026-07 | 18 | -162 | -112 | 2 · +37 | 16 · -200 | 0 · +0 |
| JCTUSDT · 2026-11 | 9 | -181 | -157 | 0 · +0 | 9 · -181 | 0 · +0 |
| TUTUSDT · 2026-08 | 16 | -233 | -188 | 1 · +6 | 15 · -239 | 0 · +0 |
| BANKUSDT · 2026-07 | 52 | -268 | -122 | 5 · +123 | 47 · -392 | 0 · +0 |

Episodes with trades 346 on 96 coins; of 100 episodes 14 positive; Σ $ -2,789; Σ without the best episode -3,119, without the best coin -3,106; months with ≥ 1 episode: 5. Episode table: coin groups by Σ $, episodes in time order; full table → csv.

| coin / episode start GMT+4 | length min | trigger value | trades | Σ $ print | wins n · $ | stops n · $ | small minuses n · $ | МПП Σ $ · best bps | stops in a row |
|---|---|---|---|---|---|---|---|---|---|
| **MMTUSDT**: 4 episodes, 2 positive, Σ $ +316; out-of-episode bursts 152 · trades 121 · Σ $ -664 | | | | | | | | | |
| 2026-07-31 15:41 | 0 | 2.00 | 1 | +330 | 1 · +330 | 0 · +0 | 0 · +0 | +455 · +1821.6 | 0 |
| 2026-11-20 15:50 | 0 | 2.00 | 1 | +11 | 1 · +11 | 0 · +0 | 0 · +0 | +13 · +53.1 | 0 |
| 2026-11-22 14:29 | 0 | 2.00 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +26 · +105.2 | 1 |
| 2026-11-24 10:40 | 3 | 2.00 | 2 | -16 | 0 · +0 | 2 · -16 | 0 · +0 | +0 · +0.0 | 2 |
| **YFIUSDT**: 1 episodes, 1 positive, Σ $ +50; out-of-episode bursts 9 · trades 9 · Σ $ -32 | | | | | | | | | |
| 2026-07-06 20:37 | 0 | 2.00 | 2 | +50 | 2 · +50 | 0 · +0 | 0 · +0 | +55 · +160.3 | 0 |
| **ZORAUSDT**: 2 episodes, 1 positive, Σ $ +34; out-of-episode bursts 15 · trades 13 · Σ $ -105 | | | | | | | | | |
| 2026-08-31 08:03 | 0 | 2.00 | 1 | +41 | 1 · +41 | 0 · +0 | 0 · +0 | +43 · +171.7 | 0 |
| 2026-08-31 08:49 | 0 | 2.00 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +0 · +1.8 | 1 |
| **SXTUSDT**: 1 episodes, 1 positive, Σ $ +31; out-of-episode bursts 13 · trades 12 · Σ $ -92 | | | | | | | | | |
| 2026-07-11 22:00 | 0 | 2.00 | 1 | +31 | 1 · +31 | 0 · +0 | 0 · +0 | +33 · +131.2 | 0 |
| **NMRUSDT**: 1 episodes, 1 positive, Σ $ +26; out-of-episode bursts 25 · trades 17 · Σ $ -99 | | | | | | | | | |
| 2026-10-06 16:48 | 0 | 2.00 | 1 | +26 | 1 · +26 | 0 · +0 | 0 · +0 | +28 · +111.0 | 0 |
| **ACEUSDT**: 9 episodes, 3 positive, Σ $ +17; out-of-episode bursts 169 · trades 154 · Σ $ -661 | | | | | | | | | |
| 2026-08-14 14:59 | 0 | 2.00 | 1 | +58 | 1 · +58 | 0 · +0 | 0 · +0 | +59 · +237.6 | 0 |
| 2026-08-14 15:24 | 0 | 3.00 | 2 | -26 | 0 · +0 | 2 · -26 | 0 · +0 | +54 · +214.6 | 2 |
| 2026-08-14 18:59 | 0 | 2.00 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +3 · +10.2 | 1 |
| 2026-08-14 22:09 | 0 | 2.00 | 1 | +18 | 1 · +18 | 0 · +0 | 0 · +0 | +19 · +76.7 | 0 |
| 2026-08-15 09:06 | 0 | 2.00 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +6 · +22.4 | 1 |
| 2026-08-15 09:33 | 0 | 2.00 | 1 | -13 | 0 · +0 | 1 · -13 | 0 · +0 | +37 · +149.1 | 1 |
| 2026-08-17 14:42 | 6 | 2.00 | 2 | -24 | 0 · +0 | 2 · -24 | 0 · +0 | +14 · +57.9 | 2 |
| 2026-08-18 18:31 | 0 | 3.00 | 3 | +39 | 2 · +44 | 1 · -5 | 0 · +0 | +48 · +102.5 | 1 |
| 2026-08-19 07:03 | 0 | 2.00 | 1 | -17 | 0 · +0 | 1 · -17 | 0 · +0 | +6 · +25.5 | 1 |
| **ONUSDT**: 1 episodes, 1 positive, Σ $ +16; out-of-episode bursts 90 · trades 83 · Σ $ -1,179 | | | | | | | | | |
| 2026-10-08 13:06 | 0 | 2.00 | 1 | +16 | 1 · +16 | 0 · +0 | 0 · +0 | +19 · +77.0 | 0 |
| **SOPHUSDT**: 1 episodes, 1 positive, Σ $ +15; out-of-episode bursts 87 · trades 73 · Σ $ -486 | | | | | | | | | |
| 2026-09-08 16:50 | 0 | 2.00 | 1 | +15 | 1 · +15 | 0 · +0 | 0 · +0 | +16 · +64.5 | 0 |
| **GUSDT**: 2 episodes, 1 positive, Σ $ +11; out-of-episode bursts 76 · trades 70 · Σ $ -667 | | | | | | | | | |
| 2026-09-18 15:37 | 7 | 2.00 | 2 | +39 | 2 · +39 | 0 · +0 | 0 · +0 | +42 · +91.8 | 0 |
| 2026-09-18 16:45 | 1 | 3.00 | 2 | -28 | 0 · +0 | 2 · -28 | 0 · +0 | +14 · +55.0 | 2 |
| **LYNUSDT**: 1 episodes, 1 positive, Σ $ +11; out-of-episode bursts 30 · trades 25 · Σ $ -398 | | | | | | | | | |
| 2026-10-01 01:02 | 0 | 2.00 | 1 | +11 | 1 · +11 | 0 · +0 | 0 · +0 | +14 · +54.1 | 0 |
| **1000PEPEUSDT**: 1 episodes, 1 positive, Σ $ +10; out-of-episode bursts 84 · trades 29 · Σ $ -226 | | | | | | | | | |
| 2026-09-21 19:47 | 0 | 3.00 | 1 | +10 | 1 · +10 | 0 · +0 | 0 · +0 | +11 · +43.2 | 0 |
| **牛来USDT**: 4 episodes, 1 positive, Σ $ +7; out-of-episode bursts 149 · trades 129 · Σ $ -1,294 | | | | | | | | | |
| 2026-09-05 13:24 | 0 | 2.00 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-09-11 07:57 | 1 | 2.00 | 2 | -19 | 0 · +0 | 2 · -19 | 0 · +0 | +11 · +23.7 | 2 |
| 2026-09-11 08:12 | 0 | 3.00 | 1 | -6 | 0 · +0 | 1 · -6 | 0 · +0 | +5 · +18.2 | 1 |
| 2026-09-11 13:39 | 0 | 2.00 | 1 | +38 | 1 · +38 | 0 · +0 | 0 · +0 | +40 · +158.9 | 0 |
| **VTHOUSDT**: 3 episodes, 1 positive, Σ $ +6; out-of-episode bursts 52 · trades 45 · Σ $ -252 | | | | | | | | | |
| 2026-09-10 13:12 | 0 | 2.00 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +7 · +26.1 | 1 |
| 2026-09-13 09:04 | 9 | 2.00 | 3 | +31 | 2 · +41 | 1 · -10 | 0 · +0 | +44 · +90.5 | 1 |
| … 316 more episodes in the csv | | | | | | | | | |

**best episode 1 — MMTUSDT 2026-07-31 15:41, 1 trades, Σ $ print +330**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-31 15:41:53 | short | cap 30 min | +1327.1 | +1320.1 | +1821.6 · 486911 | +330 |

**best episode 2 — LSKUSDT 2026-09-15 18:29, 1 trades, Σ $ print +95**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-15 18:29:19 | long | cap 30 min | +387.6 | +380.6 | +603.0 · 1547887 | +95 |

**best episode 3 — ACEUSDT 2026-08-14 14:59, 1 trades, Σ $ print +58**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-14 14:59:48 | long | take | +237.2 | +232.3 | +237.6 · 18249 | +58 |

**best episode 4 — BANKUSDT 2026-07-17 14:06, 2 trades, Σ $ print +58**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-17 14:06:02 | long | take | +109.3 | +104.4 | +110.7 · 11 | +26 |
| 2026-07-17 14:13:58 | long | take | +132.6 | +127.7 | +133.8 · 14 | +32 |

**best episode 5 — YFIUSDT 2026-07-06 20:37, 2 trades, Σ $ print +50**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-06 20:37:27 | long | take | +51.3 | +46.4 | +58.7 · 5 | +12 |
| 2026-07-06 20:37:27 | long | take | +156.7 | +151.8 | +160.3 · 304 | +38 |

**worst episode 1 — JCTUSDT 2026-11-08 21:57, 3 trades, Σ $ print -93**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-11-08 21:57:31 | long | stop | -103.1 | -110.1 | +56.2 · 4 | -28 |
| 2026-11-08 21:57:31 | long | stop | -83.2 | -90.2 | +78.6 · 3 | -23 |
| 2026-11-08 21:57:31 | long | stop | -165.1 | -172.1 | +31.6 · 2 | -43 |

**worst episode 2 — DEXEUSDT 2026-07-26 04:56, 1 trades, Σ $ print -72**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-26 04:56:47 | short | stop | -279.6 | -286.6 | +402.7 · 63884 | -72 |

**worst episode 3 — TUTUSDT 2026-08-08 17:08, 1 trades, Σ $ print -63**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-08 17:08:32 | long | stop | -246.0 | -253.0 | +0.0 · 0 | -63 |

**worst episode 4 — LSKUSDT 2026-09-13 02:56, 3 trades, Σ $ print -62**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-13 02:56:06 | long | stop | -33.1 | -40.1 | +122.4 · 20584 | -10 |
| 2026-09-13 03:07:25 | long | stop | -129.2 | -136.2 | +77.2 · 3 | -34 |
| 2026-09-13 03:14:32 | long | stop | -64.0 | -71.0 | +15.2 · 3 | -18 |

**worst episode 5 — LABUSDT 2026-07-09 19:38, 2 trades, Σ $ print -55**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-09 19:38:20 | long | stop | -24.4 | -31.4 | +0.0 · 0 | -8 |
| 2026-07-09 19:38:24 | long | stop | -183.3 | -190.3 | +0.0 · 0 | -48 |

### E2 × T0

Coins with Σ $ > 0: 51 of 346; Σ $ of the positive +1,464, of the negative -75,434. Coin × months with Σ $ > 0: 108 of 639.

| coin | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ | episodes | out-of-episode bursts n · trades · Σ $ |
|---|---|---|---|---|---|---|---|---|
| KOMAUSDT | 74 | +251 | +454 | 21 · +921 | 42 · -627 | 11 · -43 | 55 | 0 · 0 · +0 |
| EPICUSDT | 14 | +132 | +170 | 6 · +193 | 5 · -51 | 3 · -11 | 13 | 0 · 0 · +0 |
| ZBTUSDT | 13 | +102 | +138 | 6 · +146 | 5 · -38 | 2 · -5 | 10 | 0 · 0 · +0 |
| TAIKOUSDT | 26 | +88 | +159 | 6 · +296 | 16 · -170 | 4 · -38 | 24 | 0 · 0 · +0 |
| MTLUSDT | 1 | +88 | +91 | 1 · +88 | 0 · +0 | 0 · +0 | 1 | 0 · 0 · +0 |
| GUAUSDT | 13 | +81 | +116 | 5 · +211 | 6 · -91 | 2 · -39 | 13 | 0 · 0 · +0 |
| TAGUSDT | 7 | +64 | +83 | 1 · +122 | 5 · -55 | 1 · -3 | 7 | 0 · 0 · +0 |
| AIOUSDT | 4 | +56 | +67 | 2 · +69 | 2 · -13 | 0 · +0 | 3 | 0 · 0 · +0 |
| NFPUSDT | 16 | +52 | +95 | 6 · +269 | 9 · -213 | 1 · -5 | 13 | 0 · 0 · +0 |
| RAYSOLUSDT | 9 | +45 | +70 | 4 · +63 | 3 · -17 | 2 · -1 | 6 | 0 · 0 · +0 |
| C98USDT | 5 | +41 | +55 | 3 · +57 | 2 · -15 | 0 · +0 | 4 | 0 · 0 · +0 |
| WLFIUSDT | 1 | +38 | +40 | 1 · +38 | 0 · +0 | 0 · +0 | 1 | 0 · 0 · +0 |
| JCTUSDT | 285 | -2,312 | -1,530 | 52 · +586 | 173 · -2,578 | 60 · -320 | 192 | 0 · 0 · +0 |
| 龙虾USDT | 316 | -2,458 | -1,592 | 62 · +755 | 172 · -2,756 | 82 · -458 | 209 | 0 · 0 · +0 |
| BTWUSDT | 246 | -2,721 | -2,047 | 43 · +592 | 128 · -2,984 | 75 · -330 | 172 | 0 · 0 · +0 |
| AKEUSDT | 840 | -6,730 | -4,427 | 119 · +1,998 | 526 · -7,781 | 195 · -946 | 514 | 0 · 0 · +0 |

| coin · month | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ |
|---|---|---|---|---|---|---|
| KOMAUSDT · 2026-07 | 38 | +341 | +445 | 10 · +698 | 23 · -340 | 5 · -16 |
| TACUSDT · 2026-07 | 26 | +147 | +218 | 5 · +417 | 18 · -251 | 3 · -19 |
| EPICUSDT · 2026-07 | 8 | +133 | +155 | 4 · +171 | 4 · -37 | 0 · +0 |
| 1000RATSUSDT · 2026-07 | 4 | +123 | +134 | 2 · +138 | 2 · -15 | 0 · +0 |
| ZBTUSDT · 2026-08 | 12 | +108 | +141 | 6 · +146 | 4 · -33 | 2 · -5 |
| GUAUSDT · 2026-08 | 4 | +105 | +116 | 3 · +137 | 0 · +0 | 1 · -32 |
| TAIKOUSDT · 2026-07 | 26 | +88 | +159 | 6 · +296 | 16 · -170 | 4 · -38 |
| MTLUSDT · 2026-09 | 1 | +88 | +91 | 1 · +88 | 0 · +0 | 0 · +0 |
| UAIUSDT · 2026-07 | 6 | +68 | +84 | 4 · +77 | 1 · -8 | 1 · +0 |
| TAGUSDT · 2026-07 | 6 | +67 | +84 | 1 · +122 | 5 · -55 | 0 · +0 |
| FLOCKUSDT · 2026-08 | 2 | +60 | +65 | 2 · +60 | 0 · +0 | 0 · +0 |
| ZKCUSDT · 2026-08 | 12 | +58 | +91 | 5 · +130 | 6 · -60 | 1 · -11 |
| BTWUSDT · 2026-10 | 93 | -1,740 | -1,485 | 12 · +94 | 53 · -1,686 | 28 · -148 |
| AKEUSDT · 2026-07 | 294 | -1,911 | -1,105 | 36 · +733 | 212 · -2,470 | 46 · -175 |
| LSKUSDT · 2026-09 | 239 | -1,974 | -1,319 | 51 · +717 | 137 · -2,428 | 51 · -263 |
| AKEUSDT · 2026-09 | 262 | -2,257 | -1,538 | 35 · +549 | 145 · -2,441 | 82 · -364 |

Episodes with trades 7518 on 346 coins; of 100 episodes 20 positive; Σ $ -73,970; Σ without the best episode -74,362, without the best coin -74,221; months with ≥ 1 episode: 5. Episode table: coin groups by Σ $, episodes in time order; full table → csv.

| coin / episode start GMT+4 | length min | trigger value | trades | Σ $ print | wins n · $ | stops n · $ | small minuses n · $ | МПП Σ $ · best bps | stops in a row |
|---|---|---|---|---|---|---|---|---|---|
| **KOMAUSDT**: 55 episodes, 16 positive, Σ $ +251; out-of-episode bursts 0 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-07-30 09:28 | 0 | 4.22 | 1 | +3 | 1 · +3 | 0 · +0 | 0 · +0 | +7 · +27.9 | 0 |
| 2026-07-30 13:24 | 0 | 2.76 | 1 | +50 | 1 · +50 | 0 · +0 | 0 · +0 | +63 · +252.0 | 0 |
| 2026-07-30 14:10 | 0 | 9.61 | 1 | -25 | 0 · +0 | 1 · -25 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-30 16:19 | 9 | 9.13 | 2 | +100 | 1 · +109 | 1 · -10 | 0 · +0 | +182 · +715.4 | 1 |
| 2026-07-30 17:58 | 0 | 2.70 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-30 18:18 | 0 | 5.93 | 1 | +6 | 1 · +6 | 0 · +0 | 0 · +0 | +14 · +55.7 | 0 |
| 2026-07-30 19:25 | 0 | 7.56 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +11 · +42.5 | 1 |
| 2026-07-30 21:06 | 15 | 20.85 | 2 | -2 | 1 · +14 | 1 · -17 | 0 · +0 | +95 · +337.8 | 1 |
| 2026-07-31 06:17 | 0 | 8.19 | 1 | +392 | 1 · +392 | 0 · +0 | 0 · +0 | +663 · +2650.6 | 0 |
| 2026-07-31 07:44 | 0 | 5.43 | 2 | -28 | 1 · +1 | 1 · -30 | 0 · +0 | +63 · +223.5 | 1 |
| 2026-07-31 09:14 | 0 | 23.19 | 1 | -51 | 0 · +0 | 1 · -51 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-31 11:13 | 27 | 3.67 | 4 | +100 | 1 · +116 | 2 · -14 | 1 · -2 | +182 · +672.1 | 2 |
| 2026-07-31 12:17 | 0 | 5.16 | 1 | +1 | 1 · +1 | 0 · +0 | 0 · +0 | +7 · +27.5 | 0 |
| 2026-07-31 13:52 | 4 | 4.33 | 2 | -11 | 0 · +0 | 1 · -7 | 1 · -4 | +5 · +17.7 | 1 |
| 2026-07-31 15:11 | 14 | 28.07 | 4 | -48 | 0 · +0 | 4 · -48 | 0 · +0 | +31 · +78.8 | 4 |
| 2026-07-31 15:44 | 0 | 6.98 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +7 · +26.8 | 1 |
| 2026-07-31 16:09 | 16 | 8.05 | 4 | -24 | 0 · +0 | 3 · -20 | 1 · -4 | +38 · +99.6 | 3 |
| 2026-07-31 16:46 | 0 | 8.29 | 1 | -1 | 0 · +0 | 0 · +0 | 1 · -1 | +4 · +16.3 | 0 |
| 2026-07-31 17:57 | 0 | 6.56 | 1 | -24 | 0 · +0 | 1 · -24 | 0 · +0 | +5 · +19.7 | 1 |
| 2026-07-31 18:34 | 0 | 50.52 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +2 · +6.3 | 1 |
| 2026-07-31 19:12 | 1 | 6.22 | 2 | -5 | 1 · +4 | 1 · -8 | 0 · +0 | +16 · +63.5 | 1 |
| 2026-07-31 19:59 | 12 | 20.46 | 2 | -50 | 0 · +0 | 1 · -45 | 1 · -5 | +31 · +61.7 | 1 |
| 2026-07-31 21:10 | 0 | 14.45 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +22 · +87.5 | 1 |
| 2026-08-01 04:37 | 0 | 5.86 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +9 · +35.5 | 1 |
| 2026-08-01 05:01 | 0 | 6.29 | 1 | -12 | 0 · +0 | 1 · -12 | 0 · +0 | +45 · +181.2 | 1 |
| 2026-08-01 05:56 | 0 | 8.03 | 1 | -25 | 0 · +0 | 1 · -25 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-08-01 07:16 | 0 | 7.99 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +13 · +51.3 | 1 |
| 2026-08-01 09:30 | 0 | 9.10 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +7 · +28.8 | 1 |
| 2026-08-01 10:44 | 0 | 4.23 | 1 | -4 | 0 · +0 | 0 · +0 | 1 · -4 | +0 · +0.0 | 0 |
| 2026-08-01 11:03 | 0 | 4.77 | 1 | +18 | 1 · +18 | 0 · +0 | 0 · +0 | +35 · +141.1 | 0 |
| … 7488 more episodes in the csv | | | | | | | | | |

**best episode 1 — KOMAUSDT 2026-07-31 06:17, 1 trades, Σ $ print +392**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-31 06:17:10 | long | stall | +1575.0 | +1568.0 | +2650.6 · 10345 | +392 |

**best episode 2 — TACUSDT 2026-07-08 13:04, 1 trades, Σ $ print +290**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-08 13:04:30 | short | stall | +1165.4 | +1158.4 | +1326.7 · 5470 | +290 |

**best episode 3 — AKEUSDT 2026-07-15 18:15, 1 trades, Σ $ print +259**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-15 18:15:11 | long | stall | +1043.4 | +1036.4 | +1323.3 · 11523 | +259 |

**best episode 4 — AGTUSDT 2026-10-15 23:57, 1 trades, Σ $ print +157**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-15 23:57:29 | long | stall | +633.4 | +626.4 | +1405.7 · 2016 | +157 |

**best episode 5 — GPSUSDT 2026-08-18 05:59, 11 trades, Σ $ print +154**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-18 05:59:18 | long | stall | -7.1 | -14.1 | +17.8 · 35 | -4 |
| 2026-08-18 06:01:46 | long | stop | -12.4 | -19.4 | +0.0 · 0 | -5 |
| 2026-08-18 06:02:14 | long | stall | +1.2 | -5.8 | +23.0 · 14 | -1 |
| 2026-08-18 06:03:36 | long | stall | -0.6 | -7.6 | +8.3 · 91 | -2 |
| 2026-08-18 06:04:18 | long | stall | -11.2 | -18.2 | +0.6 · 0 | -5 |
| 2026-08-18 06:04:54 | long | stop | -13.5 | -20.5 | +0.6 · 7 | -5 |
| 2026-08-18 06:07:13 | long | stop | -14.2 | -21.2 | +0.0 · 0 | -5 |
| 2026-08-18 06:08:04 | long | stop | -11.8 | -18.8 | +0.6 · 1025 | -5 |
| 2026-08-18 06:19:34 | long | stall | -1.8 | -8.8 | +15.4 · 1 | -2 |
| 2026-08-18 06:24:33 | long | stall | +47.5 | +40.5 | +68.3 · 6860 | +10 |
| … 1 more trades | | | | | | |

**worst episode 1 — ICNTUSDT 2026-08-03 11:59, 2 trades, Σ $ print -483**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-03 11:59:42 | short | stop | -1176.5 | -1183.5 | +11.8 · 3 | -296 |
| 2026-08-03 11:59:42 | short | stop | -742.5 | -749.5 | +200.4 · 3 | -187 |

**worst episode 2 — BTWUSDT 2026-10-04 02:35, 1 trades, Σ $ print -379**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-04 02:35:02 | short | stop | -1507.2 | -1514.2 | +108.0 · 19 | -379 |

**worst episode 3 — TRUMPUSDT 2026-08-22 09:10, 2 trades, Σ $ print -331**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-22 09:10:56 | short | stop | -803.8 | -810.8 | +0.0 · 0 | -203 |
| 2026-08-22 09:10:56 | short | stop | -505.8 | -512.8 | +0.0 · 0 | -128 |

**worst episode 4 — STBLUSDT 2026-10-16 05:24, 1 trades, Σ $ print -274**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-16 05:24:51 | short | stop | -1089.4 | -1096.4 | +101.1 · 2 | -274 |

**worst episode 5 — HAEDALUSDT 2026-10-27 19:36, 1 trades, Σ $ print -273**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-27 19:36:32 | short | stop | -1083.2 | -1090.2 | +431.0 · 3 | -273 |

### E2 × T1

Coins with Σ $ > 0: 54 of 335; Σ $ of the positive +1,495, of the negative -67,320. Coin × months with Σ $ > 0: 103 of 612.

| coin | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ | episodes | out-of-episode bursts n · trades · Σ $ |
|---|---|---|---|---|---|---|---|---|
| KOMAUSDT | 71 | +163 | +358 | 19 · +825 | 41 · -619 | 11 · -43 | 52 | 3 · 3 · +88 |
| EPICUSDT | 14 | +132 | +170 | 6 · +193 | 5 · -51 | 3 · -11 | 13 | 0 · 0 · +0 |
| ZBTUSDT | 13 | +102 | +138 | 6 · +146 | 5 · -38 | 2 · -5 | 10 | 0 · 0 · +0 |
| TAIKOUSDT | 21 | +101 | +159 | 4 · +291 | 15 · -164 | 2 · -26 | 20 | 5 · 5 · -13 |
| MTLUSDT | 1 | +88 | +91 | 1 · +88 | 0 · +0 | 0 · +0 | 1 | 0 · 0 · +0 |
| GUAUSDT | 12 | +87 | +120 | 5 · +211 | 6 · -91 | 1 · -32 | 12 | 1 · 1 · -7 |
| NFPUSDT | 13 | +84 | +120 | 6 · +269 | 7 · -185 | 0 · +0 | 11 | 3 · 3 · -33 |
| TAGUSDT | 7 | +64 | +83 | 1 · +122 | 5 · -55 | 1 · -3 | 7 | 0 · 0 · +0 |
| AIOUSDT | 2 | +62 | +67 | 1 · +67 | 1 · -5 | 0 · +0 | 2 | 2 · 2 · -6 |
| RAYSOLUSDT | 9 | +45 | +70 | 4 · +63 | 3 · -17 | 2 · -1 | 6 | 0 · 0 · +0 |
| YFIUSDT | 8 | +45 | +67 | 3 · +76 | 4 · -28 | 1 · -3 | 5 | 2 · 2 · -10 |
| FUSDT | 2 | +40 | +46 | 2 · +40 | 0 · +0 | 0 · +0 | 2 | 1 · 1 · -5 |
| AGTUSDT | 85 | -2,125 | -1,892 | 7 · +246 | 65 · -2,232 | 13 · -140 | 64 | 9 · 9 · -56 |
| 龙虾USDT | 265 | -2,176 | -1,450 | 52 · +684 | 149 · -2,488 | 64 · -372 | 184 | 56 · 52 · -276 |
| BTWUSDT | 207 | -2,540 | -1,972 | 35 · +573 | 113 · -2,844 | 59 · -270 | 152 | 44 · 39 · -181 |
| AKEUSDT | 679 | -5,753 | -3,891 | 101 · +1,797 | 441 · -6,808 | 137 · -741 | 465 | 201 · 166 · -1,024 |

| coin · month | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ |
|---|---|---|---|---|---|---|
| KOMAUSDT · 2026-07 | 38 | +341 | +445 | 10 · +698 | 23 · -340 | 5 · -16 |
| TACUSDT · 2026-07 | 21 | +142 | +200 | 4 · +386 | 14 · -225 | 3 · -19 |
| EPICUSDT · 2026-07 | 8 | +133 | +155 | 4 · +171 | 4 · -37 | 0 · +0 |
| 1000RATSUSDT · 2026-07 | 4 | +123 | +134 | 2 · +138 | 2 · -15 | 0 · +0 |
| ZBTUSDT · 2026-08 | 12 | +108 | +141 | 6 · +146 | 4 · -33 | 2 · -5 |
| GUAUSDT · 2026-08 | 4 | +105 | +116 | 3 · +137 | 0 · +0 | 1 · -32 |
| TAIKOUSDT · 2026-07 | 21 | +101 | +159 | 4 · +291 | 15 · -164 | 2 · -26 |
| MTLUSDT · 2026-09 | 1 | +88 | +91 | 1 · +88 | 0 · +0 | 0 · +0 |
| NFPUSDT · 2026-07 | 13 | +84 | +120 | 6 · +269 | 7 · -185 | 0 · +0 |
| UAIUSDT · 2026-07 | 6 | +68 | +84 | 4 · +77 | 1 · -8 | 1 · +0 |
| TAGUSDT · 2026-07 | 6 | +67 | +84 | 1 · +122 | 5 · -55 | 0 · +0 |
| AIOUSDT · 2026-08 | 2 | +62 | +67 | 1 · +67 | 1 · -5 | 0 · +0 |
| QUSDT · 2026-10 | 108 | -1,574 | -1,278 | 15 · +383 | 71 · -1,819 | 22 · -138 |
| BTWUSDT · 2026-10 | 76 | -1,689 | -1,481 | 7 · +80 | 48 · -1,647 | 21 · -123 |
| LSKUSDT · 2026-09 | 216 | -1,842 | -1,250 | 46 · +684 | 124 · -2,271 | 46 · -255 |
| AKEUSDT · 2026-09 | 198 | -1,902 | -1,359 | 30 · +500 | 116 · -2,149 | 52 · -254 |

Episodes with trades 6780 on 335 coins; of 100 episodes 20 positive; Σ $ -65,825; Σ without the best episode -66,217, without the best coin -65,988; months with ≥ 1 episode: 5. Episode table: coin groups by Σ $, episodes in time order; full table → csv.

| coin / episode start GMT+4 | length min | trigger value | trades | Σ $ print | wins n · $ | stops n · $ | small minuses n · $ | МПП Σ $ · best bps | stops in a row |
|---|---|---|---|---|---|---|---|---|---|
| **KOMAUSDT**: 52 episodes, 14 positive, Σ $ +163; out-of-episode bursts 3 · trades 3 · Σ $ +88 | | | | | | | | | |
| 2026-07-30 09:28 | 0 | 4.37 | 1 | +3 | 1 · +3 | 0 · +0 | 0 · +0 | +7 · +27.9 | 0 |
| 2026-07-30 13:24 | 0 | 2.29 | 1 | +50 | 1 · +50 | 0 · +0 | 0 · +0 | +63 · +252.0 | 0 |
| 2026-07-30 14:10 | 0 | 4.40 | 1 | -25 | 0 · +0 | 1 · -25 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-30 16:19 | 9 | 2.62 | 2 | +100 | 1 · +109 | 1 · -10 | 0 · +0 | +182 · +715.4 | 1 |
| 2026-07-30 17:58 | 0 | 2.75 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-30 18:18 | 0 | 1.74 | 1 | +6 | 1 · +6 | 0 · +0 | 0 · +0 | +14 · +55.7 | 0 |
| 2026-07-30 19:25 | 0 | 3.57 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +11 · +42.5 | 1 |
| 2026-07-30 21:06 | 15 | 3.68 | 2 | -2 | 1 · +14 | 1 · -17 | 0 · +0 | +95 · +337.8 | 1 |
| 2026-07-31 06:17 | 0 | 5.92 | 1 | +392 | 1 · +392 | 0 · +0 | 0 · +0 | +663 · +2650.6 | 0 |
| 2026-07-31 07:44 | 0 | 2.19 | 2 | -28 | 1 · +1 | 1 · -30 | 0 · +0 | +63 · +223.5 | 1 |
| 2026-07-31 09:14 | 0 | 5.78 | 1 | -51 | 0 · +0 | 1 · -51 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-31 11:13 | 27 | 1.05 | 4 | +100 | 1 · +116 | 2 · -14 | 1 · -2 | +182 · +672.1 | 2 |
| 2026-07-31 12:17 | 0 | 2.86 | 1 | +1 | 1 · +1 | 0 · +0 | 0 · +0 | +7 · +27.5 | 0 |
| 2026-07-31 13:52 | 4 | 1.36 | 2 | -11 | 0 · +0 | 1 · -7 | 1 · -4 | +5 · +17.7 | 1 |
| 2026-07-31 15:11 | 14 | 5.90 | 4 | -48 | 0 · +0 | 4 · -48 | 0 · +0 | +31 · +78.8 | 4 |
| 2026-07-31 15:44 | 0 | 2.62 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +7 · +26.8 | 1 |
| 2026-07-31 16:09 | 16 | 2.82 | 4 | -24 | 0 · +0 | 3 · -20 | 1 · -4 | +38 · +99.6 | 3 |
| 2026-07-31 16:46 | 0 | 3.73 | 1 | -1 | 0 · +0 | 0 · +0 | 1 · -1 | +4 · +16.3 | 0 |
| 2026-07-31 17:57 | 0 | 3.11 | 1 | -24 | 0 · +0 | 1 · -24 | 0 · +0 | +5 · +19.7 | 1 |
| 2026-07-31 18:34 | 0 | 4.09 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +2 · +6.3 | 1 |
| 2026-07-31 19:12 | 1 | 4.67 | 2 | -5 | 1 · +4 | 1 · -8 | 0 · +0 | +16 · +63.5 | 1 |
| 2026-07-31 19:59 | 12 | 4.10 | 2 | -50 | 0 · +0 | 1 · -45 | 1 · -5 | +31 · +61.7 | 1 |
| 2026-07-31 21:10 | 0 | 2.03 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +22 · +87.5 | 1 |
| 2026-08-01 04:37 | 0 | 3.04 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +9 · +35.5 | 1 |
| 2026-08-01 05:01 | 0 | 3.92 | 1 | -12 | 0 · +0 | 1 · -12 | 0 · +0 | +45 · +181.2 | 1 |
| 2026-08-01 05:56 | 0 | 2.33 | 1 | -25 | 0 · +0 | 1 · -25 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-08-01 07:16 | 0 | 3.32 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +13 · +51.3 | 1 |
| 2026-08-01 09:30 | 0 | 3.16 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +7 · +28.8 | 1 |
| 2026-08-01 10:44 | 0 | 5.20 | 1 | -4 | 0 · +0 | 0 · +0 | 1 · -4 | +0 · +0.0 | 0 |
| 2026-08-01 12:14 | 0 | 2.95 | 1 | +14 | 1 · +14 | 0 · +0 | 0 · +0 | +19 · +76.1 | 0 |
| … 6750 more episodes in the csv | | | | | | | | | |

**best episode 1 — KOMAUSDT 2026-07-31 06:17, 1 trades, Σ $ print +392**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-31 06:17:10 | long | stall | +1575.0 | +1568.0 | +2650.6 · 10345 | +392 |

**best episode 2 — TACUSDT 2026-07-08 13:04, 1 trades, Σ $ print +290**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-08 13:04:30 | short | stall | +1165.4 | +1158.4 | +1326.7 · 5470 | +290 |

**best episode 3 — AKEUSDT 2026-07-15 18:15, 1 trades, Σ $ print +259**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-15 18:15:11 | long | stall | +1043.4 | +1036.4 | +1323.3 · 11523 | +259 |

**best episode 4 — AGTUSDT 2026-10-15 23:57, 1 trades, Σ $ print +157**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-15 23:57:29 | long | stall | +633.4 | +626.4 | +1405.7 · 2016 | +157 |

**best episode 5 — BRUSDT 2026-09-16 20:52, 2 trades, Σ $ print +142**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-16 20:52:05 | long | stop | -25.3 | -32.3 | +0.0 · 0 | -8 |
| 2026-09-16 21:00:11 | long | stall | +607.7 | +600.7 | +823.2 · 450 | +150 |

**worst episode 1 — ICNTUSDT 2026-08-03 11:59, 2 trades, Σ $ print -483**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-03 11:59:42 | short | stop | -1176.5 | -1183.5 | +11.8 · 3 | -296 |
| 2026-08-03 11:59:42 | short | stop | -742.5 | -749.5 | +200.4 · 3 | -187 |

**worst episode 2 — BTWUSDT 2026-10-04 02:35, 1 trades, Σ $ print -379**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-04 02:35:02 | short | stop | -1507.2 | -1514.2 | +108.0 · 19 | -379 |

**worst episode 3 — TRUMPUSDT 2026-08-22 09:10, 2 trades, Σ $ print -331**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-22 09:10:56 | short | stop | -803.8 | -810.8 | +0.0 · 0 | -203 |
| 2026-08-22 09:10:56 | short | stop | -505.8 | -512.8 | +0.0 · 0 | -128 |

**worst episode 4 — STBLUSDT 2026-10-16 05:24, 1 trades, Σ $ print -274**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-16 05:24:51 | short | stop | -1089.4 | -1096.4 | +101.1 · 2 | -274 |

**worst episode 5 — HAEDALUSDT 2026-10-27 19:36, 1 trades, Σ $ print -273**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-27 19:36:32 | short | stop | -1083.2 | -1090.2 | +431.0 · 3 | -273 |

### E2 × T2

Coins with Σ $ > 0: 51 of 338; Σ $ of the positive +1,399, of the negative -38,233. Coin × months with Σ $ > 0: 103 of 607.

| coin | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ | episodes | out-of-episode bursts n · trades · Σ $ |
|---|---|---|---|---|---|---|---|---|
| EPICUSDT | 10 | +129 | +157 | 4 · +183 | 4 · -45 | 2 · -9 | 9 | 4 · 4 · +3 |
| ZBTUSDT | 10 | +114 | +141 | 6 · +146 | 4 · -32 | 0 · +0 | 9 | 3 · 3 · -11 |
| TAGUSDT | 4 | +89 | +100 | 1 · +122 | 2 · -30 | 1 · -3 | 4 | 3 · 3 · -25 |
| MTLUSDT | 1 | +88 | +91 | 1 · +88 | 0 · +0 | 0 · +0 | 1 | 0 · 0 · +0 |
| GUAUSDT | 10 | +86 | +113 | 4 · +158 | 4 · -34 | 2 · -39 | 10 | 3 · 3 · -5 |
| TAIKOUSDT | 9 | +76 | +100 | 2 · +137 | 7 · -62 | 0 · +0 | 9 | 17 · 17 · +13 |
| AIOUSDT | 2 | +69 | +75 | 2 · +69 | 0 · +0 | 0 · +0 | 2 | 2 · 2 · -13 |
| DOODUSDT | 34 | +63 | +156 | 9 · +322 | 15 · -202 | 10 · -57 | 20 | 48 · 39 · -159 |
| KGENUSDT | 9 | +62 | +87 | 2 · +105 | 5 · -32 | 2 · -11 | 7 | 1 · 1 · -48 |
| VICUSDT | 6 | +53 | +69 | 3 · +72 | 2 · -13 | 1 · -5 | 6 | 7 · 7 · -30 |
| C98USDT | 5 | +41 | +55 | 3 · +57 | 2 · -15 | 0 · +0 | 4 | 0 · 0 · +0 |
| RAYSOLUSDT | 6 | +39 | +55 | 3 · +50 | 2 · -11 | 1 · -1 | 4 | 3 · 3 · +6 |
| AINUSDT | 53 | -1,119 | -974 | 6 · +106 | 37 · -1,123 | 10 · -103 | 41 | 71 · 63 · -825 |
| JCTUSDT | 101 | -1,156 | -879 | 15 · +92 | 70 · -1,185 | 16 · -63 | 56 | 199 · 184 · -1,156 |
| BTWUSDT | 96 | -1,691 | -1,427 | 15 · +320 | 61 · -1,920 | 20 · -91 | 65 | 161 · 150 · -1,031 |
| AKEUSDT | 287 | -2,870 | -2,083 | 36 · +811 | 180 · -3,328 | 71 · -353 | 165 | 643 · 553 · -3,860 |

| coin · month | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ |
|---|---|---|---|---|---|---|
| EPICUSDT · 2026-07 | 6 | +137 | +153 | 3 · +168 | 3 · -31 | 0 · +0 |
| 1000RATSUSDT · 2026-07 | 4 | +123 | +134 | 2 · +138 | 2 · -15 | 0 · +0 |
| ZBTUSDT · 2026-08 | 9 | +119 | +144 | 6 · +146 | 3 · -27 | 0 · +0 |
| TAGUSDT · 2026-07 | 3 | +92 | +100 | 1 · +122 | 2 · -30 | 0 · +0 |
| MTLUSDT · 2026-09 | 1 | +88 | +91 | 1 · +88 | 0 · +0 | 0 · +0 |
| KOMAUSDT · 2026-07 | 10 | +82 | +109 | 5 · +183 | 5 · -102 | 0 · +0 |
| TAIKOUSDT · 2026-07 | 9 | +76 | +100 | 2 · +137 | 7 · -62 | 0 · +0 |
| DOODUSDT · 2026-10 | 29 | +75 | +155 | 8 · +311 | 15 · -202 | 6 · -33 |
| KGENUSDT · 2026-11 | 8 | +68 | +90 | 2 · +105 | 4 · -26 | 2 · -11 |
| AIOUSDT · 2026-08 | 1 | +67 | +69 | 1 · +67 | 0 · +0 | 0 · +0 |
| UAIUSDT · 2026-07 | 3 | +62 | +70 | 2 · +62 | 0 · +0 | 1 · +0 |
| FLOCKUSDT · 2026-08 | 2 | +60 | +65 | 2 · +60 | 0 · +0 | 0 · +0 |
| AINUSDT · 2026-10 | 42 | -807 | -692 | 5 · +97 | 30 · -833 | 7 · -71 |
| AKEUSDT · 2026-11 | 56 | -876 | -722 | 6 · +70 | 38 · -832 | 12 · -114 |
| AKEUSDT · 2026-09 | 115 | -1,240 | -925 | 17 · +212 | 65 · -1,303 | 33 · -150 |
| BTWUSDT · 2026-10 | 35 | -1,261 | -1,165 | 3 · +37 | 28 · -1,262 | 4 · -36 |

Episodes with trades 3234 on 338 coins; of 100 episodes 20 positive; Σ $ -36,834; Σ without the best episode -37,093, without the best coin -36,963; months with ≥ 1 episode: 5. Episode table: coin groups by Σ $, episodes in time order; full table → csv.

| coin / episode start GMT+4 | length min | trigger value | trades | Σ $ print | wins n · $ | stops n · $ | small minuses n · $ | МПП Σ $ · best bps | stops in a row |
|---|---|---|---|---|---|---|---|---|---|
| **EPICUSDT**: 9 episodes, 4 positive, Σ $ +129; out-of-episode bursts 4 · trades 4 · Σ $ +3 | | | | | | | | | |
| 2026-07-07 10:53 | 0 | 14.57 | 2 | -21 | 0 · +0 | 2 · -21 | 0 · +0 | +0 · +0.0 | 2 |
| 2026-07-07 11:17 | 0 | 13.15 | 1 | +53 | 1 · +53 | 0 · +0 | 0 · +0 | +69 · +276.8 | 0 |
| 2026-07-25 11:57 | 0 | 5.46 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +2 · +9.0 | 1 |
| 2026-07-27 10:17 | 0 | 5.61 | 1 | +94 | 1 · +94 | 0 · +0 | 0 · +0 | +117 · +468.5 | 0 |
| 2026-07-30 11:00 | 0 | 45.38 | 1 | +21 | 1 · +21 | 0 · +0 | 0 · +0 | +31 · +122.2 | 0 |
| 2026-08-01 17:45 | 0 | 14.96 | 1 | -3 | 0 · +0 | 0 · +0 | 1 · -3 | +9 · +35.1 | 0 |
| 2026-09-20 00:03 | 0 | 9.75 | 1 | +15 | 1 · +15 | 0 · +0 | 0 · +0 | +32 · +126.3 | 0 |
| 2026-09-20 18:47 | 0 | 26.64 | 1 | -13 | 0 · +0 | 1 · -13 | 0 · +0 | +3 · +11.6 | 1 |
| 2026-10-20 11:20 | 0 | 13.30 | 1 | -7 | 0 · +0 | 0 · +0 | 1 · -7 | +2 · +9.8 | 0 |
| **ZBTUSDT**: 9 episodes, 6 positive, Σ $ +114; out-of-episode bursts 3 · trades 3 · Σ $ -11 | | | | | | | | | |
| 2026-07-01 15:11 | 0 | 7.49 | 1 | -5 | 0 · +0 | 1 · -5 | 0 · +0 | +1 · +4.2 | 1 |
| 2026-08-05 23:56 | 0 | 27.06 | 1 | +14 | 1 · +14 | 0 · +0 | 0 · +0 | +21 · +84.3 | 0 |
| 2026-08-06 18:11 | 0 | 17.54 | 1 | +33 | 1 · +33 | 0 · +0 | 0 · +0 | +57 · +229.6 | 0 |
| 2026-08-06 18:41 | 0 | 11.29 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +2 · +8.4 | 1 |
| 2026-08-06 18:59 | 0 | 11.73 | 1 | +35 | 1 · +35 | 0 · +0 | 0 · +0 | +82 · +327.0 | 0 |
| 2026-08-06 20:26 | 0 | 8.00 | 1 | +22 | 1 · +22 | 0 · +0 | 0 · +0 | +38 · +151.0 | 0 |
| 2026-08-06 21:32 | 0 | 5.71 | 1 | +2 | 1 · +2 | 0 · +0 | 0 · +0 | +12 · +49.5 | 0 |
| 2026-08-06 22:51 | 15 | 8.16 | 2 | -19 | 0 · +0 | 2 · -19 | 0 · +0 | +17 · +50.1 | 2 |
| 2026-08-07 05:15 | 0 | 5.06 | 1 | +40 | 1 · +40 | 0 · +0 | 0 · +0 | +51 · +203.1 | 0 |
| **TAGUSDT**: 4 episodes, 1 positive, Σ $ +89; out-of-episode bursts 3 · trades 3 · Σ $ -25 | | | | | | | | | |
| 2026-07-09 17:17 | 0 | 8.34 | 1 | +122 | 1 · +122 | 0 · +0 | 0 · +0 | +182 · +729.7 | 0 |
| 2026-07-09 18:22 | 0 | 14.40 | 1 | -13 | 0 · +0 | 1 · -13 | 0 · +0 | +11 · +45.3 | 1 |
| 2026-07-09 22:01 | 0 | 7.74 | 1 | -17 | 0 · +0 | 1 · -17 | 0 · +0 | +21 · +85.1 | 1 |
| 2026-10-26 20:24 | 0 | 31.19 | 1 | -3 | 0 · +0 | 0 · +0 | 1 · -3 | +19 · +77.1 | 0 |
| **MTLUSDT**: 1 episodes, 1 positive, Σ $ +88; out-of-episode bursts 0 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-09-12 19:20 | 0 | 65.67 | 1 | +88 | 1 · +88 | 0 · +0 | 0 · +0 | +106 · +422.2 | 0 |
| **GUAUSDT**: 10 episodes, 4 positive, Σ $ +86; out-of-episode bursts 3 · trades 3 · Σ $ -5 | | | | | | | | | |
| 2026-07-02 11:35 | 0 | 9.31 | 1 | +28 | 1 · +28 | 0 · +0 | 0 · +0 | +52 · +207.1 | 0 |
| 2026-07-02 12:36 | 0 | 7.92 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +12 · +47.3 | 1 |
| 2026-07-02 14:59 | 0 | 10.22 | 1 | -7 | 0 · +0 | 0 · +0 | 1 · -7 | +0 · +0.0 | 0 |
| 2026-07-02 15:51 | 0 | 7.11 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +5 · +21.7 | 1 |
| 2026-07-02 17:32 | 0 | 16.10 | 1 | +45 | 1 · +45 | 0 · +0 | 0 · +0 | +73 · +293.7 | 0 |
| 2026-08-10 19:50 | 0 | 41.16 | 1 | +19 | 1 · +19 | 0 · +0 | 0 · +0 | +22 · +86.6 | 0 |
| 2026-08-10 20:15 | 0 | 82.40 | 1 | +66 | 1 · +66 | 0 · +0 | 0 · +0 | +107 · +428.9 | 0 |
| 2026-08-10 21:26 | 0 | 34.95 | 1 | -32 | 0 · +0 | 0 · +0 | 1 · -32 | +44 · +177.6 | 0 |
| 2026-11-24 23:18 | 0 | 302.52 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +19 · +74.3 | 1 |
| 2026-11-25 00:04 | 0 | 435.72 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +2 · +9.0 | 1 |
| **TAIKOUSDT**: 9 episodes, 2 positive, Σ $ +76; out-of-episode bursts 17 · trades 17 · Σ $ +13 | | | | | | | | | |
| 2026-07-01 13:42 | 0 | 7.47 | 1 | +3 | 1 · +3 | 0 · +0 | 0 · +0 | +23 · +93.2 | 0 |
| 2026-07-01 16:03 | 0 | 36.71 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +5 · +21.4 | 1 |
| 2026-07-01 16:40 | 0 | 19.77 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-01 16:56 | 0 | 31.62 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +2 · +6.5 | 1 |
| 2026-07-01 19:26 | 0 | 8.79 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +11 · +44.7 | 1 |
| 2026-07-01 20:00 | 0 | 14.81 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-01 20:37 | 0 | 5.50 | 1 | -6 | 0 · +0 | 1 · -6 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-02 02:33 | 0 | 7.87 | 1 | +134 | 1 · +134 | 0 · +0 | 0 · +0 | +164 · +655.0 | 0 |
| 2026-07-02 06:23 | 0 | 5.88 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +0 · +0.0 | 1 |
| **AIOUSDT**: 2 episodes, 2 positive, Σ $ +69; out-of-episode bursts 2 · trades 2 · Σ $ -13 | | | | | | | | | |
| 2026-08-11 15:34 | 0 | 12.24 | 1 | +67 | 1 · +67 | 0 · +0 | 0 · +0 | +111 · +442.2 | 0 |
| 2026-10-04 16:28 | 0 | 55.73 | 1 | +3 | 1 · +3 | 0 · +0 | 0 · +0 | +7 · +28.9 | 0 |
| **DOODUSDT**: 20 episodes, 7 positive, Σ $ +63; out-of-episode bursts 48 · trades 39 · Σ $ -159 | | | | | | | | | |
| 2026-09-07 08:48 | 12 | 9.26 | 3 | -21 | 0 · +0 | 0 · +0 | 3 · -21 | +19 · +53.3 | 0 |
| 2026-09-07 09:24 | 11 | 10.40 | 2 | +9 | 1 · +12 | 0 · +0 | 1 · -3 | +28 · +110.9 | 0 |
| 2026-10-20 19:33 | 0 | 1053.74 | 2 | -12 | 0 · +0 | 1 · -8 | 1 · -4 | +9 · +25.5 | 1 |
| 2026-10-20 20:01 | 0 | 1958.16 | 1 | -12 | 0 · +0 | 1 · -12 | 0 · +0 | +3 · +13.2 | 1 |
| 2026-10-20 20:52 | 6 | 1288.06 | 3 | -14 | 1 · +9 | 2 · -22 | 0 · +0 | +35 · +140.4 | 2 |
| 2026-10-20 23:18 | 0 | 416.66 | 1 | -4 | 0 · +0 | 0 · +0 | 1 · -4 | +6 · +25.9 | 0 |
| 2026-10-21 16:46 | 9 | 5.45 | 2 | +8 | 1 · +41 | 1 · -33 | 0 · +0 | +99 · +362.3 | 1 |
| 2026-10-21 17:22 | 5 | 8.22 | 2 | -27 | 0 · +0 | 2 · -27 | 0 · +0 | +76 · +175.4 | 2 |
| 2026-10-21 17:53 | 0 | 5.82 | 2 | -43 | 0 · +0 | 2 · -43 | 0 · +0 | +2 · +8.1 | 2 |
| 2026-10-21 18:20 | 0 | 5.33 | 1 | -3 | 0 · +0 | 0 · +0 | 1 · -3 | +0 · +0.0 | 0 |
| 2026-10-21 18:53 | 13 | 8.83 | 2 | -16 | 0 · +0 | 2 · -16 | 0 · +0 | +10 · +38.1 | 2 |
| 2026-10-21 20:00 | 11 | 10.33 | 4 | +57 | 1 · +79 | 0 · +0 | 3 · -22 | +143 · +554.1 | 0 |
| 2026-10-26 10:45 | 5 | 86.72 | 2 | +34 | 2 · +34 | 0 · +0 | 0 · +0 | +81 · +235.5 | 0 |
| 2026-10-26 12:53 | 0 | 230.59 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +34 · +134.6 | 1 |
| 2026-10-26 13:15 | 0 | 176.90 | 1 | +103 | 1 · +103 | 0 · +0 | 0 · +0 | +127 · +509.5 | 0 |
| 2026-10-26 14:48 | 0 | 122.22 | 1 | +27 | 1 · +27 | 0 · +0 | 0 · +0 | +57 · +227.7 | 0 |
| 2026-10-26 16:01 | 0 | 131.42 | 1 | +19 | 1 · +19 | 0 · +0 | 0 · +0 | +38 · +150.8 | 0 |
| 2026-10-26 17:55 | 0 | 49.13 | 1 | -18 | 0 · +0 | 1 · -18 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-10-26 19:54 | 0 | 18.15 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-10-28 07:07 | 0 | 7.64 | 1 | -5 | 0 · +0 | 1 · -5 | 0 · +0 | +0 · +0.0 | 1 |
| **KGENUSDT**: 7 episodes, 1 positive, Σ $ +62; out-of-episode bursts 1 · trades 1 · Σ $ -48 | | | | | | | | | |
| 2026-08-07 14:13 | 0 | 38.47 | 1 | -6 | 0 · +0 | 1 · -6 | 0 · +0 | +6 · +23.3 | 1 |
| 2026-11-12 08:05 | 0 | 18.98 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +21 · +84.4 | 1 |
| 2026-11-12 08:19 | 7 | 12.30 | 2 | -9 | 1 · +1 | 0 · +0 | 1 · -10 | +25 · +74.7 | 0 |
| 2026-11-12 08:45 | 0 | 6.75 | 1 | -2 | 0 · +0 | 0 · +0 | 1 · -2 | +6 · +24.0 | 0 |
| 2026-11-12 09:15 | 7 | 7.08 | 2 | -11 | 0 · +0 | 2 · -11 | 0 · +0 | +26 · +89.9 | 2 |
| 2026-11-12 10:59 | 0 | 11.39 | 1 | +104 | 1 · +104 | 0 · +0 | 0 · +0 | +123 · +491.7 | 0 |
| 2026-11-12 12:15 | 0 | 6.39 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +0 · +0.0 | 1 |
| **VICUSDT**: 6 episodes, 3 positive, Σ $ +53; out-of-episode bursts 7 · trades 7 · Σ $ -30 | | | | | | | | | |
| 2026-08-03 18:16 | 0 | 240.00 | 1 | -5 | 0 · +0 | 0 · +0 | 1 · -5 | +5 · +18.1 | 0 |
| 2026-08-03 21:35 | 0 | 21.84 | 1 | -6 | 0 · +0 | 1 · -6 | 0 · +0 | +13 · +52.9 | 1 |
| 2026-08-03 22:54 | 0 | 19.04 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-08-04 02:17 | 0 | 6.96 | 1 | +44 | 1 · +44 | 0 · +0 | 0 · +0 | +60 · +238.8 | 0 |
| 2026-08-04 02:53 | 0 | 12.17 | 1 | +5 | 1 · +5 | 0 · +0 | 0 · +0 | +19 · +74.1 | 0 |
| 2026-08-04 05:25 | 0 | 5.71 | 1 | +22 | 1 · +22 | 0 · +0 | 0 · +0 | +36 · +144.7 | 0 |
| **C98USDT**: 4 episodes, 3 positive, Σ $ +41; out-of-episode bursts 0 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-08-07 13:40 | 0 | 112.26 | 1 | +20 | 1 · +20 | 0 · +0 | 0 · +0 | +33 · +131.4 | 0 |
| 2026-08-07 15:06 | 0 | 60.09 | 2 | -15 | 0 · +0 | 2 · -15 | 0 · +0 | +0 · +0.0 | 2 |
| 2026-08-07 18:27 | 0 | 40.53 | 1 | +24 | 1 · +24 | 0 · +0 | 0 · +0 | +54 · +217.3 | 0 |
| 2026-08-07 19:13 | 0 | 15.18 | 1 | +13 | 1 · +13 | 0 · +0 | 0 · +0 | +18 · +72.0 | 0 |
| **RAYSOLUSDT**: 4 episodes, 2 positive, Σ $ +39; out-of-episode bursts 3 · trades 3 · Σ $ +6 | | | | | | | | | |
| 2026-09-06 07:31 | 0 | 298.32 | 1 | -1 | 0 · +0 | 0 · +0 | 1 · -1 | +7 · +28.1 | 0 |
| 2026-09-06 07:59 | 10 | 219.17 | 3 | -8 | 1 · +3 | 2 · -11 | 0 · +0 | +11 · +41.9 | 2 |
| 2026-09-06 16:50 | 0 | 55.67 | 1 | +21 | 1 · +21 | 0 · +0 | 0 · +0 | +26 · +103.8 | 0 |
| 2026-09-11 09:47 | 0 | 6.50 | 1 | +26 | 1 · +26 | 0 · +0 | 0 · +0 | +55 · +218.4 | 0 |
| **WLFIUSDT**: 1 episodes, 1 positive, Σ $ +38; out-of-episode bursts 0 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-08-22 09:10 | 0 | 107.82 | 1 | +38 | 1 · +38 | 0 · +0 | 0 · +0 | +64 · +254.9 | 0 |
| **FUSDT**: 3 episodes, 2 positive, Σ $ +36; out-of-episode bursts 0 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-09-18 19:27 | 0 | 1823.17 | 1 | +30 | 1 · +30 | 0 · +0 | 0 · +0 | +47 · +188.0 | 0 |
| 2026-09-19 02:32 | 0 | 596.74 | 1 | +10 | 1 · +10 | 0 · +0 | 0 · +0 | +23 · +92.7 | 0 |
| 2026-09-19 06:33 | 0 | 25.51 | 1 | -5 | 0 · +0 | 1 · -5 | 0 · +0 | +0 · +0.0 | 1 |
| **YFIUSDT**: 4 episodes, 1 positive, Σ $ +35; out-of-episode bursts 0 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-07-06 19:51 | 31 | 65.37 | 7 | -4 | 2 · +25 | 3 · -22 | 2 · -6 | +75 · +171.9 | 2 |
| 2026-07-06 20:37 | 0 | 113.20 | 1 | +50 | 1 · +50 | 0 · +0 | 0 · +0 | +83 · +333.6 | 0 |
| 2026-07-06 20:51 | 0 | 189.08 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +1 · +4.0 | 1 |
| 2026-07-06 22:10 | 0 | 30.11 | 1 | -5 | 0 · +0 | 1 · -5 | 0 · +0 | +0 · +0.0 | 1 |
| **COMPUSDT**: 1 episodes, 1 positive, Σ $ +34; out-of-episode bursts 0 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-10-25 21:54 | 1 | 124.01 | 2 | +34 | 1 · +45 | 1 · -11 | 0 · +0 | +58 · +230.4 | 1 |
| **EULUSDT**: 8 episodes, 2 positive, Σ $ +34; out-of-episode bursts 60 · trades 58 · Σ $ -338 | | | | | | | | | |
| 2026-07-25 14:51 | 2 | 95.84 | 2 | -4 | 1 · +5 | 1 · -10 | 0 · +0 | +17 · +45.4 | 1 |
| 2026-07-25 16:02 | 0 | 89.82 | 1 | +43 | 1 · +43 | 0 · +0 | 0 · +0 | +57 · +227.6 | 0 |
| 2026-07-25 17:52 | 8 | 26.60 | 2 | -10 | 0 · +0 | 2 · -10 | 0 · +0 | +5 · +18.7 | 2 |
| 2026-07-25 18:59 | 0 | 9.97 | 1 | +50 | 1 · +50 | 0 · +0 | 0 · +0 | +98 · +391.4 | 0 |
| 2026-07-25 19:24 | 2 | 9.03 | 2 | -18 | 0 · +0 | 2 · -18 | 0 · +0 | +2 · +6.2 | 2 |
| 2026-07-25 20:27 | 0 | 5.94 | 1 | -21 | 0 · +0 | 1 · -21 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-08-01 18:40 | 0 | 11.45 | 1 | -3 | 0 · +0 | 0 · +0 | 1 · -3 | +3 · +12.7 | 0 |
| 2026-08-01 19:25 | 0 | 8.11 | 1 | -2 | 0 · +0 | 0 · +0 | 1 · -2 | +5 · +20.8 | 0 |
| **SANTOSUSDT**: 1 episodes, 1 positive, Σ $ +31; out-of-episode bursts 0 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-08-21 01:46 | 0 | 743.14 | 1 | +31 | 1 · +31 | 0 · +0 | 0 · +0 | +73 · +293.7 | 0 |
| **KOMAUSDT**: 13 episodes, 6 positive, Σ $ +29; out-of-episode bursts 64 · trades 60 · Σ $ +222 | | | | | | | | | |
| 2026-07-30 09:28 | 0 | 255.31 | 1 | +3 | 1 · +3 | 0 · +0 | 0 · +0 | +7 · +27.9 | 0 |
| 2026-07-30 13:24 | 0 | 169.04 | 1 | +50 | 1 · +50 | 0 · +0 | 0 · +0 | +63 · +252.0 | 0 |
| 2026-07-30 14:10 | 0 | 377.35 | 1 | -25 | 0 · +0 | 1 · -25 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-30 16:19 | 9 | 560.30 | 2 | +100 | 1 · +109 | 1 · -10 | 0 · +0 | +182 · +715.4 | 1 |
| 2026-07-30 17:58 | 0 | 112.94 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-30 18:18 | 0 | 104.66 | 1 | +6 | 1 · +6 | 0 · +0 | 0 · +0 | +14 · +55.7 | 0 |
| 2026-07-30 19:25 | 0 | 9.69 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +11 · +42.5 | 1 |
| 2026-07-30 21:21 | 0 | 6.07 | 1 | +14 | 1 · +14 | 0 · +0 | 0 · +0 | +84 · +337.8 | 0 |
| 2026-07-31 09:14 | 0 | 5.07 | 1 | -51 | 0 · +0 | 1 · -51 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-08-02 22:44 | 0 | 5.34 | 1 | +46 | 1 · +46 | 0 · +0 | 0 · +0 | +74 · +295.2 | 0 |
| 2026-11-08 07:31 | 0 | 9.31 | 1 | -9 | 0 · +0 | 0 · +0 | 1 · -9 | +46 · +183.4 | 0 |
| 2026-11-08 12:20 | 0 | 21.73 | 1 | -44 | 0 · +0 | 1 · -44 | 0 · +0 | +24 · +97.5 | 1 |
| 2026-11-08 15:02 | 0 | 5.78 | 1 | -45 | 0 · +0 | 1 · -45 | 0 · +0 | +0 · +0.0 | 1 |
| **BANANAS31USDT**: 1 episodes, 1 positive, Σ $ +27; out-of-episode bursts 0 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-08-10 05:19 | 0 | 6.73 | 1 | +27 | 1 · +27 | 0 · +0 | 0 · +0 | +40 · +159.9 | 0 |
| **CHIPUSDT**: 5 episodes, 2 positive, Σ $ +22; out-of-episode bursts 2 · trades 2 · Σ $ -18 | | | | | | | | | |
| 2026-08-16 15:32 | 0 | 9.66 | 1 | +6 | 1 · +6 | 0 · +0 | 0 · +0 | +25 · +98.7 | 0 |
| 2026-08-16 16:01 | 0 | 10.30 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +2 · +6.9 | 1 |
| 2026-08-16 16:17 | 19 | 10.16 | 6 | +33 | 3 · +49 | 2 · -13 | 1 · -3 | +96 · +297.8 | 1 |
| … 3114 more episodes in the csv | | | | | | | | | |

**best episode 1 — AKEUSDT 2026-07-15 18:15, 1 trades, Σ $ print +259**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-15 18:15:11 | long | stall | +1043.4 | +1036.4 | +1323.3 · 11523 | +259 |

**best episode 2 — AGTUSDT 2026-10-15 23:57, 1 trades, Σ $ print +157**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-15 23:57:29 | long | stall | +633.4 | +626.4 | +1405.7 · 2016 | +157 |

**best episode 3 — BRUSDT 2026-09-16 20:52, 2 trades, Σ $ print +142**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-16 20:52:05 | long | stop | -25.3 | -32.3 | +0.0 · 0 | -8 |
| 2026-09-16 21:00:11 | long | stall | +607.7 | +600.7 | +823.2 · 450 | +150 |

**best episode 4 — TAIKOUSDT 2026-07-02 02:33, 1 trades, Σ $ print +134**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-02 02:33:23 | long | stall | +542.6 | +535.6 | +655.0 · 3907 | +134 |

**best episode 5 — TAGUSDT 2026-07-09 17:17, 1 trades, Σ $ print +122**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-09 17:17:58 | short | stall | +495.8 | +488.8 | +729.7 · 40 | +122 |

**worst episode 1 — ICNTUSDT 2026-08-03 11:59, 2 trades, Σ $ print -483**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-03 11:59:42 | short | stop | -1176.5 | -1183.5 | +11.8 · 3 | -296 |
| 2026-08-03 11:59:42 | short | stop | -742.5 | -749.5 | +200.4 · 3 | -187 |

**worst episode 2 — BTWUSDT 2026-10-04 02:35, 1 trades, Σ $ print -379**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-04 02:35:02 | short | stop | -1507.2 | -1514.2 | +108.0 · 19 | -379 |

**worst episode 3 — TRUMPUSDT 2026-08-22 09:10, 2 trades, Σ $ print -331**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-22 09:10:56 | short | stop | -803.8 | -810.8 | +0.0 · 0 | -203 |
| 2026-08-22 09:10:56 | short | stop | -505.8 | -512.8 | +0.0 · 0 | -128 |

**worst episode 4 — STBLUSDT 2026-10-16 05:24, 1 trades, Σ $ print -274**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-16 05:24:51 | short | stop | -1089.4 | -1096.4 | +101.1 · 2 | -274 |

**worst episode 5 — HAEDALUSDT 2026-10-27 19:36, 1 trades, Σ $ print -273**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-27 19:36:32 | short | stop | -1083.2 | -1090.2 | +431.0 · 3 | -273 |

### E2 × T3

Coins with Σ $ > 0: 22 of 96; Σ $ of the positive +334, of the negative -2,603. Coin × months with Σ $ > 0: 24 of 111.

| coin | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ | episodes | out-of-episode bursts n · trades · Σ $ |
|---|---|---|---|---|---|---|---|---|
| EVAAUSDT | 12 | +51 | +84 | 4 · +118 | 6 · -66 | 2 · -1 | 9 | 397 · 355 · -1,686 |
| YFIUSDT | 1 | +50 | +53 | 1 · +50 | 0 · +0 | 0 · +0 | 1 | 9 · 9 · -16 |
| SXTUSDT | 1 | +33 | +36 | 1 · +33 | 0 · +0 | 0 · +0 | 1 | 13 · 13 · -70 |
| GIGGLEUSDT | 5 | +29 | +42 | 1 · +56 | 3 · -22 | 1 · -4 | 3 | 54 · 41 · -45 |
| VTHOUSDT | 4 | +27 | +38 | 3 · +32 | 0 · +0 | 1 · -5 | 3 | 52 · 44 · -299 |
| MMTUSDT | 5 | +27 | +41 | 3 · +40 | 1 · -7 | 1 · -6 | 4 | 152 · 121 · -741 |
| ACEUSDT | 13 | +22 | +57 | 5 · +101 | 6 · -64 | 2 · -15 | 9 | 169 · 155 · -519 |
| SOPHUSDT | 1 | +14 | +16 | 1 · +14 | 0 · +0 | 0 · +0 | 1 | 87 · 74 · -663 |
| DIAUSDT | 2 | +13 | +18 | 1 · +21 | 1 · -8 | 0 · +0 | 1 | 24 · 23 · -120 |
| 1000RATSUSDT | 1 | +12 | +15 | 1 · +12 | 0 · +0 | 0 · +0 | 1 | 85 · 70 · -163 |
| CFXUSDT | 4 | +9 | +20 | 2 · +24 | 1 · -5 | 1 · -9 | 2 | 18 · 14 · -93 |
| ONUSDT | 1 | +9 | +12 | 1 · +9 | 0 · +0 | 0 · +0 | 1 | 90 · 85 · -1,048 |
| BTRUSDT | 16 | -128 | -85 | 4 · +48 | 11 · -166 | 1 · -10 | 12 | 187 · 159 · -1,204 |
| BANKUSDT | 57 | -142 | +14 | 9 · +236 | 40 · -358 | 8 · -20 | 36 | 574 · 463 · -1,714 |
| JCTUSDT | 9 | -179 | -154 | 0 · +0 | 8 · -162 | 1 · -17 | 5 | 318 · 276 · -2,133 |
| TUTUSDT | 16 | -221 | -177 | 0 · +0 | 12 · -204 | 4 · -17 | 12 | 315 · 283 · -1,106 |

| coin · month | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ |
|---|---|---|---|---|---|---|
| YFIUSDT · 2026-07 | 1 | +50 | +53 | 1 · +50 | 0 · +0 | 0 · +0 |
| SXTUSDT · 2026-07 | 1 | +33 | +36 | 1 · +33 | 0 · +0 | 0 · +0 |
| EVAAUSDT · 2026-07 | 8 | +31 | +53 | 2 · +92 | 5 · -61 | 1 · +0 |
| GIGGLEUSDT · 2026-08 | 5 | +29 | +42 | 1 · +56 | 3 · -22 | 1 · -4 |
| VTHOUSDT · 2026-09 | 4 | +27 | +38 | 3 · +32 | 0 · +0 | 1 · -5 |
| MMTUSDT · 2026-07 | 1 | +24 | +27 | 1 · +24 | 0 · +0 | 0 · +0 |
| ACEUSDT · 2026-08 | 13 | +22 | +57 | 5 · +101 | 6 · -64 | 2 · -15 |
| EVAAUSDT · 2026-11 | 4 | +20 | +31 | 2 · +25 | 1 · -5 | 1 · -1 |
| SOPHUSDT · 2026-09 | 1 | +14 | +16 | 1 · +14 | 0 · +0 | 0 · +0 |
| DIAUSDT · 2026-07 | 2 | +13 | +18 | 1 · +21 | 1 · -8 | 0 · +0 |
| 1000RATSUSDT · 2026-08 | 1 | +12 | +15 | 1 · +12 | 0 · +0 | 0 · +0 |
| CFXUSDT · 2026-10 | 4 | +9 | +20 | 2 · +24 | 1 · -5 | 1 · -9 |
| BTRUSDT · 2026-08 | 14 | -124 | -85 | 3 · +41 | 10 · -155 | 1 · -10 |
| BANKUSDT · 2026-07 | 55 | -134 | +17 | 9 · +236 | 39 · -352 | 7 · -18 |
| JCTUSDT · 2026-11 | 9 | -179 | -154 | 0 · +0 | 8 · -162 | 1 · -17 |
| TUTUSDT · 2026-08 | 16 | -221 | -177 | 0 · +0 | 12 · -204 | 4 · -17 |

Episodes with trades 347 on 96 coins; of 100 episodes 20 positive; Σ $ -2,269; Σ without the best episode -2,371, without the best coin -2,319; months with ≥ 1 episode: 5. Episode table: coin groups by Σ $, episodes in time order; full table → csv.

| coin / episode start GMT+4 | length min | trigger value | trades | Σ $ print | wins n · $ | stops n · $ | small minuses n · $ | МПП Σ $ · best bps | stops in a row |
|---|---|---|---|---|---|---|---|---|---|
| **EVAAUSDT**: 9 episodes, 3 positive, Σ $ +51; out-of-episode bursts 397 · trades 355 · Σ $ -1,686 | | | | | | | | | |
| 2026-07-07 21:03 | 0 | 2.00 | 2 | -35 | 0 · +0 | 2 · -35 | 0 · +0 | +0 · +0.0 | 2 |
| 2026-07-08 09:24 | 0 | 3.00 | 1 | +30 | 1 · +30 | 0 · +0 | 0 · +0 | +74 · +295.7 | 0 |
| 2026-07-08 14:10 | 0 | 2.00 | 1 | -7 | 0 · +0 | 1 · -7 | 0 · +0 | +4 · +15.4 | 1 |
| 2026-07-08 14:32 | 0 | 2.00 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +9 · +34.9 | 1 |
| 2026-07-10 10:28 | 0 | 2.00 | 1 | +0 | 0 · +0 | 0 · +0 | 1 · +0 | +7 · +26.8 | 0 |
| 2026-07-12 11:28 | 0 | 2.00 | 1 | +62 | 1 · +62 | 0 · +0 | 0 · +0 | +121 · +482.5 | 0 |
| 2026-07-14 16:20 | 0 | 2.00 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +0 · +1.8 | 1 |
| 2026-11-16 12:39 | 23 | 2.00 | 3 | +21 | 2 · +25 | 1 · -5 | 0 · +0 | +59 · +126.6 | 1 |
| 2026-11-16 13:23 | 0 | 2.00 | 1 | -1 | 0 · +0 | 0 · +0 | 1 · -1 | +11 · +44.8 | 0 |
| **YFIUSDT**: 1 episodes, 1 positive, Σ $ +50; out-of-episode bursts 9 · trades 9 · Σ $ -16 | | | | | | | | | |
| 2026-07-06 20:37 | 0 | 2.00 | 1 | +50 | 1 · +50 | 0 · +0 | 0 · +0 | +83 · +333.6 | 0 |
| **SXTUSDT**: 1 episodes, 1 positive, Σ $ +33; out-of-episode bursts 13 · trades 13 · Σ $ -70 | | | | | | | | | |
| 2026-07-11 22:00 | 0 | 2.00 | 1 | +33 | 1 · +33 | 0 · +0 | 0 · +0 | +54 · +215.1 | 0 |
| **GIGGLEUSDT**: 3 episodes, 1 positive, Σ $ +29; out-of-episode bursts 54 · trades 41 · Σ $ -45 | | | | | | | | | |
| 2026-08-01 11:17 | 0 | 2.00 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +11 · +43.0 | 1 |
| 2026-08-01 11:57 | 4 | 2.00 | 2 | +49 | 1 · +56 | 1 · -6 | 0 · +0 | +75 · +285.1 | 1 |
| 2026-08-01 18:36 | 2 | 2.00 | 2 | -9 | 0 · +0 | 1 · -5 | 1 · -4 | +5 · +10.8 | 1 |
| **VTHOUSDT**: 3 episodes, 2 positive, Σ $ +27; out-of-episode bursts 52 · trades 44 · Σ $ -299 | | | | | | | | | |
| 2026-09-10 13:12 | 0 | 2.00 | 1 | -5 | 0 · +0 | 0 · +0 | 1 · -5 | +7 · +26.1 | 0 |
| 2026-09-13 09:04 | 9 | 2.00 | 2 | +30 | 2 · +30 | 0 · +0 | 0 · +0 | +57 · +136.2 | 0 |
| 2026-09-13 09:30 | 0 | 2.00 | 1 | +3 | 1 · +3 | 0 · +0 | 0 · +0 | +33 · +131.9 | 0 |
| **MMTUSDT**: 4 episodes, 3 positive, Σ $ +27; out-of-episode bursts 152 · trades 121 · Σ $ -741 | | | | | | | | | |
| 2026-07-31 15:41 | 0 | 2.00 | 1 | +24 | 1 · +24 | 0 · +0 | 0 · +0 | +53 · +211.9 | 0 |
| 2026-11-20 15:50 | 0 | 2.00 | 1 | +2 | 1 · +2 | 0 · +0 | 0 · +0 | +8 · +32.7 | 0 |
| 2026-11-22 14:29 | 0 | 2.00 | 1 | +13 | 1 · +13 | 0 · +0 | 0 · +0 | +26 · +105.2 | 0 |
| 2026-11-24 10:40 | 3 | 2.00 | 2 | -13 | 0 · +0 | 1 · -7 | 1 · -6 | +0 · +0.0 | 1 |
| **ACEUSDT**: 9 episodes, 4 positive, Σ $ +22; out-of-episode bursts 169 · trades 155 · Σ $ -519 | | | | | | | | | |
| 2026-08-14 14:59 | 0 | 2.00 | 1 | +19 | 1 · +19 | 0 · +0 | 0 · +0 | +43 · +171.2 | 0 |
| 2026-08-14 15:24 | 0 | 3.00 | 2 | +27 | 1 · +43 | 1 · -17 | 0 · +0 | +54 · +214.6 | 1 |
| 2026-08-14 18:59 | 0 | 2.00 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +3 · +10.2 | 1 |
| 2026-08-14 22:09 | 0 | 2.00 | 1 | -7 | 0 · +0 | 0 · +0 | 1 · -7 | +10 · +39.0 | 0 |
| 2026-08-15 09:06 | 0 | 2.00 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +6 · +22.4 | 1 |
| 2026-08-15 09:33 | 0 | 2.00 | 1 | +22 | 1 · +22 | 0 · +0 | 0 · +0 | +28 · +111.7 | 0 |
| 2026-08-17 14:42 | 6 | 2.00 | 2 | -24 | 0 · +0 | 2 · -24 | 0 · +0 | +14 · +57.9 | 2 |
| 2026-08-18 18:31 | 0 | 3.00 | 3 | +12 | 2 · +17 | 1 · -5 | 0 · +0 | +48 · +125.6 | 1 |
| 2026-08-19 07:03 | 0 | 2.00 | 1 | -8 | 0 · +0 | 0 · +0 | 1 · -8 | +6 · +25.5 | 0 |
| … 317 more episodes in the csv | | | | | | | | | |

**best episode 1 — BANKUSDT 2026-07-17 14:06, 2 trades, Σ $ print +102**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-17 14:06:02 | long | stall | +529.3 | +522.3 | +665.3 · 4677 | +131 |
| 2026-07-17 14:13:58 | long | stop | -105.3 | -112.3 | +208.2 · 32 | -28 |

**best episode 2 — AKEUSDT 2026-07-18 14:04, 1 trades, Σ $ print +65**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-18 14:04:13 | short | stall | +268.1 | +261.1 | +561.3 · 213 | +65 |

**best episode 3 — EVAAUSDT 2026-07-12 11:28, 1 trades, Σ $ print +62**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-12 11:28:59 | long | stall | +255.5 | +248.5 | +482.5 · 53 | +62 |

**best episode 4 — BANKUSDT 2026-07-20 13:36, 1 trades, Σ $ print +55**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-20 13:36:29 | long | stall | +226.3 | +219.3 | +320.0 · 269 | +55 |

**best episode 5 — YFIUSDT 2026-07-06 20:37, 1 trades, Σ $ print +50**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-06 20:37:27 | long | stall | +208.9 | +201.9 | +333.6 · 1930 | +50 |

**worst episode 1 — JCTUSDT 2026-11-08 21:57, 3 trades, Σ $ print -93**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-11-08 21:57:31 | long | stop | -103.1 | -110.1 | +56.2 · 4 | -28 |
| 2026-11-08 21:57:31 | long | stop | -83.2 | -90.2 | +78.6 · 3 | -23 |
| 2026-11-08 21:57:31 | long | stop | -165.1 | -172.1 | +31.6 · 2 | -43 |

**worst episode 2 — TUTUSDT 2026-08-08 17:08, 1 trades, Σ $ print -63**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-08 17:08:32 | long | stop | -246.0 | -253.0 | +0.0 · 0 | -63 |

**worst episode 3 — LABUSDT 2026-07-09 19:38, 2 trades, Σ $ print -55**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-09 19:38:20 | long | stop | -24.4 | -31.4 | +0.0 · 0 | -8 |
| 2026-07-09 19:38:24 | long | stop | -183.3 | -190.3 | +0.0 · 0 | -48 |

**worst episode 4 — QNTUSDT 2026-09-28 17:56, 1 trades, Σ $ print -50**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-28 17:56:48 | long | stop | -191.1 | -198.1 | +35.2 · 6 | -50 |

**worst episode 5 — TUTUSDT 2026-08-09 09:46, 2 trades, Σ $ print -49**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-09 09:46:52 | long | stop | -77.7 | -84.7 | +0.0 · 0 | -21 |
| 2026-08-09 09:55:04 | long | stop | -103.8 | -110.8 | +161.3 · 39 | -28 |

### E3 × T0

Coins with Σ $ > 0: 71 of 277; Σ $ of the positive +3,052, of the negative -17,046. Coin × months with Σ $ > 0: 115 of 410.

| coin | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ | episodes | out-of-episode bursts n · trades · Σ $ |
|---|---|---|---|---|---|---|---|---|
| BICOUSDT | 19 | +271 | +259 | 3 · +448 | 15 · -174 | 1 · -3 | 15 | 0 · 0 · +0 |
| DOODUSDT | 44 | +192 | +170 | 16 · +637 | 26 · -419 | 2 · -27 | 30 | 0 · 0 · +0 |
| HMSTRUSDT | 15 | +123 | +117 | 8 · +193 | 7 · -71 | 0 · +0 | 11 | 0 · 0 · +0 |
| EVAAUSDT | 73 | +119 | +81 | 23 · +897 | 45 · -739 | 5 · -38 | 63 | 0 · 0 · +0 |
| 牛来USDT | 27 | +118 | +108 | 14 · +270 | 9 · -107 | 4 · -44 | 19 | 0 · 0 · +0 |
| ALTUSDT | 2 | +114 | +114 | 2 · +114 | 0 · +0 | 0 · +0 | 1 | 0 · 0 · +0 |
| NILUSDT | 4 | +112 | +110 | 2 · +131 | 2 · -19 | 0 · +0 | 4 | 0 · 0 · +0 |
| KGENUSDT | 5 | +111 | +110 | 4 · +120 | 1 · -9 | 0 · +0 | 5 | 0 · 0 · +0 |
| ASTERUSDT | 3 | +92 | +90 | 2 · +115 | 1 · -23 | 0 · +0 | 2 | 0 · 0 · +0 |
| GPSUSDT | 15 | +71 | +65 | 6 · +175 | 9 · -104 | 0 · +0 | 9 | 0 · 0 · +0 |
| LUMIAUSDT | 4 | +71 | +70 | 2 · +89 | 2 · -18 | 0 · +0 | 3 | 0 · 0 · +0 |
| YBUSDT | 1 | +68 | +68 | 1 · +68 | 0 · +0 | 0 · +0 | 1 | 0 · 0 · +0 |
| BEATUSDT | 95 | -599 | -653 | 24 · +373 | 60 · -881 | 11 · -91 | 76 | 0 · 0 · +0 |
| UAIUSDT | 27 | -643 | -658 | 9 · +198 | 17 · -833 | 1 · -8 | 23 | 0 · 0 · +0 |
| TUTUSDT | 85 | -736 | -785 | 21 · +467 | 58 · -1,154 | 6 · -49 | 69 | 0 · 0 · +0 |
| AKEUSDT | 200 | -914 | -1,024 | 51 · +1,511 | 136 · -2,262 | 13 · -162 | 164 | 0 · 0 · +0 |

| coin · month | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ |
|---|---|---|---|---|---|---|
| BICOUSDT · 2026-08 | 19 | +271 | +259 | 3 · +448 | 15 · -174 | 1 · -3 |
| DOODUSDT · 2026-10 | 42 | +168 | +148 | 15 · +602 | 25 · -407 | 2 · -27 |
| EVAAUSDT · 2026-07 | 47 | +135 | +110 | 15 · +665 | 30 · -513 | 2 · -16 |
| GIGGLEUSDT · 2026-08 | 18 | +124 | +115 | 7 · +247 | 10 · -122 | 1 · -1 |
| HMSTRUSDT · 2026-07 | 15 | +123 | +117 | 8 · +193 | 7 · -71 | 0 · +0 |
| ASTERUSDT · 2026-09 | 2 | +115 | +114 | 2 · +115 | 0 · +0 | 0 · +0 |
| ALTUSDT · 2026-10 | 2 | +114 | +114 | 2 · +114 | 0 · +0 | 0 · +0 |
| NILUSDT · 2026-09 | 4 | +112 | +110 | 2 · +131 | 2 · -19 | 0 · +0 |
| KGENUSDT · 2026-11 | 3 | +111 | +111 | 3 · +111 | 0 · +0 | 0 · +0 |
| AKEUSDT · 2026-11 | 32 | +100 | +86 | 15 · +421 | 14 · -288 | 3 · -33 |
| 牛来USDT · 2026-08 | 7 | +86 | +85 | 6 · +104 | 0 · +0 | 1 · -18 |
| ERAUSDT · 2026-07 | 8 | +81 | +77 | 3 · +134 | 4 · -46 | 1 · -7 |
| DEXEUSDT · 2026-07 | 144 | -541 | -617 | 49 · +962 | 89 · -1,417 | 6 · -86 |
| BEATUSDT · 2026-08 | 93 | -626 | -680 | 23 · +336 | 59 · -872 | 11 · -91 |
| TUTUSDT · 2026-08 | 85 | -736 | -785 | 21 · +467 | 58 · -1,154 | 6 · -49 |
| AKEUSDT · 2026-07 | 96 | -916 | -975 | 13 · +368 | 79 · -1,249 | 4 · -36 |

Episodes with trades 2665 on 277 coins; of 100 episodes 30 positive; Σ $ -13,994; Σ without the best episode -14,390, without the best coin -14,265; months with ≥ 1 episode: 5. Episode table: coin groups by Σ $, episodes in time order; full table → csv.

| coin / episode start GMT+4 | length min | trigger value | trades | Σ $ print | wins n · $ | stops n · $ | small minuses n · $ | МПП Σ $ · best bps | stops in a row |
|---|---|---|---|---|---|---|---|---|---|
| **BICOUSDT**: 15 episodes, 3 positive, Σ $ +271; out-of-episode bursts 0 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-08-03 14:52 | 0 | 2.52 | 1 | +7 | 1 · +7 | 0 · +0 | 0 · +0 | +10 · +40.3 | 0 |
| 2026-08-03 15:43 | 1 | 5.20 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +7 · +27.7 | 1 |
| 2026-08-03 16:00 | 1 | 8.56 | 1 | -15 | 0 · +0 | 1 · -15 | 0 · +0 | +26 · +103.8 | 1 |
| 2026-08-03 16:12 | 9 | 7.76 | 2 | -24 | 0 · +0 | 2 · -24 | 0 · +0 | +10 · +23.4 | 2 |
| 2026-08-03 16:55 | 13 | 4.31 | 2 | -14 | 0 · +0 | 1 · -10 | 1 · -3 | +16 · +58.1 | 1 |
| 2026-08-03 17:16 | 0 | 8.95 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +10 · +38.6 | 1 |
| 2026-08-03 17:43 | 24 | 10.42 | 1 | -12 | 0 · +0 | 1 · -12 | 0 · +0 | +11 · +45.5 | 1 |
| 2026-08-03 18:48 | 8 | 19.82 | 2 | -24 | 0 · +0 | 2 · -24 | 0 · +0 | +12 · +48.4 | 2 |
| 2026-08-07 14:04 | 12 | 5.27 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +2 · +8.3 | 1 |
| 2026-08-07 14:56 | 8 | 11.14 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +7 · +27.2 | 1 |
| 2026-08-07 20:28 | 1 | 12.77 | 2 | +31 | 1 · +45 | 1 · -14 | 0 · +0 | +49 · +188.2 | 1 |
| 2026-08-08 18:37 | 0 | 38.75 | 1 | -14 | 0 · +0 | 1 · -14 | 0 · +0 | +1 · +5.2 | 1 |
| 2026-08-08 19:32 | 17 | 10.23 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +6 · +25.9 | 1 |
| 2026-08-08 20:18 | 9 | 4.88 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +12 · +47.1 | 1 |
| 2026-08-09 12:37 | 0 | 8.20 | 1 | +396 | 1 · +396 | 0 · +0 | 0 · +0 | +511 · +2044.9 | 0 |
| **DOODUSDT**: 30 episodes, 12 positive, Σ $ +192; out-of-episode bursts 0 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-09-07 08:48 | 12 | 2.05 | 1 | -12 | 0 · +0 | 1 · -12 | 0 · +0 | +3 · +13.5 | 1 |
| 2026-09-07 09:24 | 11 | 5.35 | 1 | +35 | 1 · +35 | 0 · +0 | 0 · +0 | +37 · +148.0 | 0 |
| 2026-10-20 19:21 | 12 | 3.02 | 1 | -15 | 0 · +0 | 1 · -15 | 0 · +0 | +3 · +10.3 | 1 |
| 2026-10-20 20:01 | 12 | 16.72 | 2 | -46 | 0 · +0 | 2 · -46 | 0 · +0 | +8 · +17.3 | 2 |
| 2026-10-20 20:30 | 2 | 2.86 | 1 | -15 | 0 · +0 | 0 · +0 | 1 · -15 | +18 · +73.0 | 0 |
| 2026-10-21 08:39 | 4 | 3.55 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +6 · +25.5 | 1 |
| 2026-10-21 10:22 | 1 | 9.67 | 1 | +14 | 1 · +14 | 0 · +0 | 0 · +0 | +16 · +65.6 | 0 |
| 2026-10-21 10:47 | 3 | 3.45 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +6 · +24.4 | 1 |
| 2026-10-21 13:15 | 18 | 23.49 | 4 | -24 | 1 · +12 | 3 · -36 | 0 · +0 | +37 · +57.8 | 3 |
| 2026-10-21 13:48 | 13 | 1.28 | 2 | +31 | 2 · +31 | 0 · +0 | 0 · +0 | +35 · +76.7 | 0 |
| 2026-10-21 14:22 | 0 | 10.85 | 1 | -13 | 0 · +0 | 1 · -13 | 0 · +0 | +23 · +93.9 | 1 |
| 2026-10-21 16:02 | 1 | 11.01 | 2 | +20 | 1 · +33 | 1 · -13 | 0 · +0 | +36 · +140.6 | 1 |
| 2026-10-21 16:31 | 24 | 16.92 | 2 | +63 | 1 · +74 | 1 · -11 | 0 · +0 | +77 · +301.1 | 1 |
| 2026-10-21 17:22 | 5 | 34.97 | 2 | +0 | 1 · +21 | 1 · -21 | 0 · +0 | +65 · +169.1 | 1 |
| 2026-10-21 18:10 | 9 | 26.95 | 2 | +4 | 1 · +22 | 1 · -18 | 0 · +0 | +24 · +95.4 | 1 |
| … 2635 more episodes in the csv | | | | | | | | | |

**best episode 1 — BICOUSDT 2026-08-09 12:37, 1 trades, Σ $ print +396**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-09 12:37:57 | short | opp. burst | +1589.7 | +1582.7 | +2044.9 · 430963 | +396 |

**best episode 2 — EVAAUSDT 2026-07-12 05:00, 1 trades, Σ $ print +159**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-12 05:00:14 | short | opp. burst | +644.4 | +637.4 | +1441.7 · 8521 | +159 |

**best episode 3 — DOODUSDT 2026-10-21 20:00, 2 trades, Σ $ print +158**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-21 20:00:05 | short | opp. burst | +805.1 | +798.1 | +1110.3 · 70786 | +200 |
| 2026-10-21 20:11:01 | short | stop | -157.9 | -164.9 | +62.3 · 9433 | -41 |

**best episode 4 — KOMAUSDT 2026-08-01 14:48, 2 trades, Σ $ print +149**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-01 14:48:29 | short | take | +89.7 | +84.8 | +90.1 · 6843 | +21 |
| 2026-08-01 15:02:47 | short | take | +517.4 | +512.5 | +517.8 · 13402 | +128 |

**best episode 5 — GIGGLEUSDT 2026-08-01 10:43, 2 trades, Σ $ print +135**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-01 10:43:56 | short | stop | -31.7 | -38.7 | +3.7 · 3 | -10 |
| 2026-08-01 10:44:29 | short | opp. burst | +587.2 | +580.2 | +675.4 · 67051 | +145 |

**worst episode 1 — UAIUSDT 2026-09-21 20:31, 1 trades, Σ $ print -325**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-21 20:31:38 | short | stop | -1294.7 | -1301.7 | +366.7 · 5 | -325 |

**worst episode 2 — TRUMPUSDT 2026-08-22 09:10, 2 trades, Σ $ print -308**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-22 09:10:56 | short | stop | -780.8 | -787.8 | +0.0 · 0 | -197 |
| 2026-08-22 09:10:56 | short | stop | -436.8 | -443.8 | +65.7 · 42 | -111 |

**worst episode 3 — STBLUSDT 2026-10-16 05:24, 1 trades, Σ $ print -251**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-16 05:24:51 | short | stop | -997.1 | -1004.1 | +206.5 · 4 | -251 |

**worst episode 4 — ICNTUSDT 2026-08-03 11:59, 1 trades, Σ $ print -206**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-03 11:59:42 | short | stop | -815.4 | -822.4 | +116.5 · 4 | -206 |

**worst episode 5 — UAIUSDT 2026-11-03 18:19, 1 trades, Σ $ print -177**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-11-03 18:19:27 | short | stop | -701.8 | -708.8 | +0.0 · 0 | -177 |

### E3 × T1

Coins with Σ $ > 0: 68 of 266; Σ $ of the positive +2,778, of the negative -15,039. Coin × months with Σ $ > 0: 113 of 388.

| coin | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ | episodes | out-of-episode bursts n · trades · Σ $ |
|---|---|---|---|---|---|---|---|---|
| BICOUSDT | 15 | +310 | +301 | 3 · +448 | 12 · -139 | 0 · +0 | 12 | 30 · 4 · -39 |
| DOODUSDT | 40 | +172 | +153 | 15 · +584 | 24 · -398 | 1 · -15 | 30 | 43 · 4 · +20 |
| 牛来USDT | 24 | +126 | +117 | 13 · +260 | 8 · -98 | 3 · -36 | 18 | 41 · 3 · -8 |
| HMSTRUSDT | 15 | +123 | +117 | 8 · +193 | 7 · -71 | 0 · +0 | 11 | 11 · 0 · +0 |
| NILUSDT | 4 | +112 | +110 | 2 · +131 | 2 · -19 | 0 · +0 | 4 | 24 · 0 · +0 |
| KGENUSDT | 4 | +103 | +101 | 3 · +111 | 1 · -9 | 0 · +0 | 4 | 4 · 2 · +25 |
| ASTERUSDT | 3 | +92 | +90 | 2 · +115 | 1 · -23 | 0 · +0 | 2 | 6 · 0 · +0 |
| GIGGLEUSDT | 23 | +81 | +70 | 8 · +262 | 14 · -179 | 1 · -1 | 15 | 14 · 1 · -13 |
| EVAAUSDT | 61 | +78 | +44 | 18 · +767 | 38 · -651 | 5 · -38 | 56 | 180 · 12 · +42 |
| AINUSDT | 17 | +78 | +70 | 8 · +200 | 8 · -114 | 1 · -9 | 16 | 62 · 3 · -3 |
| YBUSDT | 1 | +68 | +68 | 1 · +68 | 0 · +0 | 0 · +0 | 1 | 0 · 0 · +0 |
| BULLAUSDT | 7 | +65 | +62 | 4 · +100 | 3 · -35 | 0 · +0 | 7 | 62 · 0 · +0 |
| BEATUSDT | 79 | -496 | -543 | 18 · +259 | 52 · -684 | 9 · -71 | 64 | 146 · 16 · -103 |
| BANKUSDT | 135 | -529 | -604 | 37 · +776 | 94 · -1,290 | 4 · -15 | 103 | 216 · 15 · -22 |
| TUTUSDT | 74 | -694 | -736 | 18 · +430 | 51 · -1,077 | 5 · -47 | 63 | 153 · 11 · -41 |
| AKEUSDT | 170 | -878 | -974 | 41 · +1,280 | 118 · -2,010 | 11 · -147 | 149 | 468 · 31 · -19 |

| coin · month | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ |
|---|---|---|---|---|---|---|
| BICOUSDT · 2026-08 | 15 | +310 | +301 | 3 · +448 | 12 · -139 | 0 · +0 |
| DOODUSDT · 2026-10 | 38 | +148 | +130 | 14 · +549 | 23 · -386 | 1 · -15 |
| GIGGLEUSDT · 2026-08 | 18 | +124 | +115 | 7 · +247 | 10 · -122 | 1 · -1 |
| HMSTRUSDT · 2026-07 | 15 | +123 | +117 | 8 · +193 | 7 · -71 | 0 · +0 |
| ASTERUSDT · 2026-09 | 2 | +115 | +114 | 2 · +115 | 0 · +0 | 0 · +0 |
| AINUSDT · 2026-10 | 7 | +113 | +110 | 4 · +142 | 2 · -20 | 1 · -9 |
| NILUSDT · 2026-09 | 4 | +112 | +110 | 2 · +131 | 2 · -19 | 0 · +0 |
| KGENUSDT · 2026-11 | 3 | +111 | +111 | 3 · +111 | 0 · +0 | 0 · +0 |
| ONEUSDT · 2026-07 | 3 | +104 | +103 | 2 · +115 | 1 · -11 | 0 · +0 |
| 牛来USDT · 2026-08 | 7 | +86 | +85 | 6 · +104 | 0 · +0 | 1 · -18 |
| EVAAUSDT · 2026-07 | 40 | +82 | +60 | 12 · +559 | 26 · -461 | 2 · -16 |
| JCTUSDT · 2026-08 | 1 | +75 | +75 | 1 · +75 | 0 · +0 | 0 · +0 |
| BANKUSDT · 2026-07 | 125 | -479 | -548 | 34 · +745 | 87 · -1,210 | 4 · -15 |
| BEATUSDT · 2026-08 | 77 | -524 | -570 | 17 · +221 | 51 · -674 | 9 · -71 |
| TUTUSDT · 2026-08 | 74 | -694 | -736 | 18 · +430 | 51 · -1,077 | 5 · -47 |
| AKEUSDT · 2026-07 | 85 | -884 | -936 | 11 · +273 | 72 · -1,137 | 2 · -20 |

Episodes with trades 2455 on 266 coins; of 100 episodes 29 positive; Σ $ -12,262; Σ without the best episode -12,658, without the best coin -12,572; months with ≥ 1 episode: 5. Episode table: coin groups by Σ $, episodes in time order; full table → csv.

| coin / episode start GMT+4 | length min | trigger value | trades | Σ $ print | wins n · $ | stops n · $ | small minuses n · $ | МПП Σ $ · best bps | stops in a row |
|---|---|---|---|---|---|---|---|---|---|
| **BICOUSDT**: 12 episodes, 3 positive, Σ $ +310; out-of-episode bursts 30 · trades 4 · Σ $ -39 | | | | | | | | | |
| 2026-08-03 14:52 | 0 | 3.71 | 1 | +7 | 1 · +7 | 0 · +0 | 0 · +0 | +10 · +40.3 | 0 |
| 2026-08-03 16:12 | 9 | 2.86 | 2 | -24 | 0 · +0 | 2 · -24 | 0 · +0 | +10 · +23.4 | 2 |
| 2026-08-03 16:55 | 13 | 1.01 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +1 · +5.8 | 1 |
| 2026-08-03 17:16 | 0 | 2.77 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +10 · +38.6 | 1 |
| 2026-08-03 18:05 | 3 | 1.30 | 1 | -12 | 0 · +0 | 1 · -12 | 0 · +0 | +11 · +45.5 | 1 |
| 2026-08-03 18:48 | 8 | 2.40 | 2 | -24 | 0 · +0 | 2 · -24 | 0 · +0 | +12 · +48.4 | 2 |
| 2026-08-07 14:04 | 12 | 1.36 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +2 · +8.3 | 1 |
| 2026-08-07 14:56 | 8 | 2.35 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +7 · +27.2 | 1 |
| 2026-08-07 20:28 | 1 | 2.30 | 2 | +31 | 1 · +45 | 1 · -14 | 0 · +0 | +49 · +188.2 | 1 |
| 2026-08-08 18:37 | 0 | 6.79 | 1 | -14 | 0 · +0 | 1 · -14 | 0 · +0 | +1 · +5.2 | 1 |
| 2026-08-08 20:18 | 9 | 1.55 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +12 · +47.1 | 1 |
| 2026-08-09 12:37 | 0 | 1.28 | 1 | +396 | 1 · +396 | 0 · +0 | 0 · +0 | +511 · +2044.9 | 0 |
| **DOODUSDT**: 30 episodes, 12 positive, Σ $ +172; out-of-episode bursts 43 · trades 4 · Σ $ +20 | | | | | | | | | |
| 2026-09-07 08:48 | 12 | 3.77 | 1 | -12 | 0 · +0 | 1 · -12 | 0 · +0 | +3 · +13.5 | 1 |
| 2026-09-07 09:24 | 11 | 2.55 | 1 | +35 | 1 · +35 | 0 · +0 | 0 · +0 | +37 · +148.0 | 0 |
| 2026-10-20 19:21 | 12 | 3.64 | 1 | -15 | 0 · +0 | 1 · -15 | 0 · +0 | +3 · +10.3 | 1 |
| 2026-10-20 20:01 | 12 | 2.31 | 2 | -46 | 0 · +0 | 2 · -46 | 0 · +0 | +8 · +17.3 | 2 |
| 2026-10-20 20:30 | 0 | 1.03 | 1 | -15 | 0 · +0 | 0 · +0 | 1 · -15 | +18 · +73.0 | 0 |
| 2026-10-21 08:39 | 4 | 1.98 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +6 · +25.5 | 1 |
| 2026-10-21 10:22 | 1 | 3.42 | 1 | +14 | 1 · +14 | 0 · +0 | 0 · +0 | +16 · +65.6 | 0 |
| 2026-10-21 10:47 | 3 | 2.57 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +6 · +24.4 | 1 |
| 2026-10-21 13:15 | 14 | 2.75 | 2 | +1 | 1 · +12 | 1 · -12 | 0 · +0 | +19 · +57.8 | 1 |
| 2026-10-21 13:32 | 1 | 2.69 | 1 | -12 | 0 · +0 | 1 · -12 | 0 · +0 | +13 · +52.8 | 1 |
| 2026-10-21 13:49 | 12 | 1.31 | 2 | +31 | 2 · +31 | 0 · +0 | 0 · +0 | +35 · +76.7 | 0 |
| 2026-10-21 14:22 | 0 | 1.45 | 1 | -13 | 0 · +0 | 1 · -13 | 0 · +0 | +23 · +93.9 | 1 |
| 2026-10-21 16:02 | 1 | 5.26 | 2 | +20 | 1 · +33 | 1 · -13 | 0 · +0 | +36 · +140.6 | 1 |
| 2026-10-21 16:31 | 24 | 2.84 | 2 | +63 | 1 · +74 | 1 · -11 | 0 · +0 | +77 · +301.1 | 1 |
| 2026-10-21 17:22 | 5 | 3.26 | 2 | +0 | 1 · +21 | 1 · -21 | 0 · +0 | +65 · +169.1 | 1 |
| 2026-10-21 18:10 | 9 | 4.58 | 2 | +4 | 1 · +22 | 1 · -18 | 0 · +0 | +24 · +95.4 | 1 |
| 2026-10-21 18:38 | 28 | 1.29 | 2 | -32 | 0 · +0 | 2 · -32 | 0 · +0 | +13 · +38.1 | 2 |
| 2026-10-21 19:33 | 0 | 1.01 | 2 | -10 | 1 · +17 | 1 · -27 | 0 · +0 | +52 · +134.2 | 1 |
| … 2425 more episodes in the csv | | | | | | | | | |

**best episode 1 — BICOUSDT 2026-08-09 12:37, 1 trades, Σ $ print +396**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-09 12:37:57 | short | opp. burst | +1589.7 | +1582.7 | +2044.9 · 430963 | +396 |

**best episode 2 — EVAAUSDT 2026-07-12 05:00, 1 trades, Σ $ print +159**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-12 05:00:14 | short | opp. burst | +644.4 | +637.4 | +1441.7 · 8521 | +159 |

**best episode 3 — DOODUSDT 2026-10-21 20:00, 2 trades, Σ $ print +158**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-21 20:00:05 | short | opp. burst | +805.1 | +798.1 | +1110.3 · 70786 | +200 |
| 2026-10-21 20:11:01 | short | stop | -157.9 | -164.9 | +62.3 · 9433 | -41 |

**best episode 4 — KOMAUSDT 2026-08-01 14:48, 2 trades, Σ $ print +149**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-01 14:48:29 | short | take | +89.7 | +84.8 | +90.1 · 6843 | +21 |
| 2026-08-01 15:02:47 | short | take | +517.4 | +512.5 | +517.8 · 13402 | +128 |

**best episode 5 — GIGGLEUSDT 2026-08-01 10:43, 2 trades, Σ $ print +135**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-01 10:43:56 | short | stop | -31.7 | -38.7 | +3.7 · 3 | -10 |
| 2026-08-01 10:44:29 | short | opp. burst | +587.2 | +580.2 | +675.4 · 67051 | +145 |

**worst episode 1 — UAIUSDT 2026-09-21 20:31, 1 trades, Σ $ print -325**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-21 20:31:38 | short | stop | -1294.7 | -1301.7 | +366.7 · 5 | -325 |

**worst episode 2 — TRUMPUSDT 2026-08-22 09:10, 2 trades, Σ $ print -308**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-22 09:10:56 | short | stop | -780.8 | -787.8 | +0.0 · 0 | -197 |
| 2026-08-22 09:10:56 | short | stop | -436.8 | -443.8 | +65.7 · 42 | -111 |

**worst episode 3 — STBLUSDT 2026-10-16 05:24, 1 trades, Σ $ print -251**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-16 05:24:51 | short | stop | -997.1 | -1004.1 | +206.5 · 4 | -251 |

**worst episode 4 — ICNTUSDT 2026-08-03 11:59, 1 trades, Σ $ print -206**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-03 11:59:42 | short | stop | -815.4 | -822.4 | +116.5 · 4 | -206 |

**worst episode 5 — UAIUSDT 2026-09-21 18:47, 1 trades, Σ $ print -151**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-21 18:47:05 | short | stop | -598.6 | -605.6 | +0.0 · 0 | -151 |

### E3 × T2

Coins with Σ $ > 0: 75 of 264; Σ $ of the positive +2,699, of the negative -10,250. Coin × months with Σ $ > 0: 113 of 370.

| coin | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ | episodes | out-of-episode bursts n · trades · Σ $ |
|---|---|---|---|---|---|---|---|---|
| EVAAUSDT | 22 | +246 | +236 | 9 · +480 | 11 · -210 | 2 · -24 | 18 | 882 · 51 · -127 |
| DOODUSDT | 24 | +224 | +212 | 9 · +477 | 14 · -238 | 1 · -15 | 19 | 175 · 20 · -33 |
| ALTUSDT | 2 | +114 | +114 | 2 · +114 | 0 · +0 | 0 · +0 | 1 | 1 · 0 · +0 |
| LABUSDT | 15 | +111 | +103 | 5 · +248 | 10 · -137 | 0 · +0 | 11 | 1026 · 140 · -255 |
| KGENUSDT | 5 | +111 | +110 | 4 · +120 | 1 · -9 | 0 · +0 | 5 | 7 · 0 · +0 |
| ASTERUSDT | 3 | +92 | +90 | 2 · +115 | 1 · -23 | 0 · +0 | 2 | 0 · 0 · +0 |
| MMTUSDT | 20 | +88 | +80 | 9 · +219 | 10 · -125 | 1 · -6 | 16 | 405 · 48 · -262 |
| GRVTUSDT | 3 | +75 | +74 | 2 · +87 | 1 · -12 | 0 · +0 | 2 | 4 · 1 · -18 |
| HMSTRUSDT | 7 | +72 | +69 | 3 · +114 | 4 · -41 | 0 · +0 | 7 | 31 · 8 · +51 |
| YBUSDT | 1 | +68 | +68 | 1 · +68 | 0 · +0 | 0 · +0 | 1 | 0 · 0 · +0 |
| GPSUSDT | 7 | +67 | +65 | 5 · +95 | 2 · -29 | 0 · +0 | 5 | 88 · 8 · +5 |
| AINUSDT | 6 | +57 | +55 | 3 · +95 | 3 · -38 | 0 · +0 | 6 | 232 · 13 · -36 |
| ICNTUSDT | 7 | -308 | -313 | 1 · +43 | 6 · -351 | 0 · +0 | 6 | 108 · 5 · -17 |
| TRUMPUSDT | 56 | -394 | -424 | 16 · +213 | 19 · -496 | 21 · -110 | 18 | 50 · 7 · +12 |
| AKEUSDT | 71 | -542 | -584 | 15 · +647 | 50 · -1,097 | 6 · -92 | 53 | 1612 · 130 · -323 |
| UAIUSDT | 11 | -695 | -701 | 2 · +36 | 8 · -723 | 1 · -8 | 11 | 165 · 16 · +52 |

| coin · month | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ |
|---|---|---|---|---|---|---|
| EVAAUSDT · 2026-07 | 19 | +262 | +253 | 8 · +467 | 10 · -194 | 1 · -11 |
| DOODUSDT · 2026-10 | 22 | +201 | +190 | 8 · +442 | 13 · -226 | 1 · -15 |
| LABUSDT · 2026-07 | 8 | +136 | +133 | 4 · +199 | 4 · -63 | 0 · +0 |
| ASTERUSDT · 2026-09 | 2 | +115 | +114 | 2 · +115 | 0 · +0 | 0 · +0 |
| ALTUSDT · 2026-10 | 2 | +114 | +114 | 2 · +114 | 0 · +0 | 0 · +0 |
| KGENUSDT · 2026-11 | 3 | +111 | +111 | 3 · +111 | 0 · +0 | 0 · +0 |
| MMTUSDT · 2026-07 | 5 | +90 | +89 | 4 · +101 | 1 · -10 | 0 · +0 |
| GRVTUSDT · 2026-08 | 3 | +75 | +74 | 2 · +87 | 1 · -12 | 0 · +0 |
| AINUSDT · 2026-10 | 5 | +75 | +74 | 3 · +95 | 2 · -20 | 0 · +0 |
| JCTUSDT · 2026-08 | 1 | +75 | +75 | 1 · +75 | 0 · +0 | 0 · +0 |
| HMSTRUSDT · 2026-07 | 7 | +72 | +69 | 3 · +114 | 4 · -41 | 0 · +0 |
| ONEUSDT · 2026-07 | 5 | +70 | +67 | 2 · +115 | 3 · -45 | 0 · +0 |
| AKEUSDT · 2026-07 | 25 | -279 | -293 | 4 · +216 | 20 · -486 | 1 · -10 |
| TUTUSDT · 2026-08 | 25 | -303 | -318 | 4 · +68 | 20 · -369 | 1 · -2 |
| TRUMPUSDT · 2026-08 | 52 | -391 | -420 | 15 · +202 | 19 · -496 | 18 · -97 |
| UAIUSDT · 2026-09 | 4 | -467 | -469 | 1 · +22 | 3 · -489 | 0 · +0 |

Episodes with trades 1193 on 264 coins; of 100 episodes 30 positive; Σ $ -7,551; Σ without the best episode -7,711, without the best coin -7,798; months with ≥ 1 episode: 5. Episode table: coin groups by Σ $, episodes in time order; full table → csv.

| coin / episode start GMT+4 | length min | trigger value | trades | Σ $ print | wins n · $ | stops n · $ | small minuses n · $ | МПП Σ $ · best bps | stops in a row |
|---|---|---|---|---|---|---|---|---|---|
| **EVAAUSDT**: 18 episodes, 9 positive, Σ $ +246; out-of-episode bursts 882 · trades 51 · Σ $ -127 | | | | | | | | | |
| 2026-07-07 14:14 | 15 | 31.01 | 1 | -16 | 0 · +0 | 1 · -16 | 0 · +0 | +14 · +56.8 | 1 |
| 2026-07-07 15:36 | 0 | 36.02 | 1 | +10 | 1 · +10 | 0 · +0 | 0 · +0 | +11 · +45.2 | 0 |
| 2026-07-07 17:10 | 29 | 38.94 | 2 | +6 | 1 · +18 | 1 · -13 | 0 · +0 | +21 · +78.9 | 1 |
| 2026-07-07 18:03 | 8 | 93.74 | 2 | -29 | 0 · +0 | 1 · -19 | 1 · -11 | +30 · +78.7 | 1 |
| 2026-07-07 18:45 | 11 | 41.62 | 1 | -14 | 0 · +0 | 1 · -14 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-07 19:13 | 0 | 55.95 | 1 | +48 | 1 · +48 | 0 · +0 | 0 · +0 | +188 · +751.8 | 0 |
| 2026-07-07 21:03 | 14 | 34.12 | 1 | -15 | 0 · +0 | 1 · -15 | 0 · +0 | +6 · +23.6 | 1 |
| 2026-07-07 21:37 | 0 | 27.37 | 1 | +57 | 1 · +57 | 0 · +0 | 0 · +0 | +58 · +233.6 | 0 |
| 2026-07-07 22:51 | 8 | 20.31 | 1 | +75 | 1 · +75 | 0 · +0 | 0 · +0 | +76 · +304.3 | 0 |
| 2026-07-08 18:40 | 0 | 5.00 | 1 | -52 | 0 · +0 | 1 · -52 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-12 05:00 | 0 | 10.73 | 1 | +159 | 1 · +159 | 0 · +0 | 0 · +0 | +360 · +1441.7 | 0 |
| 2026-07-12 09:03 | 4 | 5.20 | 1 | -23 | 0 · +0 | 1 · -23 | 0 · +0 | +7 · +27.1 | 1 |
| 2026-07-14 14:48 | 8 | 9.11 | 1 | -18 | 0 · +0 | 1 · -18 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-14 15:22 | 0 | 10.48 | 1 | +65 | 1 · +65 | 0 · +0 | 0 · +0 | +67 · +267.6 | 0 |
| 2026-07-14 16:20 | 0 | 6.59 | 1 | -14 | 0 · +0 | 1 · -14 | 0 · +0 | +2 · +9.9 | 1 |
| 2026-07-14 17:35 | 0 | 8.27 | 2 | +23 | 1 · +34 | 1 · -11 | 0 · +0 | +35 · +141.0 | 1 |
| 2026-11-15 00:12 | 25 | 39.34 | 1 | +13 | 1 · +13 | 0 · +0 | 0 · +0 | +15 · +58.6 | 0 |
| 2026-11-16 14:10 | 4 | 7.13 | 2 | -29 | 0 · +0 | 1 · -16 | 1 · -13 | +1 · +3.5 | 1 |
| **DOODUSDT**: 19 episodes, 8 positive, Σ $ +224; out-of-episode bursts 175 · trades 20 · Σ $ -33 | | | | | | | | | |
| 2026-09-07 08:48 | 12 | 9.26 | 1 | -12 | 0 · +0 | 1 · -12 | 0 · +0 | +3 · +13.5 | 1 |
| 2026-09-07 09:24 | 11 | 10.00 | 1 | +35 | 1 · +35 | 0 · +0 | 0 · +0 | +37 · +148.0 | 0 |
| 2026-10-20 19:21 | 12 | 707.64 | 1 | -15 | 0 · +0 | 1 · -15 | 0 · +0 | +3 · +10.3 | 1 |
| 2026-10-20 20:01 | 12 | 1951.98 | 2 | -46 | 0 · +0 | 2 · -46 | 0 · +0 | +8 · +17.3 | 2 |
| 2026-10-20 20:30 | 2 | 955.78 | 1 | -15 | 0 · +0 | 0 · +0 | 1 · -15 | +18 · +73.0 | 0 |
| 2026-10-21 16:46 | 9 | 5.45 | 1 | +74 | 1 · +74 | 0 · +0 | 0 · +0 | +75 · +301.1 | 0 |
| 2026-10-21 17:22 | 5 | 8.02 | 2 | +0 | 1 · +21 | 1 · -21 | 0 · +0 | +65 · +169.1 | 1 |
| 2026-10-21 18:10 | 9 | 9.20 | 2 | +4 | 1 · +22 | 1 · -18 | 0 · +0 | +24 · +95.4 | 1 |
| 2026-10-21 18:53 | 14 | 8.83 | 2 | -32 | 0 · +0 | 2 · -32 | 0 · +0 | +13 · +38.1 | 2 |
| 2026-10-21 20:00 | 11 | 10.27 | 2 | +158 | 1 · +200 | 1 · -41 | 0 · +0 | +293 · +1110.3 | 1 |
| 2026-10-26 10:39 | 26 | 123.39 | 1 | +20 | 1 · +20 | 0 · +0 | 0 · +0 | +61 · +245.8 | 0 |
| 2026-10-26 12:20 | 2 | 83.17 | 1 | -13 | 0 · +0 | 1 · -13 | 0 · +0 | +41 · +165.2 | 1 |
| … 1163 more episodes in the csv | | | | | | | | | |

**best episode 1 — EVAAUSDT 2026-07-12 05:00, 1 trades, Σ $ print +159**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-12 05:00:14 | short | opp. burst | +644.4 | +637.4 | +1441.7 · 8521 | +159 |

**best episode 2 — DOODUSDT 2026-10-21 20:00, 2 trades, Σ $ print +158**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-21 20:00:05 | short | opp. burst | +805.1 | +798.1 | +1110.3 · 70786 | +200 |
| 2026-10-21 20:11:01 | short | stop | -157.9 | -164.9 | +62.3 · 9433 | -41 |

**best episode 3 — AKEUSDT 2026-09-20 00:00, 1 trades, Σ $ print +115**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-20 00:00:08 | short | opp. burst | +468.8 | +461.8 | +905.2 · 16623 | +115 |

**best episode 4 — ASTERUSDT 2026-09-05 17:42, 2 trades, Σ $ print +115**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-05 17:42:00 | short | take | +91.8 | +86.9 | +93.1 · 28 | +22 |
| 2026-09-05 17:42:00 | short | opp. burst | +378.8 | +371.8 | +744.1 · 25689 | +93 |

**best episode 5 — LABUSDT 2026-07-22 10:01, 2 trades, Σ $ print +114**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-22 10:02:02 | short | opp. burst | +528.4 | +521.4 | +858.0 · 17324 | +130 |
| 2026-07-22 10:22:41 | short | stop | -57.9 | -64.9 | +244.4 · 26 | -16 |

**worst episode 1 — UAIUSDT 2026-09-21 20:31, 1 trades, Σ $ print -325**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-21 20:31:38 | short | stop | -1294.7 | -1301.7 | +366.7 · 5 | -325 |

**worst episode 2 — TRUMPUSDT 2026-08-22 09:10, 2 trades, Σ $ print -308**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-22 09:10:56 | short | stop | -780.8 | -787.8 | +0.0 · 0 | -197 |
| 2026-08-22 09:10:56 | short | stop | -436.8 | -443.8 | +65.7 · 42 | -111 |

**worst episode 3 — STBLUSDT 2026-10-16 05:24, 1 trades, Σ $ print -251**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-16 05:24:51 | short | stop | -997.1 | -1004.1 | +206.5 · 4 | -251 |

**worst episode 4 — ICNTUSDT 2026-08-03 11:59, 1 trades, Σ $ print -206**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-03 11:59:42 | short | stop | -815.4 | -822.4 | +116.5 · 4 | -206 |

**worst episode 5 — UAIUSDT 2026-11-03 18:19, 1 trades, Σ $ print -177**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-11-03 18:19:27 | short | stop | -701.8 | -708.8 | +0.0 · 0 | -177 |

### E3 × T3

Coins with Σ $ > 0: 19 of 63; Σ $ of the positive +497, of the negative -1,393. Coin × months with Σ $ > 0: 20 of 68.

| coin | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ | episodes | out-of-episode bursts n · trades · Σ $ |
|---|---|---|---|---|---|---|---|---|
| NILUSDT | 1 | +89 | +88 | 1 · +89 | 0 · +0 | 0 · +0 | 1 | 123 · 3 · +23 |
| BANKUSDT | 12 | +69 | +63 | 5 · +173 | 7 · -104 | 0 · +0 | 10 | 1332 · 139 · -610 |
| ACEUSDT | 5 | +42 | +40 | 2 · +82 | 3 · -41 | 0 · +0 | 4 | 460 · 46 · +63 |
| ZORAUSDT | 1 | +42 | +42 | 1 · +42 | 0 · +0 | 0 · +0 | 1 | 40 · 2 · +2 |
| BOMEUSDT | 1 | +38 | +38 | 1 · +38 | 0 · +0 | 0 · +0 | 1 | 96 · 14 · -82 |
| GUSDT | 2 | +34 | +34 | 2 · +34 | 0 · +0 | 0 · +0 | 1 | 195 · 16 · -197 |
| NMRUSDT | 1 | +26 | +26 | 1 · +26 | 0 · +0 | 0 · +0 | 1 | 71 · 6 · +17 |
| USELESSUSDT | 1 | +23 | +23 | 1 · +23 | 0 · +0 | 0 · +0 | 1 | 200 · 8 · -24 |
| SOPHUSDT | 1 | +22 | +22 | 1 · +22 | 0 · +0 | 0 · +0 | 1 | 230 · 15 · -128 |
| RSRUSDT | 1 | +21 | +21 | 1 · +21 | 0 · +0 | 0 · +0 | 1 | 117 · 14 · -6 |
| VTHOUSDT | 1 | +19 | +19 | 1 · +19 | 0 · +0 | 0 · +0 | 1 | 136 · 8 · -28 |
| 牛来USDT | 3 | +18 | +17 | 1 · +38 | 0 · +0 | 2 · -20 | 3 | 392 · 24 · +100 |
| QNTUSDT | 7 | -83 | -87 | 1 · +8 | 6 · -92 | 0 · +0 | 6 | 735 · 67 · -415 |
| TUTUSDT | 8 | -115 | -120 | 1 · +46 | 7 · -161 | 0 · +0 | 7 | 897 · 77 · -620 |
| DEXEUSDT | 7 | -129 | -134 | 0 · +0 | 6 · -126 | 1 · -3 | 5 | 778 · 137 · -412 |
| AKEUSDT | 10 | -134 | -141 | 1 · +13 | 8 · -127 | 1 · -20 | 10 | 2347 · 190 · -780 |

| coin · month | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ |
|---|---|---|---|---|---|---|
| NILUSDT · 2026-09 | 1 | +89 | +88 | 1 · +89 | 0 · +0 | 0 · +0 |
| BANKUSDT · 2026-07 | 12 | +69 | +63 | 5 · +173 | 7 · -104 | 0 · +0 |
| ACEUSDT · 2026-08 | 5 | +42 | +40 | 2 · +82 | 3 · -41 | 0 · +0 |
| ZORAUSDT · 2026-08 | 1 | +42 | +42 | 1 · +42 | 0 · +0 | 0 · +0 |
| BOMEUSDT · 2026-08 | 1 | +38 | +38 | 1 · +38 | 0 · +0 | 0 · +0 |
| GUSDT · 2026-09 | 2 | +34 | +34 | 2 · +34 | 0 · +0 | 0 · +0 |
| NMRUSDT · 2026-10 | 1 | +26 | +26 | 1 · +26 | 0 · +0 | 0 · +0 |
| USELESSUSDT · 2026-09 | 1 | +23 | +23 | 1 · +23 | 0 · +0 | 0 · +0 |
| SOPHUSDT · 2026-09 | 1 | +22 | +22 | 1 · +22 | 0 · +0 | 0 · +0 |
| RSRUSDT · 2026-10 | 1 | +21 | +21 | 1 · +21 | 0 · +0 | 0 · +0 |
| VTHOUSDT · 2026-09 | 1 | +19 | +19 | 1 · +19 | 0 · +0 | 0 · +0 |
| 牛来USDT · 2026-09 | 3 | +18 | +17 | 1 · +38 | 0 · +0 | 2 · -20 |
| BRUSDT · 2026-09 | 1 | -74 | -75 | 0 · +0 | 0 · +0 | 1 · -74 |
| QNTUSDT · 2026-09 | 7 | -83 | -87 | 1 · +8 | 6 · -92 | 0 · +0 |
| TUTUSDT · 2026-08 | 8 | -115 | -120 | 1 · +46 | 7 · -161 | 0 · +0 |
| DEXEUSDT · 2026-07 | 7 | -129 | -134 | 0 · +0 | 6 · -126 | 1 · -3 |

Episodes with trades 157 on 63 coins; of 100 episodes 27 positive; Σ $ -896; Σ without the best episode -985, without the best coin -985; months with ≥ 1 episode: 5. Episode table: coin groups by Σ $, episodes in time order; full table → csv.

| coin / episode start GMT+4 | length min | trigger value | trades | Σ $ print | wins n · $ | stops n · $ | small minuses n · $ | МПП Σ $ · best bps | stops in a row |
|---|---|---|---|---|---|---|---|---|---|
| **NILUSDT**: 1 episodes, 1 positive, Σ $ +89; out-of-episode bursts 123 · trades 3 · Σ $ +23 | | | | | | | | | |
| 2026-09-24 10:14 | 0 | 3.00 | 1 | +89 | 1 · +89 | 0 · +0 | 0 · +0 | +119 · +477.6 | 0 |
| **BANKUSDT**: 10 episodes, 4 positive, Σ $ +69; out-of-episode bursts 1332 · trades 139 · Σ $ -610 | | | | | | | | | |
| 2026-07-17 14:05 | 8 | 2.00 | 2 | +58 | 2 · +58 | 0 · +0 | 0 · +0 | +61 · +135.0 | 0 |
| 2026-07-19 13:16 | 0 | 2.00 | 1 | +19 | 1 · +19 | 0 · +0 | 0 · +0 | +20 · +81.0 | 0 |
| 2026-07-19 13:36 | 0 | 3.00 | 1 | -13 | 0 · +0 | 1 · -13 | 0 · +0 | +0 · +1.5 | 1 |
| 2026-07-19 13:57 | 0 | 2.00 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +3 · +10.5 | 1 |
| 2026-07-19 14:13 | 0 | 2.00 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +2 · +7.7 | 1 |
| 2026-07-19 18:35 | 0 | 3.00 | 1 | -19 | 0 · +0 | 1 · -19 | 0 · +0 | +11 · +43.4 | 1 |
| 2026-07-19 21:36 | 9 | 3.00 | 2 | +67 | 1 · +81 | 1 · -14 | 0 · +0 | +144 · +505.0 | 1 |
| 2026-07-20 13:28 | 0 | 3.00 | 1 | -13 | 0 · +0 | 1 · -13 | 0 · +0 | +1 · +4.2 | 1 |
| 2026-07-22 11:12 | 0 | 2.00 | 1 | -25 | 0 · +0 | 1 · -25 | 0 · +0 | +3 · +13.5 | 1 |
| 2026-07-22 13:30 | 22 | 2.00 | 1 | +15 | 1 · +15 | 0 · +0 | 0 · +0 | +54 · +214.9 | 0 |
| **ACEUSDT**: 4 episodes, 2 positive, Σ $ +42; out-of-episode bursts 460 · trades 46 · Σ $ +63 | | | | | | | | | |
| 2026-08-14 14:59 | 0 | 2.00 | 1 | +58 | 1 · +58 | 0 · +0 | 0 · +0 | +59 · +237.8 | 0 |
| 2026-08-15 09:06 | 0 | 2.00 | 1 | -19 | 0 · +0 | 1 · -19 | 0 · +0 | +6 · +22.4 | 1 |
| 2026-08-17 14:42 | 6 | 2.00 | 1 | -13 | 0 · +0 | 1 · -13 | 0 · +0 | +22 · +89.7 | 1 |
| 2026-08-18 18:31 | 0 | 3.00 | 2 | +16 | 1 · +24 | 1 · -9 | 0 · +0 | +26 · +102.6 | 1 |
| **ZORAUSDT**: 1 episodes, 1 positive, Σ $ +42; out-of-episode bursts 40 · trades 2 · Σ $ +2 | | | | | | | | | |
| 2026-08-31 08:03 | 0 | 2.00 | 1 | +42 | 1 · +42 | 0 · +0 | 0 · +0 | +43 · +172.9 | 0 |
| **BOMEUSDT**: 1 episodes, 1 positive, Σ $ +38; out-of-episode bursts 96 · trades 14 · Σ $ -82 | | | | | | | | | |
| 2026-08-20 12:13 | 0 | 2.00 | 1 | +38 | 1 · +38 | 0 · +0 | 0 · +0 | +39 · +156.5 | 0 |
| **GUSDT**: 1 episodes, 1 positive, Σ $ +34; out-of-episode bursts 195 · trades 16 · Σ $ -197 | | | | | | | | | |
| 2026-09-18 15:37 | 7 | 2.00 | 2 | +34 | 2 · +34 | 0 · +0 | 0 · +0 | +37 · +91.8 | 0 |
| **NMRUSDT**: 1 episodes, 1 positive, Σ $ +26; out-of-episode bursts 71 · trades 6 · Σ $ +17 | | | | | | | | | |
| 2026-10-06 16:48 | 0 | 2.00 | 1 | +26 | 1 · +26 | 0 · +0 | 0 · +0 | +28 · +111.0 | 0 |
| **USELESSUSDT**: 1 episodes, 1 positive, Σ $ +23; out-of-episode bursts 200 · trades 8 · Σ $ -24 | | | | | | | | | |
| 2026-09-08 19:21 | 0 | 2.00 | 1 | +23 | 1 · +23 | 0 · +0 | 0 · +0 | +25 · +98.1 | 0 |
| **SOPHUSDT**: 1 episodes, 1 positive, Σ $ +22; out-of-episode bursts 230 · trades 15 · Σ $ -128 | | | | | | | | | |
| 2026-09-08 16:50 | 0 | 2.00 | 1 | +22 | 1 · +22 | 0 · +0 | 0 · +0 | +24 · +95.8 | 0 |
| **RSRUSDT**: 1 episodes, 1 positive, Σ $ +21; out-of-episode bursts 117 · trades 14 · Σ $ -6 | | | | | | | | | |
| 2026-10-31 20:30 | 0 | 2.00 | 1 | +21 | 1 · +21 | 0 · +0 | 0 · +0 | +24 · +95.0 | 0 |
| **VTHOUSDT**: 1 episodes, 1 positive, Σ $ +19; out-of-episode bursts 136 · trades 8 · Σ $ -28 | | | | | | | | | |
| 2026-09-13 09:04 | 9 | 2.00 | 1 | +19 | 1 · +19 | 0 · +0 | 0 · +0 | +21 · +83.8 | 0 |
| **牛来USDT**: 3 episodes, 1 positive, Σ $ +18; out-of-episode bursts 392 · trades 24 · Σ $ +100 | | | | | | | | | |
| 2026-09-11 07:56 | 1 | 2.00 | 1 | -12 | 0 · +0 | 0 · +0 | 1 · -12 | +6 · +24.4 | 0 |
| 2026-09-11 08:12 | 0 | 3.00 | 1 | -9 | 0 · +0 | 0 · +0 | 1 · -9 | +5 · +19.0 | 0 |
| 2026-09-11 13:38 | 1 | 2.00 | 1 | +38 | 1 · +38 | 0 · +0 | 0 · +0 | +40 · +158.9 | 0 |
| **MOVRUSDT**: 1 episodes, 1 positive, Σ $ +16; out-of-episode bursts 447 · trades 20 · Σ $ -62 | | | | | | | | | |
| 2026-10-01 09:38 | 3 | 3.00 | 1 | +16 | 1 · +16 | 0 · +0 | 0 · +0 | +17 · +67.4 | 0 |
| **RIFUSDT**: 1 episodes, 1 positive, Σ $ +14; out-of-episode bursts 179 · trades 11 · Σ $ -89 | | | | | | | | | |
| 2026-07-23 19:28 | 9 | 2.00 | 1 | +14 | 1 · +14 | 0 · +0 | 0 · +0 | +15 · +61.4 | 0 |
| **COTIUSDT**: 3 episodes, 2 positive, Σ $ +8; out-of-episode bursts 304 · trades 21 · Σ $ -117 | | | | | | | | | |
| 2026-07-28 15:25 | 7 | 3.00 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +6 · +23.4 | 1 |
| 2026-07-28 22:04 | 2 | 2.00 | 2 | +6 | 1 · +15 | 1 · -9 | 0 · +0 | +16 · +65.1 | 1 |
| … 127 more episodes in the csv | | | | | | | | | |

**best episode 1 — NILUSDT 2026-09-24 10:14, 1 trades, Σ $ print +89**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-24 10:14:52 | short | opp. burst | +362.3 | +355.3 | +477.6 · 96010 | +89 |

**best episode 2 — BANKUSDT 2026-07-19 21:36, 2 trades, Σ $ print +67**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-19 21:38:45 | long | opp. burst | +330.1 | +323.1 | +505.0 · 26992 | +81 |
| 2026-07-19 21:45:16 | long | stop | -48.8 | -55.8 | +70.7 · 27 | -14 |

**best episode 3 — BANKUSDT 2026-07-17 14:05, 2 trades, Σ $ print +58**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-17 14:06:02 | long | take | +109.3 | +104.4 | +110.7 · 13 | +26 |
| 2026-07-17 14:13:58 | long | take | +133.8 | +128.9 | +135.0 · 11 | +32 |

**best episode 4 — ACEUSDT 2026-08-14 14:59, 1 trades, Σ $ print +58**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-14 14:59:48 | long | take | +237.3 | +232.4 | +237.8 · 18255 | +58 |

**best episode 5 — ZORAUSDT 2026-08-31 08:03, 1 trades, Σ $ print +42**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-31 08:03:17 | long | take | +171.0 | +166.1 | +172.9 · 18327 | +42 |

**worst episode 1 — BRUSDT 2026-09-18 18:04, 1 trades, Σ $ print -74**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-18 18:04:30 | long | opp. burst | -290.0 | -297.0 | +78.8 · 20321 | -74 |

**worst episode 2 — TUTUSDT 2026-08-08 17:08, 1 trades, Σ $ print -63**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-08 17:08:32 | long | stop | -244.5 | -251.5 | +0.0 · 0 | -63 |

**worst episode 3 — DEXEUSDT 2026-07-21 16:28, 2 trades, Σ $ print -48**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-21 16:28:28 | short | stop | -88.4 | -95.4 | +44.2 · 2 | -24 |
| 2026-07-21 16:28:28 | short | stop | -88.5 | -95.5 | +44.2 · 4 | -24 |

**worst episode 4 — SOONUSDT 2026-09-30 18:52, 2 trades, Σ $ print -42**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-30 18:52:13 | long | stop | -57.4 | -64.4 | +0.0 · 0 | -16 |
| 2026-09-30 18:52:22 | long | stop | -98.4 | -105.4 | +48.3 · 1 | -26 |

**worst episode 5 — QNTUSDT 2026-09-28 17:56, 1 trades, Σ $ print -42**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-28 17:56:48 | long | stop | -161.1 | -168.1 | +73.3 · 5 | -42 |

### E4 × T0

Coins with Σ $ > 0: 73 of 277; Σ $ of the positive +2,181, of the negative -13,627. Coin × months with Σ $ > 0: 119 of 410.

| coin | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ | episodes | out-of-episode bursts n · trades · Σ $ |
|---|---|---|---|---|---|---|---|---|
| HMSTRUSDT | 15 | +210 | +199 | 5 · +295 | 7 · -73 | 3 · -13 | 11 | 0 · 0 · +0 |
| DOODUSDT | 49 | +118 | +84 | 11 · +485 | 14 · -224 | 24 · -142 | 30 | 0 · 0 · +0 |
| GPSUSDT | 16 | +117 | +106 | 5 · +221 | 7 · -85 | 4 · -19 | 9 | 0 · 0 · +0 |
| MTLUSDT | 1 | +90 | +89 | 1 · +90 | 0 · +0 | 0 · +0 | 1 | 0 · 0 · +0 |
| HEIUSDT | 25 | +89 | +71 | 8 · +278 | 7 · -139 | 10 · -50 | 16 | 0 · 0 · +0 |
| EPICUSDT | 5 | +84 | +81 | 3 · +111 | 1 · -24 | 1 · -3 | 4 | 0 · 0 · +0 |
| PROMUSDT | 37 | +80 | +54 | 15 · +237 | 8 · -90 | 14 · -67 | 26 | 0 · 0 · +0 |
| FOLKSUSDT | 2 | +78 | +76 | 2 · +78 | 0 · +0 | 0 · +0 | 2 | 0 · 0 · +0 |
| KGENUSDT | 6 | +77 | +73 | 3 · +97 | 1 · -12 | 2 · -8 | 6 | 0 · 0 · +0 |
| 牛来USDT | 27 | +66 | +47 | 10 · +162 | 3 · -42 | 14 · -54 | 19 | 0 · 0 · +0 |
| ARIAUSDT | 6 | +65 | +61 | 4 · +83 | 1 · -10 | 1 · -8 | 6 | 0 · 0 · +0 |
| BUSDT | 20 | +60 | +46 | 7 · +188 | 5 · -72 | 8 · -57 | 14 | 0 · 0 · +0 |
| TRUMPUSDT | 67 | -422 | -469 | 16 · +144 | 13 · -423 | 38 · -143 | 18 | 0 · 0 · +0 |
| BEATUSDT | 98 | -564 | -632 | 17 · +260 | 39 · -607 | 42 · -217 | 76 | 0 · 0 · +0 |
| AKEUSDT | 207 | -646 | -789 | 51 · +1,158 | 84 · -1,447 | 72 · -356 | 164 | 0 · 0 · +0 |
| UAIUSDT | 27 | -720 | -738 | 7 · +111 | 11 · -770 | 9 · -60 | 23 | 0 · 0 · +0 |

| coin · month | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ |
|---|---|---|---|---|---|---|
| HMSTRUSDT · 2026-07 | 15 | +210 | +199 | 5 · +295 | 7 · -73 | 3 · -13 |
| AKEUSDT · 2026-09 | 49 | +136 | +102 | 20 · +457 | 12 · -259 | 17 · -62 |
| DOODUSDT · 2026-10 | 47 | +125 | +92 | 11 · +485 | 14 · -224 | 22 · -136 |
| AKEUSDT · 2026-11 | 33 | +118 | +96 | 15 · +332 | 6 · -130 | 12 · -83 |
| GPSUSDT · 2026-08 | 16 | +117 | +106 | 5 · +221 | 7 · -85 | 4 · -19 |
| MTLUSDT · 2026-09 | 1 | +90 | +89 | 1 · +90 | 0 · +0 | 0 · +0 |
| HEIUSDT · 2026-08 | 25 | +89 | +71 | 8 · +278 | 7 · -139 | 10 · -50 |
| EPICUSDT · 2026-07 | 5 | +84 | +81 | 3 · +111 | 1 · -24 | 1 · -3 |
| LSKUSDT · 2026-09 | 37 | +84 | +58 | 17 · +365 | 8 · -226 | 12 · -55 |
| ONUSDT · 2026-07 | 21 | +84 | +69 | 8 · +239 | 10 · -139 | 3 · -16 |
| 1000RATSUSDT · 2026-07 | 4 | +78 | +75 | 1 · +126 | 3 · -49 | 0 · +0 |
| FOLKSUSDT · 2026-09 | 2 | +78 | +76 | 2 · +78 | 0 · +0 | 0 · +0 |
| TRUMPUSDT · 2026-08 | 62 | -412 | -455 | 16 · +144 | 13 · -423 | 33 · -133 |
| UAIUSDT · 2026-09 | 5 | -473 | -476 | 2 · +16 | 3 · -489 | 0 · +0 |
| BEATUSDT · 2026-08 | 96 | -559 | -626 | 16 · +256 | 38 · -598 | 42 · -217 |
| AKEUSDT · 2026-07 | 101 | -870 | -940 | 9 · +251 | 59 · -958 | 33 · -163 |

Episodes with trades 2666 on 277 coins; of 100 episodes 28 positive; Σ $ -11,446; Σ without the best episode -11,688, without the best coin -11,656; months with ≥ 1 episode: 5. Episode table: coin groups by Σ $, episodes in time order; full table → csv.

| coin / episode start GMT+4 | length min | trigger value | trades | Σ $ print | wins n · $ | stops n · $ | small minuses n · $ | МПП Σ $ · best bps | stops in a row |
|---|---|---|---|---|---|---|---|---|---|
| **HMSTRUSDT**: 11 episodes, 4 positive, Σ $ +210; out-of-episode bursts 0 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-07-04 07:29 | 0 | 2.92 | 1 | +4 | 1 · +4 | 0 · +0 | 0 · +0 | +39 · +154.0 | 0 |
| 2026-07-04 08:38 | 3 | 8.93 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +4 · +15.9 | 1 |
| 2026-07-04 09:09 | 25 | 1.20 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +19 · +75.8 | 1 |
| 2026-07-04 10:30 | 34 | 4.00 | 1 | +36 | 1 · +36 | 0 · +0 | 0 · +0 | +72 · +286.2 | 0 |
| 2026-07-04 11:52 | 16 | 12.35 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +1 · +2.9 | 1 |
| 2026-07-04 13:57 | 0 | 48.23 | 1 | +242 | 1 · +242 | 0 · +0 | 0 · +0 | +320 · +1279.3 | 0 |
| 2026-07-04 15:22 | 0 | 13.53 | 2 | -19 | 0 · +0 | 2 · -19 | 0 · +0 | +13 · +53.6 | 2 |
| 2026-07-04 16:32 | 22 | 4.18 | 3 | +1 | 2 · +14 | 1 · -12 | 0 · +0 | +86 · +125.6 | 1 |
| 2026-07-04 18:47 | 0 | 10.10 | 1 | -5 | 0 · +0 | 0 · +0 | 1 · -5 | +14 · +54.9 | 0 |
| 2026-07-04 19:20 | 36 | 4.00 | 2 | -8 | 0 · +0 | 0 · +0 | 2 · -8 | +4 · +15.6 | 0 |
| 2026-07-04 20:06 | 0 | 13.77 | 1 | -13 | 0 · +0 | 1 · -13 | 0 · +0 | +23 · +93.1 | 1 |
| **DOODUSDT**: 30 episodes, 10 positive, Σ $ +118; out-of-episode bursts 0 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-09-07 08:48 | 12 | 2.05 | 1 | -5 | 0 · +0 | 0 · +0 | 1 · -5 | +3 · +13.5 | 0 |
| 2026-09-07 09:24 | 11 | 5.35 | 1 | -2 | 0 · +0 | 0 · +0 | 1 · -2 | +2 · +8.7 | 0 |
| 2026-10-20 19:21 | 12 | 3.02 | 1 | -9 | 0 · +0 | 0 · +0 | 1 · -9 | +3 · +10.3 | 0 |
| 2026-10-20 20:01 | 12 | 16.72 | 2 | -46 | 0 · +0 | 2 · -46 | 0 · +0 | +8 · +17.3 | 2 |
| 2026-10-20 20:30 | 2 | 2.86 | 1 | +0 | 1 · +0 | 0 · +0 | 0 · +0 | +8 · +30.0 | 0 |
| 2026-10-21 08:39 | 4 | 3.55 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +6 · +25.5 | 1 |
| 2026-10-21 10:22 | 1 | 9.67 | 1 | -5 | 0 · +0 | 0 · +0 | 1 · -5 | +0 · +0.0 | 0 |
| 2026-10-21 10:47 | 3 | 3.45 | 1 | -4 | 0 · +0 | 0 · +0 | 1 · -4 | +1 · +3.5 | 0 |
| 2026-10-21 13:15 | 18 | 23.49 | 4 | -1 | 1 · +20 | 1 · -12 | 2 · -8 | +59 · +156.4 | 1 |
| 2026-10-21 13:48 | 13 | 1.28 | 4 | +31 | 1 · +50 | 1 · -12 | 2 · -7 | +107 · +287.1 | 1 |
| 2026-10-21 14:22 | 0 | 10.85 | 1 | +10 | 1 · +10 | 0 · +0 | 0 · +0 | +23 · +93.9 | 0 |
| 2026-10-21 16:02 | 1 | 11.01 | 2 | +7 | 1 · +16 | 0 · +0 | 1 · -9 | +39 · +152.1 | 0 |
| 2026-10-21 16:31 | 24 | 16.92 | 2 | -24 | 0 · +0 | 1 · -11 | 1 · -13 | +113 · +443.0 | 1 |
| 2026-10-21 17:22 | 5 | 34.97 | 2 | -29 | 0 · +0 | 1 · -21 | 1 · -7 | +76 · +169.1 | 1 |
| 2026-10-21 18:10 | 9 | 26.95 | 3 | -23 | 0 · +0 | 0 · +0 | 3 · -23 | +13 · +37.0 | 0 |
| 2026-10-21 18:38 | 28 | 37.09 | 2 | -32 | 0 · +0 | 2 · -32 | 0 · +0 | +13 · +38.1 | 2 |
| 2026-10-21 19:33 | 0 | 16.68 | 3 | -37 | 0 · +0 | 1 · -27 | 2 · -10 | +38 · +134.2 | 1 |
| 2026-10-21 20:00 | 11 | 100.97 | 3 | +111 | 1 · +122 | 0 · +0 | 2 · -12 | +186 · +724.3 | 0 |
| 2026-10-21 20:30 | 14 | 16.42 | 3 | +64 | 1 · +95 | 1 · -25 | 1 · -6 | +170 · +498.9 | 1 |
| … 2636 more episodes in the csv | | | | | | | | | |

**best episode 1 — HMSTRUSDT 2026-07-04 13:57, 1 trades, Σ $ print +242**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-04 13:57:50 | long | stall | +973.6 | +966.6 | +1279.3 · 8207 | +242 |

**best episode 2 — GPSUSDT 2026-08-18 05:14, 5 trades, Σ $ print +154**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-18 05:15:28 | long | stop | -28.2 | -35.2 | +0.0 · 0 | -9 |
| 2026-08-18 05:31:05 | long | stall | -19.5 | -26.5 | +11.8 · 16 | -7 |
| 2026-08-18 05:31:23 | long | stall | -5.3 | -12.3 | +0.6 · 2246 | -3 |
| 2026-08-18 06:19:34 | long | stall | -1.8 | -8.8 | +15.4 · 1 | -2 |
| 2026-08-18 06:25:07 | long | stall | +706.8 | +699.8 | +948.8 · 2169 | +175 |

**best episode 3 — TAIKOUSDT 2026-07-02 02:21, 1 trades, Σ $ print +135**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-02 02:33:23 | long | stall | +546.7 | +539.7 | +659.2 · 3916 | +135 |

**best episode 4 — 1000RATSUSDT 2026-07-31 18:59, 1 trades, Σ $ print +126**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-31 18:59:06 | long | stall | +512.5 | +505.5 | +550.0 · 3513 | +126 |

**best episode 5 — BANKUSDT 2026-07-17 14:05, 2 trades, Σ $ print +120**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-17 14:06:02 | long | stall | +529.3 | +522.3 | +665.3 · 4679 | +131 |
| 2026-07-17 14:13:58 | long | stop | -33.8 | -40.8 | +297.5 · 37 | -10 |

**worst episode 1 — UAIUSDT 2026-09-21 20:31, 1 trades, Σ $ print -325**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-21 20:31:38 | short | stop | -1294.7 | -1301.7 | +366.7 · 5 | -325 |

**worst episode 2 — TRUMPUSDT 2026-08-22 09:10, 2 trades, Σ $ print -308**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-22 09:10:56 | short | stop | -780.8 | -787.8 | +0.0 · 0 | -197 |
| 2026-08-22 09:10:56 | short | stop | -436.8 | -443.8 | +65.7 · 42 | -111 |

**worst episode 3 — STBLUSDT 2026-10-16 05:24, 1 trades, Σ $ print -251**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-16 05:24:51 | short | stop | -997.1 | -1004.1 | +206.5 · 4 | -251 |

**worst episode 4 — ICNTUSDT 2026-08-03 11:59, 1 trades, Σ $ print -206**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-03 11:59:42 | short | stop | -815.4 | -822.4 | +116.5 · 4 | -206 |

**worst episode 5 — UAIUSDT 2026-11-03 18:19, 1 trades, Σ $ print -177**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-11-03 18:19:27 | short | stop | -701.8 | -708.8 | +0.0 · 0 | -177 |

### E4 × T1

Coins with Σ $ > 0: 71 of 266; Σ $ of the positive +1,933, of the negative -12,308. Coin × months with Σ $ > 0: 112 of 388.

| coin | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ | episodes | out-of-episode bursts n · trades · Σ $ |
|---|---|---|---|---|---|---|---|---|
| HMSTRUSDT | 15 | +210 | +199 | 5 · +295 | 7 · -73 | 3 · -13 | 11 | 11 · 0 · +0 |
| LSKUSDT | 35 | +95 | +71 | 16 · +359 | 7 · -207 | 12 · -58 | 32 | 85 · 5 · -49 |
| MTLUSDT | 1 | +90 | +89 | 1 · +90 | 0 · +0 | 0 · +0 | 1 | 1 · 0 · +0 |
| HEIUSDT | 21 | +87 | +73 | 7 · +259 | 7 · -139 | 7 · -33 | 15 | 50 · 5 · +20 |
| PROMUSDT | 34 | +83 | +60 | 14 · +230 | 7 · -82 | 13 · -65 | 25 | 61 · 3 · -4 |
| EPICUSDT | 4 | +83 | +80 | 2 · +110 | 1 · -24 | 1 · -3 | 3 | 9 · 1 · +1 |
| 牛来USDT | 24 | +82 | +65 | 10 · +162 | 2 · -33 | 12 · -47 | 18 | 41 · 3 · -16 |
| NFPUSDT | 3 | +77 | +75 | 2 · +109 | 1 · -32 | 0 · +0 | 3 | 8 · 3 · -48 |
| KGENUSDT | 4 | +69 | +67 | 2 · +88 | 1 · -12 | 1 · -6 | 4 | 4 · 2 · +8 |
| ARIAUSDT | 6 | +65 | +61 | 4 · +83 | 1 · -10 | 1 · -8 | 6 | 21 · 0 · +0 |
| ORDERUSDT | 2 | +55 | +54 | 2 · +55 | 0 · +0 | 0 · +0 | 2 | 3 · 0 · +0 |
| B2USDT | 3 | +53 | +51 | 3 · +53 | 0 · +0 | 0 · +0 | 3 | 3 · 0 · +0 |
| BANKUSDT | 137 | -428 | -523 | 32 · +559 | 54 · -708 | 51 · -280 | 103 | 216 · 15 · +16 |
| UAIUSDT | 22 | -495 | -510 | 7 · +111 | 8 · -567 | 7 · -38 | 20 | 53 · 5 · -225 |
| TUTUSDT | 76 | -506 | -559 | 19 · +334 | 33 · -725 | 24 · -115 | 63 | 153 · 11 · +116 |
| AKEUSDT | 176 | -554 | -675 | 45 · +1,054 | 76 · -1,320 | 55 · -288 | 150 | 468 · 31 · -92 |

| coin · month | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ |
|---|---|---|---|---|---|---|
| HMSTRUSDT · 2026-07 | 15 | +210 | +199 | 5 · +295 | 7 · -73 | 3 · -13 |
| AKEUSDT · 2026-09 | 39 | +184 | +157 | 19 · +433 | 8 · -205 | 12 · -44 |
| LSKUSDT · 2026-09 | 33 | +113 | +90 | 16 · +359 | 6 · -193 | 11 · -54 |
| MTLUSDT · 2026-09 | 1 | +90 | +89 | 1 · +90 | 0 · +0 | 0 · +0 |
| HEIUSDT · 2026-08 | 21 | +87 | +73 | 7 · +259 | 7 · -139 | 7 · -33 |
| EPICUSDT · 2026-07 | 4 | +83 | +80 | 2 · +110 | 1 · -24 | 1 · -3 |
| AKEUSDT · 2026-11 | 29 | +82 | +62 | 14 · +284 | 6 · -130 | 9 · -72 |
| 1000RATSUSDT · 2026-07 | 4 | +78 | +75 | 1 · +126 | 3 · -49 | 0 · +0 |
| NFPUSDT · 2026-07 | 3 | +77 | +75 | 2 · +109 | 1 · -32 | 0 · +0 |
| KGENUSDT · 2026-11 | 3 | +76 | +74 | 2 · +88 | 1 · -12 | 0 · +0 |
| 牛来USDT · 2026-08 | 7 | +75 | +70 | 5 · +85 | 0 · +0 | 2 · -11 |
| ARIAUSDT · 2026-11 | 5 | +73 | +70 | 4 · +83 | 1 · -10 | 0 · +0 |
| BEATUSDT · 2026-08 | 79 | -406 | -460 | 12 · +209 | 34 · -443 | 33 · -171 |
| UAIUSDT · 2026-09 | 5 | -473 | -476 | 2 · +16 | 3 · -489 | 0 · +0 |
| TUTUSDT · 2026-08 | 76 | -506 | -559 | 19 · +334 | 33 · -725 | 24 · -115 |
| AKEUSDT · 2026-07 | 89 | -801 | -862 | 7 · +223 | 55 · -884 | 27 · -139 |

Episodes with trades 2456 on 266 coins; of 100 episodes 28 positive; Σ $ -10,375; Σ without the best episode -10,617, without the best coin -10,585; months with ≥ 1 episode: 5. Episode table: coin groups by Σ $, episodes in time order; full table → csv.

| coin / episode start GMT+4 | length min | trigger value | trades | Σ $ print | wins n · $ | stops n · $ | small minuses n · $ | МПП Σ $ · best bps | stops in a row |
|---|---|---|---|---|---|---|---|---|---|
| **HMSTRUSDT**: 11 episodes, 4 positive, Σ $ +210; out-of-episode bursts 11 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-07-04 07:29 | 0 | 1.45 | 1 | +4 | 1 · +4 | 0 · +0 | 0 · +0 | +39 · +154.0 | 0 |
| 2026-07-04 08:38 | 3 | 2.71 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +4 · +15.9 | 1 |
| 2026-07-04 09:09 | 25 | 1.89 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +19 · +75.8 | 1 |
| 2026-07-04 10:30 | 31 | 3.28 | 1 | +36 | 1 · +36 | 0 · +0 | 0 · +0 | +72 · +286.2 | 0 |
| 2026-07-04 11:52 | 7 | 2.86 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +1 · +2.9 | 1 |
| 2026-07-04 13:57 | 0 | 4.50 | 1 | +242 | 1 · +242 | 0 · +0 | 0 · +0 | +320 · +1279.3 | 0 |
| 2026-07-04 15:22 | 0 | 2.70 | 2 | -19 | 0 · +0 | 2 · -19 | 0 · +0 | +13 · +53.6 | 2 |
| 2026-07-04 16:32 | 22 | 2.49 | 3 | +1 | 2 · +14 | 1 · -12 | 0 · +0 | +86 · +125.6 | 1 |
| 2026-07-04 18:47 | 0 | 1.36 | 1 | -5 | 0 · +0 | 0 · +0 | 1 · -5 | +14 · +54.9 | 0 |
| 2026-07-04 19:20 | 14 | 3.54 | 2 | -8 | 0 · +0 | 0 · +0 | 2 · -8 | +4 · +15.6 | 0 |
| 2026-07-04 20:06 | 0 | 3.82 | 1 | -13 | 0 · +0 | 1 · -13 | 0 · +0 | +23 · +93.1 | 1 |
| **LSKUSDT**: 32 episodes, 16 positive, Σ $ +95; out-of-episode bursts 85 · trades 5 · Σ $ -49 | | | | | | | | | |
| 2026-08-12 18:08 | 0 | 7.43 | 1 | -14 | 0 · +0 | 1 · -14 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-09-11 11:03 | 0 | 3.61 | 1 | -4 | 0 · +0 | 0 · +0 | 1 · -4 | +4 · +17.1 | 0 |
| 2026-09-11 12:47 | 0 | 1.38 | 1 | -4 | 0 · +0 | 0 · +0 | 1 · -4 | +3 · +13.6 | 0 |
| 2026-09-12 17:14 | 11 | 4.17 | 2 | +43 | 1 · +43 | 0 · +0 | 1 · +0 | +72 · +258.6 | 0 |
| 2026-09-12 21:55 | 11 | 2.14 | 1 | +4 | 1 · +4 | 0 · +0 | 0 · +0 | +31 · +125.3 | 0 |
| 2026-09-13 02:36 | 58 | 1.53 | 2 | +55 | 1 · +68 | 0 · +0 | 1 · -12 | +100 · +351.5 | 0 |
| 2026-09-13 04:14 | 0 | 1.49 | 1 | +20 | 1 · +20 | 0 · +0 | 0 · +0 | +50 · +199.2 | 0 |
| 2026-09-13 09:23 | 0 | 2.29 | 1 | -13 | 0 · +0 | 0 · +0 | 1 · -13 | +5 · +21.3 | 0 |
| 2026-09-13 10:29 | 23 | 1.63 | 1 | -25 | 0 · +0 | 1 · -25 | 0 · +0 | +9 · +36.7 | 1 |
| 2026-09-13 12:39 | 1 | 3.48 | 1 | +59 | 1 · +59 | 0 · +0 | 0 · +0 | +80 · +319.8 | 0 |
| 2026-09-13 16:17 | 11 | 5.86 | 1 | -114 | 0 · +0 | 1 · -114 | 0 · +0 | +47 · +187.0 | 1 |
| 2026-09-13 19:06 | 0 | 3.42 | 1 | +11 | 1 · +11 | 0 · +0 | 0 · +0 | +27 · +107.0 | 0 |
| 2026-09-13 20:01 | 0 | 2.82 | 1 | -12 | 0 · +0 | 1 · -12 | 0 · +0 | +1 · +5.6 | 1 |
| 2026-09-14 04:03 | 6 | 3.91 | 1 | +37 | 1 · +37 | 0 · +0 | 0 · +0 | +78 · +310.3 | 0 |
| 2026-09-14 05:38 | 0 | 1.33 | 1 | -1 | 0 · +0 | 0 · +0 | 1 · -1 | +6 · +25.0 | 0 |
| 2026-09-14 06:22 | 0 | 4.85 | 1 | -16 | 0 · +0 | 1 · -16 | 0 · +0 | +2 · +9.7 | 1 |
| 2026-09-14 11:43 | 1 | 5.34 | 1 | -5 | 0 · +0 | 0 · +0 | 1 · -5 | +3 · +10.0 | 0 |
| 2026-09-14 14:19 | 10 | 4.62 | 2 | -27 | 0 · +0 | 2 · -27 | 0 · +0 | +7 · +26.3 | 2 |
| 2026-09-14 15:10 | 12 | 3.76 | 1 | +0 | 0 · +0 | 0 · +0 | 1 · +0 | +7 · +27.8 | 0 |
| … 2426 more episodes in the csv | | | | | | | | | |

**best episode 1 — HMSTRUSDT 2026-07-04 13:57, 1 trades, Σ $ print +242**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-04 13:57:50 | long | stall | +973.6 | +966.6 | +1279.3 · 8207 | +242 |

**best episode 2 — TAIKOUSDT 2026-07-02 02:21, 1 trades, Σ $ print +135**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-02 02:33:23 | long | stall | +546.7 | +539.7 | +659.2 · 3916 | +135 |

**best episode 3 — 1000RATSUSDT 2026-07-31 18:59, 1 trades, Σ $ print +126**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-31 18:59:06 | long | stall | +512.5 | +505.5 | +550.0 · 3513 | +126 |

**best episode 4 — BANKUSDT 2026-07-17 14:05, 2 trades, Σ $ print +120**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-17 14:06:02 | long | stall | +529.3 | +522.3 | +665.3 · 4679 | +131 |
| 2026-07-17 14:13:58 | long | stop | -33.8 | -40.8 | +297.5 · 37 | -10 |

**best episode 5 — DOODUSDT 2026-10-21 20:00, 3 trades, Σ $ print +111**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-21 20:00:05 | short | stall | +496.3 | +489.3 | +724.3 · 5346 | +122 |
| 2026-10-21 20:11:01 | short | stall | -4.2 | -11.2 | +20.8 · 64 | -3 |
| 2026-10-21 20:11:06 | short | stall | -29.2 | -36.2 | +0.0 · 0 | -9 |

**worst episode 1 — UAIUSDT 2026-09-21 20:31, 1 trades, Σ $ print -325**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-21 20:31:38 | short | stop | -1294.7 | -1301.7 | +366.7 · 5 | -325 |

**worst episode 2 — TRUMPUSDT 2026-08-22 09:10, 2 trades, Σ $ print -308**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-22 09:10:56 | short | stop | -780.8 | -787.8 | +0.0 · 0 | -197 |
| 2026-08-22 09:10:56 | short | stop | -436.8 | -443.8 | +65.7 · 42 | -111 |

**worst episode 3 — STBLUSDT 2026-10-16 05:24, 1 trades, Σ $ print -251**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-16 05:24:51 | short | stop | -997.1 | -1004.1 | +206.5 · 4 | -251 |

**worst episode 4 — ICNTUSDT 2026-08-03 11:59, 1 trades, Σ $ print -206**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-03 11:59:42 | short | stop | -815.4 | -822.4 | +116.5 · 4 | -206 |

**worst episode 5 — UAIUSDT 2026-09-21 18:47, 1 trades, Σ $ print -151**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-21 18:47:05 | short | stop | -598.6 | -605.6 | +0.0 · 0 | -151 |

### E4 × T2

Coins with Σ $ > 0: 70 of 264; Σ $ of the positive +2,209, of the negative -8,649. Coin × months with Σ $ > 0: 108 of 370.

| coin | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ | episodes | out-of-episode bursts n · trades · Σ $ |
|---|---|---|---|---|---|---|---|---|
| HMSTRUSDT | 7 | +240 | +235 | 3 · +282 | 4 · -41 | 0 · +0 | 7 | 31 · 8 · -31 |
| ACEUSDT | 22 | +104 | +89 | 11 · +200 | 6 · -74 | 5 · -22 | 18 | 288 · 30 · -98 |
| MTLUSDT | 1 | +90 | +89 | 1 · +90 | 0 · +0 | 0 · +0 | 1 | 2 · 0 · +0 |
| DOODUSDT | 26 | +85 | +67 | 6 · +293 | 8 · -128 | 12 · -80 | 19 | 175 · 23 · +33 |
| FOLKSUSDT | 2 | +78 | +76 | 2 · +78 | 0 · +0 | 0 · +0 | 2 | 0 · 0 · +0 |
| KGENUSDT | 6 | +77 | +73 | 3 · +97 | 1 · -12 | 2 · -8 | 6 | 7 · 0 · +0 |
| PROMUSDT | 24 | +77 | +61 | 10 · +185 | 5 · -61 | 9 · -47 | 17 | 134 · 13 · +3 |
| ARIAUSDT | 5 | +75 | +71 | 4 · +83 | 0 · +0 | 1 · -8 | 5 | 56 · 1 · -10 |
| INITUSDT | 2 | +70 | +69 | 2 · +70 | 0 · +0 | 0 · +0 | 2 | 242 · 20 · -80 |
| EULUSDT | 8 | +61 | +56 | 4 · +106 | 2 · -25 | 2 · -19 | 5 | 119 · 18 · -108 |
| BANKUSDT | 27 | +60 | +41 | 9 · +257 | 9 · -147 | 9 · -50 | 20 | 1299 · 126 · -456 |
| EVAAUSDT | 23 | +58 | +42 | 5 · +276 | 8 · -165 | 10 · -53 | 18 | 882 · 52 · -275 |
| ICNTUSDT | 7 | -321 | -326 | 1 · +20 | 4 · -326 | 2 · -15 | 6 | 108 · 5 · -15 |
| AKEUSDT | 73 | -392 | -443 | 17 · +418 | 30 · -675 | 26 · -135 | 53 | 1612 · 134 · -254 |
| TRUMPUSDT | 63 | -434 | -478 | 14 · +130 | 14 · -432 | 35 · -132 | 18 | 50 · 5 · +2 |
| UAIUSDT | 11 | -699 | -706 | 2 · +19 | 6 · -704 | 3 · -15 | 11 | 165 · 16 · -21 |

| coin · month | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ |
|---|---|---|---|---|---|---|
| HMSTRUSDT · 2026-07 | 7 | +240 | +235 | 3 · +282 | 4 · -41 | 0 · +0 |
| ACEUSDT · 2026-08 | 19 | +131 | +118 | 11 · +200 | 4 · -54 | 4 · -15 |
| DOODUSDT · 2026-10 | 24 | +92 | +75 | 6 · +293 | 8 · -128 | 10 · -74 |
| MTLUSDT · 2026-09 | 1 | +90 | +89 | 1 · +90 | 0 · +0 | 0 · +0 |
| ARIAUSDT · 2026-11 | 4 | +83 | +80 | 4 · +83 | 0 · +0 | 0 · +0 |
| AKEUSDT · 2026-09 | 27 | +79 | +61 | 9 · +278 | 8 · -162 | 10 · -37 |
| 1000RATSUSDT · 2026-07 | 4 | +78 | +75 | 1 · +126 | 3 · -49 | 0 · +0 |
| FOLKSUSDT · 2026-09 | 2 | +78 | +76 | 2 · +78 | 0 · +0 | 0 · +0 |
| KGENUSDT · 2026-11 | 4 | +74 | +72 | 2 · +88 | 1 · -12 | 1 · -1 |
| EVAAUSDT · 2026-07 | 20 | +71 | +57 | 5 · +276 | 8 · -165 | 7 · -40 |
| MMTUSDT · 2026-07 | 5 | +69 | +66 | 4 · +79 | 1 · -10 | 0 · +0 |
| EULUSDT · 2026-07 | 8 | +61 | +56 | 4 · +106 | 2 · -25 | 2 · -19 |
| ICNTUSDT · 2026-08 | 4 | -299 | -302 | 1 · +20 | 2 · -304 | 1 · -15 |
| AKEUSDT · 2026-07 | 26 | -378 | -396 | 2 · +32 | 15 · -372 | 9 · -37 |
| TRUMPUSDT · 2026-08 | 58 | -423 | -463 | 14 · +130 | 14 · -432 | 30 · -121 |
| UAIUSDT · 2026-09 | 4 | -482 | -485 | 1 · +7 | 3 · -489 | 0 · +0 |

Episodes with trades 1194 on 264 coins; of 100 episodes 28 positive; Σ $ -6,440; Σ without the best episode -6,682, without the best coin -6,680; months with ≥ 1 episode: 5. Episode table: coin groups by Σ $, episodes in time order; full table → csv.

| coin / episode start GMT+4 | length min | trigger value | trades | Σ $ print | wins n · $ | stops n · $ | small minuses n · $ | МПП Σ $ · best bps | stops in a row |
|---|---|---|---|---|---|---|---|---|---|
| **HMSTRUSDT**: 7 episodes, 3 positive, Σ $ +240; out-of-episode bursts 31 · trades 8 · Σ $ -31 | | | | | | | | | |
| 2026-07-04 07:29 | 0 | 7.87 | 1 | +4 | 1 · +4 | 0 · +0 | 0 · +0 | +39 · +154.0 | 0 |
| 2026-07-04 08:38 | 3 | 9.10 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +4 · +15.9 | 1 |
| 2026-07-04 09:09 | 25 | 10.15 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +19 · +75.8 | 1 |
| 2026-07-04 10:30 | 34 | 9.73 | 1 | +36 | 1 · +36 | 0 · +0 | 0 · +0 | +72 · +286.2 | 0 |
| 2026-07-04 11:52 | 16 | 11.69 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +1 · +2.9 | 1 |
| 2026-07-04 13:57 | 0 | 8.25 | 1 | +242 | 1 · +242 | 0 · +0 | 0 · +0 | +320 · +1279.3 | 0 |
| 2026-07-04 16:32 | 0 | 5.69 | 1 | -12 | 0 · +0 | 1 · -12 | 0 · +0 | +25 · +100.0 | 1 |
| **ACEUSDT**: 18 episodes, 10 positive, Σ $ +104; out-of-episode bursts 288 · trades 30 · Σ $ -98 | | | | | | | | | |
| 2026-07-20 08:41 | 0 | 10.93 | 1 | -7 | 0 · +0 | 0 · +0 | 1 · -7 | +6 · +22.3 | 0 |
| 2026-07-20 09:41 | 0 | 19.46 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-07-20 14:37 | 1 | 8.73 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +6 · +22.8 | 1 |
| 2026-08-06 19:13 | 11 | 35.74 | 1 | -15 | 0 · +0 | 1 · -15 | 0 · +0 | +0 · +0.0 | 1 |
| 2026-08-06 19:40 | 0 | 93.72 | 1 | -9 | 0 · +0 | 0 · +0 | 1 · -9 | +6 · +25.4 | 0 |
| 2026-08-08 20:16 | 13 | 9.22 | 1 | +15 | 1 · +15 | 0 · +0 | 0 · +0 | +28 · +112.0 | 0 |
| 2026-08-14 13:43 | 16 | 51.79 | 2 | +4 | 1 · +6 | 0 · +0 | 1 · -2 | +19 · +52.5 | 0 |
| 2026-08-14 14:50 | 9 | 38.04 | 2 | +30 | 1 · +30 | 0 · +0 | 1 · -1 | +59 · +216.9 | 0 |
| 2026-08-14 16:58 | 23 | 22.83 | 3 | +58 | 2 · +74 | 1 · -16 | 0 · +0 | +140 · +416.4 | 1 |
| 2026-08-14 18:31 | 0 | 15.79 | 1 | +11 | 1 · +11 | 0 · +0 | 0 · +0 | +43 · +173.5 | 0 |
| 2026-08-14 20:07 | 0 | 18.74 | 1 | +4 | 1 · +4 | 0 · +0 | 0 · +0 | +19 · +76.3 | 0 |
| 2026-08-17 08:29 | 0 | 5.38 | 1 | +10 | 1 · +10 | 0 · +0 | 0 · +0 | +20 · +78.8 | 0 |
| 2026-08-17 14:11 | 36 | 6.49 | 1 | +11 | 1 · +11 | 0 · +0 | 0 · +0 | +22 · +89.7 | 0 |
| 2026-08-17 16:30 | 0 | 6.42 | 1 | -10 | 0 · +0 | 1 · -10 | 0 · +0 | +4 · +18.0 | 1 |
| 2026-08-18 12:42 | 0 | 5.11 | 1 | +30 | 1 · +30 | 0 · +0 | 0 · +0 | +55 · +219.6 | 0 |
| 2026-08-18 17:02 | 3 | 5.71 | 1 | -3 | 0 · +0 | 0 · +0 | 1 · -3 | +5 · +20.5 | 0 |
| 2026-08-18 17:45 | 0 | 5.33 | 1 | +8 | 1 · +8 | 0 · +0 | 0 · +0 | +43 · +173.5 | 0 |
| 2026-08-20 21:05 | 0 | 6.65 | 1 | -13 | 0 · +0 | 1 · -13 | 0 · +0 | +14 · +54.9 | 1 |
| **MTLUSDT**: 1 episodes, 1 positive, Σ $ +90; out-of-episode bursts 2 · trades 0 · Σ $ +0 | | | | | | | | | |
| 2026-09-12 19:20 | 0 | 63.63 | 1 | +90 | 1 · +90 | 0 · +0 | 0 · +0 | +107 · +429.0 | 0 |
| **DOODUSDT**: 19 episodes, 6 positive, Σ $ +85; out-of-episode bursts 175 · trades 23 · Σ $ +33 | | | | | | | | | |
| 2026-09-07 08:48 | 12 | 9.26 | 1 | -5 | 0 · +0 | 0 · +0 | 1 · -5 | +3 · +13.5 | 0 |
| 2026-09-07 09:24 | 11 | 10.00 | 1 | -2 | 0 · +0 | 0 · +0 | 1 · -2 | +2 · +8.7 | 0 |
| 2026-10-20 19:21 | 12 | 707.64 | 1 | -9 | 0 · +0 | 0 · +0 | 1 · -9 | +3 · +10.3 | 0 |
| 2026-10-20 20:01 | 12 | 1951.98 | 2 | -46 | 0 · +0 | 2 · -46 | 0 · +0 | +8 · +17.3 | 2 |
| … 1164 more episodes in the csv | | | | | | | | | |

**best episode 1 — HMSTRUSDT 2026-07-04 13:57, 1 trades, Σ $ print +242**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-04 13:57:50 | long | stall | +973.6 | +966.6 | +1279.3 · 8207 | +242 |

**best episode 2 — TAIKOUSDT 2026-07-02 02:21, 1 trades, Σ $ print +135**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-02 02:33:23 | long | stall | +546.7 | +539.7 | +659.2 · 3916 | +135 |

**best episode 3 — 1000RATSUSDT 2026-07-31 18:59, 1 trades, Σ $ print +126**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-31 18:59:06 | long | stall | +512.5 | +505.5 | +550.0 · 3513 | +126 |

**best episode 4 — BANKUSDT 2026-07-17 14:05, 2 trades, Σ $ print +120**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-17 14:06:02 | long | stall | +529.3 | +522.3 | +665.3 · 4679 | +131 |
| 2026-07-17 14:13:58 | long | stop | -33.8 | -40.8 | +297.5 · 37 | -10 |

**best episode 5 — TUTUSDT 2026-08-09 11:15, 1 trades, Σ $ print +114**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-09 11:15:05 | short | stall | +462.3 | +455.3 | +894.9 · 5357 | +114 |

**worst episode 1 — UAIUSDT 2026-09-21 20:31, 1 trades, Σ $ print -325**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-21 20:31:38 | short | stop | -1294.7 | -1301.7 | +366.7 · 5 | -325 |

**worst episode 2 — TRUMPUSDT 2026-08-22 09:10, 2 trades, Σ $ print -308**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-22 09:10:56 | short | stop | -780.8 | -787.8 | +0.0 · 0 | -197 |
| 2026-08-22 09:10:56 | short | stop | -436.8 | -443.8 | +65.7 · 42 | -111 |

**worst episode 3 — STBLUSDT 2026-10-16 05:24, 1 trades, Σ $ print -251**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-10-16 05:24:51 | short | stop | -997.1 | -1004.1 | +206.5 · 4 | -251 |

**worst episode 4 — ICNTUSDT 2026-08-03 11:59, 1 trades, Σ $ print -206**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-03 11:59:42 | short | stop | -815.4 | -822.4 | +116.5 · 4 | -206 |

**worst episode 5 — UAIUSDT 2026-11-03 18:19, 1 trades, Σ $ print -177**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-11-03 18:19:27 | short | stop | -701.8 | -708.8 | +0.0 · 0 | -177 |

### E4 × T3

Coins with Σ $ > 0: 16 of 63; Σ $ of the positive +242, of the negative -1,195. Coin × months with Σ $ > 0: 17 of 68.

| coin | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ | episodes | out-of-episode bursts n · trades · Σ $ |
|---|---|---|---|---|---|---|---|---|
| BANKUSDT | 12 | +65 | +57 | 4 · +171 | 7 · -87 | 1 · -19 | 10 | 1332 · 141 · -487 |
| 牛来USDT | 3 | +23 | +21 | 1 · +29 | 0 · +0 | 2 · -7 | 3 | 392 · 24 · +43 |
| SOPHUSDT | 1 | +22 | +21 | 1 · +22 | 0 · +0 | 0 · +0 | 1 | 230 · 16 · -158 |
| ACEUSDT | 5 | +20 | +17 | 3 · +48 | 2 · -28 | 0 · +0 | 4 | 460 · 47 · -14 |
| MMTUSDT | 5 | +16 | +12 | 1 · +33 | 1 · -8 | 3 · -9 | 4 | 575 · 69 · -221 |
| BEAMXUSDT | 2 | +14 | +12 | 1 · +21 | 0 · +0 | 1 · -8 | 2 | 97 · 7 · -34 |
| ONGUSDT | 3 | +13 | +11 | 1 · +19 | 0 · +0 | 2 · -6 | 3 | 213 · 23 · -111 |
| BEATUSDT | 2 | +12 | +11 | 1 · +20 | 0 · +0 | 1 · -8 | 2 | 645 · 96 · -576 |
| BOMEUSDT | 1 | +12 | +11 | 1 · +12 | 0 · +0 | 0 · +0 | 1 | 96 · 14 · -18 |
| VTHOUSDT | 1 | +9 | +9 | 1 · +9 | 0 · +0 | 0 · +0 | 1 | 136 · 9 · -30 |
| ZORAUSDT | 1 | +9 | +8 | 1 · +9 | 0 · +0 | 0 · +0 | 1 | 40 · 2 · -6 |
| BICOUSDT | 1 | +8 | +8 | 1 · +8 | 0 · +0 | 0 · +0 | 1 | 207 · 19 · -57 |
| BTRUSDT | 4 | -68 | -71 | 0 · +0 | 4 · -68 | 0 · +0 | 4 | 432 · 36 · -157 |
| QNTUSDT | 7 | -94 | -99 | 0 · +0 | 5 · -83 | 2 · -12 | 6 | 735 · 68 · -310 |
| DEXEUSDT | 7 | -107 | -112 | 1 · +4 | 3 · -65 | 3 · -46 | 5 | 778 · 136 · -164 |
| TUTUSDT | 8 | -172 | -178 | 0 · +0 | 5 · -158 | 3 · -15 | 7 | 897 · 79 · -218 |

| coin · month | trades | Σ $ print | Σ $ book | wins n · $ | stops n · $ | small minuses n · $ |
|---|---|---|---|---|---|---|
| BANKUSDT · 2026-07 | 12 | +65 | +57 | 4 · +171 | 7 · -87 | 1 · -19 |
| AKEUSDT · 2026-09 | 5 | +56 | +53 | 4 · +81 | 1 · -24 | 0 · +0 |
| MMTUSDT · 2026-07 | 1 | +33 | +33 | 1 · +33 | 0 · +0 | 0 · +0 |
| 牛来USDT · 2026-09 | 3 | +23 | +21 | 1 · +29 | 0 · +0 | 2 · -7 |
| SOPHUSDT · 2026-09 | 1 | +22 | +21 | 1 · +22 | 0 · +0 | 0 · +0 |
| ACEUSDT · 2026-08 | 5 | +20 | +17 | 3 · +48 | 2 · -28 | 0 · +0 |
| BEAMXUSDT · 2026-10 | 2 | +14 | +12 | 1 · +21 | 0 · +0 | 1 · -8 |
| ONGUSDT · 2026-08 | 3 | +13 | +11 | 1 · +19 | 0 · +0 | 2 · -6 |
| BEATUSDT · 2026-08 | 2 | +12 | +11 | 1 · +20 | 0 · +0 | 1 · -8 |
| BOMEUSDT · 2026-08 | 1 | +12 | +11 | 1 · +12 | 0 · +0 | 0 · +0 |
| VTHOUSDT · 2026-09 | 1 | +9 | +9 | 1 · +9 | 0 · +0 | 0 · +0 |
| ZORAUSDT · 2026-08 | 1 | +9 | +8 | 1 · +9 | 0 · +0 | 0 · +0 |
| BTRUSDT · 2026-08 | 4 | -68 | -71 | 0 · +0 | 4 · -68 | 0 · +0 |
| QNTUSDT · 2026-09 | 7 | -94 | -99 | 0 · +0 | 5 · -83 | 2 · -12 |
| DEXEUSDT · 2026-07 | 7 | -107 | -112 | 1 · +4 | 3 · -65 | 3 · -46 |
| TUTUSDT · 2026-08 | 8 | -172 | -178 | 0 · +0 | 5 · -158 | 3 · -15 |

Episodes with trades 157 on 63 coins; of 100 episodes 18 positive; Σ $ -952; Σ without the best episode -1,073, without the best coin -1,017; months with ≥ 1 episode: 5. Episode table: coin groups by Σ $, episodes in time order; full table → csv.

| coin / episode start GMT+4 | length min | trigger value | trades | Σ $ print | wins n · $ | stops n · $ | small minuses n · $ | МПП Σ $ · best bps | stops in a row |
|---|---|---|---|---|---|---|---|---|---|
| **BANKUSDT**: 10 episodes, 3 positive, Σ $ +65; out-of-episode bursts 1332 · trades 141 · Σ $ -487 | | | | | | | | | |
| 2026-07-17 14:05 | 8 | 2.00 | 2 | +120 | 1 · +131 | 1 · -10 | 0 · +0 | +241 · +665.3 | 1 |
| 2026-07-19 13:16 | 0 | 2.00 | 1 | -12 | 0 · +0 | 1 · -12 | 0 · +0 | +58 · +232.6 | 1 |
| 2026-07-19 13:36 | 0 | 3.00 | 1 | -13 | 0 · +0 | 1 · -13 | 0 · +0 | +0 · +1.5 | 1 |
| 2026-07-19 13:57 | 0 | 2.00 | 1 | -11 | 0 · +0 | 1 · -11 | 0 · +0 | +3 · +10.5 | 1 |
| 2026-07-19 14:13 | 0 | 2.00 | 1 | -9 | 0 · +0 | 1 · -9 | 0 · +0 | +2 · +7.7 | 1 |
| 2026-07-19 18:35 | 0 | 3.00 | 1 | -19 | 0 · +0 | 1 · -19 | 0 · +0 | +11 · +43.4 | 1 |
| 2026-07-19 21:36 | 9 | 3.00 | 2 | +18 | 2 · +18 | 0 · +0 | 0 · +0 | +48 · +121.0 | 0 |
| 2026-07-20 13:28 | 0 | 3.00 | 1 | -13 | 0 · +0 | 1 · -13 | 0 · +0 | +1 · +4.2 | 1 |
| 2026-07-22 11:12 | 0 | 2.00 | 1 | -19 | 0 · +0 | 0 · +0 | 1 · -19 | +3 · +13.5 | 0 |
| 2026-07-22 13:30 | 22 | 2.00 | 1 | +23 | 1 · +23 | 0 · +0 | 0 · +0 | +34 · +137.2 | 0 |
| **牛来USDT**: 3 episodes, 1 positive, Σ $ +23; out-of-episode bursts 392 · trades 24 · Σ $ +43 | | | | | | | | | |
| 2026-09-11 07:56 | 1 | 2.00 | 1 | -4 | 0 · +0 | 0 · +0 | 1 · -4 | +6 · +24.4 | 0 |
| 2026-09-11 08:12 | 0 | 3.00 | 1 | -3 | 0 · +0 | 0 · +0 | 1 · -3 | +5 · +19.0 | 0 |
| 2026-09-11 13:38 | 1 | 2.00 | 1 | +29 | 1 · +29 | 0 · +0 | 0 · +0 | +48 · +191.8 | 0 |
| **SOPHUSDT**: 1 episodes, 1 positive, Σ $ +22; out-of-episode bursts 230 · trades 16 · Σ $ -158 | | | | | | | | | |
| 2026-09-08 16:50 | 0 | 2.00 | 1 | +22 | 1 · +22 | 0 · +0 | 0 · +0 | +91 · +362.0 | 0 |
| **ACEUSDT**: 4 episodes, 2 positive, Σ $ +20; out-of-episode bursts 460 · trades 47 · Σ $ -14 | | | | | | | | | |
| 2026-08-14 14:59 | 0 | 2.00 | 1 | +30 | 1 · +30 | 0 · +0 | 0 · +0 | +54 · +216.9 | 0 |
| 2026-08-15 09:06 | 0 | 2.00 | 1 | -19 | 0 · +0 | 1 · -19 | 0 · +0 | +6 · +22.4 | 1 |
| 2026-08-17 14:42 | 6 | 2.00 | 1 | +11 | 1 · +11 | 0 · +0 | 0 · +0 | +22 · +89.7 | 0 |
| 2026-08-18 18:31 | 0 | 3.00 | 2 | -2 | 1 · +7 | 1 · -9 | 0 · +0 | +32 · +127.4 | 1 |
| **MMTUSDT**: 4 episodes, 1 positive, Σ $ +16; out-of-episode bursts 575 · trades 69 · Σ $ -221 | | | | | | | | | |
| 2026-07-31 15:41 | 0 | 2.00 | 1 | +33 | 1 · +33 | 0 · +0 | 0 · +0 | +62 · +248.1 | 0 |
| 2026-11-18 16:12 | 0 | 2.00 | 1 | -8 | 0 · +0 | 1 · -8 | 0 · +0 | +4 · +15.2 | 1 |
| 2026-11-20 15:49 | 1 | 2.00 | 1 | -4 | 0 · +0 | 0 · +0 | 1 · -4 | +8 · +32.5 | 0 |
| 2026-11-24 10:39 | 3 | 2.00 | 2 | -5 | 0 · +0 | 0 · +0 | 2 · -5 | +11 · +34.2 | 0 |
| **BEAMXUSDT**: 2 episodes, 1 positive, Σ $ +14; out-of-episode bursts 97 · trades 7 · Σ $ -34 | | | | | | | | | |
| 2026-10-04 12:50 | 0 | 2.00 | 1 | +21 | 1 · +21 | 0 · +0 | 0 · +0 | +41 · +163.4 | 0 |
| 2026-10-04 13:06 | 0 | 3.00 | 1 | -8 | 0 · +0 | 0 · +0 | 1 · -8 | +2 · +10.0 | 0 |
| **ONGUSDT**: 3 episodes, 1 positive, Σ $ +13; out-of-episode bursts 213 · trades 23 · Σ $ -111 | | | | | | | | | |
| 2026-08-21 05:17 | 0 | 2.00 | 1 | +19 | 1 · +19 | 0 · +0 | 0 · +0 | +30 · +119.3 | 0 |
| 2026-08-21 11:54 | 3 | 3.00 | 1 | -1 | 0 · +0 | 0 · +0 | 1 · -1 | +4 · +17.4 | 0 |
| 2026-08-27 01:21 | 7 | 2.00 | 1 | -5 | 0 · +0 | 0 · +0 | 1 · -5 | +15 · +59.9 | 0 |
| **BEATUSDT**: 2 episodes, 1 positive, Σ $ +12; out-of-episode bursts 645 · trades 96 · Σ $ -576 | | | | | | | | | |
| 2026-08-12 16:51 | 0 | 2.00 | 1 | +20 | 1 · +20 | 0 · +0 | 0 · +0 | +38 · +154.0 | 0 |
| 2026-08-16 14:56 | 8 | 2.00 | 1 | -8 | 0 · +0 | 0 · +0 | 1 · -8 | +6 · +23.5 | 0 |
| **BOMEUSDT**: 1 episodes, 1 positive, Σ $ +12; out-of-episode bursts 96 · trades 14 · Σ $ -18 | | | | | | | | | |
| 2026-08-20 12:13 | 0 | 2.00 | 1 | +12 | 1 · +12 | 0 · +0 | 0 · +0 | +41 · +162.6 | 0 |
| … 127 more episodes in the csv | | | | | | | | | |

**best episode 1 — BANKUSDT 2026-07-17 14:05, 2 trades, Σ $ print +120**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-17 14:06:02 | long | stall | +529.3 | +522.3 | +665.3 · 4679 | +131 |
| 2026-07-17 14:13:58 | long | stop | -33.8 | -40.8 | +297.5 · 37 | -10 |

**best episode 2 — MMTUSDT 2026-07-31 15:41, 1 trades, Σ $ print +33**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-31 15:41:53 | short | stall | +140.7 | +133.7 | +248.1 · 1531 | +33 |

**best episode 3 — AKEUSDT 2026-09-20 13:06, 1 trades, Σ $ print +31**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-20 13:06:42 | long | stall | +131.1 | +124.1 | +473.7 · 751 | +31 |

**best episode 4 — ACEUSDT 2026-08-14 14:59, 1 trades, Σ $ print +30**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-14 14:59:48 | long | stall | +128.4 | +121.4 | +216.9 · 30 | +30 |

**best episode 5 — 牛来USDT 2026-09-11 13:38, 1 trades, Σ $ print +29**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-11 13:39:02 | long | stall | +124.7 | +117.7 | +191.8 · 602 | +29 |

**worst episode 1 — TUTUSDT 2026-08-09 09:35, 2 trades, Σ $ print -64**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-09 09:35:27 | long | stop | -138.8 | -145.8 | +274.6 · 82 | -36 |
| 2026-08-09 09:55:04 | long | stop | -103.8 | -110.8 | +161.3 · 39 | -28 |

**worst episode 2 — TUTUSDT 2026-08-08 17:08, 1 trades, Σ $ print -63**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-08-08 17:08:32 | long | stop | -244.5 | -251.5 | +0.0 · 0 | -63 |

**worst episode 3 — DEXEUSDT 2026-07-21 16:28, 2 trades, Σ $ print -48**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-07-21 16:28:28 | short | stop | -88.4 | -95.4 | +44.2 · 2 | -24 |
| 2026-07-21 16:28:28 | short | stop | -88.5 | -95.5 | +44.2 · 4 | -24 |

**worst episode 4 — SOONUSDT 2026-09-30 18:52, 2 trades, Σ $ print -42**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-30 18:52:13 | long | stop | -57.4 | -64.4 | +0.0 · 0 | -16 |
| 2026-09-30 18:52:22 | long | stop | -98.4 | -105.4 | +48.3 · 1 | -26 |

**worst episode 5 — QNTUSDT 2026-09-28 17:56, 1 trades, Σ $ print -42**

| fill GMT+4 | side | exit | gross bps | net bps print | МПП until exit bps · at ms | net $ print |
|---|---|---|---|---|---|---|
| 2026-09-28 17:56:48 | long | stop | -161.1 | -168.1 | +73.3 · 5 | -42 |

## 8. Fixed facts

Lost events (engine): {'2:outzone': 764477, '2:jump': 80477, '2:short:4': 215, '1:short:4': 2, '1:short:50': 2, '1:short:250': 2, '1:short:e3': 1, '2:tick': 8}.
Runtime of the analysis: prep 1 s, cells 4 s, null 13 s, race 54 s, all 57 s.
