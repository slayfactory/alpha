# TK-1125 retune spec v4 — critic record, fourth (short) reading (20.12.2026)

Object: `kb/task/TK-1125/retune/SPEC.md` v4 on `t3/tk1125-wick-retune-f1-check` @ 8b0ccd43c (read with `git show`), with `v4/controls.tsv` and `v4/fastcmp.tsv` @ 8b0ccd43c. Third record: `docs/research/reviews/tk1125-critic-2026-12-20-retune-spec-3.md` @ 9cb6b737a (FIX, H1 – H6, open point 4 decided). Scope: only whether the third record's items are closed. Nothing run.

Owner words: «оптимизируй будущее смотри прошлое» · «и то и это unseen» · «перетитровывай … обязательно прогоняй не по одному гиперпараметру а по много сразу тоже».

**Verdict: FIX (text, 3 lines + one step-0 count; no re-reading needed after them).** Open point 4, H1, H2, H3, H5, H6 are closed (6 of 6). Not registrable as is: § 8.3 still lists the dead «25 nearest points» threshold (contradicts § 6.3 in an immutable prereg), the control's reference value of guard (h) is not measured and its source is not named, and the step-0 gate «missing tick days per coin per month = 0» that record 3 kept before the registration is still open (§ 7 step 0).

**Scope vs owner words:** «оптимизируй будущее смотри прошлое» — the score is the worst of the three newest tune blocks, restated on the strict run; «и то и это unseen» — the check is labelled family-read, the family-unseen part is the days after 18.12 (§ 6.5 c); «по много сразу» — joint Sobol + 5⁶ blocks unchanged. Met.

**Speed first:** nothing in the three fixes adds wall; the missing-tick-days count is a reducer on the stored tick store index (seconds to minutes, модель); the long pole stays the unwritten driver / account book / reducer (§ 4.4) and the verifier LAND.

## 1. Items of the third record

| item | status | check |
|---|---|---|
| Open point 4 (K1 days) | **closed** | § 8.4 «closed by the critic's third reading»; § 6.5 (c) carries the K1 net $ per check month and the label «on months the family has read (passes 4 / 5, K1); the family-unseen check is the forward days after 18.12». |
| H1 D0 / pilot ordering | **closed** | § 5: D0 is a formula (max over 8 control parts × 3 strict blocks of the peak open notional, rounded up strictly to the next 1 000 $). Re-derived from `v4/controls.tsv`: peak max 9 000 $ (r0-ph500 Dec, W10s10-ph500 Dec) → D0 = 10 000 $. The pilot (§ 4.2 row, § 4.3, § 7 step 3) prints no money, on 2 filter points. Restated facts re-derived: Oct share median 57.26 % (43.47 – 70.68), worst block Nov 6 of 8 / Dec 2 of 8; net medians Oct 2 934.73, Nov 650.01, Dec 1 – 18 768.15 $ — all match. Fast path: 24 of 24 parts with fills, bit-equal fills, positions and money equal (`v4/fastcmp.tsv`, my awk). |
| H2 region in a crossed design | **closed** | § 6.3: «seed score» = median S over one entry point's 32 filter points, «Stage 1 therefore tests NO entry-neighbourhood plateau»; «within it» replaced by «≥ 25 of its 32 filter points are admitted». Residue → T1. |
| H3 exposure | **closed** | § 5 column «net $ per 1 000 $ of MEAN open notional», bps per fill, coins traded; § 6.1 (h) guard ≥ 0.9 × same-base control (tune blocks, pooled); § 6.5 (b) label «exposure-driven» in ≥ 4 of 6 check months. Stronger than asked (a guard, not only a label) — ours, listed as open point 15. Residue → T2. |
| H5 realised trial count | **closed** | § 6.5: N_run = 63 751 + extra ring cells actually run (≤ 64 031); pilot cells counted once in stage 1. |
| H6 18-day block | **closed** | § 6.2: per-day × 30 for all three blocks, noise ≈ 1.29 × stated, min block and «min = Dec 1 – 18» among the top 5 against the controls' 2 of 8 printed. |

Count: closed 6 of 6.

## 2. What blocks `chron.py psec add --prereg` as is

- **T1 (text).** § 8.3 «Thresholds … 25 nearest points» — the v3 threshold that § 6.3 removed. Replace by «≥ 25 of 32 filter points admitted (a seed)». In an immutable prereg two rules for one step is a fork after the look. Also § 8 header still reads «(v3)», and § 6.3 / § 6.4 say «region's values» / «stage-1 region pick» — read as «the seed's» (§ 4 line «a «region» below = the stage-2 block around a seed» covers it; optional).
- **T2 (text).** Guard (h) needs the same-base control's net $ per 1 000 $ of mean open notional; `v4/controls.tsv` has peak, not mean, open notional, so the reference is not measured. Write in § 6.1 (h): «the control's ratio is computed by the same reducer on the controls' strict tune rows before any candidate is admitted, and printed in the registration-time controls table» (or measure it now, ≈ the 21 s controls run, and put the two numbers R3 / R2 in the text).
- **T3 (count).** Step-0 gate «missing tick days per coin per month = 0» on the 6 check months and the 3 tune blocks — record 3 kept it before the registration; § 7 step 0 still says «still open». Run it, or write in the prereg what a non-zero count does (the coin-month excluded from both candidate and control, counted).

## 3. Placement (RULEBOOK § 4)

False positive: n/a — no result yet; H3's guard now blocks the size-only path on the tune months, H2's rename removes the plateau claim from stage 1.
False negative: n/a — no result yet; guard (h) at 0.9 can drop a cell whose edge per notional is slightly lower but whose capacity is real (open point 15; the label alternative stays printed).

## 4. Not checked

The code diff of 8b0ccd43c (`src/wickwalk/tape.rs` tape bound, `src/wickentry/*`) — the verifier's; the v4 `summary.json` and `wall.txt` beyond the two tsv files; whether the walker computes a time-averaged open notional at all (the § 5 column assumes it).
