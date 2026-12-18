# TK-1125 — pre-registration DRAFT v3: per-coin thresholds (every coin gets its own gate, bar and size cut, fitted on its own earlier month)

Status: **DRAFT v3, written 19.12.2026 BEFORE any run of the per-coin picks. Not registered in the Chronicle** (after the critic's PASS: `chron.py psec add --prereg`). v1 (7a05a91b4) was read by the critic: FIX, F1 – F10 (`docs/research/reviews/tk1125-critic-2026-12-19-per-coin-prereg.md`); v2 (06e54001e) was read again: narrow FIX, G1 – G8 (`…-per-coin-prereg-2.md`); every finding is applied below and marked «F#» / «G#». **Step 0a is computed** (`kb/task/TK-1125/per-coin/step0a.md`: counts of the stored S rows, no walk, no dd, no money, 220 ms); its numbers are in § 9. Nothing here is a verdict; every outcome ends in development paths.

Owner words: «для каждой монеты индивидуально?» · «не понял. то есть все монеты одним конфигом прогнаны?» · «почему?» · «зачем ждать моего да?» · «в каком протоколе это было записано? задача стояла такая что каждая монета индивидуальна» · «ну окей. покажи что мы нашли. раз уж есть итог то показывай по каждой монете и эквити курв». Standing decisions that make per-coin the frame, not an option: В-331 (item 2: a coin is fitted in advance on its own data; item 5: results per coin and per burst, «средних тут нет»), В-334 (item 2: the strategy develops per coin, no averages or pooled values), В-337 (per-coin tables in % of the coin's capital with the metric set, dollars last). Also read: В-332 (our reading: a coin's earlier bursts only select the coin), В-333 (no exit time-out without a reason), В-335 (one order per price).

| finding | where applied |
|---|---|
| F1 the shuffle favours the picks | § 6.5 SH permutes only the non-off picks among R; § 11 |
| F2 no null for the best of 17 | § 6.5 SEL (within-coin random option), § 8, § 11 `q_sel` |
| F3 the test month's own capital sets the gate | § 6.2 (gate R from the fit month's cap), § 8, § 10 E6 |
| F4 one fill decides a fit | § 6.3 leave-one-fill-out + ≥ 2 distinct affected fills, everywhere |
| F5 the primary direction may be BLIND | § 10 step 0 BEFORE registration, § 9 |
| F6 forced close at window end + 660 s (В-333) | § 7, § 10 step 0, § 12 |
| F7 fallback is a shared parameter | § 6.3 not-fitted coins take off (S) |
| F8 N1 by linear scaling | § 6.1 N1, § 10 E4 |
| F9 S was chosen on A | § 12 weakness 1 |
| F10 the 7 is a floor, not a sign test | § 9, § 11 |
| scope, В-332 reading, equity curves | § 0, § 2, § 7, § 10 |
| G1 step 0 not computed | step 0a computed, § 9 (numbers), § 10 (0a / 0b split) |
| G2 the cap rewrite moves the % denominator | § 6.2, § 10 E6 |
| G3 the 660-s close is a condition, not a count (В-333) | § 7, § 10 step 0a, § 12 item 6 |
| G4 LOFO stricter for size options | § 6.3 one formula for every option, § 12 item 4 |
| G5 the existing result per coin | § 7 (the stored-walk read is a separate task) |
| G6 SEL = PC on one-option coins | § 6.5, § 10 step 3, § 11 |
| G7 N1 and the gate cap in the shuffle | § 6.5 SH |
| G8 cut caps differ in A → B | § 6.2 |

## 0. What the earlier runs did, and what this one does (stated plainly)

