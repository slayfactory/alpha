## TK-911 prereg 2 — klines-only spot hypotheses SP12, SP14, SP16, SP17, SP18 — definitions before any P&L of the groups

Coordinator 06.12 (owner asked for more spot hypotheses; plan rows SP8–SP18 in `docs/archive/plan/p42-hypotheses-plan-2026-12-05.md`). Same trades, money, tables and «differs» rule as PS-1184. Written before any P&L split by these features was computed.

**Universe.** Trades whose spot pair is listed at signal time and whose spot cache has a bar in the 24 h before the signal minute t (PS-1184 groups Y ∪ N); SP17 — all listed trades. Spot bars = the PS-1184 spot store (TK-907 klines); futures bars = the trade window's minute cache (the TK-908 caches). Only minutes < t (closed before the signal) are used, except SP14 «after».

**Features at t.**
- **SP12 perp dominance** = futures quote $ volume / spot quote $ volume over [t − 1440, t) min (spot quote volume in USDT, no price multiplier needed).
- **SP16 spot turnover** = spot quote $ volume over [t − 1440, t).
- **SP18a spot day return** = spot close(t − 1) / spot close(t − 1441) − 1; **SP18b distance to the spot 7-day low** = spot close(t − 1) / min spot low over [t − 10 080, t) − 1.
- **SP14 spot confirmation.** Basis-adjusted level on spot: L_s = L × b, b = mean over the closed minutes [t − 60, t) of spot close × mult / futures close (the prevailing spot/futures ratio). **SP14 before** = spot close(t − 1) × mult < L_s (spot already closed below the level before the signal). **SP14 after** = the spot minute of the entry (e_min) closes below L_s (descriptive only: known one minute after entry — an «entry delay» cell, not an entry filter).
- **SP17 fresh spot listing** = the first day of the pair in the TK-907 S3 listing is ≤ 30 d (**SP17-30**) / ≤ 90 d (**SP17-90**) before the signal day and later than 12.12.2024 (pairs present on 12.12.2024 are «old»). Delisting notices: no data in hand — not checked.

**Buckets.** SP12, SP16, SP18a, SP18b: terciles T1 / T2 / T3 by cut points computed on the pooled universe (both years, K0N trades) — fixed by the feature values only, before any P&L. Each tercile is compared with the other two. SP14 before / after, SP17-30 / -90: flag vs no flag.

**Rule.** PS-1184 «differs» (a) / (b), unchanged, per bucket vs the rest of the universe (both years on K0N, same sign on K5N, ≥ 30 trades in the smaller group per year). A differing bucket → ≤ 4 cells drafted as a prereg in the card, not run before the report.

**Trial counter (looks):** SP12 3 + SP16 3 + SP18 6 + SP14 2 + SP17 2 = 16 buckets × 2 bases × 2 years = 64 (task total with PS-1184: 80). Everything is «найдено на этих данных».
