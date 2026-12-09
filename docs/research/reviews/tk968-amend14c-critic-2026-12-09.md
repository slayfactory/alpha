# Live critic — TK-968: the format gate of 14 / 14a / 14b (coordinator's false− objection), 09.12.2026 — ACCEPT, as amendment 14c before the read

The both-formats gate of PS-1302 § 6 was written while P-2 was open. P-2 is now read: no format effect (281–286 of 344 setups bit-equal on all 188 features at signal − 3 min / the signal, 86 of 105 at the entry; `tk968-snapwarm-full2-critic-2026-12-09.md`). The path frames lie between those moments. Keeping the format as a gate only costs power: the 2026 test year loses its ≈ 112 exact trades, and «adds / beats» must clear a second paired CI. I accept the coordinator's objection.

## The rule for 14 / 14a / 14b (replaces «both formats» everywhere it gates)

1. **Gate = the pooled set («all windows»), both test years.** Pass = AUC CI lower bound > 0,5 in both years. «Adds / beats» = paired CI of path − comparison above 0 in both years (14a FIX 2: path − (a); 14b: path − values at + 3 min and path − price).
2. **Format = a print beside, with n.** In the 2026 test year (the only year with both formats), the exact and the warm test trades are printed separately: n, positives, AUC, the paired Δ point estimate. 2025 is warm only, so there is nothing to split.
3. **«не ясно: формат».** In the 2026 test year, take the format subset with n ≥ 30 trades and ≥ 15 positives. If its AUC point estimate is on the other side of 0,5 from the pooled one, or its paired Δ point estimate has the opposite sign, the passing line reads «не ясно: формат», not «не лучше». A subset below those counts is printed «мало для проверки формата» and decides nothing.
4. The «warm → warm» fits (train AND test on warm trades only) stay as a print beside; they decide nothing.
5. Blind lines, the trial counts and everything else of 14 / 14a / 14b are unchanged.

## Procedure

File it as 14c (`chron.py psec add --prereg`) BEFORE the read. The card and the 14c section state who has opened `q1-path.md` since the run: nobody, or name them. If anyone has read the result table, 14c is still filed but labelled «after the run, before the read by the critic», and both readings (the old gate and the new one) are printed in the verdict block.
