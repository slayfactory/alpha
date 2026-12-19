# TK-1125 «flat with spikes»: the registered run, one part per month (executor, 19.12.2026, decision В-346)

Owner words: «я вроде говорил что если идёт ровно и даёт пики это наше» · «зачем ждать моего да?». Registration: Chronicle **PS-1431** (spec v3 = `SPEC.md` at commit 4b5e756ed, written BEFORE any `$` of a new cell was loaded; critic readings 1 and 2 applied), hypothesis rows **H-462** (FS1), **H-463** (FS2), **H-464** (FS3). Binary `alpha-wickfit` md5 `a9957e2d206d809286195f4cd6904568` (commit febe961c6), run `run/run.txt`.

**Label (a direction, not a verdict; the coordinator sends it to the critic first, SPEC § 5.11):** the thesis «on flagged lots more size earns more money than on the others» is **not supported in both months on this part**. One cell reads `above` in one month: **FS1-w15-q50 in A: 18 flagged lots of 1 359 (1.3 %) hold +243.04 $ = 9.6 % of the month's $ (ratio 7.25), z 3.82 against the bar 2.49, nested z 4.75 / 3.28, p_MC ≤ 0.001, 6 coins all positive, without the top coin AKEUSDT +147.10 $** — **but the 18 lots are 10 positions on 6 coins and 8 calendar days; the top 3 positions hold 71.0 % of the +243.04 $ (AKEUSDT ep 613: 6 lots, +95.95 $ = 39.5 %); counted by position cluster the z is 2.48 against the bar 2.49 (MC p 0.00085; whole flagged positions against random 10-position sets: z 1.90); 17 of the 18 lots sit inside the seen FC-w15-q50-s1 (= FS2-w15-q50)** (critic of the result, `docs/research/reviews/tk1125-critic-2026-12-19-flat-spikes-result.md`, measured on srv by joining the verdict file to the stored lots) — and in B the same cell flags 8 lots (**unreadable**, −2.01 $). The only cell with a sign in both months is FS1-w29-q50 (`sign-up`: A ratio 3.94 at z 2.03, B 2.86 at z 0.89), both under the bar; only 4 cells are readable in both months, so 1 of 4 against about 1 of 4 under the null (the critic's count; v1 of this line said 1 of 8 against 2 of 8). **EK4 / EK2 (checked afterwards on 16 of 91 coins of part A, § EK4 / EK2 on real coins below: EK2 equal, EK4 within 7e-9, no flag changed; the other coins and B not checked); FS1 and FS2 were seen on this part before registration (FS1-w29 ⊂ FC-w30; FS1-w15 is 17 of 18 lots inside FC-w15 = FS2-w15) — their labels are a recomputation on the lot unit, not a confirmation (SPEC § 5.5, § 5.9).**

## What was run

* Gate (`alpha-wickfit regime --grid fs`, 20 cells, E1 on 50 minutes: **0 feature values differ in both months**, 66 / 64 gate minutes re-evaluated) on `A-r3-ph0` (14.10 – 13.11.2026, 1 359 lots, 759 positions, net 2 531.79 $) and `B-r3-ph0` (14.09 – 13.10.2026, 1 108 lots, 633 positions, net 1 602.55 $); then `alpha-wickfit fsrun` (join of the base fills to the stored `ctrl-live` one-position lots on (sym, t_in, level); the episodes sum to the lots within 5e-3 in both months; the sha256 of each base fills file equals the one the gate read, N2). `main` = the registered reading (the 25 source-fail coins: price features unknown), `sens` = the same without the list (printed, labels nothing, § 5.10; tables in `run/tables-sens.md`).
* Wall (измерено): gate A 6.2 s + gate B 5.4 s + fsrun 2.6 s = **14.2 s** against the base 13.5 s of the count (the sensitivity run another 14.4 s). One unit `tk1125-fs` under `flock /data/p42-engine.lock`, MemoryMax 40G; the script `tools/p42/tk1125/flat_spikes_run.sh`, the tables `tools/p42/tk1125/flat_spikes_tables.py`.
* Tests before the run: lint-gate 8 of 8, 1 452 tests passed, `clippy -D warnings` and `fmt` clean (the whole crate; `vps-check all wickfit`); the three code changes of the second reading (N1 nested pool, N2 sha256, R3 p_MC in `above`) have tests in `regimefs_tests.rs`.

## Result by month (измерено; lot unit; z against the best-of-8 bar 2.49; `floor` = the flagged sum at which z reaches 2.49 on this part, and its multiple of the random share, SPEC § 5.8)

