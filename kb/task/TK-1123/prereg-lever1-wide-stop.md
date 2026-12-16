# П-42 · TK-1123 lever 1 · the wide insurance stop with the return line, on the base K0N + e — protocol DRAFT (17.12.2026)

**Status: DRAFT for the critic. Not registered** (`chron.py psec add --prereg` is NOT run), no engine run, no srv compute. The protocol id `P-<NN>` is assigned at registration. Template `.claude/skills/alpha-research/templates/protocol.md`; rules `docs/research/RULEBOOK.md`; row `docs/research/VESSELS.md` § 2; plan and ceilings `docs/research/reviews/tk1123-turbo-critic-2026-12-17.md` § 2 (b), rank 1; card `kb/task/TK-1123.md`.
Labels: **m** measured · **model** model (arithmetic over measured numbers) · **guess**. Every number below is on seen data (found on these data) unless a line says «unseen». Units: % of the deposit, position = the whole deposit, no leverage (В-274).
**Approval:** critic PASS on the row and this protocol (date and record path to be filled at PASS); the owner does not approve research forks (В-165).

Owner words (17.12.2026): «и мы не имеем понятия как сделать прибыль в каждом месяце или не в каждом но в большинстве без плеча от 3%?» · «да но ты смотри 2025 год вообще минусы или 0. отдавай».
Words | our definition | decides? — «в большинстве» months = ≥ 9 of 16 months ≥ 3 % (≥ 12 of 16 printed beside) | ours | yes, both printed; «2025 … минусы или 0» = 2025-08 … 10 (2025-11 +10.46 and 2025-12 +7.16 are not ≤ 0, `kb/task/TK-1001.md:33-34`) | ours | the three months are a named row, not the bar.

## 1. VESSELS row

**Tail read FIRST (VESSELS § 6, В-293), at the lever's distances.** Stored rows, no run: `tools/p42/tk1123/tail_read.py` on `kb/task/TK-1026/data/wide.csv` (the 42 base stops of the 615 TK-1024 base trades re-walked on the tick store at stop S), output `kb/task/TK-1123/tail-read-lever1.txt` (m; the S 6 and S 10 rows equal VESSELS § 6: 28 saved / 14 crossed at −3.27, +24.1 pp; 33 / 9 at −5.58, +19.3 pp).

| S % | saved n (end mean, n ≥ 0) | crossed n (mean loss) | net vs base, pp, 16 months | 2025 · 2026 | 2025-08 … 10 (16 setups) |
|---|---|---|---|---|---|
| 4 | 17 (+0.17, 10) | 25 (−2.24) | +12.14 | +3.28 · +8.86 | 7 saved, 9 crossed, +6.91 |
| 5 | 22 (+0.16, 13) | 20 (−2.80) | +12.89 | +7.19 · +5.70 | 8 / 8, +5.79 |
| 6 | 28 (+0.16, 17) | 14 (−3.27) | **+24.12** | +11.71 · +12.41 | 11 / 5, +11.33 |
| 8 | 31 (+0.13, 18) | 11 (−4.43) | +20.75 | +12.02 · +8.72 | 13 / 3, +13.75 |
| 10 | 33 (+0.13, 19) | 9 (−5.58) | +19.30 | +7.05 · +12.24 | 13 / 3, +10.72 |

Reading of the tail (m, VESSELS § 6, raw 24 h window): at 4 – 10 % the plus side is reached as often or more (≥ 4 % 81 against 69 %; ≥ 10 % 44 against 38 %); the minus tail overtakes at ≈ 13 % pooled, **at ≈ 8 % in 2025** (14 % in 2026) — the upper edge of the band 4 – 8 % sits where the 2025 tail turns, the very year of the question. The worst crossed trades: S 6 SQDUSDT 2025-11 −6.19, AIOTUSDT 2026-05 −3.30, CYSUSDT 2026-01 −3.13; S 8 SQDUSDT −8.31 (crossed mean −4.43, without the three worst −4.01). The money is not monotone in S: +12.1 at 4, +12.9 at 5, +24.1 at 6, +20.8 at 8, +19.3 at 10 — the band is a hump around 6 – 8 on 42 setups; the per-month Δ at S 6 is positive in 9 of 15 months with a base stop, negative in 6 (m). Not in this table: the first-come slot change when a wide-stop trade stays open longer (the deposit is busy 0.53 % of the time, model), fees, E + Δ fills — the engine run adds them.

