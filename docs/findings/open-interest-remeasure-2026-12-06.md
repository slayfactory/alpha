# TK-894 — open interest re-measured on K5N (06.12.2026)

Owner 06.12: «и наверно пришло время перезамерить открытый интерес». Base K5N = engine `c5n` (В-257): 327 trades 01.01–04.12, Σ +1 111,1 $ (lev 5, 500 $ margin), 19 stops (A1 13 · A2 4 · F 2), dd A1 87,5 / A2 64,3 $, longest time to a new high 35 d. Pre-registration PS-1176 (L-744), written after the descriptive tables, before the cells. Everything below is «найдено на этих данных» (A1/A2 are the period that produced the cells); the forward bot data is the real out-of-sample.

## Result

- **O2 — size ×1,5 when the 24-h OI change is ≥ 0** (177 of 327 trades): ΔΣ A1 +227,0 / A2 +250,7 (ALL +458,6 → Σ 1 569,7), excess over random sizing +157,9 (permutation p 0,012; A2 p 0,002, A1 p 0,17), day-block CI of ΔΣ [+88; +372] / [+138; +374], dd 90,6 / 64,3 (limits 105,0 / 77,2). Passes the rule. Longest gap unchanged (35 d).
- **O1 — skip when the 24-h OI change < 0 AND OI is below its 7-day mean** (72 trades, 22 %): cuts **8 of 19 stops (42 %, 1,91×, P 0,035)**, ΔΣ A1 +4,7 / A2 +68,9, dd 66,4 / 33,2 (−24 % / −48 %), Sharpe 3,94 → 5,02, longest gap 35 → 19 d. Passes the rule; it is a risk cut at about the same Σ, see weak point 2.
- **O3 = O1 + O2**: Σ +1 667,4 (+556,3, +50 %), ΔΣ A1 +231,7 / A2 +319,6, Sharpe 5,10, dd 81,7 (16,3 %) / 42,3, **longest gap 35 → 15 d (03.04–18.04)**, every quarter positive (+100,9 / +130,8 / +278,3 / +46,2), 10 of 12 months above K5N. Passes the rule.
- The last-minutes OI (5 / 15 / 60 min) and the L-403 1-h value carry **no stable signal on K5N**; the exit side is not testable (wins last 3 min on average).

## Data

Binance futures/um 5-min `sum_open_interest`. `/data/p42-metrics` has 18.07–16.11 only; the missing days (24.12.2025–17.07, 17.11–04.12, 1 714 daily zips, 21 MB) were fetched from `data.binance.vision` into srv `/data/tk894/oi` (`tools/p42/tk894/tk894_fetch.py`). 44 more files do not exist (404) — days before a coin's listing (9 coins). Coverage of the 327 trades: 5 / 15 / 60 min, 4 h, L-403 `oi_c1` 327; 24 h 326; 7-day level 320 (7 trades of coins younger than 7 days, all A1, Σ +65,3 $, get no flag). Causal: a bar stamped T is used only when T + 5 min < the signal ms.

## What OI says (mechanism)

A short enters on a break down through a support. The decisive quantity is the **crowd built over the last day**, not the last minutes:
- **24 h OI up (177 trades): Σ +917,3 $, 6 stops, wins +10,24 avg.** 24 h OI down (149): Σ +155,7, **13 of 19 stops** (A1 8 of 13, A2 4 of 4); wins +10,24 avg and non-stop losses −2,5 … −2,9 are the same in both — the whole difference is the stop rate (3,4 % vs 8,7 %) and a slightly larger stop (−32,0 vs −38,2). Positions opened in the last 24 h and still open sit on the wrong side of the break: their exits feed the move, the stop is rare. When OI has shrunk for a day and is below its 7-day mean (O1 set) nobody is left to be squeezed out: 8 of 19 stops in 22 % of trades, Σ −97,7 $ (A1 −4,7, A2 −68,9), and the two largest stops of the year (SIREN −76,2, AKE −64,3) sit there.
- It is not price context: rank correlation of d24h with the 3-day move −0,07, with NATR30 +0,06; inside terciles of the 3-day move and of NATR30 the OI-up side has the higher Σ in all 6 strata (NATR mid only +8 $) and fewer stops in 4 (equal in the 3-day-high stratum, 3 / 3; more in NATR mid, 4 vs 1).
- **Falling OI into the break at short horizons ("longs closing = fuel") does not hold up**: 15 min falling +4,47 $/trade vs rising +2,15 over ALL, but in A2 it reverses (+211,9 on 69 vs +291,6 on 57); 60 min and 5 min reverse or mix between halves; 4 h is U-shaped (middle tercile holds 10 of 19 stops, +0,85 $/trade). The old L-403 value `oi_c1 ≤ −2,9 bp` does not separate stops on K5N (9 vs 10 of 19; Σ/trade +3,23 vs +3,59): its gain (24.11, old base c539) does not carry over.

## Cells (ALL = 01.01–04.12, lev 5 money; rule: ΔΣ > 0 vs K5N in A1 and A2, dd of each half ≤ 1,2 × K5N's)

| cell | n | Σ $ | Sharpe | dd $ (% margin) | days to new high max / mean / p90 | stops n·Σ | ΔΣ A1 | ΔΣ A2 | dd A1 / A2 | rule |
|---|---|---|---|---|---|---|---|---|---|---|
| K5N | 327 | +1111,1 | 3,94 | 87,5 (17,5 %) | 35 / 3,3 / 8 | 19·−688,9 | — | — | 87,5 / 64,3 | — |
| O1 skip | 255 | +1208,8 | 5,02 | 66,4 (13,3 %) | 19 / 2,8 / 8 | 11·−357,6 | +4,7 | +68,9 | 66,4 / 33,2 | **yes** |
| O2 size ×1,5 | 327 | +1569,7 | 4,36 | 90,6 (18,1 %) | 35 / 3,1 / 8 | 19·−785,0 | +227,0 | +250,7 | 90,6 / 64,3 | **yes** |
| O3 line | 255 | +1667,4 | 5,10 | 81,7 (16,3 %) | 15 / 2,9 / 8 | 11·−453,7 | +231,7 | +319,6 | 81,7 / 42,3 | **yes** |

