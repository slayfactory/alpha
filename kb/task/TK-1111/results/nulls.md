# TK-1111 step 1: the nulls, the selectors and the strata from the stored dumps of sweep 1

Unit: pp a month of the 500 $ deposit (one place, no leverage, engine fills E in the grid), Σ of the 11 fold differences «pick − the base cell of the line, same month» ÷ 11; headline walk = expanding (training from 2025-08, tests 2026-01 … 2026-11), the reversed walk = training from 2026-11 backwards, tests 2026-01 … 2025-12 stepping back (11 folds, the only walk that tests 2025-08 … 2025-12). Trial count N = the variants of the panel (cells), printed per row of the CSV; draws of the re-selection null: 1 000 (the smallest p it can print is 0.001).

Clears = raw p at most 0.05 (rank: one-sided normal p of the z of the within-month ranks; fixed = exact sign flip of the 11 differences, picks held, 2^11 patterns; re-selection = sign flip of every variant's difference per month with the selection redone in each draw); Holm = the step-down adjusted p of the re-selection null within the family of the table, at most 0.05. Found on seen data; a label of the reading.


## the four registered procedures

| panel | procedure | N cells | Σ Δ pp a month | folds >0 / <0 / =0 | worst test month | months <0 (base) | rank z (p) | rank | fixed picks p | fixed | re-selection p | re-sel. | Holm (family) | Holm | null Σ 5th … 95th |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| LAD_K0N | total-expanding | 104,626,080 | 1.94 | 9 / 2 / 0 | 1.02 | 0 (1) | -2.98 (0.0014) | yes | 0.0020 | yes | 0.014 | yes | 0.350 | no | -1.39 … 1.31 |
| LAD_K0N | monthsup-expanding | 104,626,080 | 1.94 | 9 / 2 / 0 | 1.02 | 0 (1) | -2.98 (0.0014) | yes | 0.0020 | yes | 0.014 | yes | 0.350 | no | -1.29 … 1.38 |
| LAD_K0N | total-reversed | 104,626,080 | 2.53 | 7 / 4 / 0 | -0.99 | 2 (4) | -1.91 (0.0284) | yes | 0.0176 | yes | 0.011 | yes | 0.297 | no | -1.75 … 1.80 |
| LAD_K0N | monthsup-reversed | 104,626,080 | 2.48 | 7 / 4 / 0 | -0.99 | 2 (4) | -1.90 (0.0289) | yes | 0.0220 | yes | 0.015 | yes | 0.350 | no | -1.40 … 1.55 |
| LAD_K5N | total-expanding | 104,626,080 | 1.13 | 7 / 4 / 0 | -0.85 | 2 (1) | -1.88 (0.0298) | yes | 0.0513 | no | 0.069 | no | 0.662 | no | -1.24 … 1.20 |
| LAD_K5N | monthsup-expanding | 104,626,080 | 1.17 | 7 / 4 / 0 | -0.85 | 2 (1) | -1.67 (0.0471) | yes | 0.0444 | yes | 0.052 | no | 0.662 | no | -1.13 … 1.19 |
| LAD_K5N | total-reversed | 104,626,080 | 1.14 | 8 / 3 / 0 | -2.82 | 2 (1) | -1.26 (0.1032) | no | 0.1987 | no | 0.134 | no | 0.662 | no | -1.69 … 1.60 |
| LAD_K5N | monthsup-reversed | 104,626,080 | 1.08 | 8 / 3 / 0 | -2.82 | 2 (1) | -1.26 (0.1031) | no | 0.2148 | no | 0.148 | no | 0.662 | no | -1.71 … 1.63 |
| RET_K0N | total-expanding | 28,957,824 | 6.36 | 9 / 2 / 0 | -3.01 | 1 (1) | -2.78 (0.0027) | yes | 0.0068 | yes | 0.071 | no | 0.662 | no | -5.64 … 7.00 |
| RET_K0N | monthsup-expanding | 28,957,824 | 7.89 | 10 / 1 / 0 | 0.70 | 0 (1) | -3.70 (0.0001) | yes | 0.0010 | yes | 0.018 | yes | 0.360 | no | -3.94 … 5.76 |
| RET_K0N | total-reversed | 28,957,824 | 5.09 | 8 / 3 / 0 | -10.55 | 2 (4) | -1.63 (0.0520) | no | 0.0708 | no | 0.101 | no | 0.662 | no | -5.57 … 6.43 |
| RET_K0N | monthsup-reversed | 28,957,824 | 5.87 | 9 / 2 / 0 | -19.39 | 2 (4) | -2.24 (0.0127) | yes | 0.0752 | no | 0.038 | yes | 0.575 | no | -3.56 … 5.07 |
| RET_K5N | total-expanding | 28,957,824 | 3.54 | 9 / 2 / 0 | -0.78 | 1 (1) | -2.29 (0.0111) | yes | 0.0273 | yes | 0.131 | no | 0.662 | no | -4.42 … 5.52 |
| RET_K5N | monthsup-expanding | 28,957,824 | 5.48 | 8 / 3 / 0 | 1.47 | 0 (1) | -2.84 (0.0022) | yes | 0.0073 | yes | 0.031 | yes | 0.557 | no | -3.71 … 4.52 |
| RET_K5N | total-reversed | 28,957,824 | 3.13 | 7 / 4 / 0 | -8.20 | 3 (1) | -0.63 (0.2644) | no | 0.1792 | no | 0.172 | no | 0.662 | no | -4.94 … 5.50 |
| RET_K5N | monthsup-reversed | 28,957,824 | 4.47 | 7 / 4 / 0 | -4.81 | 3 (1) | -0.18 (0.4283) | no | 0.0894 | no | 0.055 | no | 0.662 | no | -3.23 … 4.49 |
| LOT_K0N | total-expanding | 4,043,520 | 2.24 | 7 / 4 / 0 | -4.42 | 2 (1) | -2.14 (0.0160) | yes | 0.0801 | no | 0.036 | yes | 0.575 | no | -1.94 … 1.98 |
| LOT_K0N | monthsup-expanding | 4,043,520 | 2.46 | 6 / 5 / 0 | -2.38 | 1 (1) | -2.10 (0.0177) | yes | 0.0366 | yes | 0.011 | yes | 0.297 | no | -1.41 … 1.44 |
| LOT_K0N | total-reversed | 4,043,520 | 2.30 | 7 / 4 / 0 | -5.74 | 4 (4) | -0.59 (0.2771) | no | 0.1011 | no | 0.040 | yes | 0.575 | no | -2.15 … 2.10 |
| LOT_K0N | monthsup-reversed | 4,043,520 | 2.90 | 8 / 3 / 0 | -5.74 | 3 (4) | -1.59 (0.0557) | no | 0.0259 | yes | 0.016 | yes | 0.350 | no | -1.84 … 2.06 |
| LOT_K5N | total-expanding | 4,043,520 | 2.72 | 10 / 1 / 0 | -3.43 | 1 (1) | -3.68 (0.0001) | yes | 0.0283 | yes | 0.015 | yes | 0.350 | no | -1.67 … 1.90 |
| LOT_K5N | monthsup-expanding | 4,043,520 | 2.15 | 7 / 4 / 0 | -3.57 | 2 (1) | -2.19 (0.0144) | yes | 0.0610 | no | 0.020 | yes | 0.380 | no | -1.32 … 1.60 |
| LOT_K5N | total-reversed | 4,043,520 | 2.59 | 8 / 3 / 0 | -7.23 | 2 (1) | -2.45 (0.0071) | yes | 0.0728 | no | 0.032 | yes | 0.557 | no | -1.95 … 2.19 |
| LOT_K5N | monthsup-reversed | 4,043,520 | 3.16 | 10 / 1 / 0 | -3.57 | 2 (1) | -2.75 (0.0030) | yes | 0.0098 | yes | 0.007 | yes | 0.210 | no | -2.02 … 2.03 |
| RULE_K0N | total-expanding | 64,945,152 | 3.23 | 9 / 2 / 0 | -0.72 | 1 (1) | -4.02 (0.0000) | yes | 0.0029 | yes | 0.001 | yes | 0.040 | yes | -1.78 … 1.84 |
| RULE_K0N | monthsup-expanding | 64,945,152 | 3.23 | 9 / 2 / 0 | -0.72 | 1 (1) | -4.02 (0.0000) | yes | 0.0029 | yes | 0.001 | yes | 0.040 | yes | -1.65 … 1.63 |
| RULE_K0N | total-reversed | 64,945,152 | 3.88 | 8 / 3 / 0 | 0.75 | 0 (4) | -4.12 (0.0000) | yes | 0.0093 | yes | 0.001 | yes | 0.040 | yes | -2.14 … 2.08 |
| RULE_K0N | monthsup-reversed | 64,945,152 | 4.89 | 10 / 1 / 0 | 2.21 | 0 (4) | -4.72 (0.0000) | yes | 0.0034 | yes | 0.001 | yes | 0.040 | yes | -1.76 … 1.98 |
| PORT_K0N | total-expanding | 69,120,000 | 2.92 | 8 / 3 / 0 | -0.30 | 1 (1) | -2.91 (0.0018) | yes | 0.0117 | yes | 0.005 | yes | 0.155 | no | -1.59 … 1.66 |
| PORT_K0N | monthsup-expanding | 69,120,000 | 2.84 | 7 / 4 / 0 | -0.30 | 1 (1) | -2.56 (0.0052) | yes | 0.0142 | yes | 0.003 | yes | 0.102 | no | -1.28 … 1.44 |
| PORT_K0N | total-reversed | 69,120,000 | 4.05 | 10 / 1 / 0 | 1.00 | 0 (4) | -3.96 (0.0000) | yes | 0.0010 | yes | 0.001 | yes | 0.040 | yes | -1.58 … 1.91 |
| PORT_K0N | monthsup-reversed | 69,120,000 | 2.86 | 9 / 2 / 0 | -1.32 | 1 (4) | -2.66 (0.0039) | yes | 0.0024 | yes | 0.001 | yes | 0.040 | yes | -1.29 … 1.56 |
| PORT_K5N | total-expanding | 69,120,000 | 2.23 | 9 / 2 / 0 | -1.77 | 1 (1) | -2.48 (0.0066) | yes | 0.0093 | yes | 0.009 | yes | 0.252 | no | -1.29 … 1.49 |
| PORT_K5N | monthsup-expanding | 69,120,000 | 2.38 | 9 / 2 / 0 | -1.77 | 1 (1) | -2.72 (0.0033) | yes | 0.0068 | yes | 0.004 | yes | 0.132 | no | -1.21 … 1.49 |
| PORT_K5N | total-reversed | 69,120,000 | 2.81 | 9 / 2 / 0 | -0.61 | 1 (1) | -2.37 (0.0090) | yes | 0.0229 | yes | 0.004 | yes | 0.132 | no | -1.58 … 1.92 |
| PORT_K5N | monthsup-reversed | 69,120,000 | 2.34 | 8 / 3 / 0 | -3.74 | 2 (1) | -1.71 (0.0440) | yes | 0.0615 | no | 0.007 | yes | 0.210 | no | -1.49 … 1.82 |
| ENTRY | total-expanding | 2,985,984 | 2.06 | 8 / 3 / 0 | -0.30 | 1 (1) | -1.54 (0.0619) | no | 0.0381 | yes | 0.051 | no | 0.662 | no | -2.01 … 2.05 |
| ENTRY | monthsup-expanding | 2,985,984 | 1.96 | 8 / 3 / 0 | -0.51 | 2 (1) | -1.96 (0.0247) | yes | 0.0200 | yes | 0.065 | no | 0.662 | no | -1.91 … 2.13 |
| ENTRY | total-reversed | 2,985,984 | 1.65 | 7 / 4 / 0 | -3.30 | 1 (4) | -1.81 (0.0348) | yes | 0.0498 | yes | 0.120 | no | 0.662 | no | -2.23 … 2.20 |
| ENTRY | monthsup-reversed | 2,985,984 | 2.19 | 8 / 3 / 0 | -3.30 | 1 (4) | -1.43 (0.0764) | no | 0.0356 | yes | 0.057 | no | 0.662 | no | -2.06 … 2.22 |

## the «worst month first» selectors

| panel | procedure | N cells | Σ Δ pp a month | folds >0 / <0 / =0 | worst test month | months <0 (base) | rank z (p) | rank | fixed picks p | fixed | re-selection p | re-sel. | Holm (family) | Holm | null Σ 5th … 95th |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| LAD_K0N | worst-expanding | 104,626,080 | 2.18 | 9 / 2 / 0 | 0.45 | 0 (1) | -3.37 (0.0004) | yes | 0.0024 | yes | 0.003 | yes | 0.096 | no | -1.14 … 1.16 |
| LAD_K0N | worst-reversed | 104,626,080 | 2.78 | 9 / 2 / 0 | -2.21 | 1 (4) | -2.46 (0.0070) | yes | 0.0107 | yes | 0.002 | yes | 0.072 | no | -1.08 … 1.55 |
| LAD_K0N | upworst-expanding | 104,626,080 | 2.18 | 9 / 2 / 0 | 0.45 | 0 (1) | -3.37 (0.0004) | yes | 0.0024 | yes | 0.003 | yes | 0.096 | no | -1.14 … 1.18 |
| LAD_K0N | upworst-reversed | 104,626,080 | 2.78 | 9 / 2 / 0 | -2.21 | 1 (4) | -2.46 (0.0070) | yes | 0.0107 | yes | 0.002 | yes | 0.072 | no | -1.09 … 1.55 |
| LAD_K5N | worst-expanding | 104,626,080 | 0.40 | 6 / 5 / 0 | -0.68 | 1 (1) | 0.25 (0.5972) | no | 0.2612 | no | 0.219 | no | 1.000 | no | -0.85 … 0.81 |
| LAD_K5N | worst-reversed | 104,626,080 | 0.03 | 8 / 3 / 0 | -3.68 | 2 (1) | 0.43 (0.6658) | no | 0.4912 | no | 0.497 | no | 1.000 | no | -1.61 … 1.51 |
| LAD_K5N | upworst-expanding | 104,626,080 | 0.40 | 6 / 5 / 0 | -0.68 | 1 (1) | 0.25 (0.5972) | no | 0.2612 | no | 0.216 | no | 1.000 | no | -0.84 … 0.80 |
| LAD_K5N | upworst-reversed | 104,626,080 | 0.03 | 8 / 3 / 0 | -3.68 | 2 (1) | 0.43 (0.6658) | no | 0.4912 | no | 0.497 | no | 1.000 | no | -1.62 … 1.51 |
| RET_K0N | worst-expanding | 28,957,824 | 4.07 | 8 / 3 / 0 | -8.55 | 3 (1) | -1.42 (0.0772) | no | 0.0576 | no | 0.083 | no | 1.000 | no | -3.41 … 5.01 |
| RET_K0N | worst-reversed | 28,957,824 | 10.14 | 9 / 2 / 0 | 3.04 | 0 (4) | -3.90 (0.0000) | yes | 0.0024 | yes | 0.003 | yes | 0.096 | no | -2.93 … 4.52 |
| RET_K0N | upworst-expanding | 28,957,824 | 4.07 | 8 / 3 / 0 | -8.55 | 3 (1) | -1.42 (0.0772) | no | 0.0576 | no | 0.080 | no | 1.000 | no | -3.46 … 5.01 |
| RET_K0N | upworst-reversed | 28,957,824 | 10.14 | 9 / 2 / 0 | 3.04 | 0 (4) | -3.90 (0.0000) | yes | 0.0024 | yes | 0.003 | yes | 0.096 | no | -2.91 … 4.52 |
| RET_K5N | worst-expanding | 28,957,824 | 2.96 | 7 / 4 / 0 | -1.56 | 1 (1) | -1.73 (0.0417) | yes | 0.0352 | yes | 0.098 | no | 1.000 | no | -2.99 … 4.20 |
| RET_K5N | worst-reversed | 28,957,824 | 4.67 | 7 / 4 / 0 | -6.46 | 2 (1) | -0.70 (0.2416) | no | 0.0747 | no | 0.041 | yes | 0.983 | no | -3.15 … 4.32 |
| RET_K5N | upworst-expanding | 28,957,824 | 2.96 | 7 / 4 / 0 | -1.56 | 1 (1) | -1.73 (0.0417) | yes | 0.0352 | yes | 0.099 | no | 1.000 | no | -3.14 … 4.23 |
| RET_K5N | upworst-reversed | 28,957,824 | 4.67 | 7 / 4 / 0 | -6.46 | 2 (1) | -0.70 (0.2416) | no | 0.0747 | no | 0.042 | yes | 0.983 | no | -3.13 … 4.33 |
| LOT_K0N | worst-expanding | 4,043,520 | -0.10 | 6 / 5 / 0 | -1.12 | 1 (1) | 0.88 (0.8094) | no | 0.5752 | no | 0.577 | no | 1.000 | no | -1.12 … 1.15 |
| LOT_K0N | worst-reversed | 4,043,520 | 2.17 | 7 / 4 / 0 | -0.83 | 2 (4) | -0.62 (0.2688) | no | 0.0176 | yes | 0.021 | yes | 0.545 | no | -1.49 … 1.82 |
| LOT_K0N | upworst-expanding | 4,043,520 | -0.10 | 6 / 5 / 0 | -1.12 | 1 (1) | 0.88 (0.8094) | no | 0.5752 | no | 0.571 | no | 1.000 | no | -1.13 … 1.17 |
| LOT_K0N | upworst-reversed | 4,043,520 | 2.17 | 7 / 4 / 0 | -0.83 | 2 (4) | -0.62 (0.2688) | no | 0.0176 | yes | 0.021 | yes | 0.545 | no | -1.49 … 1.82 |
| LOT_K5N | worst-expanding | 4,043,520 | -0.36 | 4 / 7 / 0 | -2.20 | 1 (1) | 1.56 (0.9407) | no | 0.7402 | no | 0.721 | no | 1.000 | no | -0.99 … 1.22 |
| LOT_K5N | worst-reversed | 4,043,520 | 3.55 | 10 / 1 / 0 | -1.74 | 2 (1) | -3.03 (0.0012) | yes | 0.0044 | yes | 0.002 | yes | 0.072 | no | -1.99 … 1.97 |
| LOT_K5N | upworst-expanding | 4,043,520 | -0.36 | 4 / 7 / 0 | -2.20 | 1 (1) | 1.56 (0.9407) | no | 0.7402 | no | 0.722 | no | 1.000 | no | -1.03 … 1.22 |
| LOT_K5N | upworst-reversed | 4,043,520 | 3.55 | 10 / 1 / 0 | -1.74 | 2 (1) | -3.03 (0.0012) | yes | 0.0044 | yes | 0.002 | yes | 0.072 | no | -1.99 … 1.97 |
| RULE_K0N | worst-expanding | 64,945,152 | 4.11 | 10 / 1 / 0 | 0.30 | 0 (1) | -4.72 (0.0000) | yes | 0.0024 | yes | 0.001 | yes | 0.040 | yes | -1.44 … 1.61 |
| RULE_K0N | worst-reversed | 64,945,152 | 0.40 | 4 / 7 / 0 | -3.38 | 2 (4) | -0.61 (0.2713) | no | 0.3979 | no | 0.306 | no | 1.000 | no | -1.54 … 1.66 |
| RULE_K0N | upworst-expanding | 64,945,152 | 4.11 | 10 / 1 / 0 | 0.30 | 0 (1) | -4.72 (0.0000) | yes | 0.0024 | yes | 0.001 | yes | 0.040 | yes | -1.40 … 1.56 |
| RULE_K0N | upworst-reversed | 64,945,152 | 0.40 | 4 / 7 / 0 | -3.38 | 2 (4) | -0.61 (0.2713) | no | 0.3979 | no | 0.306 | no | 1.000 | no | -1.54 … 1.66 |
| PORT_K0N | worst-expanding | 69,120,000 | 2.19 | 7 / 4 / 0 | -0.30 | 1 (1) | -1.65 (0.0495) | yes | 0.0146 | yes | 0.001 | yes | 0.040 | yes | -1.22 … 1.22 |
| PORT_K0N | worst-reversed | 69,120,000 | 2.22 | 9 / 2 / 0 | -3.09 | 2 (4) | -1.63 (0.0515) | no | 0.0127 | yes | 0.003 | yes | 0.096 | no | -0.86 … 1.32 |
| PORT_K0N | upworst-expanding | 69,120,000 | 2.19 | 7 / 4 / 0 | -0.30 | 1 (1) | -1.65 (0.0495) | yes | 0.0146 | yes | 0.001 | yes | 0.040 | yes | -1.33 … 1.27 |
| PORT_K0N | upworst-reversed | 69,120,000 | 2.22 | 9 / 2 / 0 | -3.09 | 2 (4) | -1.63 (0.0515) | no | 0.0127 | yes | 0.003 | yes | 0.096 | no | -0.87 … 1.29 |
| PORT_K5N | worst-expanding | 69,120,000 | 1.10 | 6 / 5 / 0 | -1.45 | 1 (1) | -0.60 (0.2754) | no | 0.0610 | no | 0.055 | no | 1.000 | no | -1.05 … 1.10 |
| PORT_K5N | worst-reversed | 69,120,000 | 0.99 | 8 / 3 / 0 | -3.74 | 1 (1) | -0.88 (0.1896) | no | 0.1885 | no | 0.140 | no | 1.000 | no | -1.18 … 1.72 |
| PORT_K5N | upworst-expanding | 69,120,000 | 1.10 | 6 / 5 / 0 | -1.45 | 1 (1) | -0.60 (0.2754) | no | 0.0610 | no | 0.048 | yes | 1.000 | no | -1.02 … 1.05 |
| PORT_K5N | upworst-reversed | 69,120,000 | 0.53 | 5 / 6 / 0 | -3.74 | 1 (1) | 0.45 (0.6722) | no | 0.2808 | no | 0.241 | no | 1.000 | no | -1.07 … 1.71 |
| ENTRY | worst-expanding | 2,985,984 | -0.56 | 6 / 5 / 0 | -8.62 | 1 (1) | -0.48 (0.3172) | no | 0.5864 | no | 0.670 | no | 1.000 | no | -2.00 … 2.09 |
| ENTRY | worst-reversed | 2,985,984 | 1.49 | 9 / 2 / 0 | -3.62 | 1 (4) | -1.11 (0.1339) | no | 0.0527 | no | 0.111 | no | 1.000 | no | -2.10 … 2.00 |
| ENTRY | upworst-expanding | 2,985,984 | -0.56 | 6 / 5 / 0 | -8.62 | 1 (1) | -0.48 (0.3172) | no | 0.5864 | no | 0.681 | no | 1.000 | no | -1.96 … 1.95 |
| ENTRY | upworst-reversed | 2,985,984 | 1.49 | 9 / 2 / 0 | -3.62 | 1 (4) | -1.11 (0.1339) | no | 0.0527 | no | 0.111 | no | 1.000 | no | -2.16 … 2.00 |

## the sum inside strata of the loss of one stop (|loss per stop| at most 1.6 / 2.5 / 3.3 % of the deposit)

| panel | procedure | N cells | Σ Δ pp a month | folds >0 / <0 / =0 | worst test month | months <0 (base) | rank z (p) | rank | fixed picks p | fixed | re-selection p | re-sel. | Holm (family) | Holm | null Σ 5th … 95th |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| LAD_K0N | total-expanding-lps1.6 | 24,144,480 | 0.53 | 5 / 6 / 0 | -0.21 | 1 (1) | -2.05 (0.0200) | yes | 0.1489 | no | 0.193 | no | 1.000 | no | -1.02 … 1.09 |
| LAD_K0N | total-reversed-lps1.6 | 24,144,480 | 0.52 | 8 / 3 / 0 | -1.92 | 1 (4) | -1.42 (0.0774) | no | 0.2197 | no | 0.265 | no | 1.000 | no | -1.35 … 1.46 |
| LAD_K0N | total-expanding-lps2.5 | 40,240,800 | 1.76 | 8 / 3 / 0 | -0.88 | 1 (1) | -2.59 (0.0048) | yes | 0.0244 | yes | 0.012 | yes | 0.539 | no | -1.14 … 1.26 |
| LAD_K0N | total-reversed-lps2.5 | 40,240,800 | 1.63 | 7 / 4 / 0 | 0.51 | 0 (4) | -1.56 (0.0589) | no | 0.0693 | no | 0.046 | yes | 1.000 | no | -1.59 … 1.56 |
| LAD_K0N | total-expanding-lps3.3 | 56,337,120 | 2.14 | 9 / 2 / 0 | 1.02 | 0 (1) | -3.57 (0.0002) | yes | 0.0020 | yes | 0.003 | yes | 0.159 | no | -1.29 … 1.26 |
| LAD_K0N | total-reversed-lps3.3 | 56,337,120 | 2.92 | 9 / 2 / 0 | -0.99 | 1 (4) | -2.59 (0.0047) | yes | 0.0078 | yes | 0.003 | yes | 0.159 | no | -1.60 … 1.65 |
| LAD_K5N | total-expanding-lps1.6 | 24,144,480 | 0.80 | 6 / 5 / 0 | -1.68 | 1 (1) | -2.49 (0.0064) | yes | 0.0498 | yes | 0.113 | no | 1.000 | no | -1.00 … 1.10 |
| LAD_K5N | total-reversed-lps1.6 | 24,144,480 | 0.60 | 6 / 5 / 0 | -2.03 | 1 (1) | -1.32 (0.0940) | no | 0.2100 | no | 0.232 | no | 1.000 | no | -1.25 … 1.29 |
| LAD_K5N | total-expanding-lps2.5 | 40,240,800 | 1.11 | 6 / 5 / 0 | -0.45 | 1 (1) | -2.59 (0.0048) | yes | 0.0786 | no | 0.064 | no | 1.000 | no | -1.06 … 1.16 |
| LAD_K5N | total-reversed-lps2.5 | 40,240,800 | 1.14 | 6 / 5 / 0 | 0.61 | 0 (1) | -1.09 (0.1385) | no | 0.1348 | no | 0.106 | no | 1.000 | no | -1.38 … 1.46 |
| LAD_K5N | total-expanding-lps3.3 | 48,388,752 | 0.77 | 6 / 5 / 0 | -0.82 | 3 (1) | -2.04 (0.0206) | yes | 0.1772 | no | 0.155 | no | 1.000 | no | -1.15 … 1.22 |
| LAD_K5N | total-reversed-lps3.3 | 48,388,752 | 1.09 | 6 / 5 / 0 | 0.61 | 0 (1) | -0.89 (0.1859) | no | 0.1460 | no | 0.145 | no | 1.000 | no | -1.53 … 1.58 |
| RET_K0N | total-expanding-lps1.6 | 13,771,296 | 0.62 | 4 / 7 / 0 | -4.64 | 4 (1) | 0.41 (0.6591) | no | 0.3745 | no | 0.377 | no | 1.000 | no | -3.79 … 5.08 |
| RET_K0N | total-reversed-lps1.6 | 13,771,296 | 2.51 | 7 / 4 / 0 | -10.83 | 5 (4) | 0.19 (0.5769) | no | 0.2808 | no | 0.193 | no | 1.000 | no | -4.32 … 5.30 |
| RET_K0N | total-expanding-lps2.5 | 14,478,912 | 3.04 | 6 / 5 / 0 | -4.62 | 3 (1) | -0.85 (0.1975) | no | 0.0879 | no | 0.190 | no | 1.000 | no | -4.52 … 6.02 |
| RET_K0N | total-reversed-lps2.5 | 14,478,912 | 3.46 | 5 / 6 / 0 | -7.98 | 6 (4) | 0.61 (0.7286) | no | 0.2202 | no | 0.150 | no | 1.000 | no | -4.51 … 5.56 |
| RET_K0N | total-expanding-lps3.3 | 25,520,832 | 1.54 | 6 / 5 / 0 | -7.82 | 3 (1) | 0.06 (0.5234) | no | 0.2310 | no | 0.309 | no | 1.000 | no | -4.26 … 5.96 |
| RET_K0N | total-reversed-lps3.3 | 25,520,832 | 3.46 | 5 / 6 / 0 | -7.98 | 6 (4) | 0.65 (0.7406) | no | 0.2202 | no | 0.144 | no | 1.000 | no | -4.48 … 5.53 |
| RET_K5N | total-expanding-lps1.6 | 13,752,720 | 2.23 | 6 / 5 / 0 | -0.63 | 1 (1) | -1.57 (0.0580) | no | 0.0820 | no | 0.165 | no | 1.000 | no | -3.04 … 4.26 |
| RET_K5N | total-reversed-lps1.6 | 13,752,720 | 3.25 | 6 / 5 / 0 | -6.03 | 3 (1) | -1.60 (0.0548) | no | 0.1572 | no | 0.102 | no | 1.000 | no | -3.56 … 4.47 |
| RET_K5N | total-expanding-lps2.5 | 14,478,912 | 1.70 | 6 / 5 / 0 | -0.63 | 1 (1) | -1.36 (0.0872) | no | 0.0796 | no | 0.256 | no | 1.000 | no | -3.65 … 4.94 |
| RET_K5N | total-reversed-lps2.5 | 14,478,912 | 2.09 | 6 / 5 / 0 | -7.63 | 3 (1) | -0.32 (0.3760) | no | 0.2803 | no | 0.216 | no | 1.000 | no | -3.87 … 4.87 |
| RET_K5N | total-expanding-lps3.3 | 16,438,464 | 2.29 | 7 / 4 / 0 | -7.23 | 2 (1) | -1.23 (0.1099) | no | 0.1406 | no | 0.208 | no | 1.000 | no | -3.57 … 4.84 |
| RET_K5N | total-reversed-lps3.3 | 16,438,464 | 2.09 | 6 / 5 / 0 | -7.63 | 3 (1) | -0.18 (0.4278) | no | 0.2803 | no | 0.215 | no | 1.000 | no | -3.82 … 4.87 |
| LOT_K0N | total-expanding-lps1.6 | 1,368,576 | 0.54 | 6 / 5 / 0 | -0.81 | 2 (1) | -0.96 (0.1693) | no | 0.2207 | no | 0.229 | no | 1.000 | no | -1.26 … 1.16 |
| LOT_K0N | total-reversed-lps1.6 | 1,368,576 | 0.28 | 6 / 5 / 0 | -10.68 | 2 (4) | -0.03 (0.4900) | no | 0.4053 | no | 0.399 | no | 1.000 | no | -1.88 … 1.74 |
| LOT_K0N | total-expanding-lps2.5 | 2,052,864 | 0.98 | 6 / 5 / 0 | -0.19 | 1 (1) | -1.45 (0.0734) | no | 0.0610 | no | 0.091 | no | 1.000 | no | -1.27 … 1.23 |
| LOT_K0N | total-reversed-lps2.5 | 2,052,864 | 0.70 | 5 / 6 / 0 | -6.36 | 3 (4) | 0.06 (0.5226) | no | 0.2700 | no | 0.257 | no | 1.000 | no | -1.85 … 1.77 |
| LOT_K0N | total-expanding-lps3.3 | 2,488,320 | 1.92 | 9 / 2 / 0 | 0.13 | 0 (1) | -2.50 (0.0061) | yes | 0.0088 | yes | 0.012 | yes | 0.539 | no | -1.38 … 1.33 |
| LOT_K0N | total-reversed-lps3.3 | 2,488,320 | 1.12 | 6 / 5 / 0 | -2.08 | 3 (4) | 0.43 (0.6665) | no | 0.1426 | no | 0.142 | no | 1.000 | no | -1.93 … 1.78 |
| LOT_K5N | total-expanding-lps1.6 | 1,306,368 | 0.81 | 7 / 4 / 0 | -3.51 | 1 (1) | -1.47 (0.0713) | no | 0.1069 | no | 0.123 | no | 1.000 | no | -1.17 … 1.24 |
| LOT_K5N | total-reversed-lps1.6 | 1,306,368 | 1.65 | 7 / 4 / 0 | -6.22 | 1 (1) | -1.92 (0.0276) | yes | 0.0903 | no | 0.039 | yes | 1.000 | no | -1.51 … 1.48 |
| LOT_K5N | total-expanding-lps2.5 | 1,928,448 | 1.74 | 9 / 2 / 0 | -1.14 | 1 (1) | -3.74 (0.0001) | yes | 0.0049 | yes | 0.018 | yes | 0.719 | no | -1.22 … 1.28 |
| LOT_K5N | total-reversed-lps2.5 | 1,928,448 | 1.08 | 7 / 4 / 0 | -5.35 | 2 (1) | -1.21 (0.1128) | no | 0.1538 | no | 0.138 | no | 1.000 | no | -1.57 … 1.56 |
| LOT_K5N | total-expanding-lps3.3 | 2,363,904 | 1.51 | 7 / 4 / 0 | -1.56 | 1 (1) | -2.45 (0.0072) | yes | 0.0474 | yes | 0.031 | yes | 1.000 | no | -1.23 … 1.28 |
| LOT_K5N | total-reversed-lps3.3 | 2,363,904 | 1.01 | 7 / 4 / 0 | -5.35 | 2 (1) | -1.04 (0.1499) | no | 0.1665 | no | 0.159 | no | 1.000 | no | -1.56 … 1.57 |
| RULE_K0N | total-expanding-lps1.6 | 27,853,632 | 2.17 | 7 / 4 / 0 | -1.66 | 1 (1) | -3.03 (0.0012) | yes | 0.0234 | yes | 0.025 | yes | 0.899 | no | -1.64 … 1.74 |
| RULE_K0N | total-reversed-lps1.6 | 27,853,632 | 2.73 | 10 / 1 / 0 | -1.07 | 1 (4) | -4.50 (0.0000) | yes | 0.0083 | yes | 0.010 | yes | 0.469 | no | -1.79 … 1.92 |
| RULE_K0N | total-expanding-lps2.5 | 44,649,792 | 3.01 | 9 / 2 / 0 | 0.30 | 0 (1) | -4.11 (0.0000) | yes | 0.0029 | yes | 0.002 | yes | 0.112 | no | -1.70 … 1.89 |
| RULE_K0N | total-reversed-lps2.5 | 44,649,792 | 3.57 | 9 / 2 / 0 | -1.42 | 1 (4) | -4.28 (0.0000) | yes | 0.0068 | yes | 0.002 | yes | 0.112 | no | -1.95 … 2.04 |
| RULE_K0N | total-expanding-lps3.3 | 55,287,360 | 3.59 | 8 / 3 / 0 | -0.72 | 1 (1) | -4.22 (0.0000) | yes | 0.0049 | yes | 0.001 | yes | 0.060 | no | -1.79 … 1.85 |
| RULE_K0N | total-reversed-lps3.3 | 55,287,360 | 4.47 | 9 / 2 / 0 | 0.75 | 0 (4) | -4.79 (0.0000) | yes | 0.0029 | yes | 0.001 | yes | 0.060 | no | -2.01 … 2.07 |
| PORT_K0N | total-expanding-lps1.6 | 17,280,000 | 1.88 | 7 / 4 / 0 | -1.47 | 1 (1) | -2.74 (0.0031) | yes | 0.0386 | yes | 0.024 | yes | 0.887 | no | -1.30 … 1.58 |
| PORT_K0N | total-reversed-lps1.6 | 17,280,000 | 2.61 | 8 / 3 / 0 | -2.15 | 1 (4) | -3.63 (0.0001) | yes | 0.0107 | yes | 0.009 | yes | 0.432 | no | -1.33 … 1.64 |
| PORT_K0N | total-expanding-lps2.5 | 34,560,000 | 2.78 | 8 / 3 / 0 | -0.30 | 1 (1) | -3.16 (0.0008) | yes | 0.0093 | yes | 0.005 | yes | 0.255 | no | -1.34 … 1.71 |
| PORT_K0N | total-reversed-lps2.5 | 34,560,000 | 3.60 | 9 / 2 / 0 | 0.16 | 0 (4) | -3.60 (0.0002) | yes | 0.0049 | yes | 0.001 | yes | 0.060 | no | -1.56 … 1.94 |
| PORT_K0N | total-expanding-lps3.3 | 51,840,000 | 3.12 | 8 / 3 / 0 | -0.30 | 1 (1) | -3.05 (0.0012) | yes | 0.0073 | yes | 0.002 | yes | 0.112 | no | -1.45 … 1.72 |
| PORT_K0N | total-reversed-lps3.3 | 51,840,000 | 4.10 | 10 / 1 / 0 | 1.00 | 0 (4) | -4.20 (0.0000) | yes | 0.0010 | yes | 0.001 | yes | 0.060 | no | -1.49 … 1.91 |
| PORT_K5N | total-expanding-lps1.6 | 17,280,000 | 1.80 | 8 / 3 / 0 | -2.95 | 1 (1) | -2.88 (0.0020) | yes | 0.0239 | yes | 0.016 | yes | 0.687 | no | -1.16 … 1.39 |
| PORT_K5N | total-reversed-lps1.6 | 17,280,000 | 2.05 | 7 / 4 / 0 | -1.97 | 1 (1) | -3.07 (0.0011) | yes | 0.0371 | yes | 0.019 | yes | 0.740 | no | -1.29 … 1.71 |
| PORT_K5N | total-expanding-lps2.5 | 34,560,000 | 2.06 | 6 / 5 / 0 | -1.77 | 1 (1) | -2.65 (0.0040) | yes | 0.0303 | yes | 0.016 | yes | 0.687 | no | -1.26 … 1.56 |
| PORT_K5N | total-reversed-lps2.5 | 34,560,000 | 2.10 | 7 / 4 / 0 | 0.53 | 0 (1) | -2.12 (0.0169) | yes | 0.0752 | no | 0.032 | yes | 1.000 | no | -1.48 … 1.88 |
| PORT_K5N | total-expanding-lps3.3 | 34,560,000 | 2.06 | 6 / 5 / 0 | -1.77 | 1 (1) | -2.65 (0.0040) | yes | 0.0303 | yes | 0.016 | yes | 0.687 | no | -1.26 … 1.56 |
| PORT_K5N | total-reversed-lps3.3 | 34,560,000 | 2.10 | 7 / 4 / 0 | 0.53 | 0 (1) | -2.12 (0.0169) | yes | 0.0752 | no | 0.032 | yes | 1.000 | no | -1.48 … 1.88 |
| ENTRY | total-expanding-lps1.6 | 536,544 | 0.75 | 6 / 5 / 0 | -2.79 | 1 (1) | -0.44 (0.3303) | no | 0.2144 | no | 0.230 | no | 1.000 | no | -1.52 … 1.78 |
| ENTRY | total-reversed-lps1.6 | 536,544 | 1.25 | 4 / 7 / 0 | -2.56 | 2 (4) | -0.27 (0.3952) | no | 0.1875 | no | 0.166 | no | 1.000 | no | -1.66 … 2.08 |
| ENTRY | total-expanding-lps2.5 | 1,423,008 | 2.62 | 10 / 1 / 0 | 1.54 | 0 (1) | -3.04 (0.0012) | yes | 0.0103 | yes | 0.008 | yes | 0.400 | no | -1.49 … 1.79 |
| ENTRY | total-reversed-lps2.5 | 1,423,008 | 2.81 | 8 / 3 / 0 | -0.93 | 1 (4) | -2.37 (0.0089) | yes | 0.0254 | yes | 0.011 | yes | 0.505 | no | -1.93 … 2.17 |
| ENTRY | total-expanding-lps3.3 | 1,539,648 | 2.42 | 8 / 3 / 0 | -0.30 | 1 (1) | -2.29 (0.0110) | yes | 0.0098 | yes | 0.019 | yes | 0.740 | no | -1.48 … 1.81 |
| ENTRY | total-reversed-lps3.3 | 1,539,648 | 2.99 | 9 / 2 / 0 | -0.93 | 1 (4) | -2.93 (0.0017) | yes | 0.0034 | yes | 0.008 | yes | 0.400 | no | -1.99 … 2.15 |

## Per line: which nulls the registered readings clear (total / months-up × expanding / reversed)

| panel | rank | fixed picks | re-selection | Holm (family of 40) |
|---|---|---|---|---|
| LAD_K0N | 4 of 4 (Te, Me, Tr, Mr) | 4 of 4 (Te, Me, Tr, Mr) | 4 of 4 (Te, Me, Tr, Mr) | 0 of 4 |
| LAD_K5N | 2 of 4 (Te, Me) | 1 of 4 (Me) | 0 of 4 | 0 of 4 |
| RET_K0N | 3 of 4 (Te, Me, Mr) | 2 of 4 (Te, Me) | 2 of 4 (Me, Mr) | 0 of 4 |
| RET_K5N | 2 of 4 (Te, Me) | 2 of 4 (Te, Me) | 1 of 4 (Me) | 0 of 4 |
| LOT_K0N | 2 of 4 (Te, Me) | 2 of 4 (Me, Mr) | 4 of 4 (Te, Me, Tr, Mr) | 0 of 4 |
| LOT_K5N | 4 of 4 (Te, Me, Tr, Mr) | 2 of 4 (Te, Mr) | 4 of 4 (Te, Me, Tr, Mr) | 0 of 4 |
| RULE_K0N | 4 of 4 (Te, Me, Tr, Mr) | 4 of 4 (Te, Me, Tr, Mr) | 4 of 4 (Te, Me, Tr, Mr) | 4 of 4 (Te, Me, Tr, Mr) |
| PORT_K0N | 4 of 4 (Te, Me, Tr, Mr) | 4 of 4 (Te, Me, Tr, Mr) | 4 of 4 (Te, Me, Tr, Mr) | 2 of 4 (Tr, Mr) |
| PORT_K5N | 4 of 4 (Te, Me, Tr, Mr) | 3 of 4 (Te, Me, Tr) | 4 of 4 (Te, Me, Tr, Mr) | 0 of 4 |
| ENTRY | 2 of 4 (Me, Tr) | 4 of 4 (Te, Me, Tr, Mr) | 0 of 4 | 0 of 4 |

(T = total, M = months-up, e = expanding, r = reversed.)