| field | content |
|---|---|
| vessel | stops: n ↓ (a wider stop is not touched by the first push), L ↑ per crossed stop; with the far take also wins (W ↑, n ↓); price in small minuses (more negative in 16 of 16 months, +64 $ at 500 $: the review § 2 (b)) |
| reason | the 2.5 % stop is hit by the first push, not by the move: 28 of the 42 base stops come back inside a 6 % stop and end at +0.16 % on average, 38 of 42 big stops never go 10 bps our way before the 2.5 % stop (m, VESSELS § 6, § 3) |
| in the base? | no — `x_e25_cn` is `s=2.5` (`tools/p42/tk985/cells3.txt:1`); the base keeps the return line (`rt` exits in the stored rows) |
| size of the move | recorded (m, seen): cell «both 6 % × 2» +2.08 pp a month, Σ 83.83 against 50.47 (`kb/task/TK-1024.md:130-146`); LAD_K0N walk-forward +1.94 on 11 test months, worst month +1.02 (`docs/research/reviews/tk1110-turbo-critic-2026-12-15.md:87`); on 2025-08 … 10: +3.8 (seen cell), +4.2 (reversed walk). Forward size = the pooled +1.9 … +2.1 pp a month, not the +3.8 … +4.2 of those months (34 % of the 16-month Δ sits in the three months, by construction) |
| ceiling | never-errs: the whole stop line −71.7 pp in 17 months = **4.2 pp a month** (4.08 with fees, `kb/task/TK-1110.md:22`); on 2025-08 … 10 −23.07 pp = **7.7 pp a month** (m, `tools/p42/tk1123/count.py`) |
| rung | the sum of levers, not one task's bar (ledger § 5): this lever alone takes months ≥ 3 % from 8 to 10 – 11 of 16 (**модель**: the base month plus the recorded Δ, a sum of two series, no joint run); «most months ≥ 3 %» needs ≈ +2 pp of month mean or the stop line halved (model, count.txt § 4) |
| opposite direction | counted in the same pass (§ 6): a tighter stop 1.5 / 2.0 (recorded: «2026-only candidate», month ≈ base, `docs/findings/vessels-2026-12-10.md:108`; `s 3` −0.25, `s 4` +0.77, `kb/task/TK-1110.md:56`); the return line OFF (`rf 0`): −25.87 % in 2025-10 and −10.55 % in 2025-12 on the reversed walk (RET with `s 6`) — the wide stop pays only with the return line ON, which this protocol checks instead of assuming |
| data | the tick store: stop, return line and take are prices of our own trade, the store sees the object fully; fills past a wide stop measured on one trade only (6.5 – 8.3 bps) |

