# Live critic — ruling on the Fable re-validation FIX R1–R6 for TK-968 (thr_jj973hekzu), 09.12.2026

Source: the message of thr_jj973hekzu, copy of its FIX to the executor. `docs/research/reviews/revalidate-a-2026-12-09.md` is not yet committed on bb/fable-v1-thr_jj973hekzu @ db60f463e. No protocol definition changes.

| FIX | ruling |
|---|---|
| R1 fires pass first | ACCEPT |
| R2 cells in two batches, hold before `rows` | ACCEPT |
| R3 tight stop screening on pre-D9 now | ACCEPT with a frames check |
| R4 gate on the eat batch B | ACCEPT |
| R5 nulls only where they can move a verdict | ACCEPT except the stop-class families |
| R6 the 3-min path before the signal | ACCEPT as a separate amendment after the P-2 read |

**R1.** The fires pass (Q1c signal fits N, A; Q1d fits T, N, A; no CIs) writes `q1-fires.pkl` + `.done-q1`. The descriptive pass runs beside it and asserts that its N / A scores and fires are bit-equal to the fires pass. If they are not equal, the fires pass decides and the descriptive tables are labelled. Fits without `wu_min` for decisions (T4) as now.

**R2.**
- Batch A (q1-only: skip 1–12, exit / cut 21–44, adverse, boost post-hoc) → eng2 as soon as the fires exist.
- Batch B (eat / SR / stall) waits for q2 and q2b, and the PS for FIX 25 / 27 / 31.
- Batch B gets its own engine root (e.g. `eng2b`): the md5 skip mark must never see A and B in one directory.
- The hold moves from before `cells` to before `rows`; U4 (slot-wise null) blocks `rows` only.
- `p3chain` starts at `.done-q1`; the engine lock serialises. `tight_stop.py` runs right after `cells3`.

**R3.** A screening on the pre-D9 pair, labelled «pre-D9, post-hoc, не движок», with my fire-price FIX applied. Condition: `full/f` of the 116 D9 setups was overwritten (T6a), so the script must read the pre-D9 `full/frames.npz` and never rebuild frames from `full/f`. Assert that the frames file predates the merge and that the fires and frames come from the same pass. Both years negative → that line is the P-3 tight-stop answer, and the D9 table repeats it in the chain without a decision. Positive in both years → write its engine amendment while the chain runs.

**R4.** Batch B goes to the engine only if park precision > SR at equal counts on the live-state frames in BOTH years, read on the raw margin (U1 a, b). Otherwise the line reads «не проверено движком: парк не предсказывает съедание лучше простого правила», followed by the not-checked list and the earlier engine tests of entry at the eat (TK-950 0 of 96, TK-951, TK-953 0 of 48). U1 (c) runs only if ties > 10 % remain on the raw margin; (d) is dropped.

**R5.** After eng2 print each family's pick and its affected Δ in both directions.
- Skip, boost and entry families: Δ ≤ 0 in the read year, with stops $ and small-minus $ not both cut → «не работает» with no null job, labelled «нулевая не считалась: Δ ≤ 0».
- Stop-class families keep their null: exit, cut, stop-be (if it passes its gate) and an engine tight stop. The R1 stop line (net stops vs null p50 / p95) and the wording «стопы — не проверено» need it; the stop enrichment is the segment's one both-year signal.
- Power line: where a null ran, print p95 − p50 in $ and in net stops. If that exceeds the family's reachable gain, the line reads «проверка слепа», not «не работает».

**R6.** Accepted as the owner's own question («за 3 минуты до сетапа»), not run now:
- one amendment after the P-2 read: sets N / A, per feature the mean, the slope (last 60 s − first 60 s) and the share of frames above the feature's own window median over (signal − 3 min, signal];
- AUC cross-year and warm → warm, trials stated;
- engine cells only if a stop or loss AUC CI excludes 0,5 in both years;
- decision fits without `wu_min`.