F (25.11–04.12, 9 trades) ΔΣ: O1 +24,0 · O2 −19,1 · O3 +5,0; December: +31,7 · −0,9 · +30,8 (observation).

Monthly Σ $ (entry UTC month):

| month | K5N | O1 | O2 | O3 |
|---|---|---|---|---|
| 01 | +112,5 | +72,3 | +109,1 | +68,9 |
| 02 | +108,9 | +161,0 | +170,6 | +222,6 |
| 03 | +51,4 | +54,3 | +79,3 | +82,3 |
| 04 | +87,6 | +75,1 | +136,0 | +123,5 |
| 05 | +218,9 | +193,1 | +264,2 | +238,4 |
| 06 | +71,5 | +99,7 | +118,7 | +146,9 |
| 07 | +86,8 | +150,9 | +151,1 | +215,1 |
| 08 | +123,7 | +111,1 | +197,1 | +184,5 |
| 09 | +200,2 | +211,6 | +277,9 | +289,3 |
| 10 | −27,4 | +14,6 | −25,7 | +16,3 |
| 11 | +88,2 | +44,6 | +103,7 | +60,0 |
| 12 (to 04.12) | −11,3 | +20,4 | −12,2 | +19,5 |

O2 is above K5N in 10 of 12 months (Jan −3,4, Dec −0,9 are the two below); O3 in 10 of 12 (Jan −43,7 and Nov −28,2 are the two below).

Plateau (post-hoc, descriptive): O2 with the threshold x from −1 000 to +500 bp keeps ΔΣ A1 +194 … +323 and A2 +181 … +259 (excess over random positive in both halves for every x ≤ 500; dd of A2 stays ≤ 77,2 only for x ≥ −250). O1 over 9 neighbours (d24h < −500/0/+500, lvl7 < −500/0/+500): dd of A1 lower in all 9 (A2 lower in 6, equal in 3), ΔΣ A2 > 0 in all 9, ΔΣ A1 from −25,8 to +69,6 (negative in 2).

## Weak points (п. 45)

1. **Same data.** ≈ 45 looks in the descriptive stage + 3 cells + 4 observation rows; A1/A2 are the period that produced the cells, no holdout (F is 9 trades). The sign threshold 0 is not fitted; the plateau above is the only robustness check. Real confirmation: the forward bot.
2. **O1's Σ rests on two stops.** Without SIREN −76,2 (A1) and AKE −64,3 (A2) ΔΣ of O1 is −71,5 (A1) / +4,6 (A2); the other 6 stops in the set cost the same as the stops outside (−31,8 vs −32,5), and the 64 non-stop trades it cuts earn +233,7 $. What stays without them: dd −24 % / −48 %, the longest gap 35 → 19 d, stops 8 of 19 with P 0,035. O1's day-block CI of ΔΣ covers 0 in both halves ([−214; +250] / [−106; +270]). Read O1 as a drawdown cut, not as a profit rule.
3. **O2 is a sizing rule, derived.** ΔΣ = 0,5 × set Σ is a gain by construction whenever the set Σ > 0; the information is the excess over random sizing (+157,9 ALL; A1 only +52,4, p 0,17). The stops of the set are ×1,5 too (stops Σ −689 → −785). Derived on the trade list (p = 3 never binds, as TK-886), no engine run; the p = 1 column (п. 44) is not computed (needs the engine, held by TK-893); ×1,5 on 177 trades needs 1,5 × the margin on those entries.
4. **Not live yet.** The flag needs the per-coin 5-min OI (24 h + 7 days) cached outside the event loop (REST refresh every 5 min, bar closed ≥ 5 min before the signal is the tested lag); not built.
5. Bar-stamp semantics assumed conservative (open time); if the stamp is the snapshot time the real lag is 5 min shorter — no look-ahead either way.
6. Sum 327 / +1 111,1 $ (brief) vs 329 / +1 107,9 on the page: different cut-off of the incomplete day.

## Not tested

- **OI exit**: wins last 3 min on average (< one 5-min bar, 201 wins), 19 stops (17 in A1/A2) — the check is blind. In-trade OI change (entry → exit) by class: stop −4,7 / −3,6, non-stop loss −9,3 / −3,6, win 0,0 / −5,2 bp (A1 / A2) — no separation.
- Thresholds other than the sign for the cells; 15-min bars; OI in USD (`sum_open_interest_value`); top-trader / taker ratios in the same files (not looked at); coin-level fixed effects; a long side (not the task).

## Files

Tables: `open-interest-remeasure-2026-12-06/{desc,desc2,cells,checks}.md`, trade table with the OI features `c5n-oi-features.csv`. Code `tools/p42/tk894/` (`tk894_trades.py` → `tk894_fetch.py` → `tk894_oi.py` → `tk894_desc.py`, `tk894_desc2.py`, `tk894_cells.py`, `tk894_checks.py`; run from a copy of `tools/p42/{tk863,tk882,tk886,tk894}` on srv, `python3 tk894_cells.py /data/tk886/gate /data/tk894/out/c5n-oi.csv`). srv: `/data/tk894/{oi,out,repo}`. Chronicle: PS-1176, L-744 (prereg).
