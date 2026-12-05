A trades 422 (A1 257, A2 165); joined to a candidate row 422, missing 0

- gate ftab vs dissect, age_last_min: 422/422 equal
- gate ftab vs dissect, age_first_min: 422/422 equal
- gate ftab vs dissect, span_min: 422/422 equal
- gate ftab vs dissect, gap1_min: 422/422 equal
- gate ftab vs dissect, n_mem: 422/422 equal
- gate ftab vs dissect, natr30: 422/422 equal
- gate ftab vs dissect, n4_any_t5: 422/422 equal
- gate ftab vs dissect, n4_4h_t5: 422/422 equal
- gate ftab vs dissect, n4_1d_t5: 422/422 equal

**N4 true HTF swing low (4h or 1d, k=1) within 0.2 % of L, closed before the first pivot**

| group | A1 n · Σ $ · mean · stops n/$ | A2 n · Σ $ · mean · stops n/$ | A n · Σ $ · mean · stops n/$ |
|---|---|---|---|
| level | 16 · -31.3 · -1.96 · 1/-33 | 7 · +37.0 · +5.29 · 0/+0 | 23 · +5.7 · +0.25 · 1/-33 |
| no level | 222 · +419.1 · +1.89 · 19/-695 | 157 · +359.7 · +2.29 · 11/-388 | 379 · +778.7 · +2.05 · 30/-1083 |
| NA | 19 · +48.6 · +2.56 · 1/-64 | 1 · +10.6 · +10.61 · 0/+0 | 20 · +59.2 · +2.96 · 1/-64 |

**N4 true HTF swing low (4h or 1d, k=1) within 0.5 % of L, closed before the first pivot**

| group | A1 n · Σ $ · mean · stops n/$ | A2 n · Σ $ · mean · stops n/$ | A n · Σ $ · mean · stops n/$ |
|---|---|---|---|
| level | 40 · +86.2 · +2.16 · 2/-66 | 19 · +51.4 · +2.71 · 0/+0 | 59 · +137.7 · +2.33 · 2/-66 |
| no level | 198 · +301.5 · +1.52 · 18/-662 | 145 · +345.3 · +2.38 · 11/-388 | 343 · +646.8 · +1.89 · 29/-1050 |
| NA | 19 · +48.6 · +2.56 · 1/-64 | 1 · +10.6 · +10.61 · 0/+0 | 20 · +59.2 · +2.96 · 1/-64 |

**N4 true HTF swing low (4h or 1d, k=1) within 1.0 % of L, closed before the first pivot**

| group | A1 n · Σ $ · mean · stops n/$ | A2 n · Σ $ · mean · stops n/$ | A n · Σ $ · mean · stops n/$ |
|---|---|---|---|
| level | 64 · +185.1 · +2.89 · 4/-131 | 37 · +43.4 · +1.17 · 3/-128 | 101 · +228.5 · +2.26 · 7/-259 |
| no level | 174 · +202.7 · +1.16 · 16/-597 | 127 · +353.3 · +2.78 · 8/-260 | 301 · +556.0 · +1.85 · 24/-857 |
| NA | 19 · +48.6 · +2.56 · 1/-64 | 1 · +10.6 · +10.61 · 0/+0 | 20 · +59.2 · +2.96 · 1/-64 |

**N4 4h only, 0.5 %**

| group | A1 n · Σ $ · mean · stops n/$ | A2 n · Σ $ · mean · stops n/$ | A n · Σ $ · mean · stops n/$ |
|---|---|---|---|
| level | 40 · +86.2 · +2.16 · 2/-66 | 19 · +51.4 · +2.71 · 0/+0 | 59 · +137.7 · +2.33 · 2/-66 |
| no level | 198 · +301.5 · +1.52 · 18/-662 | 145 · +345.3 · +2.38 · 11/-388 | 343 · +646.8 · +1.89 · 29/-1050 |
| NA | 19 · +48.6 · +2.56 · 1/-64 | 1 · +10.6 · +10.61 · 0/+0 | 20 · +59.2 · +2.96 · 1/-64 |

**N4 1d only, 0.5 %**

