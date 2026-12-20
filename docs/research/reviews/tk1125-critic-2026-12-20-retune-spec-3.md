# TK-1125 retune spec v3 — critic record, third reading (20.12.2026)

Object: `kb/task/TK-1125/retune/SPEC.md` v3 on `t3/tk1125-wick-retune-f1-check` @ 021f649bc (read with `git show`). Second record: `docs/research/reviews/tk1125-critic-2026-12-20-retune-spec-2.md` @ ceb8e9def (FIX, G1 – G9; F2 / F4 / F6 / F8 open values). Also read @ 021f649bc: `kb/task/TK-1125/retune/v3/oct-share-and-peaks.tsv`, `v3/counts.tsv`, `v3/hyp-ids.md`, `v3/README.md`. Nothing run.

Owner words: «оптимизируй будущее смотри прошлое» · «и то и это unseen» · «перетитровывай, добавляй шагов, обязательно прогоняй не по одному гиперпараметру а по много сразу тоже» · «декабрь по вчера» · «МЕСЯЦ а не рандомный набор дат или не 30 ДНЕЙ».

**Verdict: FIX (text only, no new measurement).** G1 – G9 and F2 / F4 / F6 / F8 are all done (13 of 13). Re-derived from the stored files: Oct share median 57.5 % (8 values 43.7 – 71.0, median of 57.2 and 57.8), the worst block Nov in 6 of 8 parts and Dec 1 – 18 in 2, the peak 9 000 $ (phase +500, both bases, Dec 1 – 18), check windows 6 274 → 5 802 (−472), tune 1 517 + 1 636 + 1 029 = 4 182, trial count 16 384 + 492 + 46 875 = 63 751, + 4 190 = 67 941 — all match. Three new items (H1 – H3) must be in the text before the registration; H4 – H6 are labels. The coordinator checks H1 – H6 against the text; no fourth full reading is needed.

**Scope vs owner words:** «оптимизируй будущее смотри прошлое» — met: tune = the newest 79 days, check = Feb – Jul, the score is the worst tune block, so October (57.5 % of the mean) no longer drives the pick. «декабрь по вчера» — 18.12, the last strict context; 19.12 would need a new build, the spec says so (one day short of «по вчера», stated, ours). «МЕСЯЦ» — calendar months throughout, Dec 1 – 18 named with its days. «по много сразу … тоже» — joint Sobol 512 × 32, stage 2 5⁶, plus 492 profile cells. «и то и это unseen» — true for the 20 parameters, not for the family (passes 4 / 5 and K1 read the check months): labelled, see § 2.

**Speed first:** the run is modelled at ≤ 2.7 h at 8 threads (модель; T3 column is an upper bound at 2.63 vs 2.28 A-units); the long pole stays the unwritten driver / account book / reducer (§ 4.4 items 2 – 4) and the verifier LAND. H1's fix (controls on three strict blocks) costs ≈ 8 parts × 3 blocks × 0.87 s per cell-part of the fast path ≈ 21 s (модель on the measured 0.87 s), nothing else adds wall.

## 1. G1 – G9, F2 / F4 / F6 / F8

