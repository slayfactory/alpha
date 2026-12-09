# TK-968 prereg PS-1267 — critic review (09.12.2026)

Verdict: **FIX** (7 required, then PASS without a new review if applied as written).

1. **Engine gate first.** tk966-fut is deleting pre-28.06.2025 futures (В-266) right now; y07 (July 2025) levels need prior-days history. Run the c5n byte-equal gate (≈ 2 min) BEFORE any feature compute; if y07/y08 differ from `/data/tk951`, stop and report (do not rebase the references silently).
2. **Noise on every decision number.** 2025 has 31 stops, 2026 has 20: AUC SE ≈ 0,06–0,07. Report a setup-level bootstrap 95 % CI for every AUC / precision (Q1, Q2) and a day-block paired bootstrap CI of Δ Sharpe and Δ Σ $ vs base and vs the SR cell (Q3). A pass whose CI includes 0 is labelled «работает, в шуме» (still a candidate to the critic, not dropped).
3. **False− guard for cross-year (В-264).** Cross-year trains on 20–31 stops. Beside (no decision): pooled month-blocked CV (train on all other months of both years) for the stop / loss models. If pooled AUC lower CI bound > 0,55 while cross-year fails → verdict «не ясно», never «не работает».
4. **Second simple exit baseline.** Stall alone is a weak baseline for stop-coming exits. Add adverse-move cut: `xx` / `x2c` at the first frame with mid ≥ entry + d bps, d ∈ {10, 20, 30}, windows W and W ∪ W+ (2 × 3 × 2 = 12 cells). The family's SR comparator = best of stall + adverse picked on the training year. Update the trial counter.
5. **W+ definition.** Define W+ as (anchor + 3 min, exit] for every trade with exit > anchor + 3 min (incl. trades entered after anchor + 3 min), not only «open at + 3 min». Report the count of trades with entry > anchor + 3 min and the entry − signal distribution.
6. **Random-skip null validity.** The post-hoc null (removing base trades) is exact only if a skip never changes later trades. Check: in every model skip cell, the non-skipped trades are byte-equal to base trades; if not, the null runs through the engine (or the mismatch count is reported and the skip verdict is «не ясно»).
7. **Test-year firing.** θ_q comes from the training year; stop rate differs by year (11–12 % vs 6–8 %). Report the realised fire count / share in the test year next to every cell; a cell firing < 5 trades in a test year is «мало сделок», no verdict.

Accepted as is: cross-year only for decisions; skip without SR (SR cannot fire at the signal) with the 200-draw same-count random null; stall rule kept as one SR family; Sharpe rank + перехай ≤ base; key metrics list (перехай, WR, Sharpe, stops n·$, small n·$, rows in a row, R:R) per year and month; owner window [signal − 3 min, signal + 3 min].
Known mild bias (no fix): ranking configs on 2025 uses a model trained on 2026 labels before testing on 2026 — note it in the report.
