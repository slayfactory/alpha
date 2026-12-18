# TK-1125 round 2, row P8 — the leg window W 90 / 120 under the approach-share gate, four grid phases (executor, 18.12.2026)

Owner words (brief): «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»
Record: `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v3.md` §6 P8, §1.2 (the tail rule and its null).
Thesis (brief): R2's window grid stopped at W60. W90 / W120 under R0's approach-share gate (share ≥ 0.33) may hold the gate cell's 13.7–15.7 % tail with more money, or lose it.

**Result (label: измерено — one month 14.10–13.11.2026 by UTC entry date, seen data, nothing registered, no critic record; my reading, a direction, not a verdict). Thesis by this count: the tail part holds, the money part does not (more money: 0 of 16 cell-phases).**
All % are of the coin's ONE capital (P4's `capitals.csv`: the E1 base's, a coin outside it keeps its own); a largest drawdown is the largest over the coins; money in $ is the cost column, last.

**(1) The tail is R0's, not lower.** The four P8 cells have a largest realised drawdown of 12.1–17.6 % at the four phases against R0's gate cell 13.7 / 15.7 / 14.5 / 14.0 %; the difference to R0 is −2.6 … +1.9 pp. Lower than R0 at 8 of 16 cell-phases (W120: 3 of 4 phases on each share window, W90: 1 of 4), higher at 8 of 16 (W90: 3 of 4 on each share window, W120: 1 of 4). At 1-s marks it is 16.4–24.5 % against R0's 19.9 / 17.0 / 20.4 / 18.2 %; the one large excess is W90 / share 10 / 60 s at +250 ms (24.5 against 17.0 %, +7.4 pp, coin PTB). The tail coin is QUSDT or PTBUSDT at all 16 (R0's: LYN, PTB, Q, PTB), UAI never; at 1-s marks the tail coin is AGT at 7 of 16, PTB at 5, Q at 4.
**(2) The money is lower, always.** Ex-UAI money in % of R0's gate cell at the same phase: 62.0–88.1 % at 16 of 16 cell-phases (R0's own $ 2 578 / 3 044 / 3 325 / 3 151 = 100 %); against the ungated reference at the same phase 54.2–86.0 %. W60 / 5 / 30 (P4) sat at 85.9 / 77.0 / 74.5 / 70.2 % of R0, W90 / W120 on 5 / 30 s sit 0.5–10.7 pp of R0's money below it at 7 of 8 cell-phases (one above: W120 at +750, +5.3 pp) with the same tail. Money above the null's p95 (a random refusal of the same fills): 0 of 16.
**(3) Read by the §1.2 rule (against the same phase's ungated reference and the episode-level random refusal at the cell's own fill share, q = 0.40–0.48):** «lower» at W90 / 5 / 30 1 of 4 phases, W120 / 5 / 30 3 of 4, W90 / 10 / 60 0 of 4, W120 / 10 / 60 2 of 4 (R0 4 of 4, P4's W60 / 5 / 30 3 of 4, W60 / 10 / 60 1 of 4). W120 on the 5 / 30 s share is the one P8 cell that is lower than the null at three phases, with the narrowest range of the largest drawdown (12.8–14.6 %, 1.8 pp; R0's own range is 13.7–15.7 %, 2.0 pp), and it pays 75.5–83.6 % of R0's money for it.
**(4) The new bad episodes are small.** An episode of a P8 cell below −2 % of the coin's capital that no R0 episode below −2 % (same coin, same phase) overlaps: 44 rows (cell × phase), 7 distinct events, worst −3.95 % (SIRENUSDT 16.10, W90 / W120 on 5 / 30 s); 3 of the 7 are QUSDT (27.10 06:31, 18.10 00:27, 27.10 08:26, worst of each −2.2 … −2.9 %). Nothing near the 12–17 % tail: the tail is made by the same coins and days as R0's.

