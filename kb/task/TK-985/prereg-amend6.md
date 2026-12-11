# TK-985 amendment 6 to PS-1332 §3 / PS-1337 / PS-1338 — period of Part 3 / 4 (owner В-266) — written 10.12.2026 BEFORE any Part 3 / 4 run

Owner decision В-266 (08.12, verbatim): «удалить все за 2025 год, все даты у которых нет стаканов потому что ну нет их и не будет». P-42 history on srv starts 28.06.2025; ticks before it are deleted on purpose, so the windows y01…y07 (T0 2024-12-12 … 2025-06-11, warm-up before 28.06) cannot be rebuilt. Nothing of Part 3 / 4 has been run.

1. **Windows of every engine cell (Part 3 grid, arm-2 ladder of amendment 5, Part 4 M-runs): y08…y12 + m01…m06, wa, wb, wc, n1, fwd = 16 windows** (was 23). Owned entry days: 2025-08-01…2025-12-31 and 2026-01-01…2026-11-30 (fwd cut at 30.11 as before).
2. **Year units for Part 3 / 4 reads: «2025» = Aug–Dec 2025 (5 months), «2026» = Jan–Nov 2026 (11 months).** The stored Jan–Jul 2025 rows (TK-960) stay as description in Part 1 / 2 only; no Part 3 / 4 number is compared with them.
3. **Gate G3:** the base cells (K0N + e `x_e25_cn`, K5N + e `k5n_e25`, key strings in part3-cells.md) re-run with the new binary are byte-equal (`short-trades.csv` sha) to the stored TK-960 cells in all 16 windows (fwd: the stored list is a byte prefix). A failure stops the batch.
4. **Budgets re-stated on the same months** (calculator `calc.py`, stored base rows, whole deposit, L1, simple month %; stops → 0). These replace the full-year 2025 targets of PS-1337 (a) / PS-1338 item 5 for Part 3 / 4:

| line · year | month % now | ceiling | T 3: ex-stop loss allowed · extra small a month · wins lost a month | T 4 | T 5 |
|---|---|---|---|---|---|
| K0N + e Aug–Dec 2025 | +3,05 | 8,97 | 1,49 % · 47,2 · 13,3 | 1,24 % · 39,3 · 11,1 | 0,99 % · 31,4 · 8,9 |
| K0N + e 2026 | +3,25 | 6,49 | 1,75 % · 28,6 · 8,3 | 1,25 % · 20,4 · 5,9 | 0,75 % · 12,2 · 3,5 |
| K5N + e Aug–Dec 2025 | +3,85 | 8,75 | 1,69 % · 45,1 · 12,0 | 1,40 % · 37,2 · 9,9 | 1,10 % · 29,4 · 7,9 |
| K5N + e 2026 | +3,90 | 6,09 | 2,27 % · 25,5 · 7,2 | 1,54 % · 17,3 · 4,9 | 0,80 % · 9,0 · 2,5 |

(now per month, Aug–Dec 2025: K0N + e stops 4,0 · −1,48 %, small 19,8 · −0,13 %, wins 25,6 · +0,45 %; K5N + e stops 3,4 · −1,44 %, small 17,6 · −0,13 %, wins 23,0 · +0,48 %.)
5. **Part 4 choice rule (PS-1338 item 1) reads Aug–Dec 2025** instead of the full 2025. M3 (`xx=31`) needs its row file for y08…y12 + 2026 only. M4 (H-260 flag rows) is booked on the same months.
6. **Power note, stated before the run:** Aug–Dec 2025 has ≈ 20 stops per line (K0N + e 4,0 a month × 5); a «both years» verdict on stop counts rests on ≈ 20 + 22 stops — every stop-count read prints n beside it.
