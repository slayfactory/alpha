# TK-1110 · turbo-critic · reading of wide sweep 1 (results on `f0faaf3d3`) · 2026-12-15

Object: the result of the first wide sweep on `alpha breakout xgrid`, branch `worktree-agent-a0840f85041827cd0` @ `f0faaf3d3`: `kb/task/TK-1110/results.md`, `kb/task/TK-1110/results/` (`xsel/*.txt`, `xsel/summary.csv`, `stage2/stage2.csv`, `stage2/cells.txt`, `r0_curves.md`), `kb/task/TK-1110/protocol.md` (A1 – A6, D13 – D24), card `kb/task/TK-1110.md`, Chronicle L-977. Nothing was run on the engine for this review; every number below is read or recomputed from those stored files (method at the end). Labels: (m) measured in the task's files · (mod) a model computed here from them · (g) guess.

**Verdict: FIX** — the measurement stands (verifier: 0 mismatches over 72 rows; I found none either); seven lines of the reading text need repair before it reaches the owner, and the direction of the next step changes. No variant is crowned or closed.

## Owner words (verbatim) and the framing check

«как только прокачаешь сильно движок можешь поставить уже считатьсялюбые варианты» · «основная аксиома - скорость» · the ladder 2 → 3 → 4 → 5 % a month (`В-271`). Beside them, his older words that this reading touches: 28.09 «not minus in each month» (RULEBOOK §3) · 10.12 «пересидка» · 12.12 «чтобы не было вот таких казусов с расширением стопа до бесконечности или вообще его снятия» (`В-293`) · 14.12 «это НЕ переносимость на соседей. это скорее устойчавые метрики из месяца в месяц. необязательно большие» (`В-313`).

