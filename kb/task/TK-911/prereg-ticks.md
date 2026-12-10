## TK-911 prereg 3 — tick-based spot hypotheses SP2, SP3, SP4, SP8, SP9, SP10, SP11, SP15 and SP13 (spot level age) — definitions before any P&L of the groups

Plan rows SP2–SP4, SP8–SP11, SP13, SP15 (`docs/archive/plan/p42-hypotheses-plan-2026-12-05.md`). Same trades, money, tables and «differs» rule as PS-1184. Written before any tick feature was computed.

**Data.** Futures aggTrades = the engine's tick stores (`/data/tk901/tick-store` to 11.12.2025, `/data/p42-tk599/tick-store` from 12.12.2025; TK-904 / TK-903 runs read the same). Spot aggTrades = the TK-907 spot tick store `/data/spot/tick-store` (same `.tk` v2 format). Ticks in ms; $ = price × quantity; taker side from the buyer-maker bit. Universe = trades with the spot pair listed at signal time and spot ticks present on the needed days (else «spot no data», shown apart).

**Notation.** t_s = the signal time (`sig_ms`, ms), t_e = the entry time (`entry_ms`). L = the trade level (futures price). Basis ratio b = spot last price × mult / futures last price, mean over the 60 one-minute marks in [t_s − 60 min, t_s − 1 min] (last print of each minute on both markets); L_s = L × b (the level seen on spot, the prevailing basis removed).

**Features.**
- **SP2 who broke first.** t_F = the start of the futures' current run below L at t_s (the first futures print < L after the last futures print ≥ L before t_s); t_S = the same on spot with L_s, evaluated at t_e (spot not below L_s at t_e → «spot not broken»). Lag = t_F − t_S. Buckets: **spot first** (lag > 1 s), **together** (|lag| ≤ 1 s), **futures first** (lag < −1 s), **spot not broken**.
- **SP8 spot vs the level at the signal** = spot last price at t_s × mult / L_s − 1, in bps. Buckets: ≤ −10 bp (spot already through), −10…+10, > +10 (spot still above).
- **SP3 spot share of $ volume** = spot $ / (spot $ + futures $) over [t_s − 15 min, t_s); 60 min descriptive. Terciles.
- **SP4 basis at entry** = futures last price at t_e / (spot last price at t_e × mult) − 1, in bps. Terciles.
- **SP9 spot taker-sell imbalance** = spot taker-sell $ / spot $ over [t_s − 5 min, t_s); 1 min descriptive. Terciles.
- **SP10 large spot sell print** = a spot taker-sell aggTrade in [t_s − 15 min, t_s) with $ ≥ the p99 of the coin's spot aggTrade $ over the 24 h before t_s − 15 min. Flag vs no flag.
- **SP11 basis change** = basis (futures / spot × mult − 1, bps) at t_s minus its mean over the minute marks of [t_s − 60 min, t_s − 5 min]. Terciles (T1 = futures fell hardest relative to spot).
- **SP15 spot follow-through** (known only after the entry: an exit / lot-2 lever, descriptive): r = spot return over [t_e, t_e + 30 s] / futures return over the same 30 s (both from the last price at t_e; 10 s and 60 s descriptive). Buckets: **follows** (r ≥ 0,5), **lags** (r < 0,5), **futures flat** (|futures return| < 2 bp).
- **SP13 spot level age** (klines detector of PS-1184): among Y(25) trades, the age at t_s of the youngest matched spot level (t − born, hours). Terciles within Y(25). Touch counts: not in the dump — not checked.

**Buckets / rule.** Terciles with cut points on the pooled universe (both years, K0N), fixed by feature values only. Each bucket vs the rest of the universe; PS-1184 rule (a) / (b) unchanged. A differing bucket → ≤ 4 cells as a prereg draft in the card, not run before the report.

**Trial counter (looks):** SP2 4 + SP8 3 + SP3 3 + SP4 3 + SP9 3 + SP10 1 + SP11 3 + SP15 3 + SP13 3 = 26 buckets × 2 bases × 2 years = 104 (task total 184). Everything is «найдено на этих данных».
