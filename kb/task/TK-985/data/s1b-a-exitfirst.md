## (a) stage 1b — «exit the whole position at the first cluster», trade by trade, engine result (critic round 20 item 5c)

Engine order log of each trade through `ev_cf.counterfactual` (action: close the remainder of every lot at the first trade after the decision + 4 ms, cancel a pending lot 2; the decision = the END of the bar of the detection second; the cluster as defined, first firing inside the open trade). Result = engine net × 5 in $; % = $ ÷ 25 of the 2 500 $ deposit; class = the engine's. ev_cf market fills carry no 1 bp slippage (PS-1347 §4); the column «Δ − 1 bp» takes 0.01 % of the deposit off = the FLOOR of the slip of a market exit (the real slip of a thin coin is larger; the order-book depth cost is not in the column). Funding scaled by the hold. n = a handful of trades: description, no association.

| part | trade | day | detection, s after entry | clause | base class · $ | exit-at-first class · $ | Δ $ | Δ % of deposit | Δ − 1 bp (floor of the slip), % | hold s: base → cf | recon err $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026>=14.04 | AKEUSDT-1785493630973 | 2026-07-31 | 194 | print | stop · -65.6 | small · -20.8 | +44.7 | +1.79 | +1.78 | 838 → 195 | 2.1e-06 |
| 2026>=14.04 | AKEUSDT-1786977775738 | 2026-08-17 | 609 | print | small · -2.2 | small · -8.4 | -6.2 | -0.25 | -0.26 | 2964 → 609 | 2.4e-06 |
| 2026>=14.04 | BATUSDT-1791944770670 | 2026-10-14 | 54 | print | small · -1.7 | small · -11.1 | -9.4 | -0.38 | -0.39 | 292 → 54 | 1.8e-06 |
| 2026>=14.04 | GWEIUSDT-1777363710555 | 2026-04-28 | 154 | print | stop · -32.3 | small · -22.5 | +9.8 | +0.39 | +0.38 | 4481 → 155 | 5.6e-07 |
| 2026<=13.04 | RIVERUSDT-1767422045755 | 2026-01-03 | 32 | print | win · +22.4 | small · -14.0 | -36.3 | -1.45 | -1.46 | 477 → 32 | 2.0e-06 |
| 2026>=14.04 | UBUSDT-1783325882151 | 2026-07-06 | 519 | notional | stop · -32.3 | small · -16.6 | +15.6 | +0.62 | +0.61 | 2008 → 520 | 5.5e-07 |
| 2025 | EIGENUSDT-1762281220700 | 2025-11-04 | 36 | print | win · +2.5 | win · +5.4 | +2.9 | +0.11 | +0.10 | 63 → 36 | 1.7e-06 |
| 2025 | ENAUSDT-1754319312082 | 2025-08-04 | 3386 | print | win · +4.1 | small · -18.2 | -22.3 | -0.89 | -0.90 | 9629 → 3387 | 1.8e-06 |
| 2025 | MYXUSDT-1756086605312 | 2025-08-25 | 86 | print | stop · -31.7 | small · -17.2 | +14.5 | +0.58 | +0.57 | 295 → 87 | 1.6e-06 |
| 2025 | PUMPUSDT-1754482632734 | 2025-08-06 | 6645 | print | win · +8.1 | small · -18.8 | -26.9 | -1.08 | -1.09 | 7939 → 6645 | 6.4e-07 |
| 2025 | ZECUSDT-1765553775570 | 2025-12-12 | 117 | print | win · +5.8 | small · -14.9 | -20.7 | -0.83 | -0.84 | 1752 → 117 | 4.2e-07 |

Sums per part, % of the deposit (Δ = exit-at-first minus the engine; stops, small losses and wins of the ENGINE as separate lines; «without the best» = the part's sum with its single best trade removed):

| part | trades | engine: stops n · Δ % | small n · Δ % | wins n · Δ % | all: Σ base % → Σ cf % · Σ Δ % | Σ Δ − 1 bp (floor of the slip) % | Σ Δ % without the best trade |
|---|---|---|---|---|---|---|---|
| 2025 | 5 | 1 · +0.58 | 0 · +0.00 | 4 · -2.68 | -0.44 → -2.55 · -2.11 | -2.16 | -2.68 |
| 2026<=13.04 | 1 | 0 · +0.00 | 0 · +0.00 | 1 · -1.45 | +0.89 → -0.56 · -1.45 | -1.46 | +0.00 |
| 2026>=14.04 | 5 | 3 · +2.81 | 2 · -0.62 | 0 · +0.00 | -5.36 → -3.18 · +2.18 | +2.13 | +0.39 |
| all | 11 | 4 · +3.38 | 2 · -0.62 | 5 · -4.14 | -4.91 → -6.28 · -1.37 | -1.48 | -3.16 |

Outcome count of the 11 trades (engine class → exit at the first cluster): stops 4 → 0, small 2 → 10, wins 5 → 1.

Rows without tape / record: 0. A trade where the exit at detection would be the engine's own exit (changed = 0) counts Δ 0.