| item | status | note |
|---|---|---|
| G1 tune set fixed | **done** | T3 = Oct 1 – 31 + Nov 1 – 30 + Dec 1 – 18 (79 days); 18.12 everywhere (§ 3, § 6.1 b, § 6.4); Oct one calendar month from the one strict build; Sep 14 – 30 in neither set; reserve named. |
| G2 one strict window rule | **done** (измерено) | one build `out-c18-v2`, 13 cuts, per-month stored → strict table; the Python exporter not used; the A / B strict build set-equal to it for Dec 2025 – Oct 2026. Residue: the control's Oct / Nov 1 – 13 numbers (G4 share, D0 peaks) are from the stored rule — H1. |
| G3 base kind | **done** | B0 axis (2 levels), E1 / E2 / E4 inert on R3, canonicalised; ONE base per candidate; like with like in § 6.5 (b); D0 = max over the 8 parts; counts restated. R3 / R2 cell cost не посчитано (pilot). |
| G4 October in the score | **done** | measured 57.5 % (re-derived); S = median over phases of the min over blocks − ½ phase range; mean printed beside; weaker-regime facts stated. |
| G5 multiple testing in labels | **done** | (a) label; (b) LOMO bar «no gain out of month»; (c) no tune number without LOMO drop + calibration top decile; (d) rings in plateau order, cap 280. Text slip: the label count must be the realised count with the extra rings (≤ 64 031), not a fixed 63 751 — H5. |
| G6 metrics | **done** | DD $, R:R, best month and the sum without it, recovery, перехай across the 6 check months. |
| G7 netting | **done** | `how` = 21 share and net $ share per cell, ties counted, > 10 % marked; step 8 reports it. |
| G8 D0 rounding | **done** | next 1 000 $ strictly above the peak → 10 000 $; leverage printed for check months. |
| G9 stale row | **done** | the month-C row says the base was walked and read; tune months. |
| F2 one D0 | **done** | value 10 000 $; the ordering — § 2 below (H1). |
| F4 leave-one-month-out | **done** | blocks Oct, Nov, Dec 1 – 18; bar before the look. |
| F6 three step-0 counts | **done** (измерено) | pass-5 per check month (4 of 6 positive), K1 days (179 of 181), tape vs listed (532 – 550 of 625 – 652). Still open: missing tick days per coin per month (must be 0) — a gate before the registration (step 0), kept. |
| F8 hypothesis ids | **done** | H-454 … H-464 listed with the bearing number named (fills skipped / sized up per check month under the carried cell); other family results to get bank rows at the registration. |

Count: done 13 of 13; 0 not done.

## 2. Open point 4 and the D0 ordering — decisions

**Open point 4 (K1 days) — keep the six months, with the label (decision).** Reason: (i) K1 is an older-ladder paper trade on every stored armed window of 22.12.2025 – 13.11.2026, so it covers 179 of 181 check days and also the whole reserve; the drop rule empties the check AND the reserve, leaving only the days after 18.12 — the rule is disproportionate to what K1 did (it chose no parameter of the base, as the spec states; not verified by me row by row). (ii) The check is already labelled «clean for the 20 parameters, not for the family» (pass 4 / 5); K1 is one more family reader of the same kind, not a new kind of leak. Conditions (text, H4): print beside every check month the K1 net $ and fills of that month (a reducer on `/data/tk1125/wick-k1/run.npz`, as pass-5 is printed), so a reader sees whether the check is good where K1 was good; the label (c) «potential seen» reads «on months the family has read (passes 4 / 5, K1); the family-unseen check is the forward days after 18.12» — it cannot close «и то и это unseen» for the idea.

**D0 ordering (the pilot re-measures the control before D0 is frozen) — safe on three conditions, not as written (H1).** Why it can be safe: D0 is one number applied to every cell, so S ranks are unchanged by it except through admission (e) (peak ≤ D0) and the absolute rung of § 6.5 (c); setting it from the controls' tune-month peaks reads no check month and no candidate. Why not as written: (a) the pilot is «300 stage-1 cells, 1 filter point, **Nov**, 4 phases» (§ 4.2), yet the numbers to re-measure are **October** and Nov 1 – 13 (§ 3, § 8.13) — a November-only pilot cannot re-measure October; (b) the pilot runs before the registration (§ 7 steps 3 → 4) and as written prints 300 non-control cells on a tune month: candidate money seen before the rule is frozen. Fix: (1) write D0 as a **formula** now — «the max over the 8 control parts and the 3 strict tune blocks of the peak open notional, rounded to the next 1 000 $ strictly above» — so the pilot fills a number, it does not choose one; (2) the controls (8 parts) are run on **all three** strict blocks (Oct, Nov, Dec 1 – 18), ≈ 21 s (модель), and their G4 share and worst block are restated from the strict run; (3) the pilot prints only wall, RSS, distinct fill-set share and the R3 / R2 cost for the 300 cells — no money, S or admission of a non-control cell before the registration (or register first and count the pilot cells in stage 1). The pilot should also run ≥ 2 filter points of the 32, because the distinct share and the filter-point loop are what it prices.

