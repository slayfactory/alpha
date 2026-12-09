# Live critic — TK-968 batch B R4 gate (`batchB-r4-gate.txt` @ 38c5f7c29), 09.12.2026 — «no» confirmed; `.go-cellsB` is NOT touched

R4 (my ruling on the Fable re-validation): batch B goes to the engine only if the park's precision beats SR at equal counts on the live-state frames in BOTH years, on the raw margin.

- 2026, N = 83: the park is below SR in all three sets, T 7,2 % [2,4; 13,3], N 13,3 % [6,0; 20,5], A 18,1 % [10,8; 26,5] against SR 26,5 % [16,9; 36,1]; for T and N the CIs do not overlap SR's point. Not a power problem: the park is worse.
- 2025, N = 11: «мало», no read; it cannot rescue a failed 2026.
- Ties: 2 of 288 reads crossed the asked count, both ≤ 10 % (read in full); no saturation, so U1 (c) does not run.
- False− check: the park's frame AUC is high (0,75–0,93) yet its top-of-list precision is low. The AUC is carried by easy frames far from any eat; the R4 question is the top of the list, where the bot acts. The comparator is the simple sell-pressure rule picked on the training year: fair.

Verdict line as the R4 ruling wrote it: «не проверено движком: парк не предсказывает съедание лучше простого правила», with the not-checked list (eat-model entry 61…66, SR entry 71…79, causal eat entry 261…290, stall exit 81…89) and the earlier engine tests of entry at the eat (TK-950 0 of 96, TK-951, TK-953 0 of 48).

Chain B: no `eng2b`. The executor stops its own unit `tk968-chainB` (`systemctl stop`, not by name) instead of waiting on `.go-cellsB`.
