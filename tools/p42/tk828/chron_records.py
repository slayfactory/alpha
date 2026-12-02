#!/usr/bin/env python3
"""TK-828: texts of the chronicle result records (one per finding). Writes <dir>/NN.title, NN.body, NN.links; the records are added by a shell loop:
  for t in <dir>/*.title; do b=${t%.title}; python tools/chron.py add --kind result --task TK-828 --project П-42 --same-data --title "$(cat $t)" --body-file $b.body $(cat $b.links); done"""
import io
import os
import sys

R = [
    ("TK-828 / PS-1139 T1 + PS-1140 T1c: planted effects of 0,5 / 1 / 2 / 8 × the base's Σ in the unchanged TK-671 pipeline — missed in 6 of 6 runs; «Не добавляет» of TK-671 = «the check is blind»",
     "Short side, table and scripts of TK-671 unchanged (tk671_fit.py sha 8326527e…, tk671_report.py sha 9fa2fe71…), verdict by the work's own rule (§9 PS-948, Holm m = 6). "
     "T1 (group 11,4 % of rows, oracle gain +74,8 / +149,6 / +299,3 $): 0 of 9 cells «Добавляет», best p 0,088 against the step 0,0083. "
     "T1c (group 1,13 % of rows, oracle gain +149,6 / +299,3 / +1 197,1 $): 0 of 9 cells; at 8 × the model found the group (AUC 0,802, 60,9 % of the group above θ = 0), ΔΣ against the base +617 / +784 / +335 $, "
     "p 0,082 / 0,0099 / 0,077 against the steps 0,0125 / 0,0083 / 0,0100 — failed condition: Holm. The MDE of the six primary cells of TK-671 is 641–2 459 $ at a base Σ of 149,64–186,57 $ (3,4–13,2 ×). "
     "CTL_SENTENCE Limits: one side, one group per test, one fit per size; the T1c group has no rows before August. Tables t1_cells, t1_recall, t1_plant of srv /data/p42-tk828/tk828.sqlite.",
     ["PS-1139", "PS-1140", "L-280"]),
    ("TK-828: TK-671 — Σ of a model line is one draw of the fit: a label shift of 0,047–0,187 $ on 11,4 % of rows moved short θ = 0,3 from +228,7 $ to −98,2 / +430,3 / +595,1 $",
     "Three refits of the unchanged pipeline on the tables of T1 (PS-1139); the planted rows were 0,4–0,8 % of the rows selected at θ = 0,3, so the move is not the plant being traded. "
     "In T1c at 1 × and 2 × (planted rows ≤ 0,2 % of the selected) the three short lines moved by −55…+156 $. The bootstrap SD of the cell (384 $) is conditional on one fit and does not contain this spread. "
     "CTL_SENTENCE Not run: a refit of the unchanged table with another seed.",
     ["PS-1139", "L-280"]),
    ("TK-828 / PS-1139 T3: the TK-671 score carries information out of sample — daily rank correlation +0,0160 long (t 3,59), +0,0168 short (t 3,30), 105 days; the top decile still loses",
     "Ready predictions of TK-671, no fit. Daily Spearman correlation of s_hat with y_net: long +0,0160 (SD 0,0458, p 0,0003), short +0,0168 (SD 0,0521, p 0,0010); both pass Holm (m = 6); the test could see ≥ 0,0125 / 0,0142. "
     "Top decile of the score within a day minus the day's mean: +0,126 $ (t 2,56) long, +0,183 $ (t 3,69) short per row, at a day mean of −0,35…−0,98 $ per row. "
     "The work's own null model: 5 of 6 lines above the 99th percentile of 2 000 random sets. The words «шум» / «нет сигнала» about this model do not hold; no money follows from it. "
     "Limit: t by days treats days as independent, 4 models per side. Tables ic, top_decile.",
     ["PS-1139", "L-280"]),
    ("TK-828 / PS-1139 T4 + T5: TK-671 — the regressor is worse than a constant by its own loss in 3 of 4 months on each side; the share of short rows above θ fell × 13 and × 32 from August to October",
     "T4: RMSE of s_hat against the constant «mean y_net of the month's training rows», Aug–13 Nov: worse by 0,0021–0,0340 $ in 3 of 4 months on each side, better by 0,0010 $ in September; "
     "N* = 100 is the lower bound of the grid {100, 200, 400, 800} (RMSE on 22–30.07: 5,2287 → 5,2540 long, 2,9487 → 2,9938 short), a constant was not in the comparison (tk671_fit.py:34, :383-384). "
     "T5: share of short rows with s_hat ≥ θ: 5,17 % → 1,47 % (θ 0), 1,84 % → 0,14 % (θ 0,3), 0,70 % → 0,02 % (θ 0,6) from August to October; long: no fall (× 0,7–1,1), November 11,29 % at θ 0. "
     "θ is absolute in $ (tk671_report.py:64). Limit: T4 has no interval. Tables t4_rmse, t5_theta.",
     ["PS-1139", "L-280"]),
    ("TK-828 / PS-1141 T6: the TK-671 score inside the base's own rows — not seen (687 long, 1 696 short rows); «adds to the base» was tested by no work",
     "Labeled evaluation rows with meta_base_pass = 1, ready score s_hat. Rank correlation with y_net within a month: long +0,002 [−0,127; +0,127], p 0,974; short −0,032 [−0,100; +0,031], p 0,334. "
     "Upper half minus lower half by the score: +0,10 $ [−1,70; +1,52] long, +0,26 $ [−0,46; +0,97] short per row, at a base mean of 0,47 / 0,34 $ per row. "
     "The cells of TK-671 and TK-672 trade the model's rows INSTEAD of the base (tk671_report.py:582-590). Deviation: 2 000 resamples (PS-1141 says 20 000). Table t6.",
     ["PS-1141", "L-280"]),
    ("TK-828 / PS-1139 T2: TK-671 placebo — in money finds nothing (2 non-void cells, Σ −355,2 / −49,7 $; 4 of 6 cells void); in rank the long placebo score has a NEGATIVE correlation with real labels (−0,0181, p 0,0087)",
     "Ready placebo of TK-671 (y_net permuted within a UTC day among training rows; October and 01–13.11), not rerun (Gate 0). Money: no placebo line above the base; at θ 0,3 and 0,6 the placebo selects 0–26 rows, so 4 of 6 cells (0–6 trades) test nothing. "
     "Rank, 44 days: long −0,0181 (t −2,63, p 0,0087, below the Holm step 0,0125) = «finds» by the rule of PS-1139; short −0,0108 (t −0,83) = within noise. "
     "A leak of labels by code line is not shown: a leak gives a positive sign. Guess, not tested: the permutation keeps each day's mean label (tk671_fit.py:364-375), so the placebo is not a null for features that mark the day. "
     "Limit: 2 placebo models, one permutation each. Table ic.",
     ["PS-1139", "L-280"]),
    ("TK-828: TK-671 / TK-672 models were never refit after the f12 timeframe fix — 10 feature columns were wrong in 55,4 % (long) / 57,4 % (short) of rows; their weight in the regressors 0,1–4,4 %",
     "Tables /data/p42-tk671/data/{long,short}.parquet were replaced on 24.11 03:52 (TK-699); predictions are dated 21.11 15:22; the fit refuses a changed table (sha256 check, tk671_fit.py:460-461) and no second fit directory exists. "
     "Rows with at least one of the 10 columns changed: 55,37 % of 780 096 (long), 57,43 % of 691 163 (short). Share of the 10 columns in PredictionValuesChange of the regressors: 0,1–1,1 % (August), 3,6–4,4 % (November). "
     "L-407 / L-409 label the records «до исправления ТФ» and state that the models were not recounted.",
     ["L-407", "L-409", "TK-699"]),
    ("TK-828: TK-672 — the sign classifier as a replacement of the base is worse than the base in 6 of 6 cells unadjusted, in 2 of 6 after Holm; «adds to the base» not tested; N* on the grid bound in 3 of 4 fits",
     "Ready tables of TK-672 (the data directory /data/p42-tk672 is gone — not rerun). ΔΣ −137…−629 $, SD 69–220 $; 95 % upper bounds −2…−197 $ (6 of 6 below 0); with the Holm quantile for m = 6 only CatBoost short K2 (−70 $) and LightGBM long K1 (−48 $) stay below 0. "
     "MDE 207–634 $ = 1,4–3,4 × the base's Σ. Target y_pos = [y_net > 0] with balanced weights: out-of-sample AUC 0,586–0,613 (long, 4 months × 2 libraries), R:R of the selected trades 0,37–0,50 against 1,31 / 2,92 of the base. "
     "N*: CatBoost 200 = upper bound on both sides (AUC 0,5902 → 0,5922 long, 0,5930 → 0,5999 short), LightGBM long 25 = lower bound.",
     ["L-284", "PS-1139"]),
    ("TK-828: older boosting works by code — TK-598 confirmed backward in time and chose trees on the scored block; TK-610 long = 10 trees and 2 trades; TK-653 trained on 94–383 trades, 10–22 trees in 4 of 7 models",
     "Read from scripts and ready json, no rerun. TK-598: training Sep–Nov, reading Jul–Aug (tk598_lib.py:26, tk598_read.py:36-37); early stopping and the grid cell on the validation block that is then scored (tk598_fit.py:152-154, :218); "
     "11 targets × 2 sides through an OOF gate without correction; the control natr_bp beat the model in OOF (0,3636 against 0,3088 $ per trade). "
     "TK-610: long model 10 iterations = the lower bound (tk610_fit.py:141), August long 2 trades of 131; short Δ −0,435 $ [−1,327; +0,879], MDE 2,18–2,79 $ per trade. "
     "TK-653: 94–383 long / 80–296 short training rows — trades of the cell only; iterations 446 / 10 / 13 / 22 and 10 / 22 / 186; MDE 2,10 / 1,47 $ per trade = 3,5 / 2,4 × the base's mean per trade. "
     "TK-592: 160–240 uncorrected comparisons, tercile borders from in-sample predictions (tk592_tree.py:199-201). TK-594: feature time ≤ signal time by code. TK-685: noise by rows, 20 null models, no purge between the halves. "
     "Missing files: tk610_lib.py, the fit script of TK-653, artifacts of TK-592.",
     ["L-96", "L-247", "L-104"]),
    ("TK-828: registry of 13 statements about boosting models — proven as worded 4, proven only as a replacement 1, not proven 5, showcase 3; the literal «статистически невозможно» is in no record, card, report or handoff line",
     "Statuses and ready replacements — card kb/task/TK-828.md, section «Statements». Not proven: L-96 / L-139 (TK-598), L-223 (TK-600: long T1 passed Holm, +0,197 $ per trade, stopped by the block rule), L-247 (TK-653), L-280 (TK-671), L-284 «направление … закрыто». "
     "Showcase (no number of its own): p42-rehigh-2026-11-22.md:113, p42-hypotheses-bank.md:76 and :144, coord-handoff-2026-11.md:73 (told to the owner 30.11: «модели проиграли правилам; причины — постановка «иголка», разметка старым движком, издержки» — none of the three causes was measured). "
     "Search for the literal and its equivalents: whole repository and chron.py find — 0 hits outside the owner's words (В-244). The text of the coordinator's chat answer of 30.11 is not in the repository.",
     ["В-244", "L-284", "L-280"]),
]

d, ctl = sys.argv[1], (sys.argv[2] if len(sys.argv) > 2 else "")
os.makedirs(d, exist_ok=True)
for i, (title, body, links) in enumerate(R, start=1):
    for ext, txt in (("title", title), ("body", body.replace("CTL_SENTENCE ", ctl + " " if ctl else "")), ("links", " ".join("--link " + x for x in ["TK-828"] + links))):
        io.open(os.path.join(d, "%02d.%s" % (i, ext)), "w", encoding="utf-8", newline="\n").write(txt)
print(len(R), "records")