A flagged lot is one whose per-fill verdict is `K` in the cell (flat and spikes both known true); `U` = unknown (kept), `R` = refused. The label rule is `read_cell` (spec § 5.4), computed by the program: `unreadable` < 10 flagged lots; `above` needs z ≥ 2.49 against all lots AND against both halves AND the MC p of all three ≤ 0.0064; `sign-up` is a sign (z > 0), never support; `down` otherwise.

### Month A (main): 1359 lots, net 2531.79 $, mean 1.863 $/lot, sd 13.02 $/lot

| cell | flagged lots (% of lots) | U / R | $ flagged (% of month $) | ratio | z all (p MC) | nested z: half 1 / half 2 | bar floor $ (× random share) | top coin, without it, without top 3 | coins + / − | label |
|---|---|---|---|---|---|---|---|---|---|---|
| `fs1-w15-q30-s1` | 9 (0.66 %) | 53 / 1297 | 114.11 (4.51 %) | 6.806 | 2.499 (0.003) | 3.538 / 2.098 | 114 (6.8×) | QUSDT 61.62, 52.49, 11.73 | 5 / 0 | unreadable |
| `fs1-w15-q50-s1` | 18 (1.32 %) | 94 / 1247 | 243.04 (9.60 %) | 7.248 | 3.816 (0.000) | 4.745 / 3.281 | 170 (5.1×) | AKEUSDT 95.95, 147.10, 43.04 | 6 / 0 | above |
| `fs1-w29-q30-s1` | 8 (0.59 %) | 73 / 1278 | 66.22 (2.62 %) | 4.443 | 1.397 (0.052) | 1.822 / 1.093 | 106 (7.1×) | QUSDT 42.01, 24.21, 0.53 | 4 / 0 | unreadable |
| `fs1-w29-q50-s1` | 23 (1.69 %) | 104 / 1232 | 168.83 (6.67 %) | 3.940 | 2.034 (0.012) | 2.679 / 1.665 | 197 (4.6×) | AINUSDT 44.48, 124.35, 52.63 | 11 / 0 | sign-up |
| `fs2-w15-q50-s1` | 72 (5.30 %) | 94 / 1193 | 330.66 (13.06 %) | 2.465 | 1.827 (0.026) | 2.038 / 1.361 | 402 (3.0×) | QUSDT 181.37, 149.29, -42.71 | 11 / 7 | sign-up |
| `fs2-w29-q50-s1` | 100 (7.36 %) | 104 / 1155 | 153.75 (6.07 %) | 0.825 | -0.260 (0.615) | 0.071 / -0.409 | 499 (2.7×) | QUSDT 107.16, 46.59, -101.15 | 16 / 7 | down |
| `fs3-w15-q50-s1` | 8 (0.59 %) | 186 / 1165 | 36.02 (1.42 %) | 2.417 | 0.575 (0.271) | 0.955 / 0.537 | 106 (7.1×) | THEUSDT 17.26, 18.76, -9.08 | 4 / 2 | unreadable |
| `fs3-w29-q50-s1` | 18 (1.32 %) | 186 / 1155 | 21.37 (0.84 %) | 0.637 | -0.222 (0.629) | 0.172 / -0.100 | 170 (5.1×) | AINUSDT 51.12, -29.75, -59.48 | 7 / 1 | down |

| cell | size-up Δ$ (m = 2), % of month $ | KEEP as walked $ (%) | KEEP flagged only $ (%) | one-fill losers flagged (n, $) | max Jaccard (cell) | source-fail lots flagged |
|---|---|---|---|---|---|---|
| `fs1-w15-q30-s1` | 114.11 (4.51 %) | -2299.32 (-90.82 %) | -2417.67 (-95.49 %) | 0, -0.00 | 0.500 (`fs1-w15-q50-s1`) | 0 |
| `fs1-w15-q50-s1` | 243.04 (9.60 %) | -1931.76 (-76.30 %) | -2288.74 (-90.40 %) | 1, -4.31 | 0.500 (`fs1-w15-q30-s1`) | 0 |
| `fs1-w29-q30-s1` | 66.22 (2.62 %) | -2104.01 (-83.10 %) | -2465.56 (-97.38 %) | 0, -0.00 | 0.348 (`fs1-w29-q50-s1`) | 0 |
| `fs1-w29-q50-s1` | 168.83 (6.67 %) | -1918.28 (-75.77 %) | -2362.95 (-93.33 %) | 0, -0.00 | 0.348 (`fs1-w29-q30-s1`) | 0 |
| `fs2-w15-q50-s1` | 330.66 (13.06 %) | -1844.14 (-72.84 %) | -2201.13 (-86.94 %) | 6, -77.21 | 0.313 (`fs2-w29-q50-s1`) | 0 |
| `fs2-w29-q50-s1` | 153.75 (6.07 %) | -1933.36 (-76.36 %) | -2378.03 (-93.93 %) | 6, -75.27 | 0.313 (`fs2-w15-q50-s1`) | 0 |
| `fs3-w15-q50-s1` | 36.02 (1.42 %) | -1951.72 (-77.09 %) | -2495.76 (-98.58 %) | 0, -0.00 | 0.667 (`c8-w15-q50-s1`) | 0 |
| `fs3-w29-q50-s1` | 21.37 (0.84 %) | -1966.37 (-77.67 %) | -2510.42 (-99.16 %) | 1, -84.71 | 0.533 (`c8-w30-q50-s1`) | 0 |

