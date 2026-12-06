### TK-904 prereg (addendum to PS-1178): lever P5 on 2025 — written before any 2025 P5 number (and before any 2025 matrix number)

Coordinator 06.12: В-259 gained lever P5 (TK-905, PS-1179, verdict L-759); add it to the 2025 confirmation as a separate prereg section.

**P5 frozen exactly as PS-1179** (thresholds = the K5N A1 quintile edges of 2026, the same on all 4 bases): size ×1,5 when p60 < −25,78 bp, ×0,5 when −5,86 ≤ p60 < −0,22 bp, ×1 otherwise; undefined p60 → ×1. p60 = mean Binance `premiumIndexKlines` 1m close over the 60 closed minutes ending at the last minute closed before the signal (≥ 40 present), bp — `tools/p42/tk905/prem.py` unchanged. Budget-neutral factor frozen from 2026 A1 (TK-905 `matrix-h14.md`): K0 1,0000 · K0N 1,0042 · K5 0,9977 · K5N 1,0000 (not recomputed on 2025).

**Data.** Premium 1m daily zips (data.binance.vision, sha256 = .CHECKSUM, `tools/p42/tk905/fetch.sh`) only for the coin-days the 2025 trades need (signal day and the day of signal − 61 min), union of the 4 bases + w2 30 cells; deleted after the feature file is written (В-258).

**Read rule** = PS-1178 lever rule: «подтверждено» iff ΔΣ 2025 vs the 2025 base > 0, Σ 2025 > 0, Sharpe 2025 ≥ 0,5 × the 2026 P5 Sharpe of that base (K0 2,46 · K0N 2,93 · K5 3,46 · K5N 3,88), dd 2025 ≤ 1,5 × the 2026 P5 dd (K0 145,4 · K0N 134,3 · K5 111,1 · K5N 82,4 $); base readable only with ≥ 100 trades. Shown: the same metrics as the other levers, ×1,5 / ×0,5 counts and the p60 coverage on 2025.

**Weak points known before.** P5's 2026 A1 gain rested on two stops in the ×0,5 band (TK-905); the band was picked after both 2026 halves were seen. 2025 is the first data where P5 was not looked at.
