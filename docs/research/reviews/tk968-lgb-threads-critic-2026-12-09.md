# Live critic — TK-968 LightGBM thread count (a7634c03d), 09.12.2026 — PASS

`lib968.fit`: 1 thread below 200k rows (`TK968_LGB_THREADS` overrides), frame-level fits 4 threads (was 6).

- The trade / setup level is proven: eqgate on full2, Q1c sig · stop · N, both cross-year fits, 6 vs 1 thread: max |Δp| 0, max |Δθ| 0, NaN pattern equal (`/data/tk968/eqgate.log`). The fit time falls from 269 s to 1.1 s. One thread is also the deterministic case.
- The frame level (6 → 4) is not proven. Multithreaded LightGBM sums histograms in a thread-dependent order, which can move a split in rare cases. This does not block: chain q1 is restarted, so every D9 model and read comes from one run under one setting.
  - Required before the report: no stored 6-thread artifact (θ, fires, scores of the pre-D9 runs) is mixed into a D9 table. Any pre-D9 number quoted beside a D9 number is labelled «pre-D9».
  - Optional: run eqgate on one frame-level fit, 6 vs 4, in the background; if it is not identical, state it in the card.