| reference cell | role | lots kept | $ | % of month $ | ratio | z all |
|---|---|---|---|---|---|---|
| `spx-w15-s1` | half | 163 | 234.63 | 9.27 % | 0.773 | -0.442 |
| `spx-w29-s1` | half | 185 | 293.06 | 11.58 % | 0.850 | -0.313 |
| `sp-w15-s1` | half | 340 | 743.44 | 29.36 % | 1.174 | 0.529 |
| `sp-w29-s1` | half | 356 | 751.69 | 29.69 % | 1.133 | 0.419 |
| `k1-w15-q30` | half | 336 | 632.81 | 24.99 % | 1.011 | 0.033 |
| `k1-w15-q50` | half | 575 | 1490.07 | 58.85 % | 1.391 | 1.765 |
| `k1-w30-q30` | half | 398 | 949.72 | 37.51 % | 1.281 | 0.953 |
| `k1-w30-q50` | half | 641 | 1239.97 | 48.98 % | 1.038 | 0.191 |
| `c7-w15-q50` | half | 187 | 135.44 | 5.35 % | 0.389 | -1.287 |
| `c7-w29-q50` | half | 242 | 174.91 | 6.91 % | 0.388 | -1.502 |
| `c8-w15-q50-s1` | seen | 12 | -9.13 | -0.36 % | -0.409 | -0.701 |
| `c8-w30-q50-s1` | seen | 28 | 25.77 | 1.02 % | 0.494 | -0.387 |

### Month B (main): 1108 lots, net 1602.55 $, mean 1.446 $/lot, sd 12.21 $/lot

| cell | flagged lots (% of lots) | U / R | $ flagged (% of month $) | ratio | z all (p MC) | nested z: half 1 / half 2 | bar floor $ (× random share) | top coin, without it, without top 3 | coins + / − | label |
|---|---|---|---|---|---|---|---|---|---|---|
| `fs1-w15-q30-s1` | 4 (0.36 %) | 109 / 995 | 16.19 (1.01 %) | 2.799 | 0.427 (0.306) | 0.459 / 0.263 | 67 (11.5×) | ONEUSDT 5.75, 10.44, 0.32 | 4 / 0 | unreadable |
| `fs1-w15-q50-s1` | 8 (0.72 %) | 147 / 953 | -2.01 (-0.13 %) | -0.174 | -0.394 (0.729) | -0.589 / -0.247 | 97 (8.4×) | AKEUSDT 5.82, -7.83, -18.81 | 5 / 1 | unreadable |
| `fs1-w29-q30-s1` | 4 (0.36 %) | 109 / 995 | 17.98 (1.12 %) | 3.107 | 0.500 (0.274) | 0.273 / 0.211 | 67 (11.5×) | AKEUSDT 7.10, 10.88, 0.75 | 4 / 0 | unreadable |
| `fs1-w29-q50-s1` | 16 (1.44 %) | 149 / 943 | 66.11 (4.13 %) | 2.857 | 0.886 (0.168) | 0.990 / 0.361 | 144 (6.2×) | AKEUSDT 26.48, 39.63, 7.75 | 7 / 1 | sign-up |
| `fs2-w15-q50-s1` | 37 (3.34 %) | 147 / 924 | 2.35 (0.15 %) | 0.044 | -0.700 (0.773) | -1.142 / -0.533 | 235 (4.4×) | BRUSDT 97.98, -95.63, -170.85 | 9 / 3 | down |
| `fs2-w29-q50-s1` | 42 (3.79 %) | 149 / 917 | 70.32 (4.39 %) | 1.158 | 0.123 (0.470) | 0.125 / -0.185 | 254 (4.2×) | AKEUSDT 53.05, 17.27, -80.87 | 9 / 4 | sign-up |
| `fs3-w15-q50-s1` | 11 (0.99 %) | 320 / 777 | 51.41 (3.21 %) | 3.231 | 0.880 (0.159) | 1.217 / 0.557 | 116 (7.3×) | AINUSDT 30.75, 20.66, -9.88 | 5 / 2 | sign-up |
| `fs3-w29-q50-s1` | 11 (0.99 %) | 320 / 777 | 25.74 (1.61 %) | 1.618 | 0.244 (0.429) | 0.836 / -0.023 | 116 (7.3×) | AGTUSDT 16.11, 9.63, -6.07 | 3 / 3 | sign-up |

