# TK-1110: run record of wide sweep 1 (15.12.2026), protocol `P-TK1110-wide-sweep-1` (PS-1394 … PS-1412)

**Line 1 (Частично).** Short side, K0N + e and K5N + e, 01.08.2025 – 13.11.2026, walk-forward with 11 test months: the pick sequence beats the default base cell of its line in 72 of 72 readings (+1.1 … +7.9 pp a month, % of the 500 $ deposit, one place, no leverage, engine fills E), but 0 of 24 headline readings meet the lead row (a)(b)(d)(e)(f), the month-shuffle null of the same N gives the same size, and every one of the 12 panels carries the label «noise at N (core met, null clause not)» — a persistent difference to the default base on seen data, not a result that survives its own best-of-N null (измерено).

**First number (перехай, day axis = exit day, test months only, engine trade list):** RET_K0N picks 51 d (total rule) / 68 d (months-up rule) against the base 49 d on the same 11 months; RET_K5N 34 d / 25 d against 35 d; the leading Δ comes with DD 20.7 % (K0N) / 10.4 – 14.0 % (K5N) of the deposit against 4.6 % / 3.7 % for the base (measured, one realization).

**Last line (the count that decides it and its cost):** lead row met 0 of 24 headline readings (null draws meet the core in 19.5 of 24 readings, 81 %; folds at or above the null's 90th: 20 in 24 readings against 26.4 expected by the null; the row needs ≥ 4 of 11 in each reading); cost ≈ 25 min of srv machine time for 4.81e8 variants, selection and stage 2 (+ one-time 19 min PGO build).

Money units: % of the 500 $ deposit (one place on the whole deposit, no leverage; $ = % × 5), Bybit VIP 3 maker 1.4 / taker 3.5 bps minus 10 % rebate, delay 4 ms; **E fills only; E + Δ (the return exit is 84 % of it) is not computed by the grid, and the base cell holds the return exit (`rk 1`) while the leading picks switch it off (`rk 0`)**. «pp a month» = Σ of the 11 test months ÷ 11. Labels: измерено unless «модель» (the null) or «догадка».

## 1. Items, SHAs, walls (измерено)

| item | what | result | wall |
|---|---|---|---|
| 1 G0 | `alpha breakout xselect` joins the evaluator's box dumps to the walk-forward panels (commit baacccef4, 7 tests) | 12 panels, 1 969 320 boxes of K0N read in 1.4 s | |
| 1 G5 | PGO build from G0 trained on R0 + slices of R1 / R6 + one seeded selection report; `guard.py equiv` plain vs PGO, 12 result files (7 `top.csv`, `join.txt`, `summary.csv`, `leads.txt`, two panel reports) | **byte-equal**, ledger digest 9dffb194c4860c58268ccdc49388f502, PGO md5 5df2531e33e5b8ce76a3816cc9ab8d3f, plain 4031a3b574bd935ccc117282fc2d8d03; evaluator walls plain / PGO ms: r0a 4066 / 2066, r0b 1811 / 1529, r0c 1640 / 2531, r0d 2205 / 2597, r0d5 2161 / 1566, r1 slice 3521 / 2927, r6 slice 2175 / 1882 (small calls, no gain claimed) | 19 min once (three attempts) |
| 2 G1 | grid base cells = reader | K0N 615 trades (+21 in the 17th), Σ16 +50.4688 (reader 50.47), 17th −2.2645; K5N 528, +61.6026, −1.0299; `cn_s6p0_m2` Δ +33.3594 (33.4); worst month difference 0.0005 pp over the first 15 buckets: **PASS** | seconds |
| 2 G2 | 154 reference cells vs the engine per trade | K0N 848 cell-windows, 42 431 trades, missing 0, extra 0, different 6 (the known 72 h `px_trail0` trades, max |Δ| 38.03 $); K5N 464 cell-windows, 19 761 trades, 0 different; `--verify-boxes 2` 0 different in every run: **PASS as registered** | seconds |
| 2 G3 | TK-1108 tables reused | (ii) = the PGO check for reused tables: window m03 rebuilt cold with the PGO binary, `xtable.bin` / `xtable.json` byte-equal for both entries (3062aadd1c5a2acd / dba6823877400a02, 487a0db0735421c3 / 4f860aa3c42dc00b), 29 s + 16 s; (iii) `xcols --check` 16 of 16 ok; (i) fails literally (D16) | |
| 2 G4 | srv state | 8 vCPU, 62 GB (58 GB available, 151 GB disk free), load 4.5 – 7.8 at the start from a foreign `rustc` build at nice 19 | |
| 2 R0 | 5 calls: OFAT K0N 96 / K5N 96 (one line dropped, D13), rule line 116, 82 reference cells | variants 390, 0 bad boxes | 11.4 s in calls |
| 2 R1 – R6 | one unit, `--fc --dump --verify-boxes 2`, THREADS 6 | variants: R1 104 626 080, R2 104 626 080, R3a / b 28 957 824 each, R4a / b 4 043 520 each, R5 64 945 152, R6a / b 69 120 000 each valid (D17); 0 bad boxes in every run | 191.9 s in calls (R1 76.3, R2 53.1, R3 21.7 + 16.7, R4 5.6 + 3.3, R5 10.4, R6 3.1 + 1.7) |
| 2 batch | 32-line union tables, 16 windows, THREADS 4 × JOBS 2, `P42_XBATCH_CHECK` | rc 0 in all 16 windows, parity 32 configs × 16 windows **0 different** | 12.0 min (07:09:09 – 07:21:11) |
| 2 R7 | 32 calls on the batch tables | 93 312 variants each, 2 985 984 in all, 0 bad boxes | 120.1 s in calls |
| 3 selection | `xselect`, 12 panels × 6 procedures, 200 null draws, seed 1110, 7 threads | 12 panels, 72 readings (§3) | 137.1 s (first pass of 11 panels 106.1 s) |
| 3 stage 2 | engine `breakout tick --variants` on 161 distinct non-rule picks + 2 bases, 16 windows (pool 2 × 4) | §5 | 2.0 min engine (Σ window walls 232 s) + 1.6 min long-horizon rerun |
| total | machine time R0 – R7 calls 5.4 + batch 12.0 + selection 2.3 (+ 1.8 first pass) + stage 2 3.6 | **25.1 min against the base ≈ 19 min** (1.3×); with the one-time PGO pipeline (19 min) ≈ 44 min | |

Engine idle share (cpu_s against threads × evaluator seconds, `run.json`): all calls 11 % idle (R1 22.6 %, R2 0.4 %, R3 1.2 / 0.6 %, R4 1.7 / 1.5 %, R5 0.7 %, R6 19 %, R7 36 % of tiny calls); evaluator rate R2 1.04e8 variants in 51.5 s = 2.0e6 a second on 6 threads for the exit-bound blocks (the exit-bound blocks run at 1 – 2e6 variants a second, R6 (one exit config carries ≥ 1e5 cells) at 2.3e8 a second, above the protocol's 8.4e7).

## 2. Run counts

Variants evaluated 4.814e8 in 46 evaluator calls (R0 390, R1 1.046e8, R2 1.046e8, R3 5.79e7, R4 8.09e6, R5 6.49e7, R6 1.382e8, R7 2.99e6); N beside every pick is the panel's cell count (table below) and the records the walks the evaluator ran (`walks`: R1 745 200, R3a 190 768, R4a 28 800, R5 34 344, R6a 2 880, R7 20 304 over 32 calls): the independent number of trials lies between 1 and the records.

## 3. Selection stage: the 24 headline readings (two expanding rules × 12 panels)

Δ = pick − base cell of its line in the same test month (pp a month, 11 test months). «null» = month-shuffle null (модель, 200 draws, seed 1110, same N, same rule): `folds at or above null 90th` needs ≥ 4 of 11 (A1 (e)).

| panel | rule | N (cells) | Δ_oos grid | Δ_oos engine | folds >0 / <0 | Δ_oos without best fold (Σ other 10 ÷ 11) | without 10 best changed trades (engine) | engine 90 % interval | folds at or above null 90th (of 11) | test months <0 | core (a)(b)(d)(f) | row (a)(b)(d)(e)(f) | null draws meeting the core |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| LAD_K0N | total | 104626081 | +1.94 | +1.94 | 9 / 2 | +1.30 | -0.19 | +0.69 .. +3.46 | 1 | 0 | yes | no | 197 of 200 |
| LAD_K0N | monthsup | 104626081 | +1.94 | +1.94 | 9 / 2 | +1.30 | -0.19 | +0.69 .. +3.46 | 1 | 0 | yes | no | 199 of 200 |
| LAD_K5N | total | 104626081 | +1.13 | +1.13 | 7 / 4 | +0.69 | -0.63 | -0.07 .. +2.50 | 1 | 2 | yes | no | 147 of 200 |
| LAD_K5N | monthsup | 104626081 | +1.17 | +1.17 | 7 / 4 | +0.74 | -0.61 | +0.11 .. +2.47 | 1 | 2 | yes | no | 157 of 200 |
| RET_K0N | total | 28957825 | +6.36 | +6.21 | 9 / 2 | +4.83 | +1.15 | -0.21 .. +11.84 | 0 | 1 | yes | no | 153 of 200 |
| RET_K0N | monthsup | 28957825 | +7.89 | +7.55 | 10 / 1 | +6.47 | +2.58 | +1.99 .. +12.98 | 0 | 0 | yes | no | 176 of 200 |
| RET_K5N | total | 28957825 | +3.54 | +3.54 | 9 / 2 | +2.29 | +0.11 | -0.25 .. +7.29 | 1 | 1 | yes | no | 104 of 200 |
| RET_K5N | monthsup | 28957825 | +5.48 | +5.48 | 8 / 3 | +4.33 | +1.86 | +1.32 .. +9.69 | 0 | 0 | yes | no | 166 of 200 |
| LOT_K0N | total | 4043521 | +2.24 | +2.24 | 7 / 4 | +1.34 | -0.03 | -0.32 .. +5.20 | 1 | 2 | yes | no | 100 of 200 |
| LOT_K0N | monthsup | 4043521 | +2.46 | +2.46 | 6 / 5 | +1.56 | +0.21 | +0.38 .. +5.10 | 1 | 1 | yes | no | 152 of 200 |
| LOT_K5N | total | 4043521 | +2.72 | +2.72 | 10 / 1 | +1.88 | +0.55 | +0.57 .. +5.20 | 1 | 1 | yes | no | 167 of 200 |
| LOT_K5N | monthsup | 4043521 | +2.15 | +2.15 | 7 / 4 | +1.31 | +0.24 | +0.41 .. +4.16 | 1 | 2 | yes | no | 140 of 200 |
| RULE_K0N | total | 64945153 | +3.23 | не посчитано (rule column) | 9 / 2 | +2.44 | не посчитано | не посчитано | 0 | 1 | yes | no | 200 of 200 |
| RULE_K0N | monthsup | 64945153 | +3.23 | не посчитано (rule column) | 9 / 2 | +2.44 | не посчитано | не посчитано | 1 | 1 | yes | no | 200 of 200 |
| PORT_K0N | total | 69120001 | +2.92 | +2.92 | 8 / 3 | +2.13 | +0.41 | +1.30 .. +4.91 | 2 | 1 | yes | no | 200 of 200 |
| PORT_K0N | monthsup | 69120001 | +2.84 | +2.84 | 7 / 4 | +2.04 | +0.33 | +1.19 .. +4.81 | 2 | 1 | yes | no | 198 of 200 |
| PORT_K5N | total | 69120001 | +2.23 | +2.23 | 9 / 2 | +1.66 | +0.10 | +0.93 .. +3.93 | 1 | 1 | yes | no | 199 of 200 |
| PORT_K5N | monthsup | 69120001 | +2.38 | +2.38 | 9 / 2 | +1.77 | +0.25 | +1.10 .. +4.04 | 2 | 1 | yes | no | 142 of 200 |
| UNION_K0N | total | 271692577 | +6.36 | +6.21 | 9 / 2 | +4.83 | +1.15 | -0.21 .. +11.84 | 0 | 1 | yes | no | 153 of 200 |
| UNION_K0N | monthsup | 271692577 | +7.89 | +7.55 | 10 / 1 | +6.47 | +2.58 | +1.99 .. +12.98 | 0 | 0 | yes | no | 176 of 200 |
| UNION_K5N | total | 206747425 | +3.54 | +3.54 | 9 / 2 | +2.29 | +0.11 | -0.25 .. +7.29 | 1 | 1 | yes | no | 103 of 200 |
| UNION_K5N | monthsup | 206747425 | +5.48 | +5.48 | 8 / 3 | +4.33 | +1.86 | +1.32 .. +9.69 | 0 | 0 | yes | no | 166 of 200 |
| ENTRY | total | 2985985 | +2.06 | +2.06 | 8 / 3 | +1.27 | -0.52 | +0.26 .. +4.20 | 1 | 1 | yes | no | 164 of 200 |
| ENTRY | monthsup | 2985985 | +1.96 | +1.96 | 8 / 3 | +1.16 | -0.57 | +0.20 .. +4.05 | 1 | 2 | yes | no | 147 of 200 |

**Count against the null.** Lead row (a)(b)(d)(e)(f): **0 of 24** readings. Core (a)(b)(d)(f): 24 of 24 (all 12 panels, both rules); the null draws meet the core in 19.53 of 24 readings (sum of draws meeting ÷ 200: 81 %), i.e. the core is what a best-of-N pick of shuffled months gives most of the time. Folds at or above the null's 90th: 20 in 24 readings (0.83 a reading); the null expects 1.1 a reading (10 % × 11) = 26.4 in 24 readings; the bar needs ≥ 4 in each reading. Max in any headline reading: 2 (PORT_K0N both rules, PORT_K5N months-up). Δ_oos > 0 in 72 of 72 readings (24 headline + 24 rolling-6 + 24 reversed side rows); no side row meets the lead row, so the «found after the look» list is empty (leads.txt).

**Labels (the registered rule, weaker of the two expanding readings):** all 12 panels «noise at N (core met, null clause not)»: LAD_K0N, LAD_K5N, RET_K0N, RET_K5N, LOT_K0N, LOT_K5N, RULE_K0N, PORT_K0N, PORT_K5N, UNION_K0N, UNION_K5N, ENTRY. The trade-level clause (c) of stage 2 does not change a label that already fails (e); it is printed beside (§5).

**Blind-spot lines (printed in every panel report):** the bar (11 folds, own σ_Δ) sees ≥ X pp a month: LAD_K0N 1.86 (picks +1.94), LAD_K5N 1.74 (+1.13 / +1.17: below the bar), RET_K0N 5.70, RET_K5N 4.46, LOT_K0N 4.15, LOT_K5N 3.45, RULE_K0N 2.71, PORT_K0N 3.04, PORT_K5N 2.21, UNION_K0N 5.70, UNION_K5N 4.46, ENTRY 2.94; ladder / stop picks are blind below ≈ 1.5 – 1.8 pp a month at 11 folds.

**Side rows (rolling 6 and reversed walk) and the rank null.** Rolling-6 and reversed walks give the same sign everywhere (reversed e.g. LAD_K0N +2.53 / +2.48, RET_K0N +5.09 / +5.87, RET_K5N +3.13 / +4.47, PORT_K0N +4.05 / +2.86); 66 of 72 readings meet the core, 0 meet the row; the old absolute null and `rank_le` are printed per fold in the panel files (`xsel/<PANEL>.txt`). The scale-free rank null as a second headline (the amendment's trigger: the Δ null and `rank_le` disagree on more than 2 of 11 folds) was not run as a second headline; the columns are printed.

## 4. Picks of the leading panels (N beside each)

RET_K0N, N = 28 957 824 variants in 190 768 records (UNION_K0N shares its picks: its union holds R1 + R3a + R4a + R5 + R6a, 2.7e8 cells): the fold picks (total rule) repeat — `r3a#29134085` (x72 cells in its box) `s=6 t_low=2 t_high=10 bm=1 a=5 rr=3 rf=0 rk=0 c=0 m=2 mm=60 s_glob=3 w=10 ww=60 p=3 busy=0 fu=1 reentry=0` in folds 6, 7, 9, 10, 11 (stops 137 · −556.5, small 3 · −6.4, wins 398 · +808.4 over the 16 buckets, `unres` 3); `r3a#25323845` in folds 4 – 5; `r3a#27086400` (s=6 t_low=2 t_high=10 bm=0 a=1.5 rr=1.5 rf=0 rk=0 c=0 m=2 mm=60 s_glob=3 fu=0 p=1, stops 55 · −239.9, small 20 · −1.5, wins 548 · +424.3) in fold 1. Common to all: wide stop `s` 6 (base 2.5), return exit off (`rk 0`, base `rk 1`), `c 0 m 2 mm 60 s_glob 3`. Null 5th .. 95th of pick − base in a drawn month ≈ −9 … +24 pp (fold-wise in `xsel/RET_K0N.txt`).
RET_K5N: months-up picks +5.48, total +3.54 (N 28 957 824, 190 256 records). LOT_K5N total +2.72, months-up +2.15; PORT_K0N +2.92 / +2.84; RULE_K0N +3.23 (picks `xr=absorb_a5_t1bp_Znone`, `…_Z100`, `…_t0.1atr_Znone`, which exit the position by a rule column; N 64 945 153); ENTRY +2.06 / +1.96 (picks mostly entry lines `c190k_e025_none`, `c190k_e025_night`, `c190k_e02_none`).

## 5. Stage 2: the picks on the engine's own trade lists (измерено)

Engine `breakout tick --variants` (`tools/p42/tk1110/stage2.sh`, PGO binary), 163 cells = 161 distinct non-rule picks of 726 non-rule pick lines + the two bases; first-come one place; money = engine net × 5 ÷ 25 = % of 500 $; month = signal day (the grid's bucket), ownership = entry day. **Engine base Σ16 = +50.4688 % (K0N) and +61.6026 % (K5N), equal to the grid's.** A fold = pick of that fold against the base in its test month.

- Folds without `unres`: 642 of 642 equal the grid to ≤ 0.0001 pp (grid text rounding). Folds with `unres` > 0: 84, of which 62 equal and 22 differ (largest 6.79 pp, all 12 RET / UNION K0N rows and the total-rolling6 rows of RET_K5N / UNION_K5N): the grid closes a lot open at its 72 h horizon as `unres`, the engine has no such horizon. **The engine's number is the number reported.** Long-horizon check: the engine rerun with `HORIZON_H=240` is identical (14 reading rows, difference 0.0000) because `P42_XHORIZON_H` sizes only the grid's table; the TK-1108 720 h grid check is not repeated for the picks.
- Δ_oos engine vs grid for the leading panels: RET_K0N +6.21 / +7.55 (grid +6.36 / +7.89), RET_K5N +3.54 / +5.48 (equal), UNION same, LOT_K5N +2.72 / +2.15, PORT_K0N +2.92 / +2.84, LAD_K0N +1.94, ENTRY +2.06 / +1.96.
- **Clause (c), Δ_oos without the 10 best changed trades** (changed = in the pick sequence and not in the base's list or with another result, plus base trades the pick drops; 10 largest gains removed): negative for ENTRY (−0.52 / −0.57), LAD_K0N (−0.19), LAD_K5N (−0.63 / −0.61), LOT_K0N total (−0.03); positive for RET_K0N +1.15 / +2.58, RET_K5N +0.11 / +1.86, LOT_K5N +0.55 / +0.24, PORT_K0N +0.41 / +0.33, PORT_K5N +0.10 / +0.25, LOT_K0N months-up +0.21. 90 % day-block bootstrap of the daily Δ (7-day blocks, 2000 draws, seed 1110) excludes 0 in 16 of 22 non-rule headline readings; includes 0 in the total rule of LAD_K5N, LOT_K0N, RET_K0N, RET_K5N (and the two UNION twins).
- **Metric set, K0N base on the 11 test months (engine):** 368 trades, stops 22 · −35.70, small minuses 140 · −16.98, wins 206 · +87.90, NET +35.21 %, WR 56.0 %, R:R 1.31, перехай 49 d, DD 4.65 % (23.2 $ on 500 $), Sharpe 2.98 (secondary), max stops in a row 2, max minuses in a row 5, worst month −0.12 %. K5N base: 308 trades, stops 15 · −24.12, small 110 · −13.11, wins 183 · +79.61, NET +42.38 %, WR 59.4 %, R:R 1.46, перехай 35 d, DD 3.69 %, Sharpe 3.88.
- **RET_K0N picks (total rule):** 325 trades, stops 60 · −242.07, small 22 · −23.28, wins 243 · +368.88, NET +103.53 % (9.41 pp a month), WR 74.8 %, R:R 0.47, перехай 51 d, DD 20.70 % (103.5 $), Sharpe 2.50, max stops in a row 3, minuses 4, worst month −3.46 %. Months-up rule: 349 trades, stops 28 · −118.17, small 42 · −55.27, wins 279 · +291.67, NET +118.23 %, WR 79.9 %, R:R 0.42, перехай 68 d, DD 20.70 %, Sharpe 3.39. **A wide-stop profile: more wins, much smaller R:R, 4.5× the base's drawdown; the sum rests on the return exit being off.**
- RET_K5N months-up: 305 trades, stops 19 · −79.58, small 55 · −7.56, wins 231 · +189.79, NET +102.65 %, WR 75.7 %, R:R 0.70, перехай 25 d, DD 13.99 %, Sharpe 3.83, worst month +1.47 %. LOT_K5N total: 309 trades, stops 4 · −36.17, small 144 · −16.75, wins 161 · +125.24, NET +72.32 %, WR 52.1 %, R:R 2.18, перехай 37 d, DD 10.92 %. PORT_K0N total: 367 trades, stops 8 · −26.64, small 189 · −38.48, wins 170 · +132.48, NET +67.36 %, WR 46.3 %, R:R 2.36, перехай 34 d, DD 7.53 %, Sharpe 4.51. ENTRY total: 375 trades, NET +57.91 %, WR 45.6 %, R:R 2.12, перехай 51 d, DD 7.53 %. Full rows, by panel and procedure: `stage2/stage2.csv`; headline table `stage2/stage2.md`.
- Not done in stage 2 (named): RULE picks have no engine cell (external-exit file `P42_XE` not built) — «не посчитано»; no per-trade comparison of the picks with the grid trace (`parity.py` / `xgrid --parity` not run for picks; the comparison is per fold, above); the metric set is on the test months of the headline rules only, by year / month / coin tables are not cut; the price-alone twin and `affected.py` null for the RULE picks not run.

## 6. Deviations of the run (D13 – D24, entered in protocol §12)

- **D13** the OFAT line `o_reentry_2` (`fu 1 reentry 2`) is refused by the engine («fu needs reentry 0»): left out of R0a / R0b (96 of 97 lines each, `checks/dropped.txt`); frozen spec files unchanged.
- **D14** R0d evaluates the 82 reference cells that have an engine reference on these two entry lines' tables (53 on K0N, 29 on K5N); the other 72 of the 154 belong to other entry lines.
- **D15** A1 names 14 panels and 56 readings; §8 declares 12 panels; run: 12 panels × 2 headline readings = 24 (+ 48 side rows = 72).
- **D16** G3 (i) fails literally: the writer files (`table.rs`, `xcols.rs`, commit 1d43ba74c, merge 3a46a165b) are newer than the stored tables (a constant and a check function changed); (ii) and (iii) pass, so the tables are reused; the batch parity (0 different) is the second proof.
- **D17** R6 half invalid: `reentry 2` with the base `fu 1` → 69 120 000 of 138 240 000 variants invalid in R6a and R6b each; valid N = 69 120 000; the exit core × 480 000 portfolio keys give ≈ 10 distinct outcomes per exit config (2 880 boxes), so the PORT panel mixes exit-core variation and does not isolate the portfolio block.
- **D18** the PGO pipeline needed three attempts (a spec file passed as `--variants`; the invalid D13 line); training = R0 + slices of R1 / R6 + one seeded selection report; dump files are thread-ordered, so the equiv pairs hold `top.csv`, the selection outputs and `join.txt` (sha256 of the sorted boxes).
- **D19** G1: `top.csv` counts all 17 buckets (636 / 545) while the reader's 615 / 528 are 16 buckets (+21 / +17); the monthly reference `months_k0n.csv` ends at calendar 2026-11 while the 16th bucket ends 13.11, so only the first 15 buckets are compared.
- **D20** evaluator calls ran on 5 – 6 threads, not 8: srv was shared with a foreign `rustc` build at nice 19 (load 4.5 – 7.8 at the start); R1's idle share 22.6 % is that.
- **D21** the 32-line batch tables were rebuilt (12.0 min), not reused: TK-1108 holds only the K0N and K5N single tables.
- **D22** stage 2 scope: engine on non-rule picks only; engine = grid on 642 of 642 folds without `unres`; long-horizon rerun vacuous for the engine (see §5).
- **D23** stage 2 months by the signal day, ownership by the entry day; engine Σ16 of both bases equals the grid's.
- **D24** A1's strict flag «0 months below 0 among the 11 picks» is printed per reading (yes in 6 of 24 headline readings: LAD_K0N both rules and the months-up rule of RET_K0N, RET_K5N, UNION_K0N, UNION_K5N), not a gate.

## 7. Weak points of the run

- Seen data throughout: the 16 + 1 buckets were read while the plan was written; the walk-forward is selection-honest, not unseen. Only 11 test months; the bar sees 1.7 – 5.7 pp a month.
- The month-shuffle null scores pick − base in a drawn month: it cannot separate a persistent difference between the base's region and the pick's region (seen data, reversed walk agrees) from best-of-N; «noise at N» means «not separable from the null of this design», not «no effect».
- E fills only; the base keeps the return exit, the leading RET picks switch it off: the Δ is a different exit, not an add-on (E + Δ not computed). The picks' DD 20.7 % against 4.6 % is a trade-profile change.
- 4.81e8 cells are fewer independent trials; N and records are printed, the independent count is not known (between 1 and the records).
- Rule columns: only K0N; RULE picks are not engine-checked (101 of 115 columns not parity-checked in TK-1108); PORT block mixes exit-core variation (D17).
- 17th bucket (27 days, 14.11 – 10.12) is printed per reading and never decisive.

## 8. Development paths (В-282: what works, why, what next)

What works (измерено): the pipeline — 4.81e8 variants and the selection in ≈ 25 min, grid = engine on 642 of 642 folds without `unres`, PGO byte-equal, batch parity 0 different; a difference to the default base that is positive in all 72 readings, in the rolling and the reversed walk too, largest in the return line / trail / breakeven block (RET) and carried on both lines; LOT_K5N and PORT_K0N keep a positive Δ without their 10 best changed trades and the bootstrap interval above 0 while the profile stays near the base (DD 7.5 – 10.9 %, R:R 2.2 – 2.4). Why it reads as noise at N: the month-shuffle null of the same N gives the same size (core met by 81 % of draws, folds at or above the null's 90th at chance), and the large RET Δ is a wide stop with the return exit off, i.e. another profile (R:R 0.42 – 0.47, DD 4.5×), not a free gain.

Next, in order: (1) RET and LOT / PORT at the base portfolio only and the exit-core block alone (the portfolio-light keys of the picks `c 0 m 2 mm 60 s_glob 3` separated from the exit keys) so a pick's Δ is attributed; (2) E + Δ for the leading picks (the return exit's contribution, the engine with the return exit modelled) before any money reading; (3) a plateau reading: the neighbourhood of the repeated RET picks (`s 6`, `t_low 2`, `t_high 5 – 10`) instead of the best cell; (4) the K5N outsiders `k5_s6p0_m2` / `k5_s8p0_m2` as reference cells beside the picks; (5) the scale-free rank null as the second headline when the Δ null and `rank_le` disagree; (6) the rule-column engine check (`P42_XE`) for the RULE picks; (7) forward registration of the repeated picks on the owner's word, the unseen days only; (8) a resident multi-spec evaluator call (46 calls × ≈ 4 s of table reading).

Artifacts: `kb/task/TK-1110/results/` — `xsel/` (summary.csv, leads.txt, tables.md, join.txt, 12 panel reports), `stage2/` (stage2.csv, stage2.md, cells, walls), `checks/` (g1, g2, g3, walls.tsv, batch walls and parity, dropped), `r0_curves.md` (R0 axis curves), `pgo/pgo-xgrid.log`, `panels-all.txt`; scripts `tools/p42/tk1110/`; srv `/data/tk1110/` (runs, dumps, batch tables, `xsel2/`, `s2/`).
