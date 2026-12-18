# TK-1125 — pre-registration DRAFT v1: per-coin thresholds (every coin gets its own gate, bar and size cut, fitted on its own earlier month)

Status: **DRAFT v1 for the critic, written 19.12.2026 BEFORE any run. Not registered in the Chronicle** (after the critic's PASS: `chron.py psec add --prereg`). Protocol only: no walk was made for it and no per-coin table of any lever cell was opened to write it (the numbers below that come from the earlier READMEs are named; the per-coin distributions are «не посчитано» until step 0). Nothing here is a verdict; every outcome ends in development paths.

Owner words: «для каждой монеты индивидуально?» · «не понял. то есть все монеты одним конфигом прогнаны?» · «почему?» · «зачем ждать моего да?» · «в каком протоколе это было записано? задача стояла такая что каждая монета индивидуальна». Standing decisions that make per-coin the frame of the task, not an option: В-331 (item 2: a coin is fitted in advance on its own data, «никаких общих параметров»; item 5: results per coin and per burst, «средних тут нет»), В-334 (item 2: the strategy develops per coin, individually; no averages or pooled values), В-337 (every per-coin table in % of the coin's capital with the metric set, dollars last). Context: В-332 (our reading, measured 17.12: a per-coin choice of an entry setting from earlier bursts beat the shuffle on none of ten families).

## 0. What the earlier runs did (stated plainly)

**The coin-lever run (PS-1420, 12 cells) and the size-lever run (PS-1421, 18 cells) walked ONE config for ALL coins.** Every cell is S (`stk-rgk0.25-offw`) plus one gate or cut with the same N, H, k, x, R, f for every coin (PS-1420 § 2: «the rules are the same for every coin»; its thesis § 1: «at least one coin lever lowers the MTM drawdown below the base's in ≥ 5 of 8 parts, carried by ≥ 3 different coins»), and their results are pooled counts (parts passed of 8, the worst single coin of a part, money in % of S). **This deviates from В-331 (a coin is fitted in advance on its own data; no shared parameters; results per coin, no averages) and from В-334 item 2 (the strategy develops per coin; no averages or pooled values).** No owner decision asks for one config: the wording is the brief's thesis, and none of the two protocols nor the coin-lever README mentions В-331 or В-334 (grep, 0 hits in each). The cause is our process, not the data. The two runs stay as measured descriptions of the one-config question (a screen for the second month, as they say); they are not the per-coin answer. This protocol is the per-coin frame; the one config appears only as a comparison column.

## 1. VESSELS row

| field | content |
|---|---|
| vessel | the same three as the one-config cells: stops (n, L), small minuses (n, S) and size (the in-stack cut, the NATR size). What moves is where each threshold sits: per coin |
| reason | a coin's drawdown is set by a few of its own streaks and episodes; a pause, a bar or a cut placed from that coin's own earlier month releases it after the streak that sets its drawdown, if its loss pattern repeats from month to month. A reason, no condition on who pays (В-273) |
| **new against the one-config run** | (1) the config is per coin (18 options a coin chooses from, §6), not one gate line for all; (2) each coin is fitted on its own earlier month with a frozen pick rule, the one-config run fitted nothing; (3) the result is a table per coin in % of the coin's capital, the coin's own test-month result next to its own fit; the one-config run read pooled counts of parts; (4) the null is the shuffle of the picks across coins (does the coin-specific assignment matter), the one-config run's nulls were random blocks / random cuts; (5) two directions (fit B → test A, fit A → test B), the one-config run had one month and a screen for a second |
| size of the move | the coin's drawdown in pp of its capital and its money in % of its own S, per coin; pp a month at a deposit: не посчитано (a result, not a premise) |
| ceiling | a count made at step 3, before any test-month dd or money is opened: R = the coins whose pick is not «off» and that have ≥ 5 S fills in the test month. Before step 3: не посчитано: \|R\|; the per-coin config can differ from the one config only on those coins (bounded by the coins present in both months: 43 of A's 71 have windows in B, `size-levers-prereg.md` § 6, measured) |
| rung | a lever for the ledger (VESSELS § 5) only after a pre-registered forward month; none is claimed here |
| opposite direction | the anti-pick AP (each fitted coin takes the option that did worst on its own fit) is evaluated in the same pass (§ 6.5); the coin label «worse» is read beside «holds» |
| data | per-coin tables of the 8 parts of each month (`m.f64`, `rows.f64`, `gate.f64`, `size.tsv`), the stored fills listed per coin; the data see the object (the coin's own stacks, closed and marked) |
| tail read | not required for a pause or a bar (they act on the next fill, not on an open position). For the in-stack cut C1 – C6 the tail reference is the one in `size-levers-prereg.md` § 9 (the base's losing stacks at 1 – 2 R); not re-made here (guidance, В-282) |

## 2. Question and decision

- The question: **does each coin's own threshold set, fitted on that coin's own earlier month, cut that coin's drawdown in the next month, and on more coins than a random assignment of the same picks to the same coins?**
- If «yes» (label PER-COIN-CARRIES in B → A) → the picks go to a pre-registered forward month (a third month), then the engine question; if in both directions, the stability claim is stronger. If «no» → the development paths named in the report: shrink the pick toward the one config; fit on two earlier months; adapt in the moment to the burst (В-332) with the coin's history only selecting the coin; the other coin gate (a coin on / off list chosen from the earlier month, out of scope here, § 6.1). If «unclear» (BLIND) → more coins or a longer pair of months, named in the report. Every outcome ends in development paths; none closes the idea (В-282).

## 3. Thesis

See: a coin's own loss path in its fit month (its stacks: lost streaks, the UTC day's realised loss, the running loss, the marked loss of an open stack, its NATR). Do: give that coin its own N, H, k, x, R, f or NATR scale, or none, by a frozen rule on that coin's data alone; no parameter is shared across coins (fallback for a coin with too little data: § 6.3). Why money comes: the coin's drawdown sits on its own few streaks; a threshold taken from its own history cuts the next streak only if the coin's loss pattern repeats, and the test month decides that, coin by coin.

Operational form (fixed here): for a coin fitted on its own earlier month, its own pick lowers the coin's MTM drawdown below its own S's in ≥ 5 of the 8 test parts, by ≥ 1 pp of the coin's capital each, at ≥ 90 % of the coin's own money («holds», § 11); this holds on at least 7 coins, on at least twice as many coins as it makes worse, and on more coins than the shuffled picks do (q ≤ 0.025).

## 4. Hypothesis and refutation

- H1: a coin's best option on its own fit month holds on that coin in the next month on more coins than a random assignment of the same options to the same coins.
- Shown wrong at this definition by: n_hold < 7, or n_worse > n_hold, or q_hold > 0.025 (§ 11); a label of the reading, not a closure. The prior is against (В-332: 0 of 10 families beat the shuffle, a different object: entry settings per coin from earlier bursts, measured).

## 5. Data

Two months of stored fills, each walked in 8 parts (2 bases `r3` = the R0 gate cell and `r2` = W10s10, × 4 phases +0 / +250 / +500 / +750 ms):

- **A** = 14.10 – 13.11.2026: 71 coins with windows, 57 with fills; S has 11 805 fills over the 8 parts = 1 476 per part, mean 25.9 fills per coin (измерено: division of the README sums; the per-coin distribution is не посчитано, step 0).
- **B** = 14.09 – 13.10.2026: 86 coins with windows, 63 with a capital (23 have 0 fills); 9 724 `ctrl-live` entry rows over 8 variants = 1 216 per part, mean 19.3 per coin (измерено, same division; 59 rows before the month start are kept as in the base month).

| direction | fit month | test month | forward? | status of the test month |
|---|---|---|---|---|
| **B → A (primary)** | B | A | yes: the fit is earlier | seen at pooled level: all 12 coin cells and 18 size cells were read on it, and the coin-lever README names the coins that carry its worst-coin metric (PTBUSDT, QUSDT, LYNUSDT). No pick of this protocol is chosen on A (the picks come from B alone) |
| A → B (reverse) | A | B | **no**: the fit month is later; read as «read on one month, check on the other, both ways» (RULEBOOK § 3), a stability check, not a forward claim | unseen for these cells (R7 read B for the stop S only; the size-lever prereg § 6 releases B for a later section, this one) |

The coin set is the coins of the stored fills (the earlier selector's); the top-20 volatility watchlist of В-331 item 4 is not applied here (the base's rank gate already holds the 1 M$ volume floor, `levers.VOL_MIN`); the wick classes of В-331 item 3 are not used: the cells and fills are the earlier ones. Both deviations are named, a later cell.

## 6. What is frozen

### 6.1 The options a coin chooses from (18 = 17 lever cells + off)

Every option is S plus ONE lever (no combination). The cells are the earlier grids, none added, none dropped for result: no number below was set after a per-coin table was read.

| option | lever | per-coin parameter | cell as in |
|---|---|---|---|
| L1 – L4 | stop trading after N lost stacks in a row | N ∈ {2, 3} × H ∈ {4, 24} h | PS-1420 |
| D1 – D4 | stop trading after the UTC day's realised loss | k ∈ {2, 4} R × H ∈ {4, 24} h | PS-1420 |
| B1 – B2 | stop list: bar for the rest of the month at the coin's running loss | x ∈ {3, 6} R | PS-1420 |
| C1 – C6 | size cut in loss: every open leg cut by f once the stack's marked loss reaches R | R ∈ {1, 2} × f ∈ {0.25, 0.5, 0.75} (`scut1-f0.25` … `scut2-f0.75`) | PS-1421 |
| N1 | NATR size with the coin's OWN K | m = K_x / n; K_x = N_x / Σ(1 / n) over the coin's own fit-month entry fills of that base (four phases pooled), so its mean multiplier is 1 on the fit month; no outcome is read to set K_x | PS-1421 (`natrsz`) with K per coin, instead of per base |
| off | S, no lever | none | the base |

Not options, with the reason: **Q1 / Q2 / V1** (volume or NATR floors): a per-coin floor is a coin on / off list chosen from the earlier month, a coin selector (В-332 item 1: earlier bursts only select the coin), not a threshold of a trade; the coordinator decides whether it becomes a cell (PS-1420 § Scope said the same). **Rung weights a**: a tilt of the ladder, not a threshold. R is 1 % of the coin's one capital as in PS-1420; R, k, x are the earlier unit, not fitted.

### 6.2 Definitions inherited unchanged

Stack, R, the gates, the causality of the gate (a close is folded from close + 4 ms) and the metrics MTM drawdown / money: `coin-levers-prereg.md` § 2. The size cut, its causal capital `--cut-caps` and the NATR multiplier: `size-levers-prereg.md` § 6. A refused fill is dropped (no row, no marks). Drawdown and money are per coin in % of the coin's capital (max concurrent positions × 500 $; the `cap` of the fills file, as before).

**Inputs per walked month, by the rule already written** (`size-levers-prereg.md` § 6 point 3): gates use the `cap` of the month's own fills file (B: R7 pass 2, computed before any B dd or money was read); the cut uses `--cut-caps` built from the month BEFORE the walked month: A ← B (exists: `size-levers/cut-caps.csv`), B ← month C = 14.08 – 13.09.2026 (an entry run of `run_wick_r7b.sh` with `MONTH=2026-08-14:2026-09-13`, entry + capital stages only, 8 variants ≈ 15 s; the same fallback = the median of the file, rounded down to 500 $). The one-config NATR scale `NS` (§ 6.4) takes K per base from the month before, as in PS-1421. Hindsight in R (the `cap` of the month's own file) is the earlier convention; it is the same in every arm, so it does not separate them (weakness 5). **If month C's tape is missing, C1 – C6 and NS are dropped from BOTH directions before anything runs (option set: 10 gate cells + N1 + off = 12; stated here, not decided after).**

### 6.3 The fit (per coin, on that coin's fit month alone)

- **Minimum fills (a coin with too little data).** A coin is fitted only if (i) it has ≥ **15** S fills in the fit month (the median over the 8 parts) and (ii) at least one of the 17 lever cells differs from S on it in ≥ 1 fit part (a refused fill, a pause or a cut, from `gate.f64` / `size.tsv`: a count, no dd or money): with ≤ 14 fills the cells mostly equal S, and a coin on which no cell acts has nothing to fit. **A coin that fails (i) or (ii), or has no fit-month data, is «not fitted»: it takes the one config c\* (§ 6.4) in every arm, is listed apart in its own table with the reason, and enters no per-coin count.** This is a shared parameter for those coins: a named deviation from В-331, forced by the data, never a per-coin result. 15 is mine (the means are 19 – 26 per coin); the number of coins it leaves is printed at step 0 before any dd or money is opened.
- **Score of option o on coin x.** Per fit part p: `gain(x,o,p)` = dd_S(x,p) − dd_o(x,p), pp of the coin's capital; the money rule `M(x,o,p)`: net_o ≥ 0.90 × net_S of the coin when net_S > 0, else net_o ≥ net_S (PS-1420 F5). `k(x,o)` = the number of the 8 fit parts with gain ≥ 1 pp AND M.
- **Pick.** `pick(x)` = the option with the largest `k` among the 17 lever cells, if that `k` ≥ **5** (the thesis's own bar); ties: the larger mean gain over the 8 parts, then the lower grid order (L1 … L4, D1 … D4, B1, B2, C1 … C6, N1). If no option reaches 5: `pick(x)` = off (S): «no option holds on this coin's own fit», a per-coin result, not c\*.
- The picks of a direction are written to `picks-<direction>.csv` and frozen (sha256 in the run log) before any test-month dd or money is opened.

### 6.4 The one config c\* (a comparison column only)

c\* = the single option chosen on the fit month by the part-level thesis count of PS-1420 § 5 rule A over the 16 gate / cut cells (L, D, B, C) plus `NS` (`natrsz`, K per base, as PS-1421) plus off: A_fit(o) = the number of fit parts in which the worst single coin (ex-UAI and with all coins) of the cell is below S's AND money ≥ 90 % of S's (ex-UAI and all coins; S ≤ 0 → ≥ S). c\* = argmax A_fit; ties: the lower mean worst-coin dd, then grid order; if the maximum is 0, c\* = off. It is also the fallback for the not-fitted coins. It is a shared parameter chosen on pooled counts; it never decides a label.

### 6.5 Variants, mandatory table (per direction; values come from the run arguments and `picks-*.csv`, not from memory)

| variant | what each coin gets in the test month |
|---|---|
| S | off (the base, `stk-rgk0.25-offw`) |
| c\* | the one config on every coin (comparison column) |
| **PC** | fitted coins: their own pick; not-fitted coins: c\* |
| AP (opposite) | fitted coins: their option with the smallest `k` among the 17 lever cells (ties: the smaller mean gain, then the later grid order); not-fitted: c\* |
| SH_1 … SH_1000 (null) | not-fitted coins: c\*. The coins F = fitted coins that have S fills in the test month take the picks of F permuted at random (all coins, parts and phases share one permutation per draw: the object of a draw is the coin; draw i = `Pcg64(7 + i)` over the symbols sorted); picks «off» move too, so the mix of picks is matched |

### 6.6 Code and binary (Rust, В-339; Python glue only)

Built after the critic's PASS and before the run, not in this step: (1) `alpha-wick walk --natr-k-coin FILE` (symbol,K per coin; the walk with every K equal to the per-base K must equal `--natr-k` byte for byte); (2) `alpha-wick percoin` (reads the per-part run dirs of both families, writes step 0, the fit and the frozen picks, the blind check, the per-coin tables, the labels and the shuffle null; the label function is Rust, the coin-lever lesson that a Python reader of the labels counts as computing); (3) a bash driver. The run binary is the head of master at the run; its md5 goes into the log and the Chronicle entry.

## 7. Metrics (В-337, `.claude/agents/executor.md` «Result tables»)

**The result is a table per coin, no mean row.** One line per coin and month, all in % of the coin's capital except the counts: trades; net %; gross profit % / gross loss %; max drawdown %; Sharpe (daily returns of the coin's equity); best / worst trade % (of one position); max losses in a row; win rate %; MFE % / MAE % (median and worst); a column the walker's rows do not carry is printed «n/a» with the reason, never made up. For each fitted coin: its pick; on the fit month S and the pick (in-sample: `k`, the mean gain in pp over the 8 parts, money % of S); on the test month S, the pick and c\* (out-of-sample: the parts that hold, the mean gain in pp over the 8 parts, money % of S); the coin's label (§ 11); and the **list of the fills the pick refused or cut** (window, time, the fill's net % in S), so each coin is read case by case, with its fills. Per burst: the refused list is by window; a separate burst classification is not made. The coin's own test result sits next to its own fit, so the shrinkage is read coin by coin. The part-level numbers (the worst coin of a part, parts passed of 8, carriers) are a **secondary footnote** (PS-1420 rules A / C, for PC, AP and c\* against S), never a label.

## 8. Trial budget

- Options a coin chooses from: 18 (17 lever cells + off). Selections per direction: n_fit × 18 (n_fit printed at step 0).
- Looks at the thesis: **2** (one per direction: `q_hold`); the family bar is 0.05 / 2 = **0.025**; 1 000 draws per direction resolve 0.001.
- Variants evaluated on a test month: S, c\*, PC, AP + 1 000 shuffles = 1 004 per direction, 2 008 in all. Cell-walks new: B 19 cells × 8 parts = 152 (S, S+never, 10 gate cells, 6 cuts, NS), N1 4 sets × 8 = 32 (K of B on B and on A, K of A on A and on B) = **184**; the one-config cells on A are the stored walks (S + 10 gate cells + 6 cuts + NS = 18 cells × 8 parts = 144 cell-parts, 0 re-walked, except the control below). Everything that is looked at is counted, including AP and the footnote columns.

## 9. What the bar can see

- The unit of the question is the coin: R is bounded by the coins in both months (43 of A's 71 have windows in B) and by the fills (mean 19 – 26 per coin); \|R\| is не посчитано until step 3, and `BLIND` (\|R\| < 10) says so before any result.
- Within a coin the 8 parts are about 2 independent units (2 bases × 4 phases of largely the same fills); a pick is the best of 17 options on ~19 – 26 fills; if each part were a fair coin P(k ≥ 5 of 8) = 0.363 per option (модель), so some option passes the pick bar by luck for almost every coin where options act: **the picks are expected to be mostly fitted noise unless the shuffle null separates them**, and that is what the null measures. The exact sign test needs 7 coins one-way for p < 0.025 (2 × 0.5^7 = 0.0156; at 6: 0.031), the reason for the count 7 in § 11.
- Expected: **unclear to against** (В-332, measured 17.12, other object: 0 of 10 families beat the shuffle). This protocol may well return noise; that is a label, not a failure of the idea.

## 10. Analysis plan, speed, controls

Under `/data/p42-engine.lock` on srv, one `systemd-run` unit (MemoryMax 40G), Rust only. Steps:

0. **Build + controls (nothing read).** (E1) the run binary re-walks 2 stored A parts (`r3-ph0`, `r2-ph0`) with S + the 10 gate cells + the 6 cuts + NS: rows and `m.f64` equal the stored cells byte for byte, else STOP. (E2) B's S equals R7's stored `stk-rgk0.25-offw` byte for byte on 8 of 8 parts; `S+never` equals S and `gate.f64` is empty. (E3) **coin independence** (the composition below rests on it): the same 2 B parts walked with the fills of 3 coins only (one of the most, one of the median, one of the fewest fills): those coins' rows and `m.f64` equal the full walk's. (E4) `--natr-k-coin` with equal K = `--natr-k`. (E5) the composed «every coin takes option o» equals the walk of o byte for byte.
1. **Month C inputs, the B walks, the N1 sets** (one `walk` call per part with all cells, as before).
2. **Step 0 counts, no dd or money:** S fills per coin and month (the distribution), the coins in both months, fitted / not-fitted with the reason (rules (i), (ii)), n_fit per direction. If n_fit < 20 in a direction, that direction is read `BLIND` (the bar sees nothing smaller).
3. **Fit and freeze:** picks, c\*, AP, sha256 of `picks-*.csv`; the blind check: \|R\| (picks + test-month S fill counts only).
4. **Open the test month:** the per-coin tables, labels, c\*, AP; then the 1 000 shuffles; `labels.md`, `README.md` in `kb/task/TK-1125/per-coin/`.
5. A Chronicle result entry (`chron.py add --kind result`, verdict empty) for the critic.

Outputs fixed before the run (`kb/task/TK-1125/per-coin/`): `step0.md`, `picks-B-to-A.csv`, `picks-A-to-B.csv`, `coin-table-<direction>.md/.csv`, `refused-<direction>.csv`, `null-<direction>.csv` (per draw), `labels.md`, `README.md`.

**Speed (convention; the axiom).** The fastest existing path: A's 144 cell-parts are read from the stored walks (not re-walked); B is walked once, all cells in one call per part (the tape decoded once); **no per-draw re-walk: the walker is per-coin independent, so a variant is composed by looking up each coin's column of the option it holds (E3, E5 prove it)**. Measured base: the coin-lever walk 128 cell-walks in 104.3 s = **1.23 cell-walks/s** (= 0.154 cells of 8 parts per s; the size-lever walk 160 in 136.7 s = 1.17, 8 cores shared, load 6 – 7). Estimate (модель, linear in cell-walks, lock wait excluded): 184 new cell-walks ≈ **150 s**; controls E1 + E3 ≤ 72 cell-walks (2 parts × 18 cells, twice) ≈ 59 s; month C inputs ≈ 16 s (the R7 entry run: 8 variants in 14.7 s, measured); the composition: the measured block null did 2 050 part-draws/s = **≥ 256 variants/s** (8 parts a variant) and a composed draw does less (a table lookup, no interval search), so 2 008 variants ≤ 8 s (модель; догадка 10^3 – 10^4 variants/s). **Total ≈ 4 min of wall** (модель), plus the one-time build (3 min 17 s on 3 cores in the last build). The run reports `Wall:` measured and `Slow:` if over 2×.

## 11. Reading rule (labels; no label kills or crowns; written before the run)

**Per coin (the unit, per direction, on the test month; coins of R = fitted, pick ≠ off, ≥ 5 S fills in the test month (median over the parts)).** A coin is **HOLDS** if in ≥ 5 of its 8 test parts the pick's dd is below S's by ≥ 1 pp of the coin's capital AND the money rule M holds; **WORSE** if in ≥ 5 parts its dd is above S's by ≥ 1 pp; **EMPTY** if the pick refused or cut nothing on the coin in any test part (counted as neither holds nor worse); otherwise **MIXED**. Each coin gets its own line and its label; the same labels are computed for c\* on the same coins as a comparison column (`n_hold(c*)`, `n_worse(c*)`).

**Per direction, first that applies (the statistics are counts of coins, not averages):** `n_hold`, `n_worse` over R; `q_hold` = the share of the 1 000 shuffles with `n_hold_shuffled ≥ n_hold` (the plus-one form beside it; the shuffled picks are labelled by the same rule on the same coins of R; a shuffled pick that does not act counts as not holding).

| label | when | reading |
|---|---|---|
| BLIND | \|R\| < 10 or n_fit < 20 | not distinguishable: the bar sees an effect only on ≥ 10 readable coins; the per-coin tables are printed, no label beyond it |
| PER-COIN-CARRIES | n_hold ≥ 7, n_hold ≥ 2 × n_worse, q_hold ≤ 0.025 | the coins' own picks hold on more coins than a random assignment of the same picks; next: a pre-registered forward month with the picks frozen |
| PER-COIN-WITHIN-NOISE | n_hold ≥ 7, n_hold ≥ 2 × n_worse, q_hold > 0.025 | a random assignment of the same picks to the same coins holds as often: the picks work as a mix, not as coin-specific fits; next: the mix as one config with the shuffle beside it |
| PER-COIN-WORSE | n_worse > n_hold | the fitted thresholds raise the coin's drawdown on more coins than they cut it; next: the AP column and the F8 (when the gate fired) columns say why |
| FIT-DOES-NOT-CARRY | n_hold < 7 | the pick holds on too few coins in the next month at this definition; next: shrink toward c\*, fit on two months, adapt in the moment (В-332) |
| NOT-SHOWN | the rest | counts only |

Printed beside, no label: `n_hold(c*)` / `n_worse(c*)` on the same R; the coins where the pick beats c\* / loses to c\* by ≥ 1 pp in ≥ 5 parts (exact two-sided sign p, descriptive: it is biased the same way for every fit); the AP column (if the fit carried information, AP should hold on fewer coins than the shuffle's median; if it does not, the opposite direction is the same noise); the sign agreement between each coin's fit gain and its test gain (a count); the part-level secondary counts for PC, AP, c\*; the exposure ($-seconds) of the size options per coin (a cut that holds only by holding less size is read as less size, PS-1421 § 11). **Both directions are read separately; their labels are not pooled.** «PER-COIN-CARRIES in both» is the strongest statement this protocol can make, and is still a label. A reading never relabels itself to fit a look; what is found after the look is «found after the look» and gets its own prereg on days not yet seen.

## 12. Known weaknesses (for the critic to attack) and deviations

1. **A is seen** at pooled level; the picks of the primary direction come from B alone, but the grid, the labels and the bar were written after A's pooled counts and the carrier coins were read. A→B is the cleaner test month and the backward one.
2. The 8 parts are ~2 independent units per coin; the pick bar of 5 of 8 is a bar on ~2 units; 17 options on ~19 – 26 fills. The shuffle null is the guard; the minimum fills (15) and the blind bars (n_fit 20, \|R\| 10, hold 7) are mine, set before any per-coin number.
3. The coin-level money rule (90 % of the coin's own net) is noisy for a coin with a few $.
4. Fixed fills: the entry engine is not re-run, a refused fill frees no slot (PS-1420 § 7.1); the money of the lever options is understated where the exposure cap binds.
5. The capital of R is the month's own (hindsight) for the gates, the same in all arms; absolute thresholds in $ per coin are therefore not causal; only the comparison between arms is read.
6. The composition by table lookup rests on per-coin independence of the walker; E3 / E5 check it on the data, not by reading the code.
7. N1 needs a walker change (`--natr-k-coin`); until it is built and E4 passes, N1 is not run and the option set is 17.
8. c\* and the not-fitted fallback are shared parameters, named as a deviation from В-331; the top-20 watchlist and the two wick classes are not applied.
9. The earlier per-coin check (`tools/p42/tk1125/levers_percoin_check.py`, 17.12, Python, 300 draws) tested entry settings per coin from earlier bursts; this one tests the risk gates and cuts per coin from an earlier month, in Rust, 1 000 draws; the two are not the same object.
10. A→B uses a later month to fit an earlier one; it measures stability across months, not a tradable rule.

Deviations (filled along the way): none yet.
