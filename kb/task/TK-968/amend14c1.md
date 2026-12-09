### TK-968 amendment 14c-1 — the two thresholds of 14c as amended by the live critic's PASS, written 09.12.2026 BEFORE the read

Amends PS-1305 (14c). Source: live critic `docs/research/reviews/tk968-amend14c-prereg-critic-2026-12-09.md` @ 0fcfc33b8 (PASS with the two thresholds amended). **Who has opened `q1-path.md`: nobody; `q1-path` has not been run on `full2`.** Everything else is as in 14c.

1. **Power line (14c item 2).** «Could see» = 80 % power: A_min = 0,5 + 2,80 · SE0 (1,96 + 0,84), SE0 = sqrt((n + 1) / (12 · k · (n − k))). The 0,60 cut stays: a «no pass» of a label whose 80 % A_min exceeds 0,60 in a test year reads «проверка слепа», never «не отделяет». The 50 % line (0,5 + 1,96 · SE0) is printed beside and decides nothing.
2. **Format flag (14c item 1, «не ясно: формат»).** A 2026 format subset (n ≥ 30, ≥ 15 positives — floor unchanged) turns a pass into «не ясно: формат» only when its CI lies WHOLLY on the other side: the subset AUC CI wholly below 0,5 while the pooled 2026 AUC is above (or the reverse), or the subset paired Δ CI (path − comparison, setup-level bootstrap) wholly of the sign opposite to the pooled Δ. A point estimate on the other side with the CI crossing the line is printed «знак другой, CI пересекает — формат не проверен» and decides nothing. The format table prints the subset CIs.

Code: `tools/p42/tk968/q1path.py` (`min_visible_auc(z=2.80)`, `format_flag`), tests `test_q1path.py` (hand counts for both A_min lines, wholly-opposite vs crossing cases for the AUC and the Δ).