| cell | size-up Δ$ (m = 2), % of month $ | KEEP as walked $ (%) | KEEP flagged only $ (%) | one-fill losers flagged (n, $) | max Jaccard (cell) | source-fail lots flagged |
|---|---|---|---|---|---|---|
| `fs1-w15-q30-s1` | 16.19 (1.01 %) | -1501.96 (-93.72 %) | -1586.35 (-98.99 %) | 0, -0.00 | 0.500 (`fs1-w15-q50-s1`) | 0 |
| `fs1-w15-q50-s1` | -2.01 (-0.13 %) | -1506.84 (-94.03 %) | -1604.56 (-100.13 %) | 1, -14.97 | 0.500 (`fs1-w15-q30-s1`) | 0 |
| `fs1-w29-q30-s1` | 17.98 (1.12 %) | -1535.17 (-95.80 %) | -1584.57 (-98.88 %) | 0, -0.00 | 0.333 (`fs1-w15-q30-s1`) | 0 |
| `fs1-w29-q50-s1` | 66.11 (4.13 %) | -1422.81 (-88.78 %) | -1536.44 (-95.87 %) | 0, -0.00 | 0.381 (`fs2-w29-q50-s1`) | 0 |
| `fs2-w15-q50-s1` | 2.35 (0.15 %) | -1502.48 (-93.76 %) | -1600.20 (-99.85 %) | 3, -28.56 | 0.436 (`fs2-w29-q50-s1`) | 0 |
| `fs2-w29-q50-s1` | 70.32 (4.39 %) | -1418.60 (-88.52 %) | -1532.23 (-95.61 %) | 1, -0.07 | 0.436 (`fs2-w15-q50-s1`) | 0 |
| `fs3-w15-q50-s1` | 51.41 (3.21 %) | -1226.98 (-76.56 %) | -1551.14 (-96.79 %) | 3, -24.63 | 0.611 (`c8-w15-q50-s1`) | 0 |
| `fs3-w29-q50-s1` | 25.74 (1.61 %) | -1252.65 (-78.17 %) | -1576.81 (-98.39 %) | 3, -8.26 | 0.611 (`c8-w30-q50-s1`) | 0 |

| reference cell | role | lots kept | $ | % of month $ | ratio | z all |
|---|---|---|---|---|---|---|
| `spx-w15-s1` | half | 139 | 201.29 | 12.56 % | 1.001 | 0.002 |
| `spx-w29-s1` | half | 158 | 390.61 | 24.37 % | 1.709 | 1.140 |
| `sp-w15-s1` | half | 208 | 352.66 | 22.01 % | 1.172 | 0.326 |
| `sp-w29-s1` | half | 221 | 484.87 | 30.26 % | 1.517 | 1.017 |
| `k1-w15-q30` | half | 318 | 490.26 | 30.59 % | 1.066 | 0.165 |
| `k1-w15-q50` | half | 502 | 870.27 | 54.31 % | 1.199 | 0.712 |
| `k1-w30-q30` | half | 294 | 656.60 | 40.97 % | 1.544 | 1.288 |
| `k1-w30-q50` | half | 527 | 715.22 | 44.63 % | 0.938 | -0.231 |
| `c7-w15-q50` | half | 141 | -83.72 | -5.22 % | -0.410 | -2.122 |
| `c7-w29-q50` | half | 147 | -68.87 | -4.30 % | -0.324 | -2.040 |
| `c8-w15-q50-s1` | seen | 18 | 67.53 | 4.21 % | 2.594 | 0.807 |
| `c8-w30-q50-s1` | seen | 18 | 73.50 | 4.59 % | 2.823 | 0.923 |

## Reading (the rule applied; the coordinator's words go to the critic first)

