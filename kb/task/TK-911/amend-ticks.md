## TK-911 amendment to PS-1186 — SP2 and SP8 measured after the entry / relative to futures (before any P&L of the tick groups)

Found while checking the features (no P&L split looked at): the K0N / K5N short enters **above** the level — at the signal the futures price is typically 25–40 bp above L (example SYNUSDT 01.01.2025: entry 0,63474, L 0,63310), and spot is equally above L_s (sp8 median +34 bp, 5–95 % +14…+54 bp). So «who printed beyond L first, at the signal» is empty (261 of 270 trades «spot not broken» on the months checked).

- **SP2 (replaces):** after the entry, the first futures print < L (t_F) and the first spot print < L_s (t_S) within [t_e, t_e + 30 min]. Lag = t_F − t_S. Buckets: **spot first** (lag > 1 s, or only spot broke), **together** (|lag| ≤ 1 s), **futures first** (lag < −1 s, or only futures broke), **neither** (no break in 30 min).
- **SP8 (replaces the fixed ±10 bp buckets):** relative position at the signal = (spot last × mult / L_s − 1) − (futures last / L − 1), in bp; negative = spot is closer to (or beyond) its level than futures. Terciles. Note: close to SP11 (basis now vs its recent mean) by construction.
- Trial counter: SP2 4, SP8 3 — unchanged (104 / task 184).