## 2. Question and decision
- The question: with the base K0N + e entries untouched, does a wide insurance stop (4 – 8 %) with the return line ON turn the stop vessel into more months ≥ 3 % and fewer minus months, month by month (VESSELS § 7: the vessel's own metric steady), at a tail that is named, on the 16 months and on the days after 10.12.2026?
- If «yes» (a candidate): the stop enters the ledger sum with its price in the other vessels; next the joint month with a second leg (`prereg-lever2-long-mirror.md`), the cap for the crossed trades, the forward registration on the owner's word, days not yet seen only. If «no» (at this definition): the nearest-to-working cell, stops and small minuses as separate lines, the opposite direction already counted, the E + Δ fill line and a cap on the tail (the a5 rule exits, TK-1110 Next 4 – 5) are the paths. If «unclear»: more unseen days — the count that makes them readable is in § 9. Every outcome ends in development paths; none closes the idea (В-282).

## 3. Thesis
We see a short stopped at 2.5 % by the first push of a trade that later returns (28 of 42 inside 6 %) → we widen only the insurance stop to 4 – 8 % and keep the return line that takes the trade out when the price comes back → money comes because the plus side of the path is reached as often as the minus side at those distances (VESSELS § 6) and the base's exit by return, not the stop, pays the saved trade; the price is a fatter minus tail on the trades that never come back. A reason, not a condition (В-273).

## 4. Hypothesis and refutation
- **H1 (headline cell, fixed now):** `s 6`, return line ON, no far take, on the K0N + e base: months ≥ 3 % of 16 ≥ 10 (base 8), months < 0 ≤ 1 (base 4), each of 2025-08, 09, 10 above its base month (base −2.14 / −0.22 / −0.01), at hard stops ≤ 21 of 42. **Found on these data:** `s 6` is the centre of the recorded hump, chosen from the seen tables; the band reading (R5) is its guard against one lucky cell.
- **H2 (the band):** the same bars hold in at least 3 of the 5 cells `s 4, 5, 6, 7, 8` (return line ON, no take).
- **H3 (the ledger pair):** with the far take `t_low 2 t_high 10` (the recorded `m2`) the gain is the stop's plus the take's (TK-1024 ledger § 5: far take +1.38 / +0.16 / +0.64 / +0.39; both +2.30 / +1.34 / +1.36 / +1.39 pp a month, four periods) — counted as an arm, not the headline.
- **Shown wrong at this definition by (a label, not a closure):** R1 – R4 of § 11 not met on `s 6`, or fewer than 3 of the 5 band cells meeting R1 – R2.

## 5. Data
Binance tick store (aggTrades, bookDepth) read by the engine's own run (E fills, VIP 3 fee, delay 4 ms; Binance only for П-42). Window: all data for all participants — the engine windows of the TK-1024 reference (16 months, 01.08.2025 – 13.11.2026; the windows are named engine windows, not months — the executor lists them with their date ranges in the run header and checks that they sum to the reference's 615 base trades, 42 stops, Σ +50.47). Pick year / check year: **both years are seen** (2025 and 2026, TK-1024 / TK-1110); the recorded Δ is found on these data. **Seen, not new:** the 27 days 14.11 – 10.12.2026 (TK-1000 – 1002: base −5.36 %, the 10 % line −12.57 %, one trade RIVERUSDT −10.15 %) — printed as their own row with the 6 % and 8 % lines (not counted before), labelled «found after the look: a line chosen after TK-1000». **Unseen:** days after 10.12.2026 in the store at the freeze (the freeze date is written into § 12 at registration); read once, by the same frozen cells; used up when read (RULEBOOK § 3). Month = the entry month UTC (as `kb/task/TK-1001.md` and `tools/p42/tk1123/months.py`); the exit-day axis is printed for перехай only. Checks before any number: the base cell and `cn_s6p0_m2` against the TK-1024 reference (`OFFS` of `driver.sh`, byte for byte); the raw series looked at.

## 6. What is frozen — the variants table (columns in trade order; the executor copies the values from the run's `keys.tsv`, not from this file)
Base line (`tools/p42/tk985/cells3.txt:1`): `x_e25_cn tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.25 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=s0004 fo=hi fv=0.5 fu=1`. Entries, levels, filters, the night skip, the lot shape: frozen. Changed only: the exit keys below. The return line ON = the base's own `exit.return` (`rf 0.2`, `src/breakout/graph/default.graph.json:24`; the executor prints the base cell's value from `keys.tsv` and stops if it is not 0.2); OFF = `rf=0`. The far take = `t_low=2 t_high=10`, the unit and meaning as in cells `cn_s4p0_m2` / `cn_s10p0_m2` (`cells3.txt:30,35`).

| arm | cells (stop `s`, %) | return line | far take | n |
|---|---|---|---|---|
| A — the lever alone | 2.5 (**base**), 3, 3.5, 4, 5, 6 (**headline**), 7, 8, 10, 12 | ON | none | 10 |
| A′ — opposite direction, tighter | 1.5, 2.0 | ON | none | 2 |
| B — the ledger pair | 2.5, 4, 6, 8, 10 | ON | `t_low 2 t_high 10` | 5 |
| C — return line OFF (twin of the claim «pays only with the line ON») | 4, 6, 8, 10 | `rf 0` | none | 4 |
| C′ — RET shape of TK-1110 | 6, 10 | `rf 0` | `t_low 2 t_high 10` | 2 |

