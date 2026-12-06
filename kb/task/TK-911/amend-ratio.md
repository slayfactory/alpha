## TK-911 amendment to PS-1185 — spot / futures $ volume ratio at three horizons (owner, first priority; before any P&L of these groups)

Owner 06.12 (via the coordinator, verbatim): «глянь еще гипотезу соотношение объёма спот фьюч».

- **SP12 (replaces the 24-h futures / spot ratio):** R_h = spot quote $ volume / futures quote $ volume of the coin over the closed minutes [t − h, t), t = the signal minute, h ∈ {7 d, 24 h, 15 min}: **sp12_7d, sp12_24h, sp12_15m** (1-min klines of both markets; spot = the PS-1184 spot store, futures = the trade window cache; minutes before the window start count as missing — the 7-d horizon is within the 14–20 d warm-up of every window). Universe = PS-1184 Y ∪ N (pair listed, spot bars present). R undefined when futures volume = 0.
- **Buckets:** terciles T1 (spot share lowest = most perp-dominated) / T2 / T3, cut points **fixed on the K0N trades of 01.01–30.06.2025** (feature values only, frozen in this amendment's run log before any P&L split); each tercile vs the other two; PS-1184 rule (a) / (b) unchanged.
- **Early look:** the months TK-907 has finished, labelled «partial»; final numbers both years after TK-907 completes. SP3 (ticks, 15 min, PS-1186) stays as the tick cross-check.
- Trial counter: SP12 3 → 9 buckets (+6 × 4 = +24 looks; task 208).
