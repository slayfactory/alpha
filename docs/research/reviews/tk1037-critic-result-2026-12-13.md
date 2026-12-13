# TK-1037 critic: stage A result (prereg PS-1379), 2026-12-13

Object: `kb/task/TK-1037/stage-a-report.md`, `kb/task/TK-1037.md`, `kb/task/TK-1037/stage_a.json`, `tools/p42/tk1037/stage_a.py` at `d3e0eb95f` (branch `worktree-agent-a461c7fe114627a13`); the prereg is §16 of `protocol-draft.md`, and the protocol record is `tk1037-critic-protocol-2026-12-13.md`.
Verdict: **PASS on the reading, with 3 wording fixes** (none changes a label). Stage B (money) is not run, so the vessel effect is **не посчитано**: this record reads only the label separation.

## What I re-derived

- I joined `sensors_retest.csv` with the classes of `retests.csv` after the run. My counts match the report: T6 (BTC ≤ −10 bps) is 88 flagged with 13 failed; T7 (≥ 1 short-liquidation print in 300 s) is 87 flagged with 12 failed; 0 rows were missing in the join.
- Clustering: neither cell's failed rows sit on one day (every failed day holds 1 row) or on one coin (at most 4USDT 2 in T6, 1 per coin in T7). Flagged days with ≥ 3 rows: one per cell (16.10.2025 for T6, 15.09.2025 for T7). Neither cell is a crash-day artefact.
- `sensors_retest.csv` changed between the PASS and the run. The visible change is in the liquidation columns (the 63 hour files were fetched, as §10.0 e requires); T7 moved 70 / 304 → 87 / 366 before the join, as the prereg orders.

## The deviations, judged

1. **The reversed-sign bug was fixed after the first output was seen.**
   - The first run evaluated a one-sided cell's opposite side with the frozen-side p, which is always large there, so «reversed sign» could never fire.
   - The fix (`stage_a.py:214`, `p_data` on the side where the data lie; `:244–245`) does what the prereg text says word for word: «reversed sign: the opposite-side p ≤ 0,05» (§16, line 231). Seed and p-values are unchanged; one label changed (T6 FAILED: not distinguishable → reversed sign).
   - **Forking-paths risk: low.** The alternative branch (the bug) contradicts the frozen text, so there was no choice to make after the look: the code was brought to the rule, not the rule to the data.
   - The fix is right: it skips T1 and the two-sided FP4 cells, which by the rule have no reversed side, and it uses 0,05 on the one-sided FAILED cells.
   - The disclosure («the first-run print was seen») is in the card. Keep it in the Chronicle entry as a deviation.
2. **The TK-1029 re-scan was not repeated** (Gate 0 a asked for it). The light tick check proves that `t_in` is a band print ≥ L × 0,997. It does not prove that `t_in` is the *first* such print, nor that the held / failed class is right.
   - For stage A this is acceptable: the reading is «no lead», and a class error would have to sit selectively in flagged rows to change it.
   - **Before stage B it is binding** (money rests on those rows): run the full re-scan as Gate 0 a of stage B.
3. **The T7 strict neighbour (≥ 2 prints).** It is pre-registered in §16 («T7 strict only: ≥ 2 prints in 300 s»), opened only because T7 reached partial, and counted (17 of 60). Clean.

## The reading, attacked

| cell | label by the rule | attack | where it stands |
|---|---|---|---|
| group, 16 cells | 1 partial-or-better vs 1,79 null-expected (5–95 %: 0–4) | the group is at noise. The falsifier of §4 for stage A is met: no lead, and partials are not above the null | stage-A «no separation at the visible size» holds |
| T7 × FAILED | partial (12 vs 7,8, p 0,109, both years up, beyond twin 9) | the dose goes the wrong way: ≥ 2 prints give 1 of 34 vs 3,1 expected. A lift of 1,55 is below the 80 %-power lift of 2,15. The partial is one of about 1,8 expected by chance | false-plus risk high; a lead to re-read with more failures, not a result |
| T6 × FAILED | reversed sign (13 vs 7,9, p_up 0,027) | only 6 cells can carry «reversed sign» (one-sided FAILED: T2–T7), so ≈ 0,3 are expected by chance and P(≥ 1) ≈ 0,26 (model, independent cells). The report's «≈ 0,4–0,6» overstates the null. T5 (the same BTC variable, mirror side) leans the same way (2 vs 4,9, p_dn 0,094). Both years are above base (0,206 / 0,111 against about 0,114 / 0,075); no day or coin cluster. Twin = 8, so the twin does not explain it | the strongest single fact of stage A, and still one variable at p 0,027 in a batch of 17: a hypothesis with its own prereg |
| FP4, 8 cells | not distinguishable; every cell has a lift of 0,87–1,16, while the bar sees 1,4–1,65 | this label has the power: 112 of 367 | **closest to a true minus** at this definition and size: no frozen sensor concentrates the −5 %-before-the-stop path by ≥ 1,4–1,65 |
| FAILED, T1–T5 | not distinguishable | the bar is blind below a lift of 2,0–2,25 / a cut of 65–88 % | false-minus risk: this is not «no effect» |

