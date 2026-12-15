# TK-1107 · Wave 2 · 2A — ST-C3, price part (a stop that survives a one-print wick: does the price return through the stop level within 3 / 10 / 30 s on the stop exits)

**Thesis:** we see the prints right after a stop trigger → if the price is back below the stop level a few seconds later, the stop was a wick → a stop that waits T seconds (or a mark-price trigger, P-MARK, 2D) would not have fired → the stop line's loss is smaller; the price-alone twin is the same wait applied to every stop (exit at the price T seconds later whatever it is). **Price part only:** the mark-price part waits for P-MARK; the exchange option to confirm in the docs.

Settings: T ∈ (3, 10, 30) s = 3 (trial counter of this row: 3). Stops: 46 (42 seen + 4 of the 27 read days). By construction the rule fires only on stop exits: small minuses 0 and wins 0 (a trade that exits by the return line or the trail has no stop trigger), so the cost on non-stops is nil.

Data sheet: K0N + e first-come trades `x_e25_cn`, 639 trades = 615 seen (entries 01.08.2025 – 13.11.2026: stops 42 · small minuses 239 · wins 334; 16 monthly buckets, 2025 = 5, 2026 = 11) + 24 trades of the 27 read days 14.11 – 10.12.2026 (stops 4 · small 12 · wins 8), printed apart as the 17th bucket «seen, used up»: no cut or setting is chosen on them. Source: srv `/data/tk1107/path/out/path_trades.csv` and the per-trade `path/<id>.npz` of P-PATH (1D), read only, the second lot from the stored `short-lots.csv` (639 of 639 joined). Money = % of the deposit (500 $, position = deposit, no leverage), engine fee VIP 3 (maker 1.4 / taker 3.5 bps a leg, 10 % rebate: 3.15 bp taker as in the engine), delay 4 ms. Δ = the change of a trade's money if the rule acts («модель», `w2a_lib.py`: one lot = 0.5 of the deposit, second lot only if filled by the moment of the act, a taker exit at the first print after the decision + 4 ms at 1-s resolution; Δ absolute = the money of the act rebuilt from the lots minus the engine's stored net; «diff-model» = the Wave-1A differential form). Counts are «измерено». «Σ ÷ 16» = the Σ of the 16 seen buckets ÷ 16 (the plan's unit «pp a month»; 2025 Σ and 2026 Σ are plain sums); no per-trade figure is quoted. **Fill line:** the base is the engine's own exits as stored (line E); every act here is priced at the last print (no spread, no depth, no impact), while Wave 1B (R4, E+Δ) counts the true book fill of the return exits as worse than E (rt −0.69 pp a month ÷ 16 at 500 $); the acts are not charged this, so read every positive Σ as an upper edge in that respect. Every number is **seen data, not pre-registered: a direction**. Stop level S = the higher fill of the lots × 1.025; trigger = the first print ≥ S in the exit window (ticks [exit − 10 s, exit + 60 s]); «returned» = a print below S within T s after the trigger.

Trigger found by a print ≥ S: 46 of 46; exit lag after the trigger in ms (sorted, all): [4, 4, 4, 4, 4, 4, 4, 4, 4, 5, 6, 6, 8, 8, 9, 11, 14, 19, 20, 22, 22, 25, 27, 45, 52, 61, 90, 124, 135, 139, 214, 218, 225, 308, 317, 343, 389, 410, 736, 1115, 1240, 1671, 1877, 5366, 8196, 9813].

## Counts and the delay-exit twin per T (seen stops; the last two columns apart)

| T after the trigger | seen stops | price printed below S within T | … by ≥ 10 · ≥ 50 · ≥ 100 bps | price went ≥ 50 bps further above S within T | kept by a wick rule (price below S at +T) | twin Δ Σ (exit T s later, any price) | Σ ÷ 16 | 2025 Σ | 2026 Σ | 27 days: stops · returned · kept · twin Σ | Σ ÷ 16 diff-model |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 3 s | 42 | 35 | 18 · 2 · 1 | 6 | 22 | +2.43 | +0.15 | -0.02 | +2.44 | 4 · 4 · 2 · -0.14 | +0.10 |
| 10 s | 42 | 40 | 27 · 2 · 1 | 8 | 29 | +1.51 | +0.09 | +0.26 | +1.25 | 4 · 4 · 4 · +0.05 | +0.05 |
| 30 s | 42 | 40 | 33 · 5 · 3 | 11 | 29 | +3.99 | +0.25 | +1.30 | +2.69 | 4 · 4 · 4 · +0.57 | +0.20 |


Reading: the twin Δ is the money of exiting T seconds after the trigger at whatever the price is (a negative Σ = the plain delay costs more than the wicks give back). The wick rule keeps the stops whose price is below S at +T; their money after that moment is **not replayed** (the base's later management is not modelled): below, the count of those kept, the second touch of S and the hindsight reach.


**The best-trades test on every positive twin (seen stops; Σ Δ pp without the 3 / 10 stops with the largest Δ):** T = 3 s: Σ +2.43, without 3 -0.33, without 10 -1.05; T = 10 s: Σ +1.51, without 3 -1.01, without 10 -1.84; T = 30 s: Σ +3.99, without 3 +1.22, without 10 -0.15.


## The stops a wick rule would have kept (price below S at +T), what the path did next («измерено»; hindsight reach = the lowest 1-s low before the second touch, bps below S)

| T | kept (seen + 27 days) | second touch of S within 24 h | no second touch in 24 h | hindsight reach ≥ 100 bps below S before it | 24-h end below S |
|---|---|---|---|---|---|
| 3 s | 24 | 23 | 1 | 6 | 14 of 24 |
| 10 s | 33 | 31 | 2 | 6 | 19 of 33 |
| 30 s | 33 | 30 | 3 | 9 | 19 of 33 |


## Every stop exit named (seen then 27 days) — life, lag trigger → exit, return depth below S at 3 / 10 / 30 s (bps), kept at 10 s, Δ of the 10-s delay twin (pp)

| stop | bucket | life | lag ms | return depth 3 · 10 · 30 s | kept at 10 s | twin Δ pp (10 s) | note |
|---|---|---|---|---|---|---|---|
| CFXUSDT-1754039707964 | 2025-08 | 725 s | 218 | 9.8 · 17.0 · 23.3 | yes | +0.08 |  |
| BBUSDT-1754642120068 | 2025-08 | 651 s | 27 | 28.0 · 44.1 · 44.1 | yes | +0.20 |  |
| PLAYUSDT-1754799786257 | 2025-08 | 1266 s | 4 | 51.8 · 51.8 · 58.4 | yes | +0.10 |  |
| XNYUSDT-1755854327028 | 2025-08 | 955 s | 11 | 18.0 · 18.0 · 23.5 | yes | +0.17 |  |
| MYXUSDT-1756086605312 | 2025-08 | 295 s | 14 | 3.9 · 4.7 · 8.1 | yes | -0.00 | under 5 min |
| QUSDT-1757606469055 | 2025-09 | 226 s | 135 | -3.2 · 1.8 · 19.8 | no | -0.02 | under 5 min |
| HOLOUSDT-1757771475348 | 2025-09 | 1689 s | 736 | 0.6 · 5.5 · 5.5 | yes | +0.02 |  |
| XPINUSDT-1757941605032 | 2025-09 | 715 s | 22 | 12.6 · 12.6 · 38.8 | no | -0.09 |  |
| SUNUSDT-1759062348582 | 2025-09 | 88 s | 1671 | 11.4 · 11.4 · 32.4 | yes | -0.03 | under 5 min |
| ZECUSDT-1759457363984 | 2025-10 | 362 s | 61 | 29.8 · 29.8 · 46.1 | yes | +0.07 |  |
| STBLUSDT-1759825309307 | 2025-10 | 941 s | 5 | -1.4 · 5.4 · 18.3 | yes | +0.03 |  |
| USELESSUSDT-1760065557612 | 2025-10 | 888 s | 20 | 5.9 · 14.2 · 33.6 | yes | +0.06 |  |
| TURBOUSDT-1760315936046 | 2025-10 | 7984 s | 8196 | -0.6 · 3.8 · 3.8 | yes | -0.01 |  |
| BLESSUSDT-1760630607105 | 2025-10 | 14 s | 4 | 32.4 · 32.4 · 154.9 | no | -0.67 | under 5 min |
| AVNTUSDT-1761111087164 | 2025-10 | 2024 s | 4 | 5.5 · 27.0 · 33.7 | yes | +0.12 |  |
| YBUSDT-1761634555308 | 2025-10 | 1576 s | 9 | 0.6 · 0.6 · 22.0 | yes | +0.01 |  |
| EVAAUSDT-1762106948039 | 2025-11 | 1279 s | 214 | 4.8 · 17.8 · 17.8 | yes | +0.03 |  |
| SQDUSDT-1764440256569 | 2025-11 | 5657 s | 8 | 17.4 · 17.4 · 38.9 | yes | +0.10 |  |
| PTBUSDT-1766475727557 | 2025-12 | 711 s | 1877 | -5.4 · 0.6 · 27.2 | no | +0.02 |  |
| NILUSDT-1766826962418 | 2025-12 | 7709 s | 139 | 8.1 · 15.7 · 15.7 | yes | +0.06 |  |
| CYBERUSDT-1767226909884 | 2026-01 | 955 s | 1115 | 5.0 · 14.3 · 25.0 | yes | +0.07 |  |
| CYSUSDT-1767322258376 | 2026-01 | 53 s | 90 | -8.8 · -8.8 · -8.8 | no | -0.65 | under 5 min |
| HUSDT-1768459209442 | 2026-01 | 361 s | 45 | 15.8 · 19.7 · 19.7 | yes | +0.06 |  |
| PIPPINUSDT-1769731573977 | 2026-01 | 682 s | 124 | 2.1 · 22.2 · 23.2 | yes | +0.11 |  |
| SIRENUSDT-1772151213606 | 2026-02 | 912 s | 4 | 40.1 · 43.8 · 112.6 | yes | +0.84 |  |
| SPACEUSDT-1772901039175 | 2026-03 | 7 s | 9813 | 164.0 · 249.0 · 249.0 | yes | +0.02 | under 5 min |
| BEATUSDT-1773997382388 | 2026-03 | 1663 s | 308 | 8.0 · 8.0 · 8.0 | yes | -0.00 |  |
| REDUSDT-1775635490569 | 2026-04 | 358 s | 4 | -1.4 · 14.2 · 35.1 | yes | +0.11 |  |
| NEIROUSDT-1776180453353 | 2026-04 | 3810 s | 4 | 16.8 · 16.8 · 16.8 | no | -0.08 |  |
| GWEIUSDT-1777363710555 | 2026-04 | 4481 s | 389 | 3.8 · 3.8 · 3.8 | no | -0.23 |  |
| AIOTUSDT-1777608716219 | 2026-05 | 634 s | 8 | 12.4 · 23.8 · 36.0 | yes | +0.05 |  |
| BSBUSDT-1779276720663 | 2026-05 | 101 s | 4 | 46.8 · 46.8 · 46.8 | no | -0.00 | under 5 min |
| EDGEUSDT-1781366626505 | 2026-06 | 1540 s | 225 | 7.4 · 9.8 · 19.5 | yes | +0.04 |  |
| VELVETUSDT-1781929641203 | 2026-06 | 2385 s | 1240 | 29.7 · 34.3 · 34.3 | yes | -0.03 |  |
| GUAUSDT-1781981072462 | 2026-06 | 844 s | 4 | -1.3 · -1.3 · -1.3 | no | +1.48 |  |
| ARXUSDT-1782606898142 | 2026-06 | 601 s | 6 | 13.0 · 16.5 · 16.5 | yes | +0.01 |  |
| UBUSDT-1783325882151 | 2026-07 | 2008 s | 6 | 10.6 · 10.6 · 39.0 | no | -0.06 |  |
| AKEUSDT-1785493630973 | 2026-07 | 838 s | 4 | 22.1 · 22.1 · 24.5 | yes | +0.10 |  |
| TUTUSDT-1786900500470 | 2026-08 | 550 s | 317 | 1.3 · 1.3 · 1.3 | no | -0.07 |  |
| ETHFIUSDT-1787579391856 | 2026-08 | 2028 s | 5366 | 9.2 · 46.8 · 89.2 | yes | +0.11 |  |
| MAGMAUSDT-1788685319431 | 2026-09 | 494 s | 19 | 9.6 · 9.6 · 9.6 | no | -0.18 |  |
| BMTUSDT-1793233270138 | 2026-10 | 340 s | 25 | 3.8 · 3.8 · 21.8 | no | -0.45 |  |
| BILLUSDT-1796275819208 | U27 | 67 s | 410 | 22.3 · 33.6 · 37.4 | yes | +0.01 | under 5 min |
| USELESSUSDT-1796407352184 | U27 | 1326 s | 343 | 15.1 · 22.9 · 71.0 | yes | +0.03 |  |
| RIVERUSDT-1796896817153 | U27 | 549 s | 52 | 0.1 · 5.0 · 32.3 | yes | -0.01 |  |
| IOTXUSDT-1796915226350 | U27 | 195 s | 22 | 20.7 · 26.0 · 34.1 | yes | +0.03 | under 5 min |


## Month by month — the delay-exit twin on the stops (stops n · Σ Δ pp; the other classes have no stop trigger)

| bucket | trades (st·sm·wi) | twin 3 s | twin 10 s | twin 30 s |
|---|---|---|---|---|
| 2025-08 | 30 (5·12·13) | 5 (5·0·0) · +0.22 | 5 (5·0·0) · +0.55 | 5 (5·0·0) · +0.13 |
| 2025-09 | 41 (4·18·19) | 4 (4·0·0) · -0.33 | 4 (4·0·0) · -0.12 | 4 (4·0·0) · +0.43 |
| 2025-10 | 76 (7·31·38) | 7 (7·0·0) · -0.02 | 7 (7·0·0) · -0.38 | 7 (7·0·0) · +0.42 |
| 2025-11 | 60 (2·21·37) | 2 (2·0·0) · +0.10 | 2 (2·0·0) · +0.13 | 2 (2·0·0) · +0.32 |
| 2025-12 | 40 (2·17·21) | 2 (2·0·0) · +0.01 | 2 (2·0·0) · +0.08 | 2 (2·0·0) · -0.00 |
| 2026-01 | 33 (4·11·18) | 4 (4·0·0) · +0.06 | 4 (4·0·0) · -0.41 | 4 (4·0·0) · -0.23 |
| 2026-02 | 38 (1·13·24) | 1 (1·0·0) · +0.69 | 1 (1·0·0) · +0.84 | 1 (1·0·0) · +1.14 |
| 2026-03 | 30 (2·15·13) | 2 (2·0·0) · +0.74 | 2 (2·0·0) · +0.02 | 2 (2·0·0) · +0.04 |
| 2026-04 | 38 (3·13·22) | 3 (3·0·0) · -0.20 | 3 (3·0·0) · -0.20 | 3 (3·0·0) · +0.01 |
| 2026-05 | 46 (2·17·27) | 2 (2·0·0) · +0.17 | 2 (2·0·0) · +0.05 | 2 (2·0·0) · +0.05 |
| 2026-06 | 44 (4·18·22) | 4 (4·0·0) · +1.45 | 4 (4·0·0) · +1.50 | 4 (4·0·0) · +1.25 |
| 2026-07 | 31 (2·11·18) | 2 (2·0·0) · -0.03 | 2 (2·0·0) · +0.05 | 2 (2·0·0) · +0.23 |
| 2026-08 | 36 (2·15·19) | 2 (2·0·0) · -0.06 | 2 (2·0·0) · +0.04 | 2 (2·0·0) · +0.21 |
| 2026-09 | 31 (1·10·20) | 1 (1·0·0) · -0.06 | 1 (1·0·0) · -0.18 | 1 (1·0·0) · -0.06 |
| 2026-10 | 31 (1·13·17) | 1 (1·0·0) · -0.32 | 1 (1·0·0) · -0.45 | 1 (1·0·0) · +0.06 |
| 2026-11 | 10 (0·4·6) | 0 (0·0·0) · +0.00 | 0 (0·0·0) · +0.00 | 0 (0·0·0) · +0.00 |
| U27 (read days, seen, used up) | 24 (4·12·8) | 4 (4·0·0) · -0.14 | 4 (4·0·0) · +0.05 | 4 (4·0·0) · +0.57 |
| Σ seen (16 buckets) | 615 (42·239·334) | 42 (42·0·0) · +2.43 | 42 (42·0·0) · +1.51 | 42 (42·0·0) · +3.99 |


Stops under 5 min of life: 7 seen + 2 of the 27 days (the plan's bound «7 stops under 5 min, Σ −10.25 %» = 0.64 pp ÷ 16; own Σ of the seen ones here -10.25 pp).
