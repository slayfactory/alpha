# Live critic — TK-968 amendment 14c PS-1305 (prereg @ 7a7c1725b), 09.12.2026 — PASS with the two thresholds amended

Everything ruled in `tk968-amend14c-critic-2026-12-09.md` and `tk968-fable-block-adjudication-2026-12-09.md` is in as ruled (pooled gate, format print, warm → warm print, power line, month-blocked print, search table with 200 shuffles, the 4e note, the label «rem», lot 2 cancel dropped, the reach line, base rates). Nobody has opened `q1-path.md`: recorded.

## Threshold 1 — power line: 80 % power, not 50 %

A_min = 0,5 + 1,96 · SE0 is the AUC whose point estimate would just reach significance: the rule sees it only half of the time. «Could see» means 80 % power: **A_min = 0,5 + 2,80 · SE0** (1,96 + 0,84). The 0,60 cut stays: a «no pass» reads «проверка слепа» when A_min > 0,60 in a test year. Rough numbers (Hanley–McNeil): stops 25 of 255 → 0,67 (blind); loss ≈ 100 of 300 → 0,60 (borderline); 14b survivors loss ≈ 50 of 100 → 0,66 (blind). Print A_min at both 50 % and 80 % beside; the 80 % one decides the wording.

## Threshold 2 — format flag: opposite AND outside its CI

A point estimate on the other side of 0,5 in a subset of 30 trades with 15 positives happens by noise about one time in six when the pooled AUC is 0,60. That would turn the format flag into the false− the coordinator objected to, and P-2 has closed the format question. **The flag fires only when the subset's CI lies wholly on the other side**: the AUC CI wholly below 0,5 while the pooled one is above (or the reverse), or the paired Δ CI wholly of the opposite sign. A point estimate on the other side with its CI crossing the line is printed «знак другой, CI пересекает — формат не проверен» and decides nothing. The n ≥ 30 and ≥ 15 positives floor stays.

## Accepted as written

The price print (`TK968_Q1_PASS=price`, `q/q1-price.md`), with an e180 fit made like e60: print only, not a trial.

Both thresholds go into 14c as a short addendum (`chron.py psec add --prereg`) before the run; then run 14 / 14a / 14b / 14c on full2 without another critic round. The read comes to me first.
