# TK-965 transfer data sanity (POWER, EVAA vs FIGHT)

Checked 09.12.2026 on srv, read-only (hourly parquet columns, `completeness.csv`, logs). Nothing built or changed.

| item | FIGHT `/data/tk965/stream` | POWER `/data/tk965/power/stream` | EVAA `/data/tk965/evaa/stream` |
|---|---|---|---|
| window needed (lead-in + W) | 28.11 10:00 → 03.12 08:00 (118 h) | 04.12 11:00 → 08.12 01:00 (86 h) | 27.11 13:00 → 01.12 20:00 (103 h) |
| hourly parquet present | 118 / 118 | 86 / 86, none missing | **67 / 103**, 27.11 13 → 30.11 07; missing 30.11 08 → 01.12 19 (36 h) |
| `.evc.zst` per hour | 118 | 0 | 0 |
| `completeness.csv`, `book_top_hist.json` | yes, yes | yes, yes | **no, no** (build never finished; `evaa.log` has no `exit`) |
| trade rows / h (min, med, max) | 398, 504,748, 1,513,766 | 1,678, 64,586, 1,423,871 | 45,795, 768,176, 3,821,625 |
| book rows / h (completeness) | 24,427, 7,967,882, 15,083,158 | 74,633, 1,581,787, 11,825,171 | 1.12 M, 10.2 M, 25.3 M |
| book snapshot rows / h | n/a | 426, 2,913, 12,926 (all 86 h) | 7,932, 11,914, 32,478 (all 67 h) |
| mark rows / h | 3594–3600 | 3561–3600 | 3600 |
| liquidation rows (total, empty hours) | 13,135, 18 | 5,078, 9 | 6,779, 0 |
| OI rows / h | 10–13 | 0–30 (empty hour 05.12 01) | 10–13 |
| trade rows with price or qty <= 0 | 15,249 (from 29.11 16:00) | 5,949 in 58 h (first 04.12 15:00, 129 in 04.12 22) | 5,691 in 66 h (from the first hour 27.11 13:00) |
| book chain breaks / crossed msgs | 1 / 0 | 0 / 0 | not computed |
| trade price low → high (trade) | 0.00288 → 0.0299 | 0.03444 → 0.2184 (x6.3) | 1.18 → 13.31 (x11.3), file ends 30.11 07:00 |
| mark price low → high | 0.00289 → 0.0293 | 0.0350 (04.12 23h) → 0.2149 (07.12 01h), x6.1 | 1.199 (28.11 01h) → 13.07 (30.11 06h), x10.9 |
| columns / dtypes | ts_ns, ex_ns, kind, side, px_e8, qty_e8, u, pu, aux_e8, aux2_e8 | identical | identical |
| rows time-sorted | yes | yes | yes |
| raw (chft pq, vision, funding.json) | present | 86 h chft + daily vision 04.12 → (08.12 404) + funding | 103 h chft to 01.12 19 + vision to 01.12 + funding |
| pass cache / decisions.bin / labels.bin / models | `pass-*.bin`, `fight/{decisions,labels}.bin`, models | none | none |

## Findings

- POWER stream is complete: all 86 hours, all kinds, no chain breaks, no crossed messages, same format as FIGHT. Last file is 08.12 00 (covers up to 01:00).
- EVAA stream is NOT complete: the build stopped after 30.11 07:00 (67 of 103 h), so 30.11 08:00 → 01.12 19:00 is missing, and the file with the high (30.11 20:00) is absent. Raw chft covers all 103 h, so only the build step must be rerun for the remaining hours. Memory per hour is large (30.11 07 file is 117 MB).
- EVAA has no `completeness.csv` or `book_top_hist.json`, so its book chain breaks and crossed books are unchecked.
- Zero/negative trade rows exist in all three builds (FIGHT 15,249; POWER 5,949; EVAA 5,691). The engine drops them and counts them in the build log; they are spread over most hours, not one burst.
- POWER price move in the window is x6.3 by trades and x6.1 by mark (low 04.12 23h, high 07.12 01h as described); the x5.3 in amend3 is a different low/high measure, not a data gap.
- Book load per hour (median rows): FIGHT 8.0 M, EVAA 10.2 M, POWER 1.6 M; POWER is much thinner, so its per-hour cost is lower.
- `alpha pump rl2 --stream <dir>` should read POWER as is, if it needs only `*.parquet` (same names and columns); if it also reads `*.evc.zst`, POWER and EVAA lack them (118 for FIGHT). Not tested.
- Missing versus FIGHT for both: `.evc.zst`, pass cache `pass-*.bin`, `decisions.bin`, `labels.bin`, models, `sanity.md`.
