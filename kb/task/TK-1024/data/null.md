# TK-1024 — the affected-setups null column (FIX 2 of the result critic; same-count month-stratified, 400 draws; pp a month; no engine)

Definition and what it sees: `tools/p42/tk1024/null.py` header. Δ = Σ (cell − base) over the affected setups of the year / months of the year; p50 / p95 of the same sum over a same-count month-stratified random set of setups of base ∪ cell. «> p95» / «> p50» as the RULEBOOK §4 «кандидат» reading (> p95 in one year and > p50 in the other).

| cell | line | year | affected n | Δ | null p50 | null p95 | P(null ≥ Δ) | Δ − p50 | > p95 | > p50 | short draws |
|---|---|---|---|---|---|---|---|---|---|---|---|
| far take alone (2,5; ×2) | K0N | 2025 | 129 | +1.38 | +0.80 | +1.54 | 0.092 | +0.58 | no | yes | 0 |
| far take alone (2,5; ×2) | K0N | 2026 | 195 | +0.28 | +0.09 | +0.43 | 0.150 | +0.19 | no | yes | 0 |
| far take alone (2,5; ×2) | K5N | 2025 | 118 | +0.65 | +0.38 | +0.92 | 0.235 | +0.27 | no | yes | 0 |
| far take alone (2,5; ×2) | K5N | 2026 | 177 | +0.50 | +0.22 | +0.57 | 0.105 | +0.27 | no | yes | 0 |
| stop 10 % alone (×1) | K0N | 2025 | 30 | +0.97 | +0.30 | +1.40 | 0.190 | +0.67 | no | yes | 0 |
| stop 10 % alone (×1) | K0N | 2026 | 24 | +1.09 | +0.09 | +0.49 | 0.000 | +1.00 | yes | yes | 0 |
| stop 10 % alone (×1) | K5N | 2025 | 23 | +0.77 | +0.22 | +1.17 | 0.155 | +0.55 | no | yes | 0 |
| stop 10 % alone (×1) | K5N | 2026 | 16 | +0.97 | +0.00 | +0.34 | 0.000 | +0.97 | yes | yes | 0 |
| stop 6 % alone (×1) | K0N | 2025 | 26 | +2.11 | +0.28 | +1.22 | 0.003 | +1.83 | yes | yes | 0 |
| stop 6 % alone (×1) | K0N | 2026 | 23 | +1.11 | +0.06 | +0.43 | 0.003 | +1.05 | yes | yes | 0 |
| stop 6 % alone (×1) | K5N | 2025 | 19 | +1.51 | +0.22 | +0.98 | 0.000 | +1.28 | yes | yes | 0 |
| stop 6 % alone (×1) | K5N | 2026 | 16 | +0.61 | +0.00 | +0.29 | 0.000 | +0.61 | yes | yes | 0 |
| stop 4 % alone (×1) | K0N | 2025 | 23 | +0.68 | +0.13 | +0.79 | 0.090 | +0.55 | no | yes | 0 |
| stop 4 % alone (×1) | K0N | 2026 | 21 | +0.81 | +0.00 | +0.34 | 0.000 | +0.81 | yes | yes | 0 |
| stop 4 % alone (×1) | K5N | 2025 | 17 | +0.37 | +0.00 | +0.61 | 0.188 | +0.37 | no | yes | 0 |
| stop 4 % alone (×1) | K5N | 2026 | 14 | +0.28 | +0.00 | +0.13 | 0.018 | +0.28 | yes | yes | 0 |
| both S 4; ×2 | K0N | 2025 | 151 | +2.06 | +1.30 | +2.35 | 0.120 | +0.76 | no | yes | 0 |
| both S 4; ×2 | K0N | 2026 | 216 | +1.17 | +0.73 | +1.38 | 0.133 | +0.45 | no | yes | 0 |
| both S 4; ×2 | K5N | 2025 | 135 | +0.97 | +0.66 | +1.60 | 0.305 | +0.31 | no | yes | 0 |
| both S 4; ×2 | K5N | 2026 | 191 | +0.81 | +0.55 | +1.04 | 0.185 | +0.27 | no | yes | 0 |
| both S 4; ×3 | K0N | 2025 | 151 | +2.12 | +1.40 | +2.72 | 0.180 | +0.72 | no | yes | 0 |
| both S 4; ×3 | K0N | 2026 | 216 | +1.10 | +0.65 | +1.27 | 0.130 | +0.45 | no | yes | 0 |
| both S 4; ×3 | K5N | 2025 | 135 | +0.78 | +0.55 | +1.52 | 0.357 | +0.23 | no | yes | 0 |
| both S 4; ×3 | K5N | 2026 | 191 | +0.76 | +0.47 | +1.07 | 0.188 | +0.29 | no | yes | 0 |
| both S 4; ×4 | K0N | 2025 | 151 | +2.10 | +1.40 | +2.68 | 0.175 | +0.70 | no | yes | 0 |
| both S 4; ×4 | K0N | 2026 | 216 | +1.03 | +0.61 | +1.15 | 0.107 | +0.42 | no | yes | 0 |
| both S 4; ×4 | K5N | 2025 | 135 | +0.77 | +0.56 | +1.58 | 0.412 | +0.21 | no | yes | 0 |
| both S 4; ×4 | K5N | 2026 | 191 | +0.71 | +0.45 | +0.98 | 0.223 | +0.26 | no | yes | 0 |
| both S 5; ×2 | K0N | 2025 | 151 | +2.58 | +1.65 | +2.89 | 0.122 | +0.92 | no | yes | 0 |
| both S 5; ×2 | K0N | 2026 | 217 | +0.88 | +0.55 | +1.19 | 0.200 | +0.34 | no | yes | 0 |
| both S 5; ×2 | K5N | 2025 | 135 | +1.69 | +1.09 | +2.35 | 0.247 | +0.60 | no | yes | 0 |
| both S 5; ×2 | K5N | 2026 | 192 | +0.46 | +0.32 | +0.93 | 0.345 | +0.14 | no | yes | 0 |
| both S 5; ×3 | K0N | 2025 | 151 | +2.64 | +1.62 | +3.13 | 0.158 | +1.02 | no | yes | 0 |
| both S 5; ×3 | K0N | 2026 | 217 | +0.82 | +0.55 | +1.22 | 0.265 | +0.26 | no | yes | 0 |
| both S 5; ×3 | K5N | 2025 | 135 | +1.50 | +1.08 | +2.23 | 0.235 | +0.43 | no | yes | 0 |
| both S 5; ×3 | K5N | 2026 | 192 | +0.41 | +0.27 | +0.83 | 0.347 | +0.14 | no | yes | 0 |
| both S 5; ×4 | K0N | 2025 | 151 | +2.63 | +1.72 | +2.95 | 0.110 | +0.91 | no | yes | 0 |
| both S 5; ×4 | K0N | 2026 | 217 | +0.74 | +0.46 | +1.11 | 0.253 | +0.28 | no | yes | 0 |
| both S 5; ×4 | K5N | 2025 | 135 | +1.49 | +0.93 | +2.14 | 0.260 | +0.56 | no | yes | 0 |
| both S 5; ×4 | K5N | 2026 | 192 | +0.36 | +0.22 | +0.83 | 0.355 | +0.14 | no | yes | 0 |
| both S 6; ×2 | K0N | 2025 | 152 | +3.42 | +2.22 | +3.56 | 0.070 | +1.20 | no | yes | 0 |
| both S 6; ×2 | K0N | 2026 | 217 | +1.48 | +0.96 | +1.61 | 0.090 | +0.52 | no | yes | 0 |
| both S 6; ×2 | K5N | 2025 | 135 | +2.08 | +1.41 | +2.61 | 0.193 | +0.67 | no | yes | 0 |
| both S 6; ×2 | K5N | 2026 | 192 | +1.14 | +0.73 | +1.30 | 0.113 | +0.42 | no | yes | 0 |
| both S 6; ×3 | K0N | 2025 | 152 | +3.46 | +2.24 | +3.77 | 0.102 | +1.23 | no | yes | 0 |
| both S 6; ×3 | K0N | 2026 | 217 | +1.41 | +0.91 | +1.61 | 0.102 | +0.50 | no | yes | 0 |
| both S 6; ×3 | K5N | 2025 | 135 | +1.88 | +1.18 | +2.50 | 0.223 | +0.70 | no | yes | 0 |
| both S 6; ×3 | K5N | 2026 | 192 | +1.09 | +0.69 | +1.29 | 0.160 | +0.40 | no | yes | 0 |
| both S 6; ×4 | K0N | 2025 | 152 | +3.45 | +2.19 | +3.67 | 0.080 | +1.25 | no | yes | 0 |
| both S 6; ×4 | K0N | 2026 | 217 | +1.33 | +0.88 | +1.60 | 0.147 | +0.45 | no | yes | 0 |
| both S 6; ×4 | K5N | 2025 | 135 | +1.87 | +1.13 | +2.49 | 0.200 | +0.74 | no | yes | 0 |
| both S 6; ×4 | K5N | 2026 | 192 | +1.04 | +0.65 | +1.27 | 0.180 | +0.38 | no | yes | 0 |
| both S 8; ×2 | K0N | 2025 | 154 | +3.50 | +2.29 | +3.95 | 0.130 | +1.20 | no | yes | 0 |
| both S 8; ×2 | K0N | 2026 | 217 | +1.15 | +0.67 | +1.49 | 0.152 | +0.48 | no | yes | 0 |
| both S 8; ×2 | K5N | 2025 | 137 | +2.36 | +1.43 | +2.87 | 0.163 | +0.93 | no | yes | 0 |
| both S 8; ×2 | K5N | 2026 | 192 | +1.02 | +0.63 | +1.38 | 0.177 | +0.39 | no | yes | 0 |
| both S 10; ×2 | K0N | 2025 | 154 | +2.30 | +1.31 | +3.43 | 0.245 | +0.99 | no | yes | 0 |
| both S 10; ×2 | K0N | 2026 | 218 | +1.46 | +0.79 | +1.73 | 0.120 | +0.66 | no | yes | 0 |
| both S 10; ×2 | K5N | 2025 | 137 | +1.36 | +0.89 | +3.12 | 0.380 | +0.47 | no | yes | 0 |
| both S 10; ×2 | K5N | 2026 | 192 | +1.49 | +0.90 | +1.73 | 0.115 | +0.60 | no | yes | 0 |
| both S 10; ×3 | K0N | 2025 | 154 | +2.35 | +1.42 | +3.30 | 0.225 | +0.93 | no | yes | 0 |
| both S 10; ×3 | K0N | 2026 | 218 | +1.39 | +0.84 | +1.77 | 0.165 | +0.55 | no | yes | 0 |
| both S 10; ×3 | K5N | 2025 | 137 | +1.18 | +0.84 | +2.66 | 0.383 | +0.34 | no | yes | 0 |
| both S 10; ×3 | K5N | 2026 | 192 | +1.44 | +0.91 | +1.69 | 0.142 | +0.53 | no | yes | 0 |
| both S 10; ×4 | K0N | 2025 | 154 | +2.33 | +1.53 | +3.76 | 0.292 | +0.80 | no | yes | 0 |
| both S 10; ×4 | K0N | 2026 | 218 | +1.30 | +0.82 | +1.69 | 0.177 | +0.48 | no | yes | 0 |
| both S 10; ×4 | K5N | 2025 | 137 | +1.16 | +0.56 | +2.70 | 0.325 | +0.60 | no | yes | 0 |
| both S 10; ×4 | K5N | 2026 | 192 | +1.38 | +0.82 | +1.69 | 0.128 | +0.56 | no | yes | 0 |