1. **Month A.** FS1-w15-q50 `above` (18 lots; the centre flat over 15 minutes at the coin's median AND a spike bar among the 15 minutes before the fill's own minute): +243.04 $ = 7.2× its random share (18 lots × 1.86 $); the bar's floor on this part for 18 lots is 170 $ (5.1×). **Position cluster (critic, measured):** the 18 lots are 10 positions — AKEUSDT ep 613 (6 of 6 lots, +95.95 $), QUSDT ep 94 (2 of 8 lots, +40.81 $ of a position that nets +2.75 $), UAIUSDT ep 490 (+35.89 $), AINUSDT ep 231 (+29.17 $), QUSDT ep 201 (+20.81 $), five more (+20.41 $); top position 39.5 %, top 2 56.3 %, top 3 71.0 %. The lot z treats 18 lots as 18 independent draws; with random positions drawn until 18 lots (20 000 draws, модель of the null) mean 32.4 $, sd 84.9 $ (1.55× the lot sd), **z 2.48, p 0.00085**, under the bar 2.49; whole flagged positions against random 10-position sets **z 1.90**. With the count's looks added (about 26 cells on these lots, модель) the best-of bar is about 2.88: the lot z 3.82 passes it, the cluster z 2.48 does not. The A reading is a direction of the strength of one cluster-z of about 2.5 on a cut made after the parent cell was seen; it is not shown to be a selection artefact and not shown to be free of one. Its halves: centre flat only (`k1-w15-q50`: 575 lots, +1 490.07 $, ratio 1.39, z 1.77) and spikes only (`spx-w15-s1`: 163 lots, +234.63 $, ratio 0.77, z −0.44): inside the spike half the 18 flagged lots are the money (z 3.28), the spike half alone is below its lot share. FS1-w29-q50 `sign-up` (23 lots, +168.83 $, z 2.03: under 2.49 and under 2.12). FS2 (own minute included): w15 `sign-up` (72 lots, +330.66 $, z 1.83, nested 2.04 / 1.36), w29 `down` (100 lots, +153.75 $, ratio 0.83). FS3 (price flat): 8 and 18 lots, +36.02 / +21.37 $, `unreadable` / `down`.
2. **Month B.** No cell reads `above`. FS1-w15-q50 has 8 lots (−2.01 $): unreadable. FS1-w29-q50 `sign-up` (16 lots, +66.11 $, 4.1 % of $, z 0.89, 7 coins +, 1 −). FS2-w15 `down` (37 lots, +2.35 $), FS2-w29 `sign-up` (42 lots, +70.32 $, ratio 1.16, z 0.12). FS3 `sign-up` on 11 lots each (+51.41 / +25.74 $, z 0.88 / 0.24). The flagged sets are 0.4 – 3.8 % of the lots and the bar needs 4 – 12× the random share (floor column): **B cannot read an effect of the size seen in A, so «no» in B is «under the bar»**, not «no effect» (§ 5.8). For FS1-w15-q50 the floor at 8 lots is 97 $ (8.4× the random share), i.e. only an effect larger than A's ratio 7.25 could read `above`. What B does allow (critic, модель on the measured B moments: mean 1.446 $/lot, sd 12.21): the flag is rarer (0.72 % of lots against 1.32 %), and at A's ratio the 8 lots would hold about +83.9 $ against the observed −2.01 $ (−2.5 lot sd; −1.8 position-cluster sd), −1.3 sd below a half-size effect (+41.9 $); the B minus is two QUSDT lots (−24.46 $), the other six lots are +22.45 $. Allowed sentence: **B is too thin to read; it leans against the full A size and says nothing about a smaller effect.**
3. **Counts of signs (R1).** Cells with a `sign-up` (not one-coin) in both months: **1 of 8** (FS1-w29-q50) as printed by `labels.csv`, whose null (about 2 of 8) counts the four cells unreadable in a month; **only 4 cells are readable in both months** (FS1-w29-q50, FS2-w15, FS2-w29, FS3-w29), so the null is about 1 of 4 and the observed 1 of 4 equals it (critic amendment). Cells `above` in both months: 0 of 8. The sign column is not evidence; with 1 of 4 it also shows no pattern across cells.
4. **Selection split (§ 5.5; the B pick read on A at the best-of-3 bar 2.12).** FS1 pick `fs1-w29-q50-s1` (B z 0.89) reads on A `sign-up` (z 2.03, ratio 3.94); FS2 pick `fs2-w29-q50-s1` (B z 0.12) reads `down` (z −0.26, ratio 0.83); FS3 pick `fs3-w15-q50-s1` (B z 0.88) is `unreadable` in A (8 lots). The picks of FS1 and FS2 were not blind (seen).
5. **SIZE-UP at m = 2, first order (модель): Δ$ = Σ$(flagged lots)** — A: FS1-w15-q50 +243.04 $ (+9.60 % of the part's $), FS2-w15-q50 +330.66 $ (+13.06 %), FS1-w29-q50 +168.83 $ (+6.67 %); B: FS1-w29-q50 +66.11 $ (+4.13 %), FS2-w29-q50 +70.32 $ (+4.39 %), FS3-w15-q50 +51.41 $ (+3.21 %); the capital denominator of `executor.md` is not applied (the lots file has none; stated in § 4). No queue / capital / margin effect, no walker check (not built).
6. **KEEP is a descriptive line and loses**, as written before the run (§ 4): refusing every unflagged lot (unknown kept, as walked) changes the part by −1 844 … −2 299 $ in A (−73 … −91 %) and −1 227 … −1 535 $ in B (−77 … −96 %); flagged only: −2 201 … −2 511 $ in A, −1 532 … −1 605 $ in B. The unflagged lots hold most of the money in every cell; a KEEP «no» says nothing about SIZE-UP. **KEEP-only (refuse everything not flagged) loses 73 – 91 % of month A (77 – 96 % of B), so «only flat-with-spikes» is not «ours» as an exclusive regime on this part; «more size there» has one month-A reading on 10 positions, not a two-month one.**
7. **One-coin / LOO.** No `one-coin` flag on a readable cell: the flagged $ without the top coin stays positive in A for FS1-w15-q50 (+147.10 $), FS1-w29-q50 (+124.35 $), FS2-w15-q50 (+149.29 $), FS2-w29-q50 (+46.59 $); without the top 3 coins FS2-w15-q50 is −42.71 $ and FS2-w29-q50 −101.15 $ (the FS2 money in A is a few coins); FS1-w15-q50 stays +43.04 $, FS1-w29-q50 +52.63 $. In B FS2-w15-q50 has −95.63 $ without BRUSDT (+97.98 $): carried by one coin.
8. **Twins.** No flag cell has a twin (Jaccard ≥ 0.8); the largest Jaccards are 0.50 (FS1-w15-q30 / q50) and 0.67 (FS3-w15 with the seen C8 cell). The one-fill losers among the flagged lots: 0 – 6 per cell (−0.07 … −84.71 $).
9. **Source-fail sensitivity (`run/tables-sens.md`, labels nothing).** Without the list the flagged sets grow (FS2-w15-q50 A 88 lots, +502.62 $, z 2.87; FS2-w29-q50 113 lots, +321.18 $; 16 and 13 of them on source-fail coins, whose price features are unreliable), FS1-w15-q50 stays `above` in A (21 lots, +236.95 $, z 3.34) and unreadable in B (8 lots); cells with a sign in both months: 3 of 8.
10. **A correction of the count's lot totals (not of its sums).** The count's «flagged» lots were the lots of coins with no unknown verdict; its «unclear» (65 lots in FC-w30-q50-s1, A) = 26 truly unknown + 39 flagged lots on coins that have an unknown fill elsewhere: 74 + 39 = 113 = the sensitivity run's FS2-w29-q50 lots. The per-lot figures of this run replace the count's.

## Deviations

* sha256 instead of md5 for the fills-file identity (N2): the crate has `sha2`, no md5; the md5 of the binary is in `run/run.txt`.
* `above` also needs the MC p (R3), `sign-up` replaces `up`, the `seen` and `ek` columns, the nested pool (N1, `half*_kept` = all lots the half keeps, `half*_pool` = the pool): all from the second critic reading, registered in PS-1431 (v3), none changes the walk or the lots.
* The count README is corrected to the lot unit (4 of 8, not 7 of 8; T1); the spec § 5.8 floors are 2.2× / 2.6× at T = 8.
* EK4 / EK2 were not run with the registered run; they were run afterwards (§ EK4 / EK2 on real coins below); no walker check of the size-up; no other parts or phases read (stored `ctrl-live` lots of other phases not checked).

## Development paths (В-282: a direction, not a closure)

* **Best working variant:** FS1-w15-q50 (the base's Kalman centre flat over 15 minutes AND a spike bar 1 – 15 minutes before the fill's own minute): `above` in A on 18 lots / 6 coins, +243 $ at m = 2 on top of the part's 2 532 $.
* **The caveat that changes the decision:** B flags 8 lots (−2.01 $) so the second month cannot read it, and 17 of the 18 A lots sit inside the count's FC-w15-q50-s1 seen before registration. **The other parts / phases of the same months are not new evidence** (the flag is a per-(coin, minute) feature, so another phase re-reads the same minutes; they test the walk, not the regime — a correction of the earlier line of this README and of the critic's spec-2 record). A confirming read is an unseen month with FS1-w15-q50 as the one registered cell (best-of-1 bar 1.645) and the position-cluster null; at A's rate a month flags about 10 – 18 lots, the floor is 5 – 8× the random share, so months must be pooled until at least 40 flagged lots (about 3 months, модель). Stored `ctrl-live` lots exist on srv only for A and B (`/data/tk1125/equity/out/{A,B}-onepos`): a new month needs a walk first (cost не посчитано).
* **What part works / why / next:** the centre as the «flat» measure and a spike bar before the own minute carry the money in A (the spikes-only half is below its lot share, the centre-flat half 1.39×); next, in this order: EK4 / EK2 on real coins: **done** on 16 of 91 coins of A (§ EK4 / EK2 on real coins below; no flag changed; the other 75 coins of A and B are not checked); then an unseen month with FS1-w15-q50 fixed and the position-cluster null (cost of the walk не посчитано, to the coordinator before the spec); later `spx` / `sp` as a size-up reference (the «пики alone» side is untested) and the walker check of a per-fill size.