| cell (share ≥ 0.33; own p15 floor) | «lower» phases (§1.2) | largest dd % realised at +0 / +250 / +500 / +750 ms | largest dd % at 1-s marks | ten worst episodes ex-UAI, loss pp of the coins' capital | ex-UAI money, % of R0's gate cell at the same phase | fills at the four phases | ex-UAI money $ (cost column) |
|---|---|---|---|---|---|---|---|
| R0 gate cell (W10, share 10 / 60 s, the gate on the fill) | 4 of 4 | 13.7 / 15.7 / 14.5 / 14.0 | 19.9 / 17.0 / 20.4 / 18.2 | 44.6 / 37.1 / 43.8 / 42.9 | 100 | 1357 / 1438 / 1448 / 1428 | 2578 / 3044 / 3325 / 3151 |
| P4: W60, share 5 / 30 s | 3 of 4 | 12.6 / 18.8 / 14.6 / 14.1 | 16.9 / 21.5 / 20.3 / 19.2 | 40.0 / 37.2 / 51.8 / 53.0 | 85.9 / 77.0 / 74.5 / 70.2 | 1153 / 1243 / 1275 / 1202 | 2215 / 2345 / 2478 / 2212 |
| P8: W90, share 5 / 30 s | 1 of 4 | 12.5 / 17.2 / 14.7 / 15.2 | 16.6 / 18.5 / 20.3 / 19.2 | 38.1 / 34.6 / 52.9 / 43.9 | 77.8 / 70.7 / 63.8 / 69.7 | 1074 / 1159 / 1198 / 1104 | 2007 / 2151 / 2122 / 2197 |
| P8: W120, share 5 / 30 s | 3 of 4 | 12.8 / 13.2 / 14.4 / 14.6 | 17.0 / 16.4 / 20.3 / 19.2 | 35.6 / 27.8 / 48.9 / 42.8 | 83.6 / 76.5 / 70.1 / 75.5 | 1035 / 1086 / 1142 / 1057 | 2155 / 2328 / 2329 / 2378 |
| P8: W90, share 10 / 60 s | 0 of 4 | 12.1 / 17.6 / 14.7 / 14.1 | 17.0 / 24.5 / 20.4 / 19.2 | 43.3 / 37.3 / 52.6 / 48.0 | 78.0 / 84.3 / 68.8 / 62.0 | 1130 / 1238 / 1264 / 1192 | 2012 / 2566 / 2288 / 1954 |
| P8: W120, share 10 / 60 s | 2 of 4 | 12.6 / 13.9 / 14.7 / 13.5 | 17.5 / 20.6 / 20.3 / 19.2 | 42.8 / 33.6 / 51.5 / 47.5 | 79.1 / 88.1 / 71.9 / 65.5 | 1099 / 1172 / 1214 / 1143 | 2039 / 2684 / 2389 / 2063 |

Against R0's gate cell, pp of the coin's capital (negative = lower than R0), realised / at 1-s marks:

| cell | +0 | +250 | +500 | +750 | tail coin (realised) at the four phases |
|---|---|---|---|---|---|
| W90 / 5 / 30 | −1.2 / −3.3 | +1.5 / +1.5 | +0.1 / −0.1 | +1.2 / +1.0 | Q / PTB / Q / Q |
| W120 / 5 / 30 | −0.9 / −2.9 | −2.6 / −0.7 | −0.2 / −0.1 | +0.6 / +1.0 | Q / PTB / PTB / Q |
| W90 / 10 / 60 | −1.6 / −2.9 | +1.9 / +7.4 | +0.1 / +0.1 | +0.1 / +1.0 | Q / PTB / PTB / Q |
| W120 / 10 / 60 | −1.1 / −2.4 | −1.9 / +3.6 | +0.1 / −0.1 | −0.5 / +1.0 | Q / PTB / PTB / Q |

