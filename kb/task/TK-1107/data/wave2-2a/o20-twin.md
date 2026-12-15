# TK-1107 · Wave 2 · 2A — the age rule of O20 («not below L by age T») against its price-alone twins on the trades where they differ

Critic's note (plan third read): measure «alive at age T and no print below L in (0, T]» against «alive and the price above the entry at T» (twin tw0) and «alive and never 10 bps our way by T» (twin tw10) on the trades where the rule and the twin differ. The flags are recomputed from the stored 1-s arrays and equal the 1D `count_age.csv` flags on every trade (check: 0 differences in 639 × 4 ages × 3 forms). Money: the cover decided at age T (a cover at the first 1-s bin after T + 4 ms), Δ absolute («модель»).

Data sheet: K0N + e first-come trades `x_e25_cn`, 639 trades = 615 seen (entries 01.08.2025 – 13.11.2026: stops 42 · small minuses 239 · wins 334; 16 monthly buckets, 2025 = 5, 2026 = 11) + 24 trades of the 27 read days 14.11 – 10.12.2026 (stops 4 · small 12 · wins 8), printed apart as the 17th bucket «seen, used up»: no cut or setting is chosen on them. Source: srv `/data/tk1107/path/out/path_trades.csv` and the per-trade `path/<id>.npz` of P-PATH (1D), read only, the second lot from the stored `short-lots.csv` (639 of 639 joined). Money = % of the deposit (500 $, position = deposit, no leverage), engine fee VIP 3 (maker 1.4 / taker 3.5 bps a leg, 10 % rebate: 3.15 bp taker as in the engine), delay 4 ms. Δ = the change of a trade's money if the rule acts («модель», `w2a_lib.py`: one lot = 0.5 of the deposit, second lot only if filled by the moment of the act, a taker exit at the first print after the decision + 4 ms at 1-s resolution; Δ absolute = the money of the act rebuilt from the lots minus the engine's stored net; «diff-model» = the Wave-1A differential form). Counts are «измерено». «Σ ÷ 16» = the Σ of the 16 seen buckets ÷ 16 (the plan's unit «pp a month»; 2025 Σ and 2026 Σ are plain sums); no per-trade figure is quoted. **Fill line:** the base is the engine's own exits as stored (line E); every act here is priced at the last print (no spread, no depth, no impact), while Wave 1B (R4, E+Δ) counts the true book fill of the return exits as worse than E (rt −0.69 pp a month ÷ 16 at 500 $); the acts are not charged this, so read every positive Σ as an upper edge in that respect. Every number is **seen data, not pre-registered: a direction**. 

## Counts and the cover Δ by set, per age (seen: n (stops·small·wins); Σ Δ pp of a cover at age T; the 27 read days apart)

| age T | set | seen n (st·sm·wi) | Σ Δ of a cover at T (pp) | 27 days n · Σ Δ |
|---|---|---|---|---|
| 30 s | rule: not below L by T | 265 (40·104·121) | -36.97 | 15 · +2.45 |
| 30 s | twin tw0: above the entry at T | 234 (40·82·112) | -39.11 | 15 · +2.45 |
| 30 s | twin tw10: never 10 bps our way | 197 (35·72·90) | -23.95 | 13 · +0.33 |
| 30 s | rule only (rule, not tw0) | 32 (0·22·10) | -0.44 | 0 · +0.00 |
| 30 s | tw0 only (tw0, not rule) | 1 (0·0·1) | -2.57 | 0 · +0.00 |
| 30 s | rule only (rule, not tw10) | 68 (5·32·31) | -13.02 | 2 · +2.12 |
| 30 s | tw10 only (tw10, not rule) | 0 (0·0·0) | +0.00 | 0 · +0.00 |
| 60 s | rule: not below L by T | 220 (39·83·98) | -35.98 | 15 · +2.20 |
| 60 s | twin tw0: above the entry at T | 207 (38·75·94) | -36.69 | 14 · +2.04 |
| 60 s | twin tw10: never 10 bps our way | 157 (33·53·71) | -19.58 | 12 · +0.01 |
| 60 s | rule only (rule, not tw0) | 13 (1·8·4) | +0.72 | 1 · +0.16 |
| 60 s | tw0 only (tw0, not rule) | 0 (0·0·0) | +0.00 | 0 · +0.00 |
| 60 s | rule only (rule, not tw10) | 63 (6·30·27) | -16.39 | 3 · +2.19 |
| 60 s | tw10 only (tw10, not rule) | 0 (0·0·0) | +0.00 | 0 · +0.00 |
| 5 min | rule: not below L by T | 126 (35·44·47) | -21.41 | 8 · +1.20 |
| 5 min | twin tw0: above the entry at T | 121 (35·40·46) | -20.62 | 8 · +1.20 |
| 5 min | twin tw10: never 10 bps our way | 86 (29·28·29) | -8.19 | 6 · -0.54 |
| 5 min | rule only (rule, not tw0) | 5 (0·4·1) | -0.79 | 0 · +0.00 |
| 5 min | tw0 only (tw0, not rule) | 0 (0·0·0) | +0.00 | 0 · +0.00 |
| 5 min | rule only (rule, not tw10) | 40 (6·16·18) | -13.23 | 2 · +1.74 |
| 5 min | tw10 only (tw10, not rule) | 0 (0·0·0) | +0.00 | 0 · +0.00 |
| 30 min | rule: not below L by T | 26 (9·9·8) | -3.95 | 1 · -0.91 |
| 30 min | twin tw0: above the entry at T | 25 (9·9·7) | -2.99 | 1 · -0.91 |
| 30 min | twin tw10: never 10 bps our way | 15 (6·6·3) | +0.37 | 0 · +0.00 |
| 30 min | rule only (rule, not tw0) | 1 (0·0·1) | -0.96 | 0 · +0.00 |
| 30 min | tw0 only (tw0, not rule) | 0 (0·0·0) | +0.00 | 0 · +0.00 |
| 30 min | rule only (rule, not tw10) | 11 (3·3·5) | -4.32 | 1 · -0.91 |
| 30 min | tw10 only (tw10, not rule) | 0 (0·0·0) | +0.00 | 0 · +0.00 |


## The trades where the rule and the twin tw0 differ at 60 s — rule fires, the price is not above the entry: 13 seen + 1 of the 27 read days, named («измерено» / «модель»)

| trade | bucket | class | exit kind | own pp | price at 60 s vs fill (bps) | MFE within 60 s (bps) | Δ of a cover at 60 s (pp) | note |
|---|---|---|---|---|---|---|---|---|
| PUMPUSDT-1757081762521 | 2025-09 | small | rt | -0.02 | -14.4 | 14.4 | +0.07 |  |
| LINEAUSDT-1757498518526 | 2025-09 | small | rt | -0.18 | -6.7 | 18.2 | +0.09 |  |
| BANKUSDT-1757934211192 | 2025-09 | win | rt | +0.18 | -0.2 | 4.0 | -0.20 |  |
| XPINUSDT-1757941605032 | 2025-09 | stop | stop | -1.25 | -6.1 | 13.7 | +1.25 |  |
| TWTUSDT-1759939275796 | 2025-10 | small | rt | -0.02 | -1.5 | 8.4 | -0.00 |  |
| EVAAUSDT-1760897730186 | 2025-10 | small | rt | -0.15 | -0.6 | 0.6 | +0.11 |  |
| EVAAUSDT-1761615130834 | 2025-10 | small | rt | -0.15 | -1.4 | 15.3 | +0.15 |  |
| ZENUSDT-1762130460011 | 2025-11 | win | rt | +0.07 | -9.5 | 14.2 | -0.11 |  |
| PARTIUSDT-1763145540718 | 2025-11 | small | rt | -0.16 | -6.7 | 16.9 | +0.16 |  |
| MONUSDT-1764645675513 | 2025-12 | win | trail | +0.43 | -9.8 | 13.5 | -0.39 |  |
| HUMAUSDT-1774849345042 | 2026-03 | small | rt | -0.04 | -5.8 | 12.6 | +0.04 |  |
| ARIAUSDT-1774891860560 | 2026-03 | win | trail | +0.51 | -6.1 | 12.1 | -0.51 |  |
| JTOUSDT-1780640317215 | 2026-06 | small | rt | -0.19 | -1.0 | 16.6 | +0.07 |  |
| TAGUSDT-1796032940315 | U27 | small | rt | -0.18 | -2.7 | 10.1 | +0.16 | 27 days (apart) |


The seen 13: stops 1 · own Σ -1.25 | small 8 · -0.91 | wins 4 · +1.19; Σ Δ of a cover at 60 s over them: +0.72 pp. The rule and its twin choose different trades only where the price at T sits between L and the fill (the fill is 0 – 24 bps above L), so the extra trades are mostly the ones the short is already winning; a cover on them has no stop to take.