## EK4 / EK2 on real coins (SPEC § 6, A5; executor, 19.12.2026, branch `t3/tk1125-flat-spikes-ek`, decision В-346)

Owner words: «я вроде говорил что если идёт ровно и даёт пики это наше» · «зачем ждать моего да?». Nothing of the money result is reread or changed: the registered verdict files of the run above are the reference.

**What was checked (измерено, srv, one unit under the engine lock, wall 106.7 s: `ek` 85.7 s + four gate reruns 3 – 4 s).** 16 coins of part A (`A-r3-ph0`, 14.10 – 13.11.2026): the **6 coins of the 10 positions behind the A plus of FS1-w15-q50** (AGTUSDT, AINUSDT, AKEUSDT, BULLAUSDT, QUSDT, UAIUSDT — the coins of the 18 flagged lots, read from the registered `verdict-fs1-w15-q50-s1.txt`) and **10 control coins** drawn with seed 7 from the other 48 coins of the part that have a stored `g42` (4USDT, ARIAUSDT, ESPORTSUSDT, HOTUSDT, LYNUSDT, MOVRUSDT, PROMUSDT, TRUTHUSDT, TSTUSDT, XANUSDT); 632 of the part's 1 359 fills, 985 gate instants. Code: `alpha-wickfit ek` (`src/wickfit/regimeek.rs`, Rust; glue `tools/p42/tk1125/flat_spikes_ek.sh`, `flat_spikes_ek_glue.py`), binary md5 `ebf46d6ee97b4ecfd5f66b3fa1bb65c5`; the stored files are the registered ones (listing md5 `fe80ea31…`, base fills sha256 as in `run/run.txt`). Output: `ek/` (`summary.txt`, `ek2.csv`, `ek4.csv`, `flags-*.md`, `run.txt`).