**Noise and what the bar could see.** The phase range of one cell's largest drawdown is 1.8–5.5 pp (R0: 2.0 pp), of its money 13.5–22.6 pp of R0's money; so a ±2 pp tail difference to R0 is inside the phase noise of R0 itself, while the money gap to R0 is negative at 16 of 16 cell-phases (−11.9 … −38.0 pp of R0's money). The one direction between windows that repeats: W120 has a lower largest drawdown than W90 at 5 of 8 cell-phases (0.3–4.0 pp; higher at 2, equal at 1), driven by +250 ms; it is one month, one tail coin set (Q, PTB), 71 coins, four phases of one clock. Not checked: a second month (R7), the fill model of P2 (printed size at the level), the walk-forward per coin.

## What was run (Algorithm)
`tools/p42/tk1125/run_wick_p8.sh` → `wick_p3.py run` (R2 engine, grid clock, the P3 mark-to-market column) with cells `W:p15:a0.33@q` — W 90 / 120 × share 5 / 30 s (q = 0, the brief) and 10 / 60 s (q = 1, R0's gate cell as P4 defines it) × the own p15 floor; the gate as a per-second mask; the fifth cell W60 / 5 / 30 is P4's W60s5 re-run. One order per price across windows, no re-entry, maker 1.4 / taker 3.5 bps, 4 ms, the 1 835 armed windows, 71 coins, the month 14.10–13.11. Four phases (+0 / +250 / +500 / +750 ms of the 1-s clock) as four `systemd-run` units, one process each (`Nice=19`), srv shared with the live P7b run. Engine change: `WINS` of `wick_r2.py` gets 90 (the burst features are per window; nothing else of W ≤ 60 changes — checked below).
Tables: `wick_p8_agg.py` reuses `wick_p4_agg.py` (summaries, the §1.2 null with 1 000 draws and seed 7, the rule, the per-coin tables, the autopsy — its two autopsy blocks became the functions `new_bad_episodes` and `merge_events`, P4's stage re-run with the refactored file on srv gives the same `summary-phase-cell.csv`, `tail-rule.csv`, `autopsy-new-bad-episodes.csv`, `autopsy-events.csv` byte for byte and the same `tables.md`, `autopsy.md` apart from line endings). The ungated reference, R0's gate cell, the R2 base and P4's W10 / W60 cells are P4's stored run files (same code, same data).
R0's gate cell is the R3 engine's gate on the fill; the P8 cells are the R2 engine's per-second mask. P4 measured the two against each other for W10 (W10s10 vs r0: 18.2 / 17.8 / 15.9 / 17.0 against 13.7 / 15.7 / 14.5 / 14.0 %, UAI the tail coin of the mask) — so a part of any P8-against-R0 difference is the implementation, not the window.

## Checks (blind, before the cells were read; `reproduction-checks.csv`)
36 of 36 equal: the W60 / 5 / 30 cell re-run in the P8 run equals P4's fill by fill and its per-coin MTM drawdowns equal P4's at 4 of 4 phases (adding 90 to the window list changed nothing else); P4's seven stored cells (ref, R0, R2 base, W10 / W60 on both share windows) give P4's own summary row (fills, largest dd, MTM dd, ex-UAI money) at 4 of 4 phases through this code. Capitals: P4's for every coin (no coin changed; `capitals-vs-p4.csv` is empty).
Tests: `test_wick_r2.py` + `test_wick_p3.py` 12 passed, `test_wick_p8.py` 3 passed (srv).

## Weak points
One month of seen data, 71 coins; the tail is two coins (Q, PTB) at 16 of 16 cell-phases, so the 16 cell-phases are not 16 independent looks; the four phases are one clock, one fill model. The per-second mask vs the gate on the fill (above). The two share windows are two looks at the same gate. Nothing registered; no critic record: this is a reading, not a verdict. The null is the §1.2 one with the reference's own fills (not a second month).

## Development paths (a direction, not a closure)
What works: W120 on the 5 / 30 s share holds R0's tail (and is lower than the null at 3 of 4 phases) at 75.5–83.6 % of R0's money; W90 does not add anything over W60. What to try next: (a) the same cell on a second month (R7) — it is the only source of new tail events; (b) the gate on the fill in the R3 engine with W120, to remove the mask-vs-fill difference; (c) a money-recovering lever on the W120 base (P7's R3 cap and arm A3 were tested on W10 only); (d) per-coin W by walk-forward (P6).

## Files
`runs/run-grid-p8ph{0,250,500,750}.npz` (fills, windows, MTM per coin) · `logs/` (run logs, `wall.txt`, `agg.log`) · `tables.md` (cell × phase, vs R0, rule rows, checks) · `summary-phase-cell.csv`, `vs-r0-phase-cell.csv`, `tail-rule.csv`, `null-phase-cell.csv`, `per-coin-phase-cell.csv`, `per-coin-tables.md` (R0, reference, the four P8 cells; the columns of the «Result tables» rule, % of the coin's capital, $ last) · `autopsy.md`, `autopsy-new-bad-episodes.csv`, `autopsy-events.csv` · `capitals.csv`, `capitals-vs-p4.csv` · `reproduction-checks.csv`.
Reproduce (srv): `PHASE=<ms> NPROC=1 OUT=/data/tk1125/wick-p8 CODE=<tools/p42/tk1125 copy> systemd-run --unit=tk1125-p8-<ms> --property=Nice=19 bash run_wick_p8.sh`, then `python wick_p8_agg.py <P4 run dir> <P8 run dir> <wick-only dir> <P4 out dir> <out dir>`. Wall 694–703 s per phase for 5 cells (measured).
