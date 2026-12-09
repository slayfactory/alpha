# TK-968 Q3 — skip: the random-skip null through the engine (critic Q3 FIX 1)

| direction | top cell | skipped n | Sharpe top / base | null p50 / p95 (200 engine runs) | перехай top / base | pass |
|---|---|---|---|---|---|---|
| 2025 → 2026 | `vxk5` skip · P(stop) at the signal · set A · top 10 % | 32 | 3,00 / 3,45 | 3,35 / 3,82 | 55 / 39 | no |
| 2026 → 2025 | `vxk1` skip · P(stop) at the signal · set N · top 5 % | 20 | 1,17 / 0,86 | 0,94 / 1,59 | 43 / 43 | no |

Verdict (PS-1267, engine null): **не работает** (directions passed 0 of 2).

Stop enrichment of the 2 top skip cells (п. 46): stops skipped % vs trades skipped % (base trades of the year with a skip row).

| cell | year | trades skipped / all | stops skipped / all | small skipped / all | wins skipped / all | stops cut % vs trades cut % |
|---|---|---|---|---|---|---|
| `vxk5` | 2025 | 52 / 242 | 7 / 28 | 14 / 82 | 31 / 132 | 25 % vs 21 % |
| `vxk5` | 2026 | 32 / 334 | 1 / 20 | 10 / 113 | 21 / 201 | 5 % vs 10 % |
| `vxk1` | 2025 | 20 / 242 | 1 / 28 | 7 / 82 | 12 / 132 | 4 % vs 8 % |
| `vxk1` | 2026 | 11 / 334 | 0 / 20 | 6 / 113 | 5 / 201 | 0 % vs 3 % |