Frozen: binary hash (the executor writes it; a plain binary equal to the PGO binary byte for byte, RULEBOOK § 3), scripts commit, the cells file. Nothing is selected on the check.

## 7. Metrics
Fee Bybit VIP 3 (maker 1.4 / taker 3.5 bps per leg by order type, 10 % rebate where the engine applies it); delay 4 ms; fills = the engine line (E fills), the E + Δ line for the crossed trades (TK-1110 step 1c) printed beside, not computed here. The first number — перехай (max days to a new P&L high, day axis = exit day, named); beside it DD $ and %, WR, Sharpe (secondary, VESSELS § 7), max stops and minuses in a row, n of each, R:R; **stops n·$ and small minuses n·$ as two lines, wins n·$, NET, by month, year, coin**; avg win and avg loss each with their counts; months ≥ 3 % of 16 (and ≥ 12 beside), months < 0, worst month, worst three months; the sum without the best three changed trades, without the best month and without the top coin; the base beside; the saved / crossed row of § 6 of VESSELS per year from the ENGINE rows at every `s` of arm A (the pre-run prediction is the table in § 1: S 6 = 28 saved / 14 crossed on the 42 setups; a difference over 2 setups at any S is explained before a money number is read).

## 8. Trial budget
**23 cells** (10 + 2 + 5 + 4 + 2) on every window. Earlier looks at this object, counted beside every number: TK-1024 (9 cells, the source of the hump), TK-1110 (4.81e8 variants; 158 of 161 picks carry `s` ≥ 4), TK-1026 (the 42 re-walked setups, § 1). The headline cell was chosen after those looks. Any cell added is an amendment with its count. Methods are not hypotheses in the Holm batch; Holm and DSR printed as info columns (`references/04-selection-bias.md`).

## 9. What the bar can see
Month sd of the base 4.15 pp (shuffle 4.15 against 4.05, i.e. luck-sized: VESSELS § 5, TK-1000 – 1002; `kb/task/TK-1001.md:21-22`); the month-order null cannot be passed by a gain that holds in every month (TK-1110: clause (e)), so it is printed, not a gate. The right noise is paired: the lever changes only the base-stop setups (42 in 16 months = 2.6 a month, m). On those setups the Δ per setup at `s 6` is +0.574 pp with sd 1.812 (m, `tail-read-lever1.txt`): **80 % power at 5 % needs (2.8 · 1.812 / 0.574)² ≈ 78 setups ≈ 30 months of base stops** (model); `s 8` 151 setups, `s 10` 246. On the 42 setups the mean Δ is +0.574 ± 0.28 (1 se, setups taken as independent; **model**): t ≈ 2.05 — borderline on the seen data, found on these data, and the day-block bootstrap of the run prints the honest interval. So: the 16 months SEE the headline as a count of months and a Δ near two standard errors, and the days after 10.12 are **blind for about two and a half years** for the money (7 days since the freeze hold ≈ 0.6 base-stop setups, model): **«expected unclear» for the unseen part** by this line, written before the run. Its use is a tail monitor: every unseen base-stop setup is listed with saved / crossed and its loss; a single crossed trade at ≤ −10 % is named in the report as a tail event (the 10 % line on RIVERUSDT, −10.15 %, was one such trade).

## 10. Analysis plan
Speed (В-305): one campaign, the fastest existing path — `tools/p42/tk1054/driver.sh` (`GROUP=win`: one resident `breakout tick --jobs` process per window with all 23 cells, `--sig-cache`, a plain binary gated against the reference), `JOBS=2 THREADS=4`; **run layout for the later run: the windows in two lanes side by side under ONE exclusive engine lock** (`P42_MODE=exclusive`, since a wall is reported; the pattern of `tools/p42/tk1116/par_final.sh` / `run_locked.sh`: lanes `<the heavy window>;<the rest>`, `systemd-run --unit=<own> --collect -p MemoryMax=30G -p Nice=10 -E PRIORITY=research`), no other engine on srv meanwhile, `nproc` and the load read before. Base for the wall: 317 s for the two-lane gate of TK-1116 on `par4` (m, `kb/task/TK-1116/grid-par-axes-long.md` § 7) — a different job, so no wall is claimed against it; the report gives the wall and the engine idle share. How noise is computed: day-block bootstrap (7-day blocks) of the monthly Δ, paired by trade; Holm / DSR as info columns; the three stages of a rule (RULEBOOK § 3): alone on K0N, on the current base, then × levers (none here: the sum with a second leg is `prereg-lever2-long-mirror.md`). The twin of the lever by price alone is the lever itself (a stop is a price rule); the return-line twin is arm C.

