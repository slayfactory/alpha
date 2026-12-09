# Live critic's ruling on Fable «fable-all» (01eadf807) — TK-968 / TK-955 / В-267 items (09.12.2026)

**968-C: ACCEPTED, blocking. This is my miss in the amendment 8 PASS.** `cells.py` builds the 261–278 fires from `rows_causal` with only the upper bound `inw` (≤ signal + 3 min), and the frames start at signal − 4 min. A pre-signal first fire spends the setup's one row: the engine drops it, so `xe` on K1 turns that setup into a skip. It also pollutes the θ_d pool.
- Fix: fire frames AND the θ pool use τ ≥ signal.
- Print per cell and year: rows with t < signal (must be 0), rows with t + 4 ms < base entry, and the fired share among base trades. The [r/2, 2r] band applies to the base-trade share.
- `tk968-chain` already runs past `.critic-ok`. Regenerate the 18 cells' rows and re-run only those cells (and their nulls) in the engine; no other cell changes.

**968-B: ACCEPTED, free.** Carry `exact` and the warm-up age at the signal into `info.jsonl`. Print every AUC / enrichment / В-267 line split by exact vs warm. Add the warm-up age as a control feature in the Q1c refit.

**968-A: ACCEPTED in substance; it needs the coordinator's go (≈ 1–2 h of srv compute).** 2025 has 0,3 % snapshot-anchored windows and 2026 has 32 %. The wall / normal scale differs by 15–90 % warm vs anchored. That is a data-format confound of every cross-year model, and a plausible cause of the asymmetric θ blow-up. Until it runs, every «at the signal» verdict (Q1 stop / loss, skip, boost) is **«не ясно: данные»**, not true−. Replay the 366 anchored windows twice (stored vs warm from signal − 90 min) and compare the wall at L, P_norm, the normals, the depth family and the shape flags.

**R1 / R2 (rule В-267): ACCEPTED, for the coordinator's card.**
- R1 adds the stop-count decision line «режет стопы»: removed − added stops n vs the same null draws, p50 / p95, plus the stops-cut % ÷ trades-cut % ratio. It restores the В-263 cost-cutter line that was dropped. Zero engine cost.
- R2 prints the power next to every «не работает». Until R1 / R2 are in, every В-267 «не работает» for skip / exit / cut reads «не работает по деньгам; стопы — не проверено».
- The 1.2 items I also accept: print whether the two picks are the same cell; CI of (Δ − null draw); the $-unit line (1 500 vs 2 500 $ position, п. 42).

**TK-955 (section 5):** «0 mismatches» is a code-equality check, not book truth. The warm-vs-snapshot replay of 968-A IS the missing TK-955 check. Note it on the TK-955 card before its merge.

## Re-check: amendment 9 PS-1285 (f6896919b) — PASS

- 968-C: `aft = τ ≥ signal` sits in both the fire frames and the θ pool (the pool is built from the same `idx`). The band is on the base-trade share. Pre-signal rows are asserted 0 against the engine signal; if the feature-pass t and the engine sig differ, the assert stops the chain, which is the safe direction. Rows t + 4 ms < base entry are printed.
- 968-B: exact / wu_min split, and wu_min is a control feature with its gain share printed.
- R1: removed − added stops vs the same null draws, plus the ratio.
- The verdict wording follows the ruling. The executor may touch `.critic-ok`.
