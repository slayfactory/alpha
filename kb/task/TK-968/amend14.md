### TK-968 amendment 14 (PS-1302) — R6: the 3 minutes before the signal as a path (the owner's question «за 3 минуты до сетапа»), written 09.12.2026 BEFORE the run

Owner (09.12, verbatim): «давай идею пампа полностью сворачивать и возвращаться кпробоям где я просил за 3 минуты до сетапа сам сетап и после 3 минуты». Ruling: live critic, `docs/research/reviews/tk968-revalidate-a-adjudication-2026-12-09.md` § R6 @ b9675a5f1 — accepted as the owner's own question, one amendment after the P-2 read. The P-2 read is done (critic `tk968-snapwarm-full2-critic-2026-12-09.md` @ 3c0608d29): no format effect on the park features at the signal, so the «at the signal» reads stand; this amendment adds the path BEFORE the signal. Nothing is run: code `tools/p42/tk968/q1path.py` (a mode of `q1.py`), tests `test_q1path.py`, dry timing `dry_q1path.py`; no engine cell is defined here.

**1. Question.** Do the pressure features over the 3 minutes before the signal — their level, their drift and how long they sat above their own typical level — separate stops and small minuses from wins, better than the features at the signal and the max over the 3 minutes that Q1c already uses?

**2. Trades and window.** The engine trades of `full2` (the trades Q1c reads: D9 features; before D9: 566 trades, 2025 loss 79 / stop 28 / win 129, 2026 loss 112 / stop 20 / win 198 — the run prints the D9 numbers). Window = the good frames (not `bad`) with τ in (signal − 3 min, signal] — nothing after the signal. A trade has a path when the window holds ≥ 100 good frames and ≥ 10 in each 60 s end part (the first 60 s: (signal − 180 s, signal − 120 s]; the last 60 s: (signal − 60 s, signal]); otherwise it leaves every row of the pass and the count per year is printed. All rows of the pass (path and comparison) use the same trades.

**3. Path features, per feature over the window.**
- mean = the mean over the finite good frames;
- slope = mean of the last 60 s − mean of the first 60 s (NaN when a part has no finite frame);
- share = the share of the finite window frames strictly above the feature's own median over the same window (a flat feature: 0).

Sets: **N** (TK-950 28 + depth 13 + tape 14 = 55 features → 165 path features) and **A** (all 188 features incl. the 24 shape flags → 564 path features). NaN stays NaN (LightGBM reads it as missing). The decision fits carry no `wu_min` (T4).

**4. Models and reads.**
- LightGBM with the PS-1267 parameters of Q1c (7 leaves, depth 3, 100 trees, seed 968, min leaf = max(15, 1 % of the rows), one thread, no θ — nothing is fired); labels as Q1c: **stop** = the trade ends in a stop, **loss** = not a win (stop + small minus).
- Cross-year: train 2025 → predict 2026 and train 2026 → predict 2025. Read = the AUC of the test year with the setup-level bootstrap CI (2 000 draws, seed 968; each trade is a setup).
- **«warm → warm»** (my reading of the ruling; the critic may amend): train AND test restricted to the trades of the warm-replayed window format (not snapshot-anchored: `exact` false) on both sides, same fits, same CIs. 2025 is warm throughout; in 2026 the snapshot-anchored trades drop out of both train and test. It answers: is the path read inside one window format, so that a difference between a warm 2025 window and a snapshot-anchored 2026 window cannot make it. (The other reading — fit on stored windows, test on warm replays of the exact windows — needs frames of the replays the pass does not have, and P-2 has already measured that gap.)
- **«all windows»** = every trade with a path, as Q1c.
- **Comparison rows**, the same fits on the same trades and folds, beside and not trials of the hypothesis: (a) the Q1c features = value at the signal + max over [signal − 3 min, signal); (b) value + max + min over [signal − 3 min, signal). Printed per row: AUC with CI, and the paired setup-level bootstrap difference path − (a) per test year with its CI (the same trades in both fits).
- Printed beside, no verdict: the share of the path model's total split gain that sits on mean / slope / share (mean of the two directions).

**5. Trials, stated.** Sets {N, A} × labels {stop, loss} × directions {2025 → 2026, 2026 → 2025} = **8 fits** of the path per window format; two formats → **16 fits and 16 AUC reads**; the rule reads 4 (set, label) cells, each in 2 test years, in 2 formats. The comparison rows add 32 fits and 32 reads that are not trials. No selection among fits, features or statistics is made: all rows are printed. With 564 features against ≈ 30–50 stops per year the models over-fit; the cross-year AUC is out of sample and honest, the CIs are wide, and the stop label is the blind one: 20–28 positives against the PS-1267 min leaf of 15 rows (a leaf must hold ≥ 15 trades; the planted test with 10 stops cannot split at all, the real data barely can).

**6. The rule (fixed now).**
- A (set, label) **passes in a format** when the lower bound of the AUC CI is above 0,5 in BOTH test years (2025 and 2026). A CI wholly below 0,5 is a reversed model and never a pass.
- **Engine cells may be written** only if a (set, label) passes on all windows AND on warm → warm. The cells would need their own amendment (fire rule, θ, action) before any engine run; this amendment defines none.
- Passes on all windows only (the format control does not confirm it) → the line reads «не ясно: данные»; no engine cell.
- No (set, label) passes → the line reads «путь за 3 минуты не отделяет стопы / минусы», with the numbers: the best (set, label, format) by the weaker CI lower bound and its AUC and CI low in both years, followed by the full tables. No engine cell, no further path variants (more windows, more statistics) are tried after the read without a new amendment.
- «Best of 4 (set, label) cells» is flagged, not a finding; the comparison rows say whether the path adds anything over the current features.

**7. What is printed** (`q/q1-path.md`): the trade counts per year (with a path / excluded / stops · small · wins / warm / exact), the feature counts and the window frame counts, the trials line, per format the table set × label × representation (AUC, CI, n, positives) with the path − current differences, the gain-by-statistic table, and the rule block with the final line. No pickle and no sidecar is read or written; `q1-fires.pkl` / `q1-scores.npz` and every engine file are untouched.

**8. Cost (оценка, dry).** On a 10-trade dir: path features 36 ms per trade (→ 20 s for 566 trades), one trade-level fit at the full2 shape (≈ 300 rows × 165 / 564 features) 0,1–1 s, a bootstrap CI 0,3 s; 48 directional fits, 48 CIs and 16 paired CIs ≈ 1 min plus `Frames` load and `moments` (≈ 20–40 s): dry total 1,6 min, so ≈ 2–4 min on one core with the real `moments`, nice 15, `MemoryMax` 20G; srv `systemd-run --unit=tk968-q1path`. Run: `TK968_Q1_PASS=path python3 q1.py /data/tk968/full2 /data/tk968/full2/q`.

**Not changed:** every other pass, cell and verdict of the chain; the «at the signal» Q1c reads stay as printed.