## 3. What can still make a winning cell an artefact

**H1 — D0 / pilot ordering (blocker, text).** § 2 above.

**H2 — the region score in a crossed design measures robustness over the filters at ONE entry point, not an entry neighbourhood (major, text).** Region = the 25 Chebyshev-nearest stage-1 points over 20 normalised axes. In the 512 × 32 cross, an entry point's 31 sister cells differ only on the 5 filter axes (typical Chebyshev gap ≈ 32^(−1/5) ≈ 0.5 of the range, модель), while the nearest other entry point differs on 15 axes (≈ 512^(−1/15) ≈ 0.66, модель): the 25 nearest are mostly the same entry point across filter points. So «region» = the median over filters of one entry point, and the top ≤ 3 regions are the best-of-512 entry points — a peak on the entry axes, not a plateau. Stage 2's 729 block and the ring do test the plateau afterwards, so this is not a leak, but the text calls it a plateau screen. Fix: compute the region distance on the six sensitivity-selected axes (B0 must match; on an R3 point E1 / E2 / E4 excluded), or state plainly that stage-1 regions are «entry points robust over the filter sample» and the plateau test starts at stage 2. Also define «within it» in «≥ 25 admitted points lie within it» (a radius).

**H3 — a winner by exposure, not by edge (major, text).** S is % of a fixed D0; admission (e) caps the peak at 10 000 $ while the control peaks at 4 500 – 9 000 $. A cell that opens more lots inside the cap (topn 30 – 60, no cap, wide ladders, re-entry) earns more % of D0 with the same per-fill edge — the size-levers result already showed this as a proportional change (`-rwF` 118 – 124 % money at 1.30 – 1.34 × exposure). § 6.5 (b) «beats the live control» then can pass on size alone. Fix: print beside every carried cell and control the net $ per 1 000 $ of mean open notional (and net bps per fill); label a carried cell «exposure-driven» if that ratio is ≤ the same-base control's in ≥ 4 of 6 check months — a label, not an exclusion. The same applies to the survivor bias (F6 iii): a cell with a larger topN reaches deeper into a universe that is a lower bound of the listed coins, so print the coins traded per check month for each carried cell beside the control's.

**H4 — K1 label and value (text).** § 2 above.

**H5 — the label's trial count (text).** «selected from 63 751 tune cells» must be the realised count including any extra rings (≤ 64 031) and the pilot cells if they are scored.

**H6 — the worst-block score on an 18-day block (label).** Dec 1 – 18 is scaled × 30 / 18; its per-30-day value has ≈ √(30 / 18) ≈ 1.29 × the spread of a 30-day block (модель, i.i.d. days), so the min will land on December more often by noise and the selection is partly a fit to 18 days. LOMO (leave Dec out) measures it; print per carried cell which block was its min, and the counts of «min = Dec» among the top 5 against the control's (2 of 8).

No look-ahead found in the text: windows from one strict build, D0 from tune months only, the selection rule and the check months fixed before the look, the controls first.

## 4. Placement (RULEBOOK § 4)

False positive: n/a — no result yet; the paths that could lift a check number without an edge are named: H3 (exposure inside the D0 cap, survivor depth) and H2 (a best-of-512 entry point called a plateau); the per-notional return column and the six-axis region distance are the counts that size them.
False negative: n/a — no result yet; H6 can drop a cell that is good on Oct + Nov and unlucky on 18 December days; the «min = Dec» count and the LOMO drop show it.

Direction (В-282): the design is ready after H1 – H3 in the text; the strongest evidence it can give is (b) on the same base plus the per-notional column; the family-unseen evidence remains the forward days after 18.12 (a new strict build per day) — the next step after this run.

## 5. What was not checked

The `v3/cal/` per-part tables row by row (only the summary tsv); whether K1 or pass 4 / 5 set any value of the base ladder (the spec's claim «chose no parameter»); the causality of the hour-rank file `watch-c18` used by the selector on the check months; the R3 / R2 cell cost; the wall numbers (re-derived, not measured); missing tick days (still open in step 0).