## Two axes (per the prereg reading rule)

- **Stage A as a whole: true minus at this definition and effect size for FP4; unclear (blind) for FAILED.** Stored as «not distinguishable» (unclear + class), never as «не работает»: money below the FP4 bar can still come from a gate, and only stage B measures that.
- The attack on that cell: is the true minus a false minus?
  - For FP4 the bar sees a lift of 1,4–1,65, so a smaller concentration is invisible, and money effects (the size of the fall, not its sign at −5 %) are not in a binary label.
  - The thresholds are single round quantiles. A sensor may work at a threshold not frozen here (that would be «found after the look» if searched on these rows).
  - So: **true minus for «a frozen sensor marks the long-profit path by ≥ 1,4×»; false-minus risk for everything smaller and for money.**
- T7 partial: **false-plus risk** (group at noise, dose reversed).
- T6 reversed: **candidate plus on the opposite action, unconfirmed** (the false-plus risk is real at P ≈ 0,26 for one such cell).

## Fixes (wording only, no label changes)

1. `kb/task/TK-1037/stage-a-report.md:58` → «≈ 0,4–0,6 reversed-sign cells expected» becomes «6 cells can carry a reversed sign; ≈ 0,3 expected by chance, P(≥ 1) ≈ 0,26 (model)».
2. `kb/task/TK-1037/stage-a-report.md:37` → «(the TK-1029 return exit)» becomes «(the TK-1029 time-in-band cutoff)». The yardstick is the 60 s / 30 s cutoff, not the return exit, so «no frozen sensor beats the return exit's count ratio» becomes «… beats the time-cutoff ratio».
3. `kb/task/TK-1037/stage-a-report.md:3` → the window is «01.08.2025 … 13.11.2026» (the first retest), not «2025-01».

Before stage B: the full TK-1029 re-scan (deviation 2), binding.

## Development

- **What works:** the measurement. The sensors are seen and causal, the thresholds are blind, the null counts are printed, the bug is caught and disclosed, and a clean FP4 read is powered at 1,4–1,65. That FP4 read is the most useful fact here: the long-profit path is not concentrated by any of the 7 frozen tape / market sensors at their round thresholds.
- **Why the stage-A signal is thin:** FAILED (band-top breach) is a 0,8 % event with 33 cases, and FP4 is a binary cut of a continuous fall. A gate may still pay through the *size* of the fall or of the tail it avoids, which only path-aware money sees.
- **Next variants (nearest first):**
  1. **Stage B on K′ / A** once TK-1036's arm vectors exist. Order: T6 reversed («keep / add after a BTC drop»), its own counted cell and a new trial, not a post-hoc flip; then T7, T3 / T4; K′ before K.
  2. **A continuous label beside FP4:** the 4-h minimum from the decision price, read as a rank test per sensor. It is not powered by 33 failures, and it gets its own prereg.
  3. **T6 as a market-context hypothesis** with a mechanism to test (a BTC drop as a washout the coin reclaims, a guess): check it on market breadth (how many coins broke at the same time), which separates a market-wide washout from a BTC tick.
  4. **T7 by size** (`liq_shortusd300`), counted as a new neighbour; the count dose (≥ 2) already went against it.
  5. **More failures before any FAILED read below a lift of 2:** the second base cell or a wider retest definition.
- **Outsiders kept alive:**
  - the ask wall T8 and H-401 (L2 replay; the 20-event timing test first);
  - the spot-perp gap (114 rows);
  - OI on a forward collector;
  - the survivor re-read at `t_in` + 5 / 15 / 30 s;
  - the in-the-moment variants (В-273), pending the band-episode definition with TK-1036.
- **What was not checked:** money (stage B, 24 + 4 cells), the vessel effect in pp a month, the full TK-1029 class re-scan, and every sensor outside the frozen thresholds.