**The coin-lever run (PS-1420, 12 cells) and the size-lever run (PS-1421, 18 cells) walked ONE config for ALL coins.** Every cell is S (`stk-rgk0.25-offw`) plus one gate or cut with the same N, H, k, x, R, f for every coin (PS-1420 § 2: «the rules are the same for every coin»; its thesis § 1: «at least one coin lever lowers the MTM drawdown below the base's in ≥ 5 of 8 parts, carried by ≥ 3 different coins»), and their results are pooled counts (parts passed of 8, the worst single coin of a part, money in % of S). **This deviates from В-331 and from В-334 item 2.** No owner decision asks for one config: the wording is the brief's thesis, and none of the two protocols nor the coin-lever README mentions В-331 or В-334 (grep, 0 hits in each). The cause is our process. The two runs stay as measured descriptions of the one-config question; they are not the per-coin answer.

**What this protocol does and does not make per coin (F, scope).** Only the risk layer is per coin: the pause, the bar, the in-stack cut and the NATR size. **The base S (the entry gate, the ladder and the rung stop of `stk-rgk0.25-offw`) is one config for every coin**; a per-coin result here reads «this coin's own risk layer on top of the common base», not «the strategy is per coin». The one config appears only as a comparison column.

## 1. VESSELS row

| field | content |
|---|---|
| vessel | the same three as the one-config cells: stops (n, L), small minuses (n, S) and size (the in-stack cut, the NATR size). What moves is where each threshold sits: per coin |
| reason | a coin's drawdown is set by a few of its own streaks and episodes; a pause, a bar or a cut placed from that coin's own earlier month releases it after the streak that sets its drawdown, if its loss pattern repeats from month to month. A reason, no condition on who pays (В-273) |
| **new against the one-config run** | (1) the config is per coin (18 options a coin chooses from, § 6.1), not one gate line for all; (2) each coin is fitted on its own earlier month with a frozen pick rule that no single fill can decide (F4); the one-config run fitted nothing; (3) the dollar thresholds of the test month come from the fit month (F3); (4) the result is a table and an equity curve per coin in % of the coin's capital, the coin's own test-month result next to its own fit; the one-config run read pooled counts of parts; (5) two nulls that measure the coin-specific assignment AND the noise of picking the best of 17 (F1, F2); the one-config run's nulls were random blocks / random cuts; (6) two directions (fit B → test A, fit A → test B) |
| size of the move | the coin's drawdown in pp of its capital and its money in % of its own S, per coin; pp a month at a deposit: не посчитано (a result, not a premise) |
| ceiling | counted at step 3, before any test-month dd or money is opened: R = the coins whose pick is not «off» and that have ≥ 5 S fills in the test month. Step 0a bounds (§ 9): \|R\| ≤ 7 in B → A, ≤ 11 in A → B, before rule (ii) and the picks; the per-coin config can differ from the one config only on those coins (bounded by the coins in both months: 43 of A's 71 have windows in B, `size-levers-prereg.md` § 6, measured) |
| rung | a lever for the ledger (VESSELS § 5) only after a pre-registered forward month; none is claimed here |
| opposite direction | the anti-pick AP (each fitted coin takes the option that did worst on its own fit) is evaluated in the same pass (§ 6.5); the coin label «worse» is read beside «holds» |
| data | per-coin tables of the 8 parts of each month (`m.f64`, `rows.f64`, `gate.f64`, `size.tsv`), the stored fills listed per coin; the data see the object (the coin's own stacks, closed and marked) |
| tail read | not required for a pause or a bar (they act on the next fill, not on an open position). For the in-stack cut C1 – C6 the reference is `size-levers-prereg.md` § 9 (the base's losing stacks at 1 – 2 R); not re-made here (guidance, В-282) |

## 2. Question and decision

- The question: **does each coin's own risk layer, fitted on that coin's own earlier month, cut that coin's drawdown in the next month — on more coins than a random assignment of the same picks to the same coins, AND on more coins than a random acting option picked per coin?** (the base S stays one config for all coins, § 0).
- **В-332 (the reading, ours, not a verdict).** В-332 says a coin's earlier bursts only select the coin and settings chosen from them are not carried to its next burst. A loss-streak pause, a bar, a size cut at a loss are properties of the coin's loss path across bursts, close to selecting the coin, not the drawing of one burst (centre, band, rung depths, exits); so В-332 does not bar them. The measured side of В-332 (17.12: a per-coin choice of an entry setting from earlier bursts beat the shuffle on none of ten families) is a different object and a prior against; the two nulls of § 6.5 are the test.
- If «yes» (PER-COIN-CARRIES; B → A is BLIND by the step 0a counts, so a «yes» can come from A → B only, § 9) → the picks go to a pre-registered forward month (a third month), then the engine question; in both directions the stability claim is stronger. If «no» → the development paths named in the report: shrink the pick toward the one config; fit on two earlier months; adapt in the moment to the burst (В-332) with the coin's history only selecting the coin; the other coin gate (a coin on / off list from the earlier month, out of scope, § 6.1). If «unclear» (BLIND) → more coins or a longer pair of months, named in the report. Every outcome ends in development paths; none closes the idea (В-282).

## 3. Thesis

See: a coin's own loss path in its fit month (its stacks: lost streaks, the UTC day's realised loss, the running loss, the marked loss of an open stack, its NATR). Do: give that coin its own N, H, k, x, R, f or NATR scale, or none, by a frozen rule on that coin's data alone, with dollar thresholds known at the end of the fit month; no parameter is shared across coins (a coin with too little data takes none: § 6.3). Why money comes: the coin's drawdown sits on its own few streaks; a threshold taken from its own history cuts the next streak only if the coin's loss pattern repeats, and the test month decides that, coin by coin.

Operational form (fixed here): for a coin fitted on its own earlier month, its own pick lowers the coin's MTM drawdown below its own S's in ≥ 5 of the 8 test parts, by ≥ 1 pp of the coin's capital each (surviving the leave-one-fill-out of § 6.3), at ≥ 90 % of the coin's own money («holds», § 11); this holds on at least 7 coins, on at least twice as many coins as it makes worse, and on more coins than both nulls do (q ≤ 0.025 each).

## 4. Hypothesis and refutation

- H1: a coin's best option on its own fit month holds on that coin in the next month on more coins than a random assignment of the same options to the same coins, and than a random acting option per coin.
- Shown wrong at this definition by: n_hold < 7, or n_worse > n_hold, or q_hold > 0.025, or q_sel > 0.025 (§ 11); a label of the reading, not a closure. The prior is against (В-332, § 2).

## 5. Data

Two months of stored fills, each walked in 8 parts (2 bases `r3` = the R0 gate cell and `r2` = W10s10, × 4 phases +0 / +250 / +500 / +750 ms):

- **A** = 14.10 – 13.11.2026: 71 coins with windows, 57 with fills; S has 11 805 fills over the 8 parts = 1 476 per part, mean 25.9 fills per coin (измерено: division of the README sums; step 0a, measured: the per-coin median over the parts has mean 26.0 and median 11.0; 24 coins have a median ≥ 15).
- **B** = 14.09 – 13.10.2026: 86 coins with windows, 63 with a capital (23 have 0 fills); 9 724 `ctrl-live` entry rows over 8 variants = 1 216 per part, mean 19.3 per coin (измерено, same division; 59 rows before the month start are kept as in the base month; step 0a, S rows: 9 613 fills, per-coin median mean 19.1 and median 8.0, 17 coins ≥ 15).

| direction | fit month | test month | forward? | status of the test month |
|---|---|---|---|---|
| **B → A (primary)** | B | A | yes: the fit is earlier; after F3 the fills, picks, c\*, K_x, the gate dollar thresholds and the cut caps are all B's | seen at pooled level: all 12 coin cells and 18 size cells were read on it, the coin-lever README names the coins that carry its worst-coin metric (PTBUSDT, QUSDT, LYNUSDT), and S itself was chosen on A (F9). No pick of this protocol is chosen on A |
| A → B (reverse) | A | B | **no**: the fit month is later; read as «read on one month, check on the other, both ways» (RULEBOOK § 3), a stability check, not a forward claim | unseen for these cells (R7 read B for the stop S only; `size-levers-prereg.md` § 6 releases B for a later section, this one) |

The coin set is the coins of the stored fills (the earlier selector's); the top-20 volatility watchlist of В-331 item 4 is not applied (the base's rank gate already holds the 1 M$ volume floor, `levers.VOL_MIN`); the wick classes of В-331 item 3 are not used. Both deviations are named, a later cell.

## 6. What is frozen

### 6.1 The options a coin chooses from (18 = 17 lever cells + off)

Every option is S plus ONE lever (no combination). The cells are the earlier grids, none added, none dropped for result.

| option | lever | per-coin parameter | cell as in |
|---|---|---|---|
| L1 – L4 | stop trading after N lost stacks in a row | N ∈ {2, 3} × H ∈ {4, 24} h | PS-1420 |
| D1 – D4 | stop trading after the UTC day's realised loss | k ∈ {2, 4} R × H ∈ {4, 24} h | PS-1420 |
| B1 – B2 | stop list: bar for the rest of the month at the coin's running loss | x ∈ {3, 6} R | PS-1420 |
| C1 – C6 | size cut in loss: every open leg cut by f once the stack's marked loss reaches R | R ∈ {1, 2} × f ∈ {0.25, 0.5, 0.75} (`scut1-f0.25` … `scut2-f0.75`) | PS-1421 |
| N1 | NATR size with the coin's OWN K | m = K_x / n; K_x = N_x / Σ(1 / n) over the coin's own fit-month entry fills of that base (four phases pooled), so its mean multiplier is 1 on the fit month; no outcome is read to set K_x. **By linear scaling (F8):** the walker is linear in size for `natrsz` (no cut, fees proportional to the notional, the capital denominator fixed), so the coin's dd and net under K_x are the stored `NS` cell's times s_x = K_x / K_NS (K_NS = the per-base K that the stored `NS` walk of that month used), per coin; no per-coin walk. Check E4 below; if it fails, `--natr-k-coin` (symbol,K per coin) is built and N1 is walked (+32 cell-walks) | PS-1421 (`natrsz`) |
| off | S, no lever | none | the base |

Not options, with the reason: **Q1 / Q2 / V1** (volume or NATR floors): a per-coin floor is a coin on / off list chosen from the earlier month, a coin selector (В-332 item 1), not a threshold of a trade; the coordinator decides whether it becomes a cell. **Rung weights a**: a tilt of the ladder, not a threshold.

### 6.2 Definitions inherited, and the inputs by month (F3)

Stack, R, the gates, the causality of the gate (a close is folded from close + 4 ms) and the metrics MTM drawdown / money: `coin-levers-prereg.md` § 2. The size cut, its causal capital `--cut-caps` and the NATR multiplier: `size-levers-prereg.md` § 6. A refused fill is dropped (no row, no marks). Drawdown and money are per coin in % of the coin's capital (max concurrent positions × 500 $; the `cap` of the month's own fills file) — **the test month's own cap is used only as the unit of the reported %, never as a threshold.** **G2 — one denominator for every arm:** the walker's % is `dd_usd` / the `cap` column of the fills file it was given (`src/wickwalk/agg.rs`), so a gate cell walked on a rewritten file would report % of the FIT cap while S reports % of the TEST cap, and a coin whose fit cap is 2× its test cap would «hold» by units. The per-coin reader therefore divides every arm's dollars (`m.f64` dd, net, the LOFO marks, the equity series) by the test month's ORIGINAL cap read from the unmodified fills file, never from a rewritten file and never from the walker's own %.

- **Gates (L, D, B) — F3.** The gate's R (1 % of the coin's capital in $; k R, x R) is a dollar threshold. **On the test month it comes from the FIT month's cap of that coin** (B → A: B's R7 pass-2 cap; A → B: A's own cap); every fitted coin has one (it has ≥ 15 fit fills). On the fit month the gate uses that month's own cap, known when the month ends and the pick is made. So the same dollar threshold is applied in the fit and in the test. Implementation: the test month's fills file is walked with its `cap` column rewritten to the fit month's cap for the fitted coins (the unfitted coins take off; any value). **This costs new walks of the 10 gate cells on the test month in each direction (A with B's cap; B with A's cap): the critic wrote «none needs a new walk» of the fixes; F3 does, the cap is an input of the walk.** E6 below checks that rewriting the cap changes `gate.f64` and nothing else in S.
- **Cut (C1 – C6).** `--cut-caps` from the month BEFORE the walked month, as PS-1421: A ← B (exists: `size-levers/cut-caps.csv`), B ← month C = 14.08 – 13.09.2026 (an entry run of `run_wick_r7b.sh` with `MONTH=2026-08-14:2026-09-13`, entry + capital stages only, 8 variants ≈ 15 s; the same fallback = the median of the file, rounded down to 500 $). **If month C's tape is missing, C1 – C6 and NS are dropped from BOTH directions before anything runs (option set: 10 gate cells + N1 + off; stated here, not decided after).** The cut is not an F3 case: it already takes the month before. **G8:** in A → B the cut's dollar threshold differs between the fit (A ← B's caps) and the test (B ← month C's caps), unlike the gates after F3; both are causal, the cut pick is read with that difference named.
- **NS** (the one-config NATR scale, § 6.4) takes K per base from the month before the walked month, as PS-1421.

### 6.3 The fit (per coin, on that coin's fit month alone)

- **Distinct affected fills and the leave-one-fill-out (LOFO) — F4, one rule everywhere (fit, PC, AP, both nulls, the test labels).** For a coin, a part and an option, Φ = the S fills the option refuses or cuts (N1: rescales by ≥ 10 %), joined by coin, window, side and entry print. **n_aff(x, o)** = the number of DISTINCT fills of Φ over the coin's 8 parts, deduplicated by window and entry time (the four phases of a base hold largely the same fills, so a fill is counted once). A part's gain counts only if it survives treating the single fill of Φ with the largest effect in the direction of the claim as the option treats it, **one formula for every option (G4)**: `gain' = dd_{S, f*→o} − dd_o`, where `S, f*→o` is S's marked equity with fill f\*'s marks replaced by f\*'s treatment under o — refused: removed; cut or rescaled: f\*'s S marks scaled by o's size ratio of f\* from the instant the cut or scale applies (o's own per-fill marks if the walk stores them) — and f\* = the fill whose replacement moves dd_S furthest in the direction of the claim (the stored marks of the fills, the block null's thinning convention; a sparse scan of the seconds the fill touches). This is not stricter for a cut or N1 than for a gate: for a gate the fill is gone in o too, for a cut o keeps the share (1 − f) of it and `S, f*→o` keeps it as well. «holds» counts if `gain' ≥ 1 pp`, «worse» if `gain' ≤ −1 pp`; dd_o is the walked one. This is an approximation (the lever cell re-walks, thinning does not: a refused rung moves the rung stop, PS-1420 § 7.1 F9); the critic reads it. The LOFO flag of every (coin, option, part) is precomputed once per month, so the nulls are lookups.
- **Minimum fills (a coin with too little data).** A coin is fitted only if (i) it has ≥ **15** S fills in the fit month (the median over the 8 parts) and (ii) at least one of the 17 lever cells has **n_aff ≥ 2** on it (a count of fills, no dd or money). **A coin that fails (i) or (ii), or has no fit-month data, is «not fitted»: it takes off (S) in every arm (F7), is listed apart with the reason, and enters no per-coin count.** c\* below is a comparison column and is not a fallback, so no coin carries a shared parameter by fallback.
- **Score of option o on coin x.** Per fit part p: `gain(x,o,p)` = dd_S(x,p) − dd_o(x,p), pp of the coin's capital; the money rule `M(x,o,p)`: net_o ≥ 0.90 × net_S of the coin when net_S > 0, else net_o ≥ net_S (PS-1420 F5). `k(x,o)` = the number of the 8 fit parts with gain ≥ 1 pp AND M AND LOFO. An option is **eligible** if n_aff(x,o) ≥ 2.
- **Pick.** `pick(x)` = the eligible option with the largest `k`, if that `k` ≥ **5**; ties: the larger mean gain over the 8 parts, then the lower grid order (L1 … L4, D1 … D4, B1, B2, C1 … C6, N1). If none: `pick(x)` = off (S): «no option holds on this coin's own fit», a per-coin result.
- The picks of a direction are written to `picks-<direction>.csv` and frozen (sha256 in the run log) before any test-month dd or money is opened.

### 6.4 The one config c\* (a comparison column only)

c\* = the single option chosen on the fit month by the part-level thesis count of PS-1420 § 5 rule A over the 16 gate / cut cells (L, D, B, C) plus `NS` (`natrsz`, K per base, as PS-1421) plus off: A_fit(o) = the number of fit parts in which the worst single coin (ex-UAI and with all coins) of the cell is below S's AND money ≥ 90 % of S's (ex-UAI and all coins; S ≤ 0 → ≥ S). c\* = argmax A_fit; ties: the lower mean worst-coin dd, then grid order; if the maximum is 0, c\* = off. It is chosen on pooled counts, applied to every coin of the test month (gates with the fit month's cap), and never decides a label.

### 6.5 Variants, mandatory table (per direction; values come from the run arguments and `picks-*.csv`, not from memory)

R = the fitted coins with pick ≠ off and ≥ 5 S fills in the test month (median over the parts).

| variant | what each coin gets in the test month |
|---|---|
| S | off (the base) |
| c\* | the one config on every coin (comparison column) |
| **PC** | fitted coins: their own pick; not-fitted coins: off |
| AP (opposite) | fitted coins: their eligible option with the smallest `k` (ties: the smaller mean gain, then the later grid order); not-fitted: off |
| SH_1 … SH_1000 (**null 1, F1: which coin gets the pick**) | the NON-OFF picks of the coins of R are permuted among the coins of R (an «off» never lands on R; the mix of lever picks is matched; all parts and phases share one permutation per draw; draw i = `Pcg64(7 + i)` over the symbols sorted); the other coins as PC. **G7:** a pick moves as a lever, not as a level: a moved N1 carries the RECEIVING coin's own K_x (its fit month), a moved gate takes the receiving coin's fit-month cap (the walks of § 6.2 are per coin, so this is a lookup) |
| SEL_1 … SEL_1000 (**null 2, F2: the best of 17 against any acting option**) | each coin of R takes a random option among its OWN eligible options (n_aff ≥ 2 on its fit month, i.e. the options the pick could have been; draw i = `Pcg64(100007 + i)`); the other coins as PC |

**G6:** a coin of R that has exactly one eligible option draws that option in every SEL draw, so it counts the same in PC and in SEL («the lever acts», nothing was selected); many such coins push `q_sel` up and read as WITHIN-NOISE, which is correct, so the run prints per direction the number of coins of R by count of eligible options (1, 2 – 4, ≥ 5) next to `q_sel`. Null 1 asks whether this coin's pick beats another coin's pick on it; null 2 asks whether choosing by `k` beats choosing any option that acts on the coin, and so does not credit PC with «fires vs does not fire», the coin's scale (F2). Both are printed under every label.

### 6.6 Code and binary (Rust, В-339; Python glue only)

Built after the critic's PASS and before the run, not in this step: (1) `alpha-wick percoin` (reads the per-part run dirs of both families, writes step 0, the LOFO flags, the fit and the frozen picks, the blind check, the per-coin tables and equity curves, the labels and both nulls; the label function is Rust, the coin-lever lesson that a Python reader of the labels counts as computing); (2) only if E4 fails: `alpha-wick walk --natr-k-coin FILE`; (3) a bash driver. The run binary is the head of master at the run; its md5 goes into the log and the Chronicle entry.

## 7. Metrics and outputs (В-337, `.claude/agents/executor.md` «Result tables»; the owner's «по каждой монете и эквити курв»)

**The result is a table and an equity curve per coin, no mean row.** One line per coin and month, all in % of the coin's capital except the counts: trades; net %; gross profit % / gross loss %; max drawdown %; Sharpe (daily returns of the coin's equity); best / worst trade % (of one position); max losses in a row; win rate %; MFE % / MAE % (median and worst); a column the walker's rows do not carry is printed «n/a» with the reason, never made up. For each fitted coin: its pick; on the fit month S and the pick (in-sample: `k`, n_aff, the mean gain in pp over the 8 parts, money % of S); on the test month S, the pick and c\* (out-of-sample: the parts that hold, n_aff, the mean gain in pp over the 8 parts, money % of S); the coin's label (§ 11); and the **list of the fills the pick refused or cut** (window, time, the fill's net % in S), so each coin is read case by case, with its fills. Per burst: the refused list is by window; a separate burst classification is not made. The part-level numbers (the worst coin of a part, parts passed of 8, carriers) are a **secondary footnote** (PS-1420 rules A / C, for PC, AP and c\* against S), never a label.

**The base's forced close (F6, G3, В-333).** The base S has no time-out in its exit rule (`walk_centre`: no stop, no take, no time-out), but the tape slice of a window ends at window end + 660 s (the 600-s constant plus 60 s: `src/wickentry/run.rs` `TIMEOUT`, `src/wickwalk/run.rs` `AFTER`), and a position still open there is closed as a taker (the walker's `how` 3, the entry engine's how 3). That is a clock exit built on a constant В-333 says has no reason, and В-333 item 2 asks that a run either names the basis of a time-out or runs without one; counting it is not enough. **Pre-registered condition (written here before the count, evaluated at step 0a): any how-3 close on any coin of the fit or the test month of S.** If there is none, the slice end acts as no exit on S and the run has no time-out: compliant. If there is one, the per-coin run WAITS for S′ = S without the forced close (the slice extended until the exit rule closes the position, or to the coin's next window or the month end, marked to market), walked and controlled first; S′ replaces S as the one base of this protocol (a replacement base, not a parallel arm, not a per-coin option). **Step 0a result (measured, `step0a.md`): how-3 closes of S = 0 of 11 805 S fills in A and 0 of 9 613 in B; 0 coins; the condition is not triggered, so the run uses no time-out.** The run re-checks the same count on every walked cell of every part (E7): a how-3 close anywhere stops the run before any number is read. The how-3 columns of the coin table stay (all zero expected). The pause lengths H ∈ {4, 24} h are round numbers too: not exit time-outs, but a per-coin pick between them is a fit, not a measured reason (§ 12).

**The result that already exists (G5).** The owner's «покажи что мы нашли … по каждой монете и эквити курв» is about the one-config result that exists. Its per-coin table and S equity per coin in % of the coin's capital are a read of the stored walks (A's coin-lever and size-lever walks, R7's stored S on B), no new walk, a separate task of the coordinator that does not wait for this protocol and opens no lever cell of B.

**Outputs** (`kb/task/TK-1125/per-coin/`, names fixed before the run): `step0.md`, `picks-B-to-A.csv`, `picks-A-to-B.csv`, `coin-table-<direction>.md/.csv`, `refused-<direction>.csv`, **`equity-<direction>.csv`**: per coin and base (phase +0), the test-month equity of S, PC and c\* in % of the coin's capital at every fill entry and exit, at window ends and on a 60-s grid inside the windows (columns `coin, base, t_ms, eq_S, eq_PC, eq_cstar`); all 8 parts at the 1-s marks in `equity.f64` on srv; the «Сделки» tab (В-334 item 1) shows them per coin with no re-walk. Also `null-<direction>.csv` (per draw, both nulls), `labels.md`, `README.md`.

## 8. Trial budget

- Options a coin chooses from: 18 (17 lever cells + off). Selections per direction: n_fit × 18 (n_fit printed at step 0).
- Looks at the thesis: **2** (one per direction: `q_hold` AND `q_sel`, both must pass; requiring both is an AND, so the bar stays **0.025** = 0.05 / 2 per direction); 1 000 draws per null resolve 0.001. Null draws: 2 directions × 2 nulls × 1 000 = 4 000.
- Variants evaluated on a test month: S, c\*, PC, AP + 1 000 SH + 1 000 SEL = 2 004 per direction, 4 008 in all. New cell-walks (F3 included): B: S, S+never, 6 cuts, NS (9 cells) + the 10 gate cells with B's own cap + the 10 gate cells with A's cap = 29 cells × 8 parts = 232; A: the 10 gate cells with B's cap × 8 = 80; total **312** (+ 32 only if E4 fails and N1 is walked). The one-config cells of A with A's own cap (S + 10 gates + 6 cuts + NS = 18 cells × 8 = 144 cell-parts) are the stored walks (0 re-walked, except the control). Everything that is looked at is counted, including AP and the footnote columns.

## 9. What the bar can see

- The unit of the question is the coin. **Step 0a (computed, G1; `kb/task/TK-1125/per-coin/step0a.md`, counts of the stored S rows only, no walk, no dd, no money):**

| month | coins with ≥ 1 S fill | S fills over the 8 parts | per-coin median over the parts: mean / median | coins with median ≥ 15 | ≥ 10 | ≥ 5 | how-3 closes | same-price pairs under S |
|---|---|---|---|---|---|---|---|---|
| A | 57 | 11 805 (= the README's count) | 26.0 / 11.0 | **24** | 30 | 38 | 0 | 0 |
| B | 63 | 9 613 | 19.1 / 8.0 | **17** | 27 | 40 | 0 | 0 |

| direction | rule (i) M | fitted by (i) | of them with ≥ 1 S fill in the test month | of them with test median ≥ 5 (the bound of \|R\|) |
|---|---|---|---|---|
| B → A | 15 (frozen) | **17** | 9 | **7** |
| A → B | 15 (frozen) | 24 | 15 | 11 |
| B → A | 10 (sensitivity only) | 27 | 12 | 10 |
| A → B | 10 (sensitivity only) | 30 | 16 | 11 |

Coins with ≥ 1 S fill in both months: 29. **Reading, before any pick: B → A (the primary direction) is BLIND by count at the bars as frozen: n_fit ≤ 17 < 20 and \|R\| ≤ 7 < 10 — rule (i) alone settles it, whatever rule (ii) and the picks say.** The per-coin tables and equity curves of B → A are still printed (the owner asked to see each coin), with the label BLIND and no reading beyond it. A → B passes (i) (n_fit ≤ 24, \|R\| ≤ 11) but rule (ii) and the pick bar can only lower both, so it is likely BLIND too; step 0b says. **The bars are NOT moved here after seeing the counts.** Sensitivity, printed only to inform the coordinator's call before registration: at M = 10 the bound of \|R\| in B → A is 10 (borderline, with picks that are not off and n_aff ≥ 2 likely below it), so lowering M alone would not make the primary direction readable; a longer pair of months or more coins would. A change of M or of the bars is an amendment with these counts quoted, not a quiet edit. В-335: the same-price pairs under S are 0 in both months (S rows: 0 in 8 parts of each month over the joinable keys; the entry engine's own ledger clock `t_out0`, every fill of B's files: 0), so the count that was expected to be 0 is 0.
- Within a coin the 8 parts are about 2 independent units (2 bases × 4 phases of largely the same fills); a pick is the best of 17 options on ~19 – 26 fills; if each part were a fair coin P(k ≥ 5 of 8) = 0.363 per option (модель), so some option passes the pick bar by luck for almost every coin where options act: **the picks are expected to be mostly fitted noise unless both nulls separate them**; null 2 measures exactly that. The count 7 in § 11 is a **floor on the number of coins**, not a sign test (an exact two-sided sign p < 0.025 needs 7 coins one-way, and only at n_worse = 0: 8 hold against 4 worse gives p = 0.39); the bar that decides is the q's.
- Expected: **unclear to against** (В-332, measured 17.12, other object). This protocol may well return noise; that is a label, not a failure of the idea.

## 10. Analysis plan, speed, controls

Under `/data/p42-engine.lock` on srv, one `systemd-run` unit (MemoryMax 40G), Rust only. Steps:

0a. **Step 0a — DONE before registration (F5, G1, G3): counts of the stored S rows, no walk, no dd, no money** (`tools/p42/tk1125/per_coin_step0a.rs`, standalone Rust; report `kb/task/TK-1125/per-coin/step0a.md`; numbers in § 9): S fills per coin and month (distribution, mean, median, the counts at M), the coins in both months, the rule-(i) bounds of n_fit and \|R\| per direction, the how-3 closes of S per coin and month (the pre-registered condition of § 7: 0, not triggered), the В-335 same-price count (0). Written into this document; the coordinator and the critic read them before registration.
0b. **Step 0b — in the run, before any dd or money is opened:** n_aff per coin and option and rule (ii) (they need the lever walks), n_fit and \|R\| after (ii) and the picks (G6: the count of coins of R by number of eligible options 1 / 2 – 4 / ≥ 5), and the mapping check of the how-3 code on the run's own walks (E7). If n_fit < 20 in a direction, that direction is read `BLIND` mechanically (B → A already is, § 9).
1. **Build + controls (nothing read).** (E1) the run binary re-walks 2 stored A parts (`r3-ph0`, `r2-ph0`) with S + the 10 gate cells (A's own cap) + the 6 cuts + NS: rows and `m.f64` equal the stored cells byte for byte, else STOP. (E2) B's S equals R7's stored `stk-rgk0.25-offw` byte for byte on 8 of 8 parts; `S+never` equals S and `gate.f64` is empty. (E3) **coin independence** (the composition rests on it): the same 2 B parts walked with the fills of 3 coins only (one of the most, one of the median, one of the fewest fills): those coins' rows and `m.f64` equal the full walk's. (E4) **linear scaling of N1:** 2 parts walked with `--natr-k` set to K_NS × s for 3 values of s: every coin's dd and net equal the stored NS cell's × s within a relative 1e-9; if not, N1 falls back to `--natr-k-coin` (§ 6.6). (E5) the composed «every coin takes option o» equals the walk of o byte for byte. (E6) **cap rewrite (G2):** 2 parts walked once with the original `cap` column and once with it rewritten: S's rows and `m.f64` (dollars) are byte equal and only `gate.f64` of the gate cells differs; the reader's % for S is the same from both files (it divides by the original cap). (E7) **how-3 (G3):** the count of `X3 == 3` rows is 0 on every cell of every walked part; a non-zero count STOPS the run (the S′ route of § 7).
2. **Month C inputs, the B and A walks** (one `walk` call per part with all cells of the month, the tape decoded once).
3. **Fit and freeze:** LOFO flags, picks, c\*, AP, sha256 of `picks-*.csv`; the blind check: \|R\| (picks + test-month S fill counts only) and the G6 count of coins of R by number of eligible options.
4. **Open the test month:** the per-coin tables and equity curves, labels, c\*, AP; then both nulls (1 000 draws each); `labels.md`, `README.md`.
5. A Chronicle result entry (`chron.py add --kind result`, verdict empty) for the critic.

**Speed (convention; the axiom).** Step 0a ran in 220 ms (measured; a standalone Rust counter over the stored rows, nothing walked). The fastest existing path: A's 144 stored cell-parts are read, not re-walked; B and the cap-rewritten gate cells are walked once per part with all cells in one call; **no per-draw re-walk: the walker is per-coin independent, so a variant is composed by looking up each coin's column of the option it holds (E3, E5 prove it)**, and N1 by scaling (E4; F8) saves a walker change and 32 cell-walks. Measured base: the coin-lever walk 128 cell-walks in 104.3 s = **1.23 cell-walks/s** (= 0.154 cells of 8 parts per s; the size-lever walk 160 in 136.7 s = 1.17; 8 cores shared, load 6 – 7). Estimate (модель, linear in cell-walks, lock wait excluded): 312 new cell-walks ≈ **254 s**; controls E1, E3, E4, E6 ≤ 82 cell-walks ≈ 67 s; month C inputs ≈ 16 s (the R7 entry run: 8 variants in 14.7 s, measured); LOFO flags and the composition: the measured block null did 2 050 part-draws/s = **≥ 256 variants/s** (8 parts a variant) and a composed draw does less (a table lookup, no interval search), so 4 008 variants ≤ 16 s, the LOFO precompute ≤ 10 s (модель; догадка 10^3 – 10^4 variants/s). **Total ≈ 6 min of wall** (модель), plus the one-time build of `percoin` (3 min 17 s on 3 cores in the last build). The run reports `Wall:` measured and `Slow:` if over 2×.

## 11. Reading rule (labels; no label kills or crowns; written before the run)

**Per coin (the unit, per direction, on the test month; coins of R).** A coin is **HOLDS** if in ≥ 5 of its 8 test parts the pick's dd is below S's by ≥ 1 pp of the coin's capital AND the money rule M holds AND the gain survives LOFO, and n_aff(test) ≥ 2; **WORSE** if in ≥ 5 parts its dd is above S's by ≥ 1 pp (LOFO in that direction) and n_aff(test) ≥ 2; **EMPTY** if the pick affects < 2 distinct fills on the coin in the test month (counted as neither holds nor worse); otherwise **MIXED**. Each coin gets its own line and label; the same labels are computed for c\* on the same coins as a comparison column (`n_hold(c*)`, `n_worse(c*)`).

**Per direction, first that applies (counts of coins, not averages):** `n_hold`, `n_worse` over R; `q_hold` = the share of the 1 000 SH draws with `n_hold_SH ≥ n_hold`, `q_sel` = the share of the 1 000 SEL draws with `n_hold_SEL ≥ n_hold` (the plus-one forms beside; the draws are labelled by the same rule on the same coins of R).

| label | when | reading |
|---|---|---|
| BLIND | \|R\| < 10 or n_fit < 20 | not distinguishable: the bar sees an effect only on ≥ 10 readable coins; the per-coin tables are printed, no label beyond it. **B → A is BLIND by the step 0a counts (§ 9)**; A → B is decided at step 0b |
| PER-COIN-CARRIES | n_hold ≥ 7, n_hold ≥ 2 × n_worse, **q_hold ≤ 0.025 AND q_sel ≤ 0.025** | the coins' own picks hold on more coins than a random assignment of the same picks and than a random acting option per coin; next: a pre-registered forward month with the picks frozen |
| PER-COIN-WITHIN-NOISE | n_hold ≥ 7, n_hold ≥ 2 × n_worse, and q_hold > 0.025 or q_sel > 0.025 (the label names which) | a random assignment of the same picks, or a random acting option per coin, holds as often: the picks work as a mix or as «the lever acts», not as coin-specific fits; next: the mix as one config with the nulls beside it |
| PER-COIN-WORSE | n_worse > n_hold | the fitted thresholds raise the coin's drawdown on more coins than they cut it; next: the AP column and the F8 (when the gate fired) columns say why |
| FIT-DOES-NOT-CARRY | n_hold < 7 | the pick holds on too few coins in the next month at this definition; next: shrink toward c\*, fit on two months, adapt in the moment (В-332) |
| NOT-SHOWN | the rest | counts only |

Printed beside, no label: `q_hold`, `q_sel` under every label, with the G6 count of coins of R by number of eligible options (1 / 2 – 4 / ≥ 5; a coin with one option is the same in PC and SEL); `n_hold(c*)` / `n_worse(c*)` on the same R; the coins where the pick beats c\* / loses to c\* by ≥ 1 pp in ≥ 5 parts (exact two-sided sign p, descriptive and biased the same way for every fit); the AP column (if the fit carried information, AP should hold on fewer coins than the null medians); the sign agreement between each coin's fit gain and its test gain (a count); the part-level secondary counts for PC, AP, c\*; the exposure ($-seconds) of the size options per coin (a cut that holds only by holding less size is read as less size, PS-1421 § 11); the how-3 columns of § 7. **Both directions are read separately; their labels are not pooled.** «PER-COIN-CARRIES in both» is the strongest statement this protocol can make, and is still a label. A reading never relabels itself to fit a look; what is found after the look is «found after the look» and gets its own prereg on days not yet seen.

## 12. Known weaknesses (for the critic to attack) and deviations

1. **A is seen** at pooled level; the picks of the primary direction come from B alone, but the grid, the labels and the bar were written after A's pooled counts and the carrier coins were read. **S itself was chosen on A (F9)** (`stk-rgk0.25-offw`, «the best stop so far», G56), so on A the off arm and the level the levers start from are in-sample; the likely bias is against the levers on A (less room left). A → B is the cleaner test month and the backward one.
2. The 8 parts are ~2 independent units per coin; the pick bar of 5 of 8 is a bar on ~2 units; 17 options on ~19 – 26 fills. The two nulls are the guard; the minimum fills (15), n_aff ≥ 2, and the blind bars (n_fit 20, \|R\| 10, hold 7) are mine, set before any per-coin number, and step 0 re-reads them with n_fit known.
3. The coin-level money rule (90 % of the coin's own net) is noisy for a coin with a few $.
4. Fixed fills: the entry engine is not re-run, a refused fill frees no slot (PS-1420 § 7.1); the money of the lever options is understated where the exposure cap binds. LOFO is a thinning approximation of a re-walk, with one formula for every option (G4).
5. The composition by table lookup rests on per-coin independence of the walker; E3 / E5 check it on the data, not by reading the code. N1 by scaling rests on linearity in size; E4 checks it.
6. The base S has a forced taker close possible at window end + 660 s from the 600-s constant (В-333, § 7); the pre-registered condition (any how-3 close) is NOT triggered: 0 in A and in B at step 0a, re-checked on every run walk (E7); the constant acts as a data horizon, not as an exit. The pause lengths 4 / 24 h and the R levels are round numbers: a per-coin pick between them is a fit, not a measured reason.
7. **В-335 one order per price:** compliant by code reading (the entry engine refuses a fill at the price of a same-side open position of the coin within half a tick, across the coin's windows; the levers only refuse or shrink fills; phases and bases are never mixed); measured at step 0a: same-side same-price overlapping pairs under S = 0 in A and in B (S rows over the joinable keys, and every fill of B's files by the engine's exit time); the keys the walker removed rungs from (6 – 29 per part) cannot be attributed and are excluded.
8. The top-20 watchlist and the two wick classes are not applied; c\* is chosen on pooled counts and is a comparison column only.
9. The earlier per-coin check (`tools/p42/tk1125/levers_percoin_check.py`, 17.12, Python, 300 draws) tested entry settings per coin from earlier bursts; this one tests risk gates and cuts per coin from an earlier month, in Rust, with two 1 000-draw nulls; the two are not the same object.
10. A → B uses a later month to fit an earlier one; it measures stability across months, not a tradable rule.

Deviations (filled along the way): step 0a was computed by a standalone single-file Rust counter (`rustc`), not by the future `alpha-wick percoin`; its first version joined S rows to fills by a non-unique key and printed 4 and 12 same-price «pairs», an artefact fixed before the report (the rungs of one stack share (coin, D, src, ie)). The bars are not moved after the counts (§ 9). Against the critic's first record: F3 needs 160 new gate walks (the record wrote «none needs a new walk»); the within-coin null SEL draws among the options with n_aff ≥ 2 (the pick-eligible set), a little stricter than the record's «acted in ≥ 1 fit part», so that the null and the pick use the same candidates after F4.
