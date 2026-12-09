# TK-968 — live critic: P-3 gate outputs (eng3/.critic-ok), 09.12.2026

Inputs: `kb/task/TK-968/out/p3/{gate.log,rows1.log,rows2.log,gate.json}` @ 2377503e2; srv `/data/tk968/b267c/picks.json` (side-cell R5 reads); `/data/tk968/eng3/cells.log`.

**Verdict: PASS — `eng3/.critic-ok` touched 16:22 UTC.** The outcome matches the expectation of the previous handoff: both P-3 families «мало сделок» with the mechanism lines.

## What the outputs say

| family | cell | effective 2025 / 2026 | Δ $ read year (stops · small · wins) | null | read |
|---|---|---|---|---|---|
| stop-be | 301–312 | 0–3 / 0–2 | — | gate FAIL | «мало сделок» |
| add-on pick (both directions) | 347 (+180 s, no fire, in profit) | 12 / 16 | 2025: −4 (−16 · −2 · +14); 2026: +14 (0 · −5 · +19) | not generated (n < 20) | «мало сделок» |
| add-on side | 362 (+180 s, in profit) | 12 / 16 | identical to 347 | not generated (n < 20) | «мало сделок» |
| add-on side | 361 (+60 s, in profit) | 26 / 26 | 2025: −24 (−32 · −13 · +21); 2026: −24 (0 · −19 · −5) | not generated (R5: Δ ≤ 0) | «не работает по деньгам» |

Stop-be mechanism (gate.log): per cell-year, armed 0–3 against «beyond» (the position is already past its entry price at the fire) 14–94; adverse move at the fire p50 30–131 bps. This is the wording in force: «на сработке позиция уже за ценой входа — безубыток почти не применим».

347 ≡ 362: the same 36 rows (2025 17 · 2026 19, `cells.log`) and identical Δ by class — the «no stop-coming fire» condition is idle at +180 s. Not a bug.

## Conditions on the read report (q3c read)

1. Delay gate: print «n/a — no null jobs», not «all jobs PASS» (the PASS lines are vacuous).
2. Stop-be: the mechanism line above; one line defining effective vs armed (cell 312, 2025: armed 2, effective 1).
3. Add-on: the 347 ≡ 362 line («условие без сработки на +180 с ничего не меняет»).
4. Side 361: the per-class Δ lines of both years must be in the read report (now only in `b267c/picks.json`, not in `rows1.log`).

## Found elsewhere (blocker for the full2 gate)

`/data/tk968/full2/rows.log` (16:19 UTC) is a traceback: `q3b.py:333 picks()` — `max()` on an empty `fam_model[f]`. `.go-q2` and `.go-rows` were touched together (16:18) and rows ran before q2 produced its models (`q2.log` empty). Re-run rows after q2; `full2/.critic-ok` waits for a clean `rows.log` (delay gate, R5 plan, short draws ≤ 5 %).

Snapwarm: the #7 rerun (unit `tk968-swrep`) FAILED at 16:22 UTC (`snapwarm/swrep.log`); the critic reads `report.pre7.md` meanwhile; the verdict follows the rerun.