**Is the rebuild the registered build?** Yes: the coins rebuilt in the registered 5-day chunks equal the stored `k42` / `g42` bit for bit: records 0 of 985 differ, minute bars 0 of 2 810 880 differ.

**EK2, chunked = continuous (the registered chunks, 25 per coin, against ONE chunk of 122 days with no restart; all 16 coins have no missing day, so every coin has a continuous chunk):**

| what | pairs | max abs difference | max relative | over the bar |
|---|---|---|---|---|
| minute-bar centre `cb` (the source of the per-coin thresholds) | 2 810 880 bars (2 787 840 after the first day) | **0** | **0** | 0 of the bars over 1e-12; the count `n` differs in 0 bars |
| minute-bar `sd` | same | **0** | – | 0 over 1e-9·n |
| record centres `kc` (8 per record) | 7 880 centre pairs in 985 records | **0** | **0** | 0 over 1e-12 |
| record `sd` (windows 1 – 240 min) | 6 895 pairs | 1.9e-8 (a difference of two prefix sums from different chunk starts; the window sums are up to 14 400 s) | – | 0 over 1e-9·n; windows with a different `n`: 0 |
| record price part (`cl`, `tr`) | 985 | – | – | 0 records differ |

Pass bar of the spec (max |Δc| / c ≤ 1e-12, equal `n` in ≥ 99.9 % of the bars, `|Δ sd| ≤ 1e-9 n`): **met on all 16 coins**; not vacuous (25 chunks against 1; the record `sd` does differ at 1.9e-8). Coverage: records known in the chunked build and not in the continuous one 0, the reverse 0.

