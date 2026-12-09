### TK-968 amendment 1 — critic FIX (thr_54iehchbse, review `docs/research/reviews/tk968-prereg-critic-2026-12-09.md` @ a7708113e), applied as written, before any count

1. **Engine gate first:** c5n byte-equal to `/data/tk951` in every window (y07…y12, m01…n1, fwd) run BEFORE the feature compute; a differing window → stop and report, references never rebased.
2. **Noise:** setup-level bootstrap 95 % CI (2 000 draws) on every AUC / precision (Q1, Q2); day-block (7 d) paired bootstrap 95 % CI of Δ Sharpe and Δ Σ $ vs base and vs the SR cell (Q3). A pass whose CI includes 0 → «работает, в шуме» (candidate to the critic, not dropped).
3. **False− guard (beside, no decision):** pooled month-blocked CV for the stop / loss models (train on all other months of both years). Pooled AUC lower CI > 0,55 while cross-year fails → «не ясно», never «не работает».
4. **Second simple exit baseline:** adverse-move cut `xx` / `x2c` at the first frame with mid ≥ entry + d bps, d ∈ {10, 20, 30}, frames W and W ∪ W+ (12 cells). The exit / cut family's SR comparator = the best of stall + adverse picked on the training year.
5. **W+** = (anchor + 3 min, exit] for every trade with exit > anchor + 3 min; the count of trades with entry > anchor + 3 min and the entry − signal distribution are reported.
6. **Random-skip null validity:** in every model skip cell the non-skipped trades must equal the base trades; else the null runs through the engine or the mismatch count is reported and the skip verdict is «не ясно».
7. **Test-year firing:** realised fire count / share in the test year next to every cell; < 5 fired trades in a test year → «мало сделок», no verdict.

Trial counter: + 12 adverse cells. Known mild bias noted in the report: the cell ranked on 2025 uses a model trained on 2026 labels before it is tested on 2026.
