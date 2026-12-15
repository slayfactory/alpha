# TK-1107 · Wave 2 · 2A — the base's tails first (`В-293`): MAE / MFE of life at the distances of the stop levers, by class

Source: `mae_life_bps` / `mfe_life_bps` of the P-PATH table (prints from the entry price to the engine exit; MAE = the highest print above the fill, MFE = the lowest print below it, bps; counts of trades that CROSSED the distance in life, with their own Σ pp). «Crossed» = the lever at that distance would have acted; «saved» for a cover at that distance is the stop line's loss left to take (see the rule tables). Seen 615; the 27 read days as the last column (n).


## MAE in life (the price against the short) — trades crossing each distance

| distance | stops n · own Σ | small minuses n · own Σ | wins n · own Σ | 27 days (st·sm·wi) |
|---|---|---|---|---|
| ≥ 25 bps | 42 · -65.31 | 118 · -15.55 | 144 · +64.61 | 4·8·2 |
| ≥ 50 bps | 42 · -65.31 | 71 · -9.06 | 91 · +44.69 | 4·8·2 |
| ≥ 100 bps | 42 · -65.31 | 36 · -3.68 | 39 · +16.80 | 4·4·1 |
| ≥ 150 bps | 42 · -65.31 | 15 · -1.61 | 16 · +7.31 | 4·2·1 |
| ≥ 200 bps | 42 · -65.31 | 7 · -0.76 | 8 · +3.78 | 4·1·0 |
| ≥ 250 bps | 42 · -65.31 | 0 · +0.00 | 0 · +0.00 | 4·0·0 |


## MFE in life (the price our way) — trades crossing each distance (the part a stop rule would take away from)

| distance | stops n · own Σ | small minuses n · own Σ | wins n · own Σ | 27 days (st·sm·wi) |
|---|---|---|---|---|
| ≥ 10 bps | 10 · -18.42 | 231 · -27.74 | 334 · +145.29 | 1·11·8 |
| ≥ 25 bps | 0 · +0.00 | 166 · -17.89 | 331 · +145.18 | 0·8·8 |
| ≥ 50 bps | 0 · +0.00 | 45 · -3.46 | 298 · +142.68 | 0·3·8 |
| ≥ 100 bps | 0 · +0.00 | 5 · -0.54 | 185 · +127.29 | 0·1·4 |
| ≥ 200 bps | 0 · +0.00 | 0 · +0.00 | 70 · +87.23 | 0·0·1 |