## 11. Reading rule (written before the run; by code; a label of the reading, not a closure)
**Primary reading (fixed now):** months ≥ 3 % of 16 and the net per month by the four vessels (stops n·$, small minuses n·$, wins n·$, NET), 2025-08, 09, 10 as named rows, base beside — R1 – R3; R4 – R5 are the attacks on it. Counted on the headline cell `s 6` (arm A), 16 months, against the base month by month:
- **R1** months ≥ 3 % ≥ 10 of 16 (base 8); the count at ≥ 9 and ≥ 12 printed.
- **R2** months < 0 ≤ 1 (base 4) and worst month ≥ −1.0 % (base −2.14).
- **R3** each of 2025-08, 09, 10 above its base month and none of the three < 0 (a month at 0.00 counts as not < 0).
- **R4** the tail: hard stops ≤ 21 (base 42); the worst single trade ≥ −10 %; the sum of Δ without the three best changed trades > 0 (TK-1110: ten changed trades carried 110 % of the LAD Δ — printed beside).
- **R5** the band: at least 3 of the 5 cells `s 4 … 8` meet R1 and R2.
Labels, applied as written: **«works at this definition» (candidate, cell TP)** = R1 – R5 all met; **«plus, not distinguishable»** = the Σ Δ > 0 in both years and R1 or R2 not met (the lever pays but the month count does not move by the bar); **«no money at this definition»** = Σ Δ ≤ 0 in a year. Arm C: if `rf 0` keeps R1 – R2 at `s 6`, the claim «pays only with the line ON» is shown wrong at this definition (a label). A cell better than `s 6` is «best of 23, found after the look», developed with its own prereg on days not yet seen, never the winner. The unseen part: «not distinguishable (sees ≥ 78 base-stop setups)» by § 9 until that count; each unseen setup named. Each reading in one of the four cells TP / FP / TN / FN with its checks; the 27-day row and the E + Δ line are the first attacks (§ 4 of the review: stop levers show most where the stops clustered).
The development paths go into the report: what part works, why, the next variants incl. the outsiders kept (stop 4 % alone, stop 10 % alone, `s 7`, tight stop × far take, K5N + e, a cap for the crossed trades, the return line looser than 0.2).

## 12. Deviations
(filled in along the way: the date, what deviated, why, how it affects the conclusion.) Freeze date for the unseen part: <to fill at registration>.

## Weak points of this draft
1. The headline `s 6` and the band are read off seen tables; the 42-setup table (§ 1) and the 16-month cells are the same data the hump came from — no part of R1 – R5 is out of sample; only the days after 10.12 are, and they are blind (§ 9).
2. A stop lever shows most where the stops clustered: 34 % of the recorded 16-month Δ sits in 2025-08 … 10 (3 of 16 months); the forward size is the pooled +1.9 … +2.1 pp a month. R3 therefore tests the named months, the 16-month sum and the 2026 months (R1) separately.
3. The tail: the 27 unseen days lean against the wide stop through one trade (RIVERUSDT −10.15 %); the 6 % and 8 % lines on those days are not counted yet; the band's upper edge 8 % is at the 2025 crossing of the minus tail over the plus tail.
4. The stored re-walk of § 1 is not the engine: no fees, no E + Δ, no slot effects; the run reconciles to it before money is read.
5. Only fills of one trade past a wide stop are measured (6.5 – 8.3 bps); a market exit through the book at a wide stop is not modelled for a thin coin.
6. The headline claims «months ≥ 3 %» as a count on a paired difference whose noise (month sd 4.15 pp) is larger than the lever's mean effect (+2 pp): the count can pass or fail by luck of a few months; the bootstrap interval is the check, not the label.