**Reading by the §4 rule (per line, descriptive; «candidate» = > p95 in one year and > p50 in the other):**

| cell | K0N | K5N |
|---|---|---|
| far take alone (2,5; ×2) | below the candidate bar (p50 2025 · p50 2026) | below the candidate bar (p50 2025 · p50 2026) |
| stop 10 % alone (×1) | candidate by the null (p50 2025 · p95 2026) | candidate by the null (p50 2025 · p95 2026) |
| stop 6 % alone (×1) | candidate by the null (p95 2025 · p95 2026) | candidate by the null (p95 2025 · p95 2026) |
| stop 4 % alone (×1) | candidate by the null (p50 2025 · p95 2026) | candidate by the null (p50 2025 · p95 2026) |
| both S 4; ×2 | below the candidate bar (p50 2025 · p50 2026) | below the candidate bar (p50 2025 · p50 2026) |
| both S 4; ×3 | below the candidate bar (p50 2025 · p50 2026) | below the candidate bar (p50 2025 · p50 2026) |
| both S 4; ×4 | below the candidate bar (p50 2025 · p50 2026) | below the candidate bar (p50 2025 · p50 2026) |
| both S 5; ×2 | below the candidate bar (p50 2025 · p50 2026) | below the candidate bar (p50 2025 · p50 2026) |
| both S 5; ×3 | below the candidate bar (p50 2025 · p50 2026) | below the candidate bar (p50 2025 · p50 2026) |
| both S 5; ×4 | below the candidate bar (p50 2025 · p50 2026) | below the candidate bar (p50 2025 · p50 2026) |
| both S 6; ×2 | below the candidate bar (p50 2025 · p50 2026) | below the candidate bar (p50 2025 · p50 2026) |
| both S 6; ×3 | below the candidate bar (p50 2025 · p50 2026) | below the candidate bar (p50 2025 · p50 2026) |
| both S 6; ×4 | below the candidate bar (p50 2025 · p50 2026) | below the candidate bar (p50 2025 · p50 2026) |
| both S 8; ×2 | below the candidate bar (p50 2025 · p50 2026) | below the candidate bar (p50 2025 · p50 2026) |
| both S 10; ×2 | below the candidate bar (p50 2025 · p50 2026) | below the candidate bar (p50 2025 · p50 2026) |
| both S 10; ×3 | below the candidate bar (p50 2025 · p50 2026) | below the candidate bar (p50 2025 · p50 2026) |
| both S 10; ×4 | below the candidate bar (p50 2025 · p50 2026) | below the candidate bar (p50 2025 · p50 2026) |