**EK4, the stored centre is the base's.** The base's own window of every fill was rebuilt (the fills file's `D`, `wend`; tape from `D − 7 200 s` to `wend + 660 s`; `wickwalk::kernel::grid_filter` from `w0`, the walker's code — a different function from the store's `wickentry::filter::grid_filter`) and compared with the stored record at the fill's decision second and at the print's gate instant (632 fills, 1 264 records):

| what | value |
|---|---|
| the `centre` column of the base fills file against my rebuild of the base window at the decision second | **equal on all 632 fills to the 17 digits written (so the rebuild is the base's) |
| decision second: base window against the stored `g42` centre | **max abs 1.0e-11** (price units), max relative **1.3e-10**; 614 of 632 fills within 1e-12, **18 over 1e-12** (8 of 484 on the position coins: BULLAUSDT 4, QUSDT 4; 10 of 148 on the controls: ARIAUSDT 8, XANUSDT 2; about 11 distinct instants), **all 18 at decision seconds 7 316 – 9 121** (the fills 2 – 32 minutes after the 7 200-s warm-up: 18 of the 243 fills with `sec` < 10 000, 0 of the 389 fills later) |
| the 18 flagged lots of FS1-w15-q50 | **all 18 are on the checked coins; their decision-second centre equals the stored one** (relative difference 0; none of the 18 over-bar fills is a flagged lot of FS1 / FS2 w15 / w29); FS2-w15-q50: 55 of its 72 flagged lots are on the checked coins, relative difference 0 |
| every centre the FS cells read (now, 1, 5, 15, 30 min back; 6 320 pairs) | max abs **8.3e-10**, max relative **6.9e-9**; 134 pairs over 1e-12; the valid-second counts `n` differ in 0 windows; `sd` over 1e-9·n in 182 window pairs |
| the 60 / 120 / 240-minute centres (not read by the FS cells) | not comparable: they reach back to the first minutes of the base window (one-sided or unconverged, up to 3.6e-2); shown in `summary.txt`, not a store property |

Reading (модель, not a measurement of the mechanism): the base window starts 2 h before `D` with its filter state at the first print, the store's chunk has been running for a day or more; the contraction 0.95 per second does not act while the innovation is clamped at ±4 σ, so a window that opens near a clamped stretch (a spike) keeps a difference of order 1e-10 – 1e-8 for a while; the stored centre is the converged one. The stored centre is NOT bit-equal to the base's on 18 of 632 fills at the decision second and 134 of 6 320 centre pairs the FS cells read.

**The flags (the count asked for).** The registered gate (`regime --grid fs`, the 20 cells, `--price-unknown-syms`, no `--e1`) was run again on three directories: the stored files (a determinism check: **0 of 27 180 verdicts differ from the registered `verdict-*.txt`**), the stored files with the 16 coins replaced by the continuous rebuild (EK2: `k42` thresholds AND `g42` records), and with the 16 coins' `g42` replaced by the records of the base's own windows (EK4; the thresholds stay the stored `k42`):

| rerun | verdicts compared (1 359 fills × 20 cells) | **flags changed** |
|---|---|---|
| stored files (determinism) | 27 180 | 0 |
| EK2: continuous rebuild | 27 180 | **0** |
| EK4: the base's own windows | 27 180 | **0** |
| canary: no `g42` for AGTUSDT | 27 180 | 1 020 (51 fills × 20 cells, all known → unknown, all on AGTUSDT, 0 on other coins) |

So **no FS1 / FS2 flag changes under either check, on the 16 checked coins; no fill list to give.** The canary shows that the gate reads the directory it is given (a missing file changes exactly its coin's verdicts).

**What this changes and what it does not.** The registered FS1 / FS2 label caveat «EK4 / EK2 open» can read «EK2 equal and EK4 within 7e-9 with no flag changed, on 16 of the 91 coins of part A (632 of 1 359 fills, the 6 coins of the FS1-w15-q50 flags included)». Not checked: the other 75 coins of A, the whole part B (the same code and stored build, other coins), the other parts and phases; EK4 is not bit-level (18 fills over 1e-12) — a fill whose feature lies within 1e-8 of its threshold could flip, none of the 632 did. The seen-on-this-part, position-cluster and B-power cautions of the reading above are untouched by this check.

## Files

`run/run.txt` (binary md5, sha256 of both base files, the g42 listing md5, walls), `run/fsrun-main/{cells-A,cells-B,labels}.csv`, `run/fsrun-sens/…`, `run/gate-main-{A,B}/{cells.tsv,e1.txt,wall.txt,missing.csv}`, `run/logs/`, `run/tables-sens.md`; the full gate outputs stay on srv (`/data/tk1125/flat-spikes/run/`).
`ek/` (the EK2 / EK4 check: `summary.txt`, `summary-run1-binary-7d2e5135.txt` (first run, first binary, before the headline was split to the 30-minute windows; same EK2 numbers), `coins.txt`, `ek2.csv` per coin, `ek4.csv` per fill, `flags-{registered-vs-rerun,cont,base}.md`, `flags-canary-head.md`, `run.txt`); on srv `/data/tk1125/flat-spikes/ek/` (the rebuilt stores `out/store-cont`, `out/store-base`, the gate reruns `gate-{reg,cont,base,canary}/`).
