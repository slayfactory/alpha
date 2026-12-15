# TK-1107 · Wave 2 · 2A — ST-C1 (cover at the first closed 5 / 30 / 60-min bar unless the close is ≥ d ATR(14) below the broken level L)

**Thesis:** we see the close of the first bar after the entry against L and its ATR(14) → we cover at that close if it is not ≥ d ATR below L → a break that cannot close a bar beyond the level is not a break (SRC-008, his own backtest, not ours), so the stops are taken where the bar says so; the price-alone twin (the same bar, the close above the FILL by X bps, or the top-n by the close above the fill) is the comparison. Settings tried here: 3 bars × 6 values of d = 18, plus 3 × 5 fixed-X twin rows and the n-matched twins (trial counter of this row: 18 rule settings; the twins are controls).

Data sheet: K0N + e first-come trades `x_e25_cn`, 639 trades = 615 seen (entries 01.08.2025 – 13.11.2026: stops 42 · small minuses 239 · wins 334; 16 monthly buckets, 2025 = 5, 2026 = 11) + 24 trades of the 27 read days 14.11 – 10.12.2026 (stops 4 · small 12 · wins 8), printed apart as the 17th bucket «seen, used up»: no cut or setting is chosen on them. Source: srv `/data/tk1107/path/out/path_trades.csv` and the per-trade `path/<id>.npz` of P-PATH (1D), read only, the second lot from the stored `short-lots.csv` (639 of 639 joined). Money = % of the deposit (500 $, position = deposit, no leverage), engine fee VIP 3 (maker 1.4 / taker 3.5 bps a leg, 10 % rebate: 3.15 bp taker as in the engine), delay 4 ms. Δ = the change of a trade's money if the rule acts («модель», `w2a_lib.py`: one lot = 0.5 of the deposit, second lot only if filled by the moment of the act, a taker exit at the first print after the decision + 4 ms at 1-s resolution; Δ absolute = the money of the act rebuilt from the lots minus the engine's stored net; «diff-model» = the Wave-1A differential form). Counts are «измерено». «Σ ÷ 16» = the Σ of the 16 seen buckets ÷ 16 (the plan's unit «pp a month»; 2025 Σ and 2026 Σ are plain sums); no per-trade figure is quoted. **Fill line:** the base is the engine's own exits as stored (line E); every act here is priced at the last print (no spread, no depth, no impact), while Wave 1B (R4, E+Δ) counts the true book fill of the return exits as worse than E (rt −0.69 pp a month ÷ 16 at 500 $); the acts are not charged this, so read every positive Σ as an upper edge in that respect. Every number is **seen data, not pre-registered: a direction**. 


## 5-min bar — touched (position still open at the first close after the entry): 227 seen (stops 36 · small 78 · wins 113), stops per 100 touched 15.9 (base 6.8); the 27 read days: 10 (stops 3 · small 6 · wins 1) («измерено»)

Bar-data checks: bars with a data flag or no ATR 0; covers priced by the fallback (empty next bar) 0. The cover price is the open of the next bar (the first print at or after the close; the engine's +4 ms is added to the time only).

| setting | fired seen (st·sm·wi) | changed | Δ stops n · Σ | Δ small n · Σ | Δ wins n · Σ | Δ Σ seen | Σ ÷ 16 | 2025 Σ | 2026 Σ | 27 days n · Σ | Σ w/o top 3 | Σ w/o top 10 | stops per 100 fired | twin, price alone (X · n · Σ) | Σ ÷ 16 diff-model |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| rule d = -2.0 ATR | 0 (0·0·0) | 0 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | +0.00 | +0.00 | +0.00 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | nc | top-0 by close above fill (bps) · common 0 | +0.00 |
| ↳ twin: the top 0 of the 639 by close above fill (bps) | 0 (0·0·0) | 0 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | +0.00 | +0.00 | +0.00 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | nc |  | +0.00 |
| ↳ twin: the top 0 of the 639 by close above fill (ATR) | 0 (0·0·0) | 0 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | +0.00 | +0.00 | +0.00 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | nc | common with the rule 0 | +0.00 |
| rule d = -1.0 ATR | 24 (13·3·8) | 24 | 13 · +7.49 | 3 · -1.42 | 8 · -8.25 | -2.18 | -0.14 | -1.48 | -0.71 | 2 · +0.99 | -4.70 | -8.86 | 54.2 | top-26 by close above fill (bps) · common 17 | -0.18 |
| ↳ twin: the top 26 of the 639 by close above fill (bps) | 24 (14·4·6) | 24 | 14 · +9.34 | 4 · -2.26 | 6 · -6.86 | +0.22 | +0.01 | -2.66 | +2.88 | 2 · +0.99 | -3.66 | -7.82 | 58.3 |  | -0.09 |
| ↳ twin: the top 26 of the 639 by close above fill (ATR) | 24 (14·3·7) | 24 | 14 · +8.34 | 3 · -1.42 | 7 · -7.26 | -0.34 | -0.02 | -0.94 | +0.60 | 2 · +0.99 | -2.91 | -7.39 | 58.3 | common with the rule 24 | -0.10 |
| rule d = -0.5 ATR | 90 (27·26·37) | 90 | 27 · +22.91 | 26 · -7.38 | 37 · -30.14 | -14.61 | -0.91 | -10.44 | -4.18 | 7 · +2.21 | -20.31 | -27.37 | 30.0 | top-97 by close above fill (bps) · common 78 | -1.10 |
| ↳ twin: the top 97 of the 639 by close above fill (bps) | 91 (29·24·38) | 91 | 29 · +25.12 | 24 · -7.43 | 38 · -34.87 | -17.18 | -1.07 | -12.33 | -4.86 | 6 · +2.14 | -23.26 | -30.39 | 31.9 |  | -1.36 |
| ↳ twin: the top 97 of the 639 by close above fill (ATR) | 90 (28·25·37) | 90 | 28 · +23.82 | 25 · -7.23 | 37 · -33.74 | -17.15 | -1.07 | -12.65 | -4.50 | 7 · +2.21 | -22.85 | -29.97 | 31.1 | common with the rule 89 | -1.33 |
| rule d = +0.0 ATR | 184 (36·72·76) | 184 | 36 · +37.62 | 72 · -8.11 | 76 · -57.17 | -27.67 | -1.73 | -17.42 | -10.25 | 10 · +1.91 | -35.93 | -46.69 | 19.6 | top-194 by close above fill (bps) · common 193 | -2.14 |
| ↳ twin: the top 194 of the 639 by close above fill (bps) | 184 (36·73·75) | 184 | 36 · +37.62 | 73 · -7.96 | 75 · -57.18 | -27.53 | -1.72 | -17.27 | -10.26 | 10 · +1.91 | -35.79 | -46.55 | 19.6 |  | -2.14 |
| ↳ twin: the top 194 of the 639 by close above fill (ATR) | 184 (36·72·76) | 184 | 36 · +37.62 | 72 · -8.17 | 76 · -58.50 | -29.05 | -1.82 | -17.27 | -11.78 | 10 · +1.91 | -37.31 | -48.07 | 19.6 | common with the rule 192 | -2.38 |
| rule d = +0.5 ATR | 208 (36·78·94) | 208 | 36 · +37.62 | 78 · -6.89 | 94 · -55.96 | -25.23 | -1.58 | -15.50 | -9.73 | 10 · +1.91 | -33.49 | -44.41 | 17.3 | top-218 by close above fill (bps) · common 216 | -2.11 |
| ↳ twin: the top 218 of the 639 by close above fill (bps) | 208 (36·78·94) | 208 | 36 · +37.62 | 78 · -6.89 | 94 · -58.75 | -28.02 | -1.75 | -16.86 | -11.16 | 10 · +1.91 | -36.28 | -47.04 | 17.3 |  | -2.34 |
| ↳ twin: the top 218 of the 639 by close above fill (ATR) | 208 (36·78·94) | 208 | 36 · +37.62 | 78 · -6.89 | 94 · -55.90 | -25.17 | -1.57 | -15.74 | -9.43 | 10 · +1.91 | -33.43 | -44.35 | 17.3 | common with the rule 217 | -2.07 |
| rule d = +1.0 ATR | 223 (36·78·109) | 223 | 36 · +37.62 | 78 · -6.89 | 109 · -52.73 | -22.01 | -1.38 | -15.32 | -6.69 | 10 · +1.91 | -30.26 | -41.18 | 16.1 | top-233 by close above fill (bps) · common 231 | -1.88 |
| ↳ twin: the top 233 of the 639 by close above fill (bps) | 223 (36·78·109) | 223 | 36 · +37.62 | 78 · -6.89 | 109 · -53.04 | -22.31 | -1.39 | -15.32 | -6.99 | 10 · +1.91 | -30.57 | -41.49 | 16.1 |  | -1.93 |
| ↳ twin: the top 233 of the 639 by close above fill (ATR) | 223 (36·78·109) | 223 | 36 · +37.62 | 78 · -6.89 | 109 · -52.73 | -22.01 | -1.38 | -15.32 | -6.69 | 10 · +1.91 | -30.26 | -41.18 | 16.1 | common with the rule 233 | -1.88 |
| twin: close ≥ fill + 0 bps | 165 (35·60·70) | 165 | 35 · +34.65 | 60 · -9.17 | 70 · -55.22 | -29.74 | -1.86 | -17.14 | -12.60 | 10 · +1.91 | -37.50 | -46.87 | 21.2 |  | -2.28 |
| twin: close ≥ fill + 25 bps | 115 (30·35·50) | 115 | 30 · +27.58 | 35 · -8.53 | 50 · -41.57 | -22.52 | -1.41 | -14.04 | -8.48 | 8 · +2.06 | -29.46 | -37.28 | 26.1 |  | -1.71 |
| twin: close ≥ fill + 50 bps | 78 (28·19·31) | 78 | 28 · +22.28 | 19 · -6.81 | 31 · -28.93 | -13.45 | -0.84 | -10.43 | -3.02 | 4 · +2.48 | -18.21 | -24.73 | 35.9 |  | -1.08 |
| twin: close ≥ fill + 100 bps | 26 (15·4·7) | 26 | 15 · +10.08 | 4 · -2.26 | 7 · -7.67 | +0.15 | +0.01 | -3.47 | +3.62 | 2 · +0.99 | -3.75 | -8.11 | 57.7 |  | -0.09 |
| twin: close ≥ fill + 200 bps | 1 (1·0·0) | 1 | 1 · +0.03 | 0 · +0.00 | 0 · +0.00 | +0.03 | +0.00 | +0.03 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | 100.0 |  | +0.00 |
| always fires (every touched trade) | 227 (36·78·113) | 227 | 36 · +37.62 | 78 · -6.89 | 113 · -52.29 | -21.56 | -1.35 | -15.24 | -6.33 | 10 · +1.91 | -29.82 | -40.74 | 15.9 |  | -1.91 |
| hindsight bound: fires = the touched stops only (never errs) | 36 (36·0·0) | 36 | 36 · +37.62 | 0 · +0.00 | 0 · +0.00 | +37.62 | +2.35 | +16.35 | +21.27 | 3 · +2.65 | +29.36 | +18.59 | 100.0 | plain number: the touched trades hold 15.9 stops per 100 | +2.30 |
| bound only on trades already ≥ 100 bps against at the close: stops among them | 15 (15·0·0) | 15 | 15 · +10.08 | 0 · +0.00 | 0 · +0.00 | +10.08 | +0.63 | +2.94 | +7.15 | 2 · +0.99 | +6.18 | +1.82 | 100.0 | plain number: cover all of them → 26 seen trades, Σ +0.15 |  |
| bound only on trades already ≥ 200 bps against at the close: stops among them | 1 (1·0·0) | 1 | 1 · +0.03 | 0 · +0.00 | 0 · +0.00 | +0.03 | +0.00 | +0.03 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | 100.0 | plain number: cover all of them → 1 seen trades, Σ +0.03 |  |
| bound only on trades already ≥ 300 bps against at the close: stops among them | 0 (0·0·0) | 0 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | +0.00 | +0.00 | +0.00 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | nc | plain number: cover all of them → 0 seen trades, Σ +0.00 |  |


**Opposite direction, 5-min bar (hold, no cover): the close against L in ATR, counts of the touched trades and their own money (Σ pp of the engine row), by class; Δ = what a cover at that close would have changed** («измерено» / «модель»)

| close vs L | touched seen | stops n · own Σ (cover Δ) | small n · own Σ (cover Δ) | wins n · own Σ (cover Δ) |
|---|---|---|---|---|
| above L by > 1 ATR | 24 | 13 · -16.66 (cover Δ +7.49) | 3 · -0.22 (cover Δ -1.42) | 8 · +3.69 (cover Δ -8.25) |
| above L by 0.5 – 1 | 66 | 14 · -23.48 (cover Δ +15.42) | 23 · -2.59 (cover Δ -5.96) | 29 · +11.94 (cover Δ -21.89) |
| above L by 0 – 0.5 | 94 | 9 · -16.18 (cover Δ +14.71) | 46 · -5.23 (cover Δ -0.73) | 39 · +19.80 (cover Δ -27.04) |
| below L by 0 – 0.5 | 24 | 0 · +0.00 (cover Δ +0.00) | 6 · -0.54 (cover Δ +1.23) | 18 · +6.57 (cover Δ +1.21) |
| below L by 0.5 – 1 | 15 | 0 · +0.00 (cover Δ +0.00) | 0 · +0.00 (cover Δ +0.00) | 15 · +11.60 (cover Δ +3.23) |
| below L by ≥ 1 ATR | 4 | 0 · +0.00 (cover Δ +0.00) | 0 · +0.00 (cover Δ +0.00) | 4 · +6.41 (cover Δ +0.44) |


**Month by month, 5-min bar, d = +0.5 ATR (chosen before the look: the middle of the three forms of the 1D age table) and «always fires»** (changed (st·sm·wi) · Σ Δ pp; the 27 read days as the 17th bucket)

| bucket | trades (st·sm·wi) | rule d = +0.5 ATR | always fires |
|---|---|---|---|
| 2025-08 | 30 (5·12·13) | 12 (5·2·5) · -0.89 | 13 (5·2·6) · -0.48 |
| 2025-09 | 41 (4·18·19) | 16 (2·7·7) · -2.89 | 16 (2·7·7) · -2.89 |
| 2025-10 | 76 (7·31·38) | 32 (6·14·12) · -1.44 | 33 (6·14·13) · -0.82 |
| 2025-11 | 60 (2·21·37) | 23 (2·8·13) · -3.12 | 27 (2·8·17) · -4.29 |
| 2025-12 | 40 (2·17·21) | 11 (2·3·6) · -7.16 | 12 (2·3·7) · -6.76 |
| 2026-01 | 33 (4·11·18) | 15 (3·5·7) · -1.52 | 16 (3·5·8) · -0.81 |
| 2026-02 | 38 (1·13·24) | 14 (1·6·7) · +0.03 | 17 (1·6·10) · +0.98 |
| 2026-03 | 30 (2·15·13) | 11 (1·5·5) · -3.23 | 12 (1·5·6) · -2.92 |
| 2026-04 | 38 (3·13·22) | 8 (3·1·4) · +0.73 | 11 (3·1·7) · +1.20 |
| 2026-05 | 46 (2·17·27) | 14 (1·6·7) · -4.32 | 15 (1·6·8) · -4.21 |
| 2026-06 | 44 (4·18·22) | 15 (4·4·7) · +2.85 | 17 (4·4·9) · +3.42 |
| 2026-07 | 31 (2·11·18) | 6 (2·3·1) · +1.45 | 6 (2·3·1) · +1.45 |
| 2026-08 | 36 (2·15·19) | 9 (2·5·2) · +0.04 | 9 (2·5·2) · +0.04 |
| 2026-09 | 31 (1·10·20) | 12 (1·4·7) · -1.85 | 13 (1·4·8) · -1.55 |
| 2026-10 | 31 (1·13·17) | 7 (1·4·2) · -1.91 | 7 (1·4·2) · -1.91 |
| 2026-11 | 10 (0·4·6) | 3 (0·1·2) · -2.00 | 3 (0·1·2) · -2.00 |
| U27 (read days, seen, used up) | 24 (4·12·8) | 10 (3·6·1) · +1.91 | 10 (3·6·1) · +1.91 |
| Σ seen (16 buckets) | 615 (42·239·334) | 208 (36·78·94) · -25.23 | 227 (36·78·113) · -21.56 |


## 30-min bar — touched (position still open at the first close after the entry): 79 seen (stops 18 · small 25 · wins 36), stops per 100 touched 22.8 (base 6.8); the 27 read days: 3 (stops 0 · small 2 · wins 1) («измерено»)

Bar-data checks: bars with a data flag or no ATR 0; covers priced by the fallback (empty next bar) 0. The cover price is the open of the next bar (the first print at or after the close; the engine's +4 ms is added to the time only).

| setting | fired seen (st·sm·wi) | changed | Δ stops n · Σ | Δ small n · Σ | Δ wins n · Σ | Δ Σ seen | Σ ÷ 16 | 2025 Σ | 2026 Σ | 27 days n · Σ | Σ w/o top 3 | Σ w/o top 10 | stops per 100 fired | twin, price alone (X · n · Σ) | Σ ÷ 16 diff-model |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| rule d = -2.0 ATR | 0 (0·0·0) | 0 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | +0.00 | +0.00 | +0.00 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | nc | top-0 by close above fill (bps) · common 0 | +0.00 |
| ↳ twin: the top 0 of the 639 by close above fill (bps) | 0 (0·0·0) | 0 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | +0.00 | +0.00 | +0.00 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | nc |  | +0.00 |
| ↳ twin: the top 0 of the 639 by close above fill (ATR) | 0 (0·0·0) | 0 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | +0.00 | +0.00 | +0.00 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | nc | common with the rule 0 | +0.00 |
| rule d = -1.0 ATR | 1 (0·0·1) | 1 | 0 · +0.00 | 0 · +0.00 | 1 · -1.74 | -1.74 | -0.11 | -1.74 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | 0.0 | top-1 by close above fill (bps) · common 0 | -0.10 |
| ↳ twin: the top 1 of the 639 by close above fill (bps) | 1 (1·0·0) | 1 | 1 · +0.28 | 0 · +0.00 | 0 · +0.00 | +0.28 | +0.02 | +0.00 | +0.28 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | 100.0 |  | +0.02 |
| ↳ twin: the top 1 of the 639 by close above fill (ATR) | 1 (0·0·1) | 1 | 0 · +0.00 | 0 · +0.00 | 1 · -1.74 | -1.74 | -0.11 | -1.74 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | 0.0 | common with the rule 1 | -0.10 |
| rule d = -0.5 ATR | 23 (11·5·7) | 23 | 11 · +7.91 | 5 · -4.07 | 7 · -8.38 | -4.54 | -0.28 | -0.11 | -4.44 | 0 · +0.00 | -8.48 | -12.17 | 47.8 | top-23 by close above fill (bps) · common 19 | -0.29 |
| ↳ twin: the top 23 of the 639 by close above fill (bps) | 23 (12·4·7) | 23 | 12 · +8.12 | 4 · -3.51 | 7 · -7.72 | -3.12 | -0.19 | -0.42 | -2.69 | 0 · +0.00 | -6.85 | -10.65 | 52.2 |  | -0.24 |
| ↳ twin: the top 23 of the 639 by close above fill (ATR) | 23 (12·4·7) | 23 | 12 · +8.43 | 4 · -3.57 | 7 · -8.38 | -3.52 | -0.22 | -0.11 | -3.41 | 0 · +0.00 | -7.46 | -11.37 | 52.2 | common with the rule 22 | -0.23 |
| rule d = +0.0 ATR | 70 (18·25·27) | 70 | 18 · +14.37 | 25 · -6.08 | 27 · -23.16 | -14.87 | -0.93 | -7.83 | -7.03 | 3 · -0.81 | -19.43 | -25.47 | 25.7 | top-73 by close above fill (bps) · common 73 | -1.00 |
| ↳ twin: the top 73 of the 639 by close above fill (bps) | 70 (18·25·27) | 70 | 18 · +14.37 | 25 · -6.08 | 27 · -23.16 | -14.87 | -0.93 | -7.83 | -7.03 | 3 · -0.81 | -19.43 | -25.47 | 25.7 |  | -1.00 |
| ↳ twin: the top 73 of the 639 by close above fill (ATR) | 70 (18·25·27) | 70 | 18 · +14.37 | 25 · -6.08 | 27 · -23.16 | -14.87 | -0.93 | -7.83 | -7.03 | 3 · -0.81 | -19.43 | -25.47 | 25.7 | common with the rule 73 | -1.00 |
| rule d = +0.5 ATR | 77 (18·25·34) | 77 | 18 · +14.37 | 25 · -6.08 | 34 · -21.71 | -13.42 | -0.84 | -6.49 | -6.93 | 3 · -0.81 | -17.98 | -24.02 | 23.4 | top-80 by close above fill (bps) · common 80 | -0.88 |
| ↳ twin: the top 80 of the 639 by close above fill (bps) | 77 (18·25·34) | 77 | 18 · +14.37 | 25 · -6.08 | 34 · -21.71 | -13.42 | -0.84 | -6.49 | -6.93 | 3 · -0.81 | -17.98 | -24.02 | 23.4 |  | -0.88 |
| ↳ twin: the top 80 of the 639 by close above fill (ATR) | 77 (18·25·34) | 77 | 18 · +14.37 | 25 · -6.08 | 34 · -21.71 | -13.42 | -0.84 | -6.49 | -6.93 | 3 · -0.81 | -17.98 | -24.02 | 23.4 | common with the rule 80 | -0.88 |
| rule d = +1.0 ATR | 79 (18·25·36) | 79 | 18 · +14.37 | 25 · -6.08 | 36 · -21.51 | -13.22 | -0.83 | -7.03 | -6.19 | 3 · -0.81 | -17.78 | -23.95 | 22.8 | top-82 by close above fill (bps) · common 82 | -0.94 |
| ↳ twin: the top 82 of the 639 by close above fill (bps) | 79 (18·25·36) | 79 | 18 · +14.37 | 25 · -6.08 | 36 · -21.51 | -13.22 | -0.83 | -7.03 | -6.19 | 3 · -0.81 | -17.78 | -23.95 | 22.8 |  | -0.94 |
| ↳ twin: the top 82 of the 639 by close above fill (ATR) | 79 (18·25·36) | 79 | 18 · +14.37 | 25 · -6.08 | 36 · -21.51 | -13.22 | -0.83 | -7.03 | -6.19 | 3 · -0.81 | -17.78 | -23.95 | 22.8 | common with the rule 82 | -0.94 |
| twin: close ≥ fill + 0 bps | 66 (18·21·27) | 66 | 18 · +14.37 | 21 · -6.44 | 27 · -23.16 | -15.23 | -0.95 | -8.19 | -7.03 | 3 · -0.81 | -19.79 | -25.83 | 27.3 |  | -1.03 |
| twin: close ≥ fill + 25 bps | 53 (17·15·21) | 53 | 17 · +13.21 | 15 · -6.24 | 21 · -18.56 | -11.59 | -0.72 | -6.39 | -5.20 | 3 · -0.81 | -16.15 | -21.64 | 32.1 |  | -0.75 |
| twin: close ≥ fill + 50 bps | 47 (17·11·19) | 47 | 17 · +13.21 | 11 · -5.74 | 19 · -17.38 | -9.91 | -0.62 | -5.52 | -4.39 | 2 · -0.75 | -14.47 | -19.96 | 36.2 |  | -0.65 |
| twin: close ≥ fill + 100 bps | 26 (14·4·8) | 26 | 14 · +10.45 | 4 · -3.51 | 8 · -8.32 | -1.38 | -0.09 | +0.39 | -1.78 | 0 · +0.00 | -5.95 | -10.30 | 53.8 |  | -0.13 |
| twin: close ≥ fill + 200 bps | 1 (1·0·0) | 1 | 1 · +0.28 | 0 · +0.00 | 0 · +0.00 | +0.28 | +0.02 | +0.00 | +0.28 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | 100.0 |  | +0.02 |
| always fires (every touched trade) | 79 (18·25·36) | 79 | 18 · +14.37 | 25 · -6.08 | 36 · -21.51 | -13.22 | -0.83 | -7.03 | -6.19 | 3 · -0.81 | -17.78 | -23.95 | 22.8 |  | -0.94 |
| hindsight bound: fires = the touched stops only (never errs) | 18 (18·0·0) | 18 | 18 · +14.37 | 0 · +0.00 | 0 · +0.00 | +14.37 | +0.90 | +7.31 | +7.06 | 0 · +0.00 | +9.80 | +3.76 | 100.0 | plain number: the touched trades hold 22.8 stops per 100 | +0.90 |
| bound only on trades already ≥ 100 bps against at the close: stops among them | 14 (14·0·0) | 14 | 14 · +10.45 | 0 · +0.00 | 0 · +0.00 | +10.45 | +0.65 | +5.27 | +5.18 | 0 · +0.00 | +5.88 | +1.53 | 100.0 | plain number: cover all of them → 26 seen trades, Σ -1.38 |  |
| bound only on trades already ≥ 200 bps against at the close: stops among them | 1 (1·0·0) | 1 | 1 · +0.28 | 0 · +0.00 | 0 · +0.00 | +0.28 | +0.02 | +0.00 | +0.28 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | 100.0 | plain number: cover all of them → 1 seen trades, Σ +0.28 |  |
| bound only on trades already ≥ 300 bps against at the close: stops among them | 0 (0·0·0) | 0 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | +0.00 | +0.00 | +0.00 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | nc | plain number: cover all of them → 0 seen trades, Σ +0.00 |  |


**Opposite direction, 30-min bar (hold, no cover): the close against L in ATR, counts of the touched trades and their own money (Σ pp of the engine row), by class; Δ = what a cover at that close would have changed** («измерено» / «модель»)

| close vs L | touched seen | stops n · own Σ (cover Δ) | small n · own Σ (cover Δ) | wins n · own Σ (cover Δ) |
|---|---|---|---|---|
| above L by > 1 ATR | 1 | 0 · +0.00 (cover Δ +0.00) | 0 · +0.00 (cover Δ +0.00) | 1 · +0.96 (cover Δ -1.74) |
| above L by 0.5 – 1 | 22 | 11 · -16.97 (cover Δ +7.91) | 5 · -0.61 (cover Δ -4.07) | 6 · +2.18 (cover Δ -6.64) |
| above L by 0 – 0.5 | 47 | 7 · -10.16 (cover Δ +6.46) | 20 · -2.22 (cover Δ -2.00) | 20 · +7.60 (cover Δ -14.78) |
| below L by 0 – 0.5 | 7 | 0 · +0.00 (cover Δ +0.00) | 0 · +0.00 (cover Δ +0.00) | 7 · +2.00 (cover Δ +1.45) |
| below L by 0.5 – 1 | 2 | 0 · +0.00 (cover Δ +0.00) | 0 · +0.00 (cover Δ +0.00) | 2 · +4.68 (cover Δ +0.20) |
| below L by ≥ 1 ATR | 0 | 0 · +0.00 (cover Δ +0.00) | 0 · +0.00 (cover Δ +0.00) | 0 · +0.00 (cover Δ +0.00) |


**Month by month, 30-min bar, d = +0.5 ATR (chosen before the look: the middle of the three forms of the 1D age table) and «always fires»** (changed (st·sm·wi) · Σ Δ pp; the 27 read days as the 17th bucket)

| bucket | trades (st·sm·wi) | rule d = +0.5 ATR | always fires |
|---|---|---|---|
| 2025-08 | 30 (5·12·13) | 8 (2·2·4) · -2.62 | 8 (2·2·4) · -2.62 |
| 2025-09 | 41 (4·18·19) | 6 (1·2·3) · -0.25 | 6 (1·2·3) · -0.25 |
| 2025-10 | 76 (7·31·38) | 14 (4·4·6) · -0.66 | 14 (4·4·6) · -0.66 |
| 2025-11 | 60 (2·21·37) | 13 (2·4·7) · -0.79 | 14 (2·4·8) · -1.33 |
| 2025-12 | 40 (2·17·21) | 5 (1·2·2) · -2.17 | 5 (1·2·2) · -2.17 |
| 2026-01 | 33 (4·11·18) | 4 (1·2·1) · +0.45 | 5 (1·2·2) · +1.19 |
| 2026-02 | 38 (1·13·24) | 4 (0·3·1) · -2.55 | 4 (0·3·1) · -2.55 |
| 2026-03 | 30 (2·15·13) | 4 (1·1·2) · -1.56 | 4 (1·1·2) · -1.56 |
| 2026-04 | 38 (3·13·22) | 3 (2·0·1) · +0.35 | 3 (2·0·1) · +0.35 |
| 2026-05 | 46 (2·17·27) | 4 (0·1·3) · -3.52 | 4 (0·1·3) · -3.52 |
| 2026-06 | 44 (4·18·22) | 2 (1·0·1) · -0.07 | 2 (1·0·1) · -0.07 |
| 2026-07 | 31 (2·11·18) | 3 (2·1·0) · +2.30 | 3 (2·1·0) · +2.30 |
| 2026-08 | 36 (2·15·19) | 3 (1·2·0) · -0.34 | 3 (1·2·0) · -0.34 |
| 2026-09 | 31 (1·10·20) | 1 (0·0·1) · +0.30 | 1 (0·0·1) · +0.30 |
| 2026-10 | 31 (1·13·17) | 3 (0·1·2) · -2.29 | 3 (0·1·2) · -2.29 |
| 2026-11 | 10 (0·4·6) | 0 (0·0·0) · +0.00 | 0 (0·0·0) · +0.00 |
| U27 (read days, seen, used up) | 24 (4·12·8) | 3 (0·2·1) · -0.81 | 3 (0·2·1) · -0.81 |
| Σ seen (16 buckets) | 615 (42·239·334) | 77 (18·25·34) · -13.42 | 79 (18·25·36) · -13.22 |


## 60-min bar — touched (position still open at the first close after the entry): 43 seen (stops 10 · small 16 · wins 17), stops per 100 touched 23.3 (base 6.8); the 27 read days: 3 (stops 0 · small 2 · wins 1) («измерено»)

Bar-data checks: bars with a data flag or no ATR 0; covers priced by the fallback (empty next bar) 0. The cover price is the open of the next bar (the first print at or after the close; the engine's +4 ms is added to the time only).

| setting | fired seen (st·sm·wi) | changed | Δ stops n · Σ | Δ small n · Σ | Δ wins n · Σ | Δ Σ seen | Σ ÷ 16 | 2025 Σ | 2026 Σ | 27 days n · Σ | Σ w/o top 3 | Σ w/o top 10 | stops per 100 fired | twin, price alone (X · n · Σ) | Σ ÷ 16 diff-model |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| rule d = -2.0 ATR | 0 (0·0·0) | 0 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | +0.00 | +0.00 | +0.00 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | nc | top-0 by close above fill (bps) · common 0 | +0.00 |
| ↳ twin: the top 0 of the 639 by close above fill (bps) | 0 (0·0·0) | 0 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | +0.00 | +0.00 | +0.00 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | nc |  | +0.00 |
| ↳ twin: the top 0 of the 639 by close above fill (ATR) | 0 (0·0·0) | 0 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | +0.00 | +0.00 | +0.00 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | nc | common with the rule 0 | +0.00 |
| rule d = -1.0 ATR | 0 (0·0·0) | 0 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | +0.00 | +0.00 | +0.00 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | nc | top-0 by close above fill (bps) · common 0 | +0.00 |
| ↳ twin: the top 0 of the 639 by close above fill (bps) | 0 (0·0·0) | 0 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | +0.00 | +0.00 | +0.00 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | nc |  | +0.00 |
| ↳ twin: the top 0 of the 639 by close above fill (ATR) | 0 (0·0·0) | 0 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | +0.00 | +0.00 | +0.00 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | nc | common with the rule 0 | +0.00 |
| rule d = -0.5 ATR | 4 (2·1·1) | 4 | 2 · +0.71 | 1 · -1.88 | 1 · -0.81 | -1.98 | -0.12 | -0.33 | -1.65 | 0 · +0.00 | -1.88 | n ≤ 10 | 50.0 | top-4 by close above fill (bps) · common 3 | -0.15 |
| ↳ twin: the top 4 of the 639 by close above fill (bps) | 4 (3·1·0) | 4 | 3 · +1.62 | 1 · -1.88 | 0 · +0.00 | -0.26 | -0.02 | +1.39 | -1.65 | 0 · +0.00 | -1.88 | n ≤ 10 | 75.0 |  | -0.02 |
| ↳ twin: the top 4 of the 639 by close above fill (ATR) | 4 (2·1·1) | 4 | 2 · +0.71 | 1 · -1.88 | 1 · -0.81 | -1.98 | -0.12 | -0.33 | -1.65 | 0 · +0.00 | -1.88 | n ≤ 10 | 50.0 | common with the rule 4 | -0.15 |
| rule d = +0.0 ATR | 38 (10·16·12) | 38 | 10 · +8.01 | 16 · -3.69 | 12 · -7.70 | -3.38 | -0.21 | -1.00 | -2.38 | 3 · -0.81 | -7.01 | -11.39 | 26.3 | top-41 by close above fill (bps) · common 41 | -0.25 |
| ↳ twin: the top 41 of the 639 by close above fill (bps) | 38 (10·16·12) | 38 | 10 · +8.01 | 16 · -3.69 | 12 · -7.70 | -3.38 | -0.21 | -1.00 | -2.38 | 3 · -0.81 | -7.01 | -11.39 | 26.3 |  | -0.25 |
| ↳ twin: the top 41 of the 639 by close above fill (ATR) | 38 (10·16·12) | 38 | 10 · +8.01 | 16 · -3.69 | 12 · -7.70 | -3.38 | -0.21 | -1.00 | -2.38 | 3 · -0.81 | -7.01 | -11.39 | 26.3 | common with the rule 41 | -0.25 |
| rule d = +0.5 ATR | 43 (10·16·17) | 43 | 10 · +8.01 | 16 · -3.69 | 17 · -7.10 | -2.78 | -0.17 | -0.63 | -2.15 | 3 · -0.81 | -6.41 | -10.96 | 23.3 | top-46 by close above fill (bps) · common 46 | -0.26 |
| ↳ twin: the top 46 of the 639 by close above fill (bps) | 43 (10·16·17) | 43 | 10 · +8.01 | 16 · -3.69 | 17 · -7.10 | -2.78 | -0.17 | -0.63 | -2.15 | 3 · -0.81 | -6.41 | -10.96 | 23.3 |  | -0.26 |
| ↳ twin: the top 46 of the 639 by close above fill (ATR) | 43 (10·16·17) | 43 | 10 · +8.01 | 16 · -3.69 | 17 · -7.10 | -2.78 | -0.17 | -0.63 | -2.15 | 3 · -0.81 | -6.41 | -10.96 | 23.3 | common with the rule 46 | -0.26 |
| rule d = +1.0 ATR | 43 (10·16·17) | 43 | 10 · +8.01 | 16 · -3.69 | 17 · -7.10 | -2.78 | -0.17 | -0.63 | -2.15 | 3 · -0.81 | -6.41 | -10.96 | 23.3 | top-46 by close above fill (bps) · common 46 | -0.26 |
| ↳ twin: the top 46 of the 639 by close above fill (bps) | 43 (10·16·17) | 43 | 10 · +8.01 | 16 · -3.69 | 17 · -7.10 | -2.78 | -0.17 | -0.63 | -2.15 | 3 · -0.81 | -6.41 | -10.96 | 23.3 |  | -0.26 |
| ↳ twin: the top 46 of the 639 by close above fill (ATR) | 43 (10·16·17) | 43 | 10 · +8.01 | 16 · -3.69 | 17 · -7.10 | -2.78 | -0.17 | -0.63 | -2.15 | 3 · -0.81 | -6.41 | -10.96 | 23.3 | common with the rule 46 | -0.26 |
| twin: close ≥ fill + 0 bps | 36 (10·14·12) | 36 | 10 · +8.01 | 14 · -3.94 | 12 · -7.70 | -3.64 | -0.23 | -1.26 | -2.38 | 3 · -0.81 | -7.27 | -11.64 | 27.8 |  | -0.26 |
| twin: close ≥ fill + 25 bps | 27 (9·10·8) | 27 | 9 · +6.85 | 10 · -3.70 | 8 · -5.83 | -2.69 | -0.17 | -1.13 | -1.55 | 3 · -0.81 | -6.07 | -9.49 | 33.3 |  | -0.20 |
| twin: close ≥ fill + 50 bps | 20 (8·5·7) | 20 | 8 · +5.80 | 5 · -3.16 | 7 · -5.25 | -2.61 | -0.16 | -1.32 | -1.30 | 2 · -0.75 | -5.83 | -8.04 | 40.0 |  | -0.19 |
| twin: close ≥ fill + 100 bps | 11 (7·2·2) | 11 | 7 · +4.91 | 2 · -2.51 | 2 · -1.41 | +0.99 | +0.06 | +1.40 | -0.40 | 0 · +0.00 | -2.16 | -1.88 | 63.6 |  | +0.04 |
| twin: close ≥ fill + 200 bps | 1 (1·0·0) | 1 | 1 · +0.23 | 0 · +0.00 | 0 · +0.00 | +0.23 | +0.01 | +0.00 | +0.23 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | 100.0 |  | +0.01 |
| always fires (every touched trade) | 43 (10·16·17) | 43 | 10 · +8.01 | 16 · -3.69 | 17 · -7.10 | -2.78 | -0.17 | -0.63 | -2.15 | 3 · -0.81 | -6.41 | -10.96 | 23.3 |  | -0.26 |
| hindsight bound: fires = the touched stops only (never errs) | 10 (10·0·0) | 10 | 10 · +8.01 | 0 · +0.00 | 0 · +0.00 | +8.01 | +0.50 | +5.30 | +2.70 | 0 · +0.00 | +4.37 | n ≤ 10 | 100.0 | plain number: the touched trades hold 23.3 stops per 100 | +0.50 |
| bound only on trades already ≥ 100 bps against at the close: stops among them | 7 (7·0·0) | 7 | 7 · +4.91 | 0 · +0.00 | 0 · +0.00 | +4.91 | +0.31 | +2.21 | +2.70 | 0 · +0.00 | +1.76 | n ≤ 10 | 100.0 | plain number: cover all of them → 11 seen trades, Σ +0.99 |  |
| bound only on trades already ≥ 200 bps against at the close: stops among them | 1 (1·0·0) | 1 | 1 · +0.23 | 0 · +0.00 | 0 · +0.00 | +0.23 | +0.01 | +0.00 | +0.23 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | 100.0 | plain number: cover all of them → 1 seen trades, Σ +0.23 |  |
| bound only on trades already ≥ 300 bps against at the close: stops among them | 0 (0·0·0) | 0 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | +0.00 | +0.00 | +0.00 | +0.00 | 0 · +0.00 | n ≤ 3 | n ≤ 10 | nc | plain number: cover all of them → 0 seen trades, Σ +0.00 |  |


**Opposite direction, 60-min bar (hold, no cover): the close against L in ATR, counts of the touched trades and their own money (Σ pp of the engine row), by class; Δ = what a cover at that close would have changed** («измерено» / «модель»)

| close vs L | touched seen | stops n · own Σ (cover Δ) | small n · own Σ (cover Δ) | wins n · own Σ (cover Δ) |
|---|---|---|---|---|
| above L by > 1 ATR | 0 | 0 · +0.00 (cover Δ +0.00) | 0 · +0.00 (cover Δ +0.00) | 0 · +0.00 (cover Δ +0.00) |
| above L by 0.5 – 1 | 4 | 2 · -2.59 (cover Δ +0.71) | 1 · -0.11 (cover Δ -1.88) | 1 · +0.23 (cover Δ -0.81) |
| above L by 0 – 0.5 | 34 | 8 · -12.88 (cover Δ +7.29) | 15 · -1.84 (cover Δ -1.80) | 11 · +2.78 (cover Δ -6.89) |
| below L by 0 – 0.5 | 5 | 0 · +0.00 (cover Δ +0.00) | 0 · +0.00 (cover Δ +0.00) | 5 · +3.54 (cover Δ +0.60) |
| below L by 0.5 – 1 | 0 | 0 · +0.00 (cover Δ +0.00) | 0 · +0.00 (cover Δ +0.00) | 0 · +0.00 (cover Δ +0.00) |
| below L by ≥ 1 ATR | 0 | 0 · +0.00 (cover Δ +0.00) | 0 · +0.00 (cover Δ +0.00) | 0 · +0.00 (cover Δ +0.00) |


**Month by month, 60-min bar, d = +0.5 ATR (chosen before the look: the middle of the three forms of the 1D age table) and «always fires»** (changed (st·sm·wi) · Σ Δ pp; the 27 read days as the 17th bucket)

| bucket | trades (st·sm·wi) | rule d = +0.5 ATR | always fires |
|---|---|---|---|
| 2025-08 | 30 (5·12·13) | 5 (0·2·3) · -1.69 | 5 (0·2·3) · -1.69 |
| 2025-09 | 41 (4·18·19) | 5 (1·1·3) · -0.34 | 5 (1·1·3) · -0.34 |
| 2025-10 | 76 (7·31·38) | 7 (3·3·1) · +1.99 | 7 (3·3·1) · +1.99 |
| 2025-11 | 60 (2·21·37) | 9 (1·3·5) · -0.56 | 9 (1·3·5) · -0.56 |
| 2025-12 | 40 (2·17·21) | 3 (1·1·1) · -0.04 | 3 (1·1·1) · -0.04 |
| 2026-01 | 33 (4·11·18) | 2 (0·1·1) · +0.19 | 2 (0·1·1) · +0.19 |
| 2026-02 | 38 (1·13·24) | 2 (0·2·0) · -1.93 | 2 (0·2·0) · -1.93 |
| 2026-03 | 30 (2·15·13) | 1 (0·0·1) · -0.60 | 1 (0·0·1) · -0.60 |
| 2026-04 | 38 (3·13·22) | 2 (2·0·0) · +1.65 | 2 (2·0·0) · +1.65 |
| 2026-05 | 46 (2·17·27) | 2 (0·1·1) · -0.89 | 2 (0·1·1) · -0.89 |
| 2026-06 | 44 (4·18·22) | 1 (1·0·0) · +0.43 | 1 (1·0·0) · +0.43 |
| 2026-07 | 31 (2·11·18) | 1 (0·1·0) · -0.16 | 1 (0·1·0) · -0.16 |
| 2026-08 | 36 (2·15·19) | 2 (1·1·0) · -0.01 | 2 (1·1·0) · -0.01 |
| 2026-09 | 31 (1·10·20) | 0 (0·0·0) · +0.00 | 0 (0·0·0) · +0.00 |
| 2026-10 | 31 (1·13·17) | 1 (0·0·1) · -0.83 | 1 (0·0·1) · -0.83 |
| 2026-11 | 10 (0·4·6) | 0 (0·0·0) · +0.00 | 0 (0·0·0) · +0.00 |
| U27 (read days, seen, used up) | 24 (4·12·8) | 3 (0·2·1) · -0.81 | 3 (0·2·1) · -0.81 |
| Σ seen (16 buckets) | 615 (42·239·334) | 43 (10·16·17) · -2.78 | 43 (10·16·17) · -2.78 |


## Cross-check with Wave 1A (bps form of the same bars) and the verified fact

| setting | fired seen (st·sm·wi) | changed | Δ stops n · Σ | Δ small n · Σ | Δ wins n · Σ | Δ Σ seen | Σ ÷ 16 | 2025 Σ | 2026 Σ | 27 days n · Σ | Σ w/o top 3 | Σ w/o top 10 | stops per 100 fired | twin, price alone (X · n · Σ) | Σ ÷ 16 diff-model |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 30-min, close above L − d, d = -200 bps | 4 (3·1·0) | 4 | 3 · +1.05 | 1 · -1.88 | 0 · +0.00 | -0.83 | -0.05 | +0.77 | -1.60 | 0 · +0.00 | -1.88 | n ≤ 10 | 75.0 | top-4 by close above fill · common 4 | -0.05 |
| 30-min, close above L − d, d = -100 bps | 29 (14·5·10) | 29 | 14 · +10.45 | 5 · -4.36 | 10 · -11.04 | -4.95 | -0.31 | -0.71 | -4.24 | 0 · +0.00 | -9.52 | -13.87 | 48.3 | top-29 by close above fill · common 29 | -0.35 |
| 30-min, close above L − d, d = -50 bps | 53 (17·15·21) | 53 | 17 · +13.21 | 15 · -6.24 | 21 · -18.56 | -11.59 | -0.72 | -6.39 | -5.20 | 3 · -0.81 | -16.15 | -21.64 | 32.1 | top-56 by close above fill · common 56 | -0.75 |
| 30-min, close above L − d, d = 0 bps | 70 (18·25·27) | 70 | 18 · +14.37 | 25 · -6.08 | 27 · -23.16 | -14.87 | -0.93 | -7.83 | -7.03 | 3 · -0.81 | -19.43 | -25.47 | 25.7 | top-73 by close above fill · common 73 | -1.00 |


The fact (Wave 1A `c1.md`, reproduced here): at the 30-min bar, «close above L by more than 100 bps» (d = −100) and «close above the fill by the same top-n» pick the same trades (29 and 29 in common in 1A; the line above prints this run's count): the level adds little beyond the price twin because the fill sits 0 – 24 bps above L (ent_vs_L_bps). Wave 1A's own money of that set −18.78 pp, Δ ÷ 16 pooled −0.35 (diff-model); this run prints the same set in the last column («Σ ÷ 16 diff-model») beside the absolute form.