| group | A1 n · Σ $ · mean · stops n/$ | A2 n · Σ $ · mean · stops n/$ | A n · Σ $ · mean · stops n/$ |
|---|---|---|---|
| level | 4 · +47.8 · +11.96 · 0/+0 | 1 · +7.3 · +7.35 · 0/+0 | 5 · +55.2 · +11.03 · 0/+0 |
| no level | 235 · +340.8 · +1.45 · 20/-728 | 163 · +389.3 · +2.39 · 11/-388 | 398 · +730.1 · +1.83 · 31/-1116 |
| NA | 18 · +47.7 · +2.65 · 1/-64 | 1 · +10.6 · +10.61 · 0/+0 | 19 · +58.3 · +3.07 · 1/-64 |
- criterion t2 A1: mean with level -1.96 (n 16) vs without +1.89 (n 222) -> NOT ok
- criterion t2 A2: mean with level +5.29 (n 7) vs without +2.29 (n 157) -> ok
- criterion t5 A1: mean with level +2.16 (n 40) vs without +1.52 (n 198) -> ok
- criterion t5 A2: mean with level +2.71 (n 19) vs without +2.38 (n 145) -> ok
- criterion t10 A1: mean with level +2.89 (n 64) vs without +1.16 (n 174) -> ok
- criterion t10 A2: mean with level +1.17 (n 37) vs without +2.78 (n 127) -> NOT ok
- criterion no-level set t5 A1: n 198 Σ +301.5 -> NOT ok
- criterion no-level set t5 A2: n 145 Σ +345.3 -> NOT ok

**N4 engine cell: NOT added** (the written criterion)


**N5 as written: room = (L − lowest 30m low of the last 7 d) / L, in first takes (1 take = 1 × engine NATR of minute t−1); members' own lows included**

| group | A1 n · Σ $ · mean · stops n/$ | A2 n · Σ $ · mean · stops n/$ | A n · Σ $ · mean · stops n/$ |
|---|---|---|---|
| 0 (L is the 7 d floor) | 3 · -2.5 · -0.83 · 1/-34 | 0 | 3 · -2.5 · -0.83 · 1/-34 |
| (0, 1) take | 15 · +35.0 · +2.34 · 1/-34 | 6 · +26.8 · +4.46 · 0/+0 | 21 · +61.8 · +2.94 · 1/-34 |
| [1, 2) takes | 4 · +49.4 · +12.34 · 0/+0 | 3 · -0.3 · -0.09 · 0/+0 | 7 · +49.1 · +7.02 · 0/+0 |
| [2, 4) takes | 2 · +1.2 · +0.59 · 0/+0 | 3 · +14.9 · +4.97 · 0/+0 | 5 · +16.1 · +3.22 · 0/+0 |
| >= 4 takes | 233 · +353.2 · +1.52 · 19/-724 | 153 · +365.9 · +2.39 · 11/-388 | 386 · +719.1 · +1.86 · 30/-1112 |
| NA | 0 | 0 | 0 |

**N5x: the same with the members' 30m bars (±2 bars) EXCLUDED from the 7 d floor — an OLDER low below the support**

| group | A1 n · Σ $ · mean · stops n/$ | A2 n · Σ $ · mean · stops n/$ | A n · Σ $ · mean · stops n/$ |
|---|---|---|---|
| < 0 (no older low below L) | 16 · +65.6 · +4.10 · 1/-34 | 6 · +26.8 · +4.46 · 0/+0 | 22 · +92.3 · +4.20 · 1/-34 |
| [0, 1) take | 2 · -33.0 · -16.50 · 1/-34 | 0 | 2 · -33.0 · -16.50 · 1/-34 |
| [1, 2) takes | 4 · +49.4 · +12.34 · 0/+0 | 3 · -0.3 · -0.09 · 0/+0 | 7 · +49.1 · +7.02 · 0/+0 |
| [2, 4) takes | 2 · +1.2 · +0.59 · 0/+0 | 3 · +14.9 · +4.97 · 0/+0 | 5 · +16.1 · +3.22 · 0/+0 |
| >= 4 takes | 233 · +353.2 · +1.52 · 19/-724 | 153 · +365.9 · +2.39 · 11/-388 | 386 · +719.1 · +1.86 · 30/-1112 |
| NA | 0 | 0 | 0 |

A total: 422 · +843.6 · +2.00 · 32/-1180  (n · Σ $ · mean · stops n/$)