| condition in the sweep | whose | decides the reading? |
|---|---|---|
| position = the deposit, one place, no leverage | his (`В-274`) | yes |
| the measure «pick minus the default base cell», pp a month | ours | yes — his measure is the month % itself and how steady it is |
| the selector: largest training sum (`Total`) | ours | **yes** — it sends every pick to the widest-risk corner of each block (below) |
| the selector `MonthsUpThenTotal` | his 28.09, our coding | yes |
| clause (e): the month-order null | ours (and the critic's own FIX 1 of the first read) | **yes** — it produced all 12 labels |
| NET per drawdown as the risk unit | ours (verifier) | yes — one realization per window; the base's own DD is 4.65 % on one window and 7.98 % on the other |
| 5 training months, 11 test months 2026-01 … 2026-11 | ours | **yes** — 2025-08 … 2025-12 can only be trained on, never tested; RET's two worst months are there (below) |

No «ours» here changes the object of his words, so no blocking owner question. Two «ours» are decisive and get his reading run beside them (Development 0e, 2): the selector by the sum, and the test window. One non-blocking question for him is at the end.

## 1. The null

**What the registered null measures.** Each draw reshuffles the order of the 16 months for all variants at once, picks on the first months of the shuffled order and scores pick − base in the drawn month. A variant keeps its identity across months, so a variant that beats the base in every month beats it in every shuffled order too. Clause (e) can be met only by a gain that is larger in the calendar order than in a random order. It is a test of «does the order of the months matter»; the bar could not say yes to a steady gain (move 5). The label «noise at N» of all 12 panels therefore reads «not placed by this null», as `results.md:109` already says. The earlier critic record (`tk1110-critic-2026-12-15.md`, FIX 1 and the re-read PASS) asked for this very statistic and passed clause (e) without asking what it could see: a miss of the critic, not only of the protocol.

**What its numbers do say, read as what they are.** «Null draws meeting the core» is the share of random train / test orders of the same 16 months in which the same selection procedure still gives the core: an order-robustness column, already computed (m, `xsel/summary.csv`, of 200): LAD_K0N 197 / 199 · PORT_K0N 200 / 198 · RULE_K0N 200 / 200 · PORT_K5N 199 / 142 · RET_K0N 153 / 176 · ENTRY 164 / 147 · LAD_K5N 147 / 157 · LOT_K5N 167 / 140 · RET_K5N **104** / 166 · LOT_K0N **100** / 152. It separates the panels: LAD_K0N, PORT_K0N and RULE_K0N hold in 98 – 100 % of orders, RET_K5N and LOT_K0N (total rule) in half. And its band tells the tail: null pick − base in a drawn month, 5th … 95th: PORT_K0N −0.5 … −1.9 to +8.7; RET_K0N −9 … −18 to +21 … +26 pp.

**N ≈ 6e8 is not what has to be paid here.** A walk-forward pick never sees its test month; under «no variant differs from the base, months independent» the expected Δ of the pick in the test month is 0 for any N. What remains to pay: (i) the noise of 11 months, (ii) the number of readings looked at (10 distinct panels × procedures; UNION repeats RET), (iii) the axis ranges set after the look (D1) — no reshuffle of these 16 months can pay (iii), only days not yet seen. DSR / Holm at an effective N of the grid belong to an in-sample best cell (e.g. the RET cell at +252 % over 16 buckets), not to a walk-forward sum; for the walk-forward they are info columns at the number of readings.

**Three nulls that answer the question, all from stored files, no engine run.**

1. *Variant labels permuted within each month* (does the training pick carry anything into the next month beyond a random cell of the grid). Under it the pick's rank in its test month is uniform; the report already prints it («variants above it in the test month … of N»). The sum of 11 uniform ranks gives z (mod). Free.
2. *Sign flip by month with the pick sequence held* (is Σ Δ_fold more than month noise). Exact over 2¹¹ sign patterns of the 11 engine Δ_fold (mod; valid because the pick is fixed before its test month). Free. The full version re-selects in every draw — per draw, multiply every variant's Δ of month m by one ±1, pick on the training part, score — this is the selection-on-noise simulation at the same N and the same correlation between variants: one more null mode in `select.rs`, ≈ 6 min on the stored dumps for 1 000 draws × 3 procedures × 10 panels (mod, from the measured 137 s for 200 draws × 6 procedures × 12 panels).
3. *Where the base sits in its grid* (is «pick > base» about the pick or about a low base): the share of cells above the base and the Δ of the grid's middle cell, per month — one pass over ≤ 2e6 box records (1.4 s read). From printed rows the base sits near the middle (LAD_K0N fold 1: the pick at 51 % of the grid with Δ +0.12; PORT_K0N fold 1: 47 % with +0.52) (m, partial).

Nulls 1 and 2 computed here (every cell: the weaker / the stronger of the two rules on that null; the reversed walk beside; rank from the grid report, sign flip on the engine Δ lists, RULE on the grid's):

| panel | rank: Σ place ÷ 11 of the pick in its test month (0.50 = a random cell), z | sign flip p, 11 folds | reversed walk: rank z · sign flip p |
|---|---|---|---|
| RULE_K0N (grid only) | 0.150 / 0.150, z −4.02 | 0.0029 / 0.0029 | −4.12 / −4.72 · 0.0093 / 0.0034 |
| LAD_K0N | 0.240 / 0.240, z −2.98 | 0.0020 / 0.0020 | −1.90 / −1.91 · 0.022 / 0.018 |
| PORT_K0N | 0.273 / 0.243, z −2.60 / −2.95 | 0.0142 / 0.0117 | −2.68 / −3.98 · 0.0024 / 0.0010 |
| PORT_K5N | 0.281 / 0.259, z −2.52 / −2.76 | 0.0093 / 0.0068 | −1.73 / −2.39 · 0.062 / 0.023 |
| RET_K0N | 0.258 / 0.178, z −2.78 / −3.70 | 0.0151 / 0.0024 | **−1.63 / −2.24 · 0.140 / 0.092** |
| RET_K5N | 0.301 / 0.253, z −2.29 / −2.84 | 0.027 / 0.0073 | **−0.18 / −0.63 · 0.18 / 0.089** |
| LOT_K5N | 0.309 / 0.179, z −2.20 / −3.69 | 0.061 / 0.028 | −2.46 / −2.75 · 0.073 / 0.0098 |
| LOT_K0N | 0.316 / 0.313, z −2.11 / −2.15 | 0.080 / 0.037 | −0.60 / −1.60 · 0.10 / 0.026 |
| ENTRY | 0.365 / 0.328, z −1.55 / −1.97 | 0.038 / 0.020 | −1.43 / −1.82 · 0.050 / 0.036 |
| LAD_K5N | 0.354 / 0.336, z −1.67 / −1.88 | 0.051 / 0.044 | −1.26 / −1.26 · 0.21 / 0.20 |

Reading (mod; Holm at 10 panels on the weaker rule is an info column, RULEBOOK §3): on both nulls LAD_K0N and RULE_K0N clear it; PORT_K0N and PORT_K5N clear the rank null and sit at p 0.007 – 0.014 on the sign flip; RET_K0N clears the rank null on the headline walk (sign flip 0.015 / 0.002) and RET does **not** hold on the reversed walk on either null (RET_K5N reversed: the pick is no better placed than a random cell, 0.445 / 0.484). The rank shows RET's shape: in 7 of 11 months the pick is in the top 1 – 15 % of 2.9e7 cells, in 2026-04 and 2026-08 at the 91st and 99th place of 100 from the top, on the reversed walk in 2025-12 at the 100.0th and in 2025-10 at the 99.9th — top or bottom, the signature of a tail carrier. Limits of both nulls: 11 months; a persistent rank is also what plain size gives, so they answer «not month noise», never «edge per unit of risk»; the look at the ranges (D1) is not paid.

## 2. The leading lines, on the two axes and per unit of risk

**One object behind eight of ten panels.** 158 of the 161 distinct picks carry a stop `s` ≥ 4 (83 of them `s 6`); 161 of 161 carry `c 0`. `r0_curves.md` (R0a, m, in-sample, one axis at a time on the K0N base; Σ over the 16 buckets, +50.47 % for the base; the class counts as printed there cover the 17 buckets, 636 trades) shows why:

| axis alone | Σ16 % (Δ, pp a month) | stops n · % | small minuses n · % | wins n · % | months < 0 of 16 · worst month | 17th bucket (base −2.26) |
|---|---|---|---|---|---|---|
| base (`s 2.5`, `t_low 1`, `rf 0.2`, `w2 50`) | +50.47 | 44 · −67.78 | 251 · −30.87 | 341 · +146.85 | 4 · −2.14 | −2.26 |
| `s 3` | +46.43 (−0.25) | 39 · −71.43 | 253 · −31.09 | 344 · +147.54 | 5 · −1.53 | −1.41 |
| `s 4` | +62.73 (+0.77) | 25 · −56.04 | 257 · −31.57 | 351 · +150.83 | 1 · −0.21 | +0.49 |
| `s 6` | +73.22 (+1.42) | 14 · −45.80 | 261 · −32.20 | 354 · +151.72 | 1 · −1.32 | +0.49 |
| `s 8` / `s 12` | +69.83 / +67.69 (+1.21 / +1.08) | 11 · −48.74 / 7 · −48.63 | ≈ base | ≈ base | 2 · −0.24 / 3 · −2.23 | +0.49 |
| `t_low 2` | +62.77 (+0.77) | 44 · −67.78 | 335 · −43.26 | 257 · +169.84 | 2 · −1.67 | −3.96 |
| `rf 0.1` / `0.15` | +21.78 / +37.64 (−1.79 / −0.80) | 44 · −67.78 | 244 · −18.86 / 253 · −24.85 | 349 · +106.37 / 339 · +128.40 | 7 · −2.81 / 4 · −1.62 | −2.04 / −1.86 |
| `rf 0.3` / `0.4` / `0.5` | +60.99 / +71.54 / +83.90 (+0.66 / +1.32 / +2.09) | **44 · −67.78** | 230 · −44.41 / 208 · −56.47 / 189 · −63.60 | 362 · +169.92 / 384 · +192.05 / 403 · +210.95 | 3 · −2.17 / 1 · −1.16 / 1 · −0.59 | −3.26 / −3.74 / −4.33 |
| `rf 1` | +87.00 (+2.28) | 44 · −67.78 | 137 · −95.40 | 455 · +250.26 | 1 · −3.46 | +0.08 |
| `rf 0` (return exit off) | +105.50 (+3.44) | **170 · −289.51** | 4 · −0.34 | 450 · +388.18 | 3 · −1.18 | −7.18 |
| `w2 10` / `30` / `70` / `90` | +55.52 / +52.99 / +47.94 / +45.42 (±0.32 / ±0.16) | 44 · −107.02 / −87.40 / −48.16 / −28.54 | | | 4 · −6.60 / 4 · −4.37 / 2 · −0.45 / 2 · −0.94 | |
| `c`, `m`, `s_glob`, `busy`, `p 2 / 4 / 5` (every value) | **+50.47 (0.00)** | identical | identical | identical | identical | |
| trail `a` `rr`, breakeven `bm`, `n_tp`, `t_high`, `q`, `tpg`, `tpk` | −3.43 … +4.27 over 16 months (at most 0.27 pp a month either way) | | | | | |

The same shapes on K5N (m): `s 6` +14.28, `t_low 2` +10.89, `rf 0.3 / 0.4 / 0.5` +9.61 / +20.48 / +26.80, `rf 0` +46.55 with stops 33 → 130.

So three axes move money and the walk-forward picks of every block are their products:

- **Core A = `s 6 – 8` × `t_low 2 – 3` × `rf 0.3`, return exit kept** — the picks of LAD_K0N, PORT_K0N, ENTRY and RULE_K0N (the same 8 stops · −26.64 in LAD_K0N and PORT_K0N; 367 – 368 trades against the base's 368). PORT_K0N is not a portfolio result: the portfolio keys do not bind at the base (Δ 0.00 for every value), R6 holds ≈ 10 distinct outcomes per exit config (D17), and its +0.98 pp over LAD_K0N comes with `rf 0.3`, which R1 does not carry (one-axis +0.66; the split per key is step 0f, not counted here). The likely cause of «better per drawdown» (g until 0f): the return line adds money and leaves the stop line untouched.
- **RET = `rf 0`, `rk 0` × `s 6`** — the far end of the return-line axis, where the small minuses turn into stops (44 → 170 on the base stop).
- **LOT = `w2 10` × `s 8 – 12`** — `w2` is a linear exposure dial (+5.05 / +2.52 / −2.52 / −5.05 with the stop money −107 / −87 / −48 / −29): weight moved to the first lot.

**The vessel metric by month (axis 1) and per unit of risk** (m, engine, 11 test months, total rule; `stage2.csv`; RULE from the grid):

| line | month %: Σ ÷ n months · sd | worst month · months < 0 · months ≥ 4 % | stops n · % (per stop) | DD % · NET per DD | reversed walk (test 2025-08 … 2026-06): worst month · DD % · NET per DD | Δ without 10 best changed trades (share of Δ in them) |
|---|---|---|---|---|---|---|
| base K0N | 3.20 · 2.56 | −0.12 · 1 · 4 | 22 · −35.70 (−1.62) | 4.65 · 7.6 | −2.14 · 7.98 · 4.8 | |
| LAD_K0N | 5.14 · 3.61 | **+1.02 · 0** · 6 | 8 · −26.64 (−3.33) | 6.99 · **8.1** | −0.99 · 7.30 · **9.0** | −0.19 (110 %) |
| PORT_K0N | 6.12 · 5.12 | −0.30 · 1 · 7 | 8 · −26.64 (−3.33) | 7.53 · **8.9** | **+1.00** · 7.84 · **10.5** | +0.41 (86 %) |
| ENTRY | 5.26 · 4.60 | −0.30 · 1 · 6 | 10 · −32.76 (−3.28) | 7.53 · 7.7 | −3.30 · 13.87 · 4.1 | −0.52 (125 %) |
| RULE_K0N (grid) | 6.43 · 4.78 | −0.72 · 1 · 8 | not counted on the engine | | worst month +0.75 / **+2.21** (grid; months-up: 10 of 11 months ≥ 5 %) | not counted |
| LOT_K0N | 5.44 · 6.34 | −4.42 · 2 · 5 | 8 · −53.4 (−6.67) | 13.40 · 4.5 | −5.74 · 18.34 · 3.5 | −0.03 (101 %) |
| RET_K0N total | 9.41 · 9.19 | −3.46 · 2 · 9 | 60 · −242.07 (−4.03) | 20.70 · 5.0 | **−10.55 (2025-12) · 28.49 · 3.1** | +1.15 (81 %); reversed −0.34 |
| RET_K0N months-up | 10.75 · 6.61 | −3.10 · 1 · 10 | 28 · −118.17 (−4.22) | 20.70 · 5.7 | **−25.87 (2025-10) · 34.89 · 2.6** | +2.58 (66 %); reversed −0.03 |
| base K5N | 3.85 · 2.66 | −1.26 · 1 · 4 | 15 · −24.12 (−1.61) | 3.69 · 11.5 | −1.96 · 5.50 · 8.3 | |
| PORT_K5N | 6.08 · 4.39 | −1.78 · 1 · 8 | 6 · −20.9 (−3.49) | 8.13 · 8.2 | −0.61 · 8.51 · 9.0 | +0.10 (96 %) |
| RET_K5N months-up | 9.33 · 4.72 | +1.47 · 0 · 10 | 19 · −79.58 (−4.19) | 13.99 · 7.3 | −4.81 · 20.61 · 4.6 | +1.86 (66 %); reversed +0.85 |
| LOT_K5N | 6.57 · 5.21 | −3.43 · 1 · 7 | 4 · −36.17 (−9.04) | 10.92 · 6.6 | −7.23 · 14.03 · 5.3 | +0.55 (80 %) |

What this places:

- «PORT_K0N is the only one better per drawdown» (the brief, and the four lines `results.md:5` prints) does not hold on the task's own CSV: LAD_K0N is above too (8.1 against 7.6, both rules), and on the reversed walk LAD_K0N 9.0 / 8.9, PORT_K0N 10.5 / 9.8 against the base 4.8, PORT_K5N 9.0 / 8.9 against 8.3. On K5N in the headline walk nothing is above the base (its DD is 3.69 %). NET per DD moves with the window (the base itself 7.6 and 4.8), so it orders, it does not prove.
- **RET's tail is outside the headline window.** The headline walk tests 2026-01 … 2026-11 and prints DD 20.7 %, worst month −3.46 %. The reversed walk — a registered side row, on the engine — also tests 2025-08 … 2025-12: the RET_K0N pick of the total rule ends 2025-12 at −10.55 % of the deposit against the base's +7.16 %, the pick of the months-up rule ends 2025-10 at **−25.87 %** against the base's −0.01 % (and 2025-12 at −5.51 %); DD 28.5 / 34.9 %, and Δ without the 10 best changed trades is −0.34 / −0.03. This is in `stage2.csv` and not in the text.
- Core A is steadier than the base by his bar on these months (no month below 0 in LAD_K0N; worst month +1.00 on PORT_K0N reversed against the base's −2.14), with a loss per stop of −3.33 against −1.62 and the stop money smaller in total (−26.6 against −35.7).
- Transfer (axis 2): the three curves repeat on K5N, but 527 of 528 K5N trades are K0N trades — one observation said twice.

**Without the ten best trades.** Every line carries 66 – 129 % of its Δ in ten changed trades of 218 – 451: about one runner a month is the lever. It holds above 0 in all six procedures only for LOT_K5N (+0.24 … +0.91) and PORT_K0N (+0.01 … +1.33); RET holds on the headline walk and not on the reversed. The cut is one-sided (ten gains out, no losses out) and the base's own share in its ten best trades is not printed, so its harshness is not calibrated.

**E + Δ: not counted.** The direction of the correction by the count of return-type exits (g, a count is not a fill run): the return exit carries −0.69 of the −0.82 pp a month of the gap on the base (251 small minuses in 17 buckets); the core-A cells have 329 – 338 of them (more exits at the line → the gap grows, against A), `rf 0.5` alone has 189 (the gap shrinks, for it), the RET cells have 3 – 4 (its gap all but vanishes, for it — RET's exposure is the fill of 28 – 60 stops at a 6 % rise, not the return exit). The return-line axis is exactly where E and E + Δ differ most; the `rf` curve is not placed until E + Δ is run on its cells.

**The newest read days lean two ways** (17th bucket, 27 days, m, in-sample cells): the wide stop helps there (+0.49 against −2.26), the looser return line and the farther first take hurt (`rf 0.3 / 0.4 / 0.5` −3.26 / −3.74 / −4.33, `t_low 2` −3.96), `rf 0` −7.18. And PORT_K0N's Δ in 2026-09 / 10 / 11 is −0.63 / −0.34 / +0.17: nothing in the last quarter.

## 3. A direction toward 3 % / 4 % a month, or size in disguise

In the VESSELS frame (month % = wins n × W − small minuses n × S − stops n × L; size multiplies every line and changes no ratio):

- **LOT (`w2 10`, `s 8 – 12`) is size.** The dial is linear in both directions and every line scales with it; loss per stop −5.4 … −9.0 % of the deposit. As a path: its other end is the steadier outsider (False negative line).
- **RET (`rf 0`, `rk 0`, `s 6`) is the small-minus vessel poured into the stop vessel**: small minuses 140 → 22 – 42, stops 22 → 28 – 60 at −4.0 … −4.2 each, WR 75 – 80 %, R:R 0.42 – 0.47. Per DD it earns two thirds of the base scaled to its drawdown (base × 20.70 ÷ 4.65 = 156.7 % against 103.5 %, mod: linear scaling of the measured base row). It is the case his words of 12.12 name («или вообще его снятия»): the fast cut is removed and one month (2025-12 for one pick, 2025-10 for the other) takes −10.6 … −25.9 % of the deposit. Not a rung; a profile with a tail that needs a cap before any money reading.
- **Core A is not size.** The count of trades is the same, the stop money falls (−35.7 → −26.6 on the test months; −67.8 → −45.8 over the 17 buckets at `s 6` alone) and the win rate falls 56 → 46 % with R:R 1.31 → 2.36: fewer and larger stops, fewer and larger wins, more small minuses. What grows is the loss of one stop (×2.06) and the drawdown (4.65 → 7.0 – 7.5 %). Against the base scaled to the same loss per stop it is level (base × 2.06 = 72.5 % against 67.4 %, DD 9.6 against 7.5; mod); against the base scaled to the same drawdown it is above by +0.3 (LAD) … +0.9 (PORT) pp a month, below the bar's own resolution of 1.5 – 1.8 at 11 folds. It is the ledger lever «both» of `VESSELS.md` §5 (+1.34 … +2.30, seen) found again walk-forward (+1.94 LAD) and extended by `rf 0.3` (+2.92 PORT). On E fills it reads 5.1 – 6.1 % a month on the 11 test months against the base's 3.20 % (m, seen data, ranges set after the look, E only).
- **The return line between 0.3 and 0.5 with the stop untouched** is the one lever here that adds money without touching the stop vessel at all (stops 44 · −67.78 at every step; small minuses 251 → 189 at −0.34 instead of −0.12; wins 341 → 403): +0.66 / +1.32 / +2.09 pp a month, monotone over seven steps from 0.05, 1 month below 0 of 16 against the base's 4 (m, in-sample, one axis). No pick used it: the grids of R5 – R7 stop at `rf 0.3` and the selector by the sum in R3 went past it to `rf 0`. It is the closest thing in the sweep to «3 → 4 % without more risk per stop», and it is the axis E + Δ can change most.
- **Rule exits `burst_a5_W60` / `absorb_a5_*` on core A** move the wide stops into small minuses: stops 14 · −45.80 → 6 · −21.26 (and 2 · −8.01 with `absorb_a5` at `s 8`), small minuses −66.3 → −80.3, wins level (m, grid, class sums of the picked cells as printed in the panel reports; the two cells also differ in portfolio keys); alone on the base +0.07 … +0.39 pp a month (+1.19 … +6.27 over 16 buckets). This is his «в моменте менять стоп … ведение позиции, вход выход» on the sweep's steadiest reading — and it is not engine-checked.

So: a direction toward the 4 % and 5 % rungs on E is there (core A, then the return line 0.4 – 0.5, then the a5 rule exits), each a vessel move with its price named; the two largest Δ of the sweep (RET, LOT) are not that direction. None of it is placed on E + Δ or on days not seen.

## 4. The next sweep

The sweep's information sat in R0 (390 cells, 11.4 s): three axes and one rule family. The product grids multiplied them by keys that are flat at the base (portfolio keys ×1 296 … ×480 000 at Δ 0.00; trail, breakeven, ladder skew within 0.27 pp a month). 4.81e8 «variants» are ≈ 2e6 distinct box records and 234 276 exit configs. The cost unit of the next sweep is the exit config: measured 1 058 – 1 606 a second (R1 80 730 in 76.3 s, R2 in 53.1 s, R5 16 704 in 10.4 s); 8.4e7 – 2.3e8 variants a second is the pace of multiplying by portfolio keys that do not change the outcome.

Step 0 — stored dumps, no engine (≈ 10 min of machine time, mod):
- 0a the rank table of §1 into the `xselect` report (free); 0b the sign-flip null with re-selection (≈ 6 min); 0c the base's place in each grid per month (seconds).
- 0d the `rf` titration from the R3a / R3b dumps: `rf` 0.05 … 1 and 0 × `rk` × `s 2.5 / 6` × `t_low 1 / 2` × `t_high 5 / 10` at the base trail and base portfolio, per month, four vessels — the interior the selector skipped is already stored.
- 0e his selectors beside ours on the same dumps: «worst training month first, then the sum»; «months ≥ 0, then worst month, then the sum»; the sum at a fixed loss per stop (strata ≤ −1.6 / ≤ −2.5 / ≤ −3.3 / any) — three more rules × 12 panels ≈ 1 – 2 min of `xselect`.
- 0f key attribution of every pick: the same cell with one key group reset to the base (`xr` → none, `rf` → 0.2, `s` → 2.5, portfolio → base), read from the boxes.

Step 1 — engine, minutes:
- 1a the RULE picks on the engine through `P42_XE` (≤ 6 distinct cells, their `xr none` twins on the same exit core, the best price-alone column of the block): stage 2 ran 163 cells × 16 windows in 2.0 min, so ≈ 1 min plus the file build; per-trade parity of the leading picks (`xgrid --parity`), seconds.
- 1b the 2025-10 and 2025-12 trade lists of the RET picks from the stored stage-2 output: coins, stops in a row, time in the trade (no run).
- 1c E + Δ on ≈ 12 cells: base · `s 6` · `t_low 2` · `rf 0.3 / 0.4 / 0.5 / 1 / 0` · core A · core A + `burst_a5_W60` · the RET pick · `w2 70`. Its cost on the TK-989 tool is not counted here.

Step 2 — sweep 2, dense on what moves: `s` 2.5 3 3.5 4 4.5 5 5.5 6 6.5 7 8 10 (12) × return line `rf` 0.15 0.2 0.25 0.3 0.35 0.4 0.45 0.5 0.6 0.75 1 with `rk 1`, plus `rf 0` (12) × `t_low` 1 1.5 2 2.5 3 (5) × `t_high` 5 10 (2) × `n_tp` 4 8 (2) × `w2` 30 50 70 90 (4) × `xr` none + the a3 / a5 / a8 burst and absorb columns + their price-alone twins (≈ 14) = 161 280 exit configs at the base portfolio only: ≈ 100 – 160 s a line; K5N needs its rule columns (94 s once, D6). The flat axes stay as one-axis rows on the new core (≈ 100 cells, seconds), so nothing is cut. Reading: the vessel metric by month first (worst month, months < 0, months ≥ 3 / 4 / 5 %, «перехай», stops n · L), the sum second, printed per stratum of loss per stop so the frontier «month % against loss per stop» is seen; nulls 1 – 3 as headline info, the month-order column kept as the side row it was registered as; the reversed walk promoted beside the expanding one (it is the only walk that tests 2025-08 … 2025-12), and `min_train` 3 as a side row (13 folds). The binding limit is months, not compute: forward days on his word.

## FIX list (file:line → change)

1. `kb/task/TK-1110/results.md:5` and `:117` (the same sentence in `kb/task/TK-1110.md:50`, L-977) → NET per DD printed for all ten panels and both walks, not four lines: LAD_K0N 8.1 against 7.6 is above too; reversed walk LAD_K0N 9.0 / 8.9, PORT_K0N 10.5 / 9.8 against 4.8, PORT_K5N 9.0 / 8.9 against 8.3.
2. `results.md:5` and `:87` → the RET tail of the reversed walk beside the headline's: worst month −10.55 % (2025-12, total rule) / −25.87 % (2025-10, months-up rule), DD 28.49 % / 34.89 %, NET per DD 3.1 / 2.6 against 4.8, Δ without the 10 best changed trades −0.34 / −0.03; RET_K5N worst month −8.20 / −4.81, DD 20.61 %. Say that the headline window cannot test 2025-08 … 2025-12.
3. `results.md:117` and `TK-1110.md:50` «the profile stays near the base» → not for LOT_K5N: loss per stop −9.04 % (4 · −36.17) against −1.61, worst month −3.43 against −1.26 (reversed −7.23); its picks carry `w2 10`, a linear exposure dial (`r0_curves.md`).
4. `results.md:77`, `:117` → PORT_K0N named by its keys: the LAD exit core (the same 8 stops · −26.64, 367 against 368 trades) + `rf 0.3`; the portfolio keys read Δ 0.00 at the base. Beside «Δ_oos > 0 in 72 of 72»: 158 of 161 distinct picks carry `s` ≥ 4 — one object, not 72.
5. `results.md:66`, `:109` → beside the registered label (which stays), the two stored-file readings of §1 as info columns marked «found after the look», and the «null draws meeting the core» column named for what it measures (order robustness: 98 – 100 % for LAD_K0N / PORT_K0N / RULE_K0N, 50 – 52 % for RET_K5N / LOT_K0N total).
6. `results.md:72` «the amendment's trigger» → no such trigger is registered (`protocol.md:229`, `:277` hold `rank_le` as info only; it was a development note of the critic's re-read); and `rank_le` is a month-order null too, with the same blind side.
7. `results.md:33` → beside 4.81e8 variants: 234 276 exit configs, ≈ 2e6 distinct records, and the R0a fact that the portfolio keys do not bind at the base; the engine pace quoted in exit configs a second.

## Two axes

The registered reading claims «not distinguishable» for all 12 panels. That cell is not earned by clause (e) (it could not say yes); placed by what the stored files allow:

- Core A (LAD_K0N / PORT_K0N; ENTRY and PORT_K5N weaker): **toward true plus, found after the look** — not month noise at 11 folds on two nulls and two walks, order-robust in 98 – 100 % of orders, steadier by month than the base; open: ten trades carry it, E + Δ, the last quarter adds nothing, ranges set on these months.
- RULE on core A: **unclear, leaning plus** — the strongest and steadiest reading, grid only.
- RET: **toward false plus as a gain, true as a profile** — the headline walk excludes its two tail months; it does not hold on the reversed walk.
- LOT: **false plus as a gain** (an exposure dial); its opposite end is a live lower-risk variant.
- The return line 0.4 – 0.5 at the base stop: **not asked by the sweep** (a false-minus risk of the design: the selector by the sum skipped it).

False positive: the leader by the sum, RET_K0N (months-up, engine +7.55 pp a month): best month 19 %, last quarter (2026-09 … 11) 37 %, ten best changed trades 66 % of Δ (total rule 25 % / 45 % / 81 %); on the reversed walk one month carries 41 – 42 %, without ten trades Δ is −0.03 / −0.34, and one test month is −10.55 / −25.87 % of the deposit. Core A (PORT_K0N total, +2.92): best month 27 %, last quarter −2 %, ten trades 86 %; LAD_K0N 33 % / 10 % / 110 %.
False negative: steadier and lower in profit than the RET leader — RULE_K0N on core A (+3.23, grid): loses 3.0 – 4.3 pp a month to RET, worst month −0.72 (reversed +0.75 / +2.21) against −3.46 (reversed −10.55 / −25.87), monthly sd 4.78 against 9.19; LAD_K0N (+1.94): loses 4.3 – 5.6, no month below 0 (worst +1.02); `rf 0.5` alone (in-sample +2.09): stops unchanged, 1 month below 0 of 16 against the base's 4, worst −0.59 against −2.14; `s 7` alone (+1.26): worst month −0.24; `w2 70` alone: loses 0.16 pp a month to the base, worst month −0.45 against −2.14, months below 0 2 against 4, stop money −48.2 against −67.8.

Scope vs owner words: matches for the run (any variants of the plan in one pass, 25 min); the reading is narrower than his words in one place — he asks for the month % on the ladder and steady months, the record leads with «pick minus base» and a label from a null that cannot see a steady gain; nothing was added beyond his words.
Speed first: the sweep was run fast first (PGO binary byte-equal, reused tables, 25.1 min of machine time, idle 11 %); 12.0 of those minutes built batch tables for the ENTRY block (0.6 % of N, the same exit core found again) and the product grids spent their count on keys that R0 shows flat in 11.4 s; this review ran nothing on the engine, its recomputation from the stored files took seconds.

## Development

What works, and why (all on seen data, E fills):

1. **The wide insurance stop, `s` 4 … 12 with the peak at 6 – 8**: it empties the stop vessel in money (44 · −67.8 → 14 · −45.8 at `s 6`) because 28 – 30 of the 42 – 44 base stops come back; price — one stop costs twice as much, DD 4.65 → 7 %. Next: the fine steps 2.5 → 4 (the curve is jagged there: `s 3` is −0.25, `s 4` +0.77), the saved / crossed rows of `VESSELS.md` §6 per year for `s 6` and `s 8`, a cap for the crossed trades (the a5 rule exits are that cap: step 1a).
2. **The return line looser than 0.2**: money without touching the stops, monotone to 0.5. Next: step 0d (stored), E + Δ on its cells (step 1c) before anything else is said about it, the 17th bucket's opposite lean checked per trade.
3. **The first take at 2 – 3 NATR**: wins fewer and larger, paid in small minuses; a plateau of four values. Next: with core A's stop, per month; it too leans the other way on the newest days.
4. **Rule exits `burst_a5` / `absorb_a5` on the wide stop**: stops into small minuses, the steadiest monthly row of the sweep. Next: step 1a (engine, the `xr none` twin, the price-alone twin), then K5N columns.
5. **RET as a profile to cap, not to drop**: 75 – 80 % wins and a month of −10 … −26 % in each reversed reading. Next: step 1b (what 2025-10 and 2025-12 were), then the same line with a stop of 3 – 4 instead of 6, with a time cap from the timer columns, with the a5 rule exits — does a cap keep +2 … +3 pp and remove the month.
6. **Outsiders that stay**: `w2 70 / 90` (less profit, a much better worst month), `s 7` alone, the reference cells `cn_s6p0_m2`, `k5_s6p0_m2` / `k5_s8p0_m2`, the tight end of the return line (`rf 0.1`: −1.79 pp a month — the opposite direction counted, it is the costly one on E; its E + Δ sign is open), the portfolio keys on a core where they bind (they do not at the base; with `rf 0` trades last long and places fill — only there can R6 say anything).
7. The method: nulls 1 – 3; his selectors beside the sum; the reversed walk as a second headline; the count in exit configs and records.

One question for the owner, not blocking (both rows are computed either way): «Ступень 3 → 4 → 5 % в месяц считаем при нынешнем убытке на один стоп (−1,6 % депозита), или стоп −3,3 % депозита допустим, если стопов втрое меньше и просадка 7 % вместо 4,6 %?»

## Method of this review

Inputs: `results/xsel/<PANEL>.txt` (per fold: pick, test net, «variants above it in the test month», base net, pick minus base, the null band), `results/stage2/stage2.csv` (engine Δ lists, class sums, DD, worst month), `results/stage2/cells.txt` (keys of the 161 picks), `results/r0_curves.md`. Rank null: u = cells above ÷ N per fold, z = (Σu − 5.5) ÷ √(11 ÷ 12). Sign flip: exact share of the 2 048 sign patterns of the 11 engine Δ_fold with a sum at or above the real one. Month rows of a pick = base net of the month + engine Δ of the fold. Not checked here: the dumps on srv, the engine trade lists, Chronicle PS-1394 … PS-1413 beyond `protocol.md` and L-977, the code of `select.rs`.
