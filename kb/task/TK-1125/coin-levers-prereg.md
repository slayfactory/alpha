# TK-1125 — pre-registration DRAFT: the coin levers on the best stop (trade stop, stop list, shortlist)

Status: **DRAFT for the critic, written BEFORE any run of these cells.** No walk of a gated cell exists (the code was written and unit-tested on srv only); the stored month 14.10 – 13.11.2026 is seen data (every number below that names it comes from earlier passes). Nothing here is a verdict; every outcome ends in development paths (the rule at the bottom). Executor, 18.12.2026.

Owner words (brief): «ты тестил стоп торговлю, шортлист, стоп лист, снижение объёма, смена весов в сетках трейлов, зависимость объёма от натра, цель по достижению прибыли рискревард» · «всё в раст» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости». This draft is the coin half of that list (trade stop, stop list, shortlist); the size half is another card.

## 1. Thesis (verbatim)

> at least one coin lever lowers the MTM drawdown below the base's in ≥ 5 of 8 parts, carried by ≥ 3 different coins (not PTBUSDT alone), while keeping money ≥ 90 % of the base's in those parts.

Reading of the words (for the critic to confirm or change; fixed here before the run):

| word | meaning in this draft |
|---|---|
| 8 parts | 2 bases (the R0 gate cell, `W10s10`) x 4 grid phases (+0 / +250 / +500 / +750 ms) of the month 14.10 – 13.11.2026, the stored fills of P4 / P5 |
| the base | the cell the lever is stacked on: **S = `stk-rgk0.25-offw`** (the rung stop 0.25 x D beyond the deepest rung, ladder off for the rest of the window = the best stop so far, G56; the cell and its walker code are on `t3/tk1125-stop-cells-rust`, NOT yet on master: the run needs that branch merged with this one). Every count is ALSO printed against `ctrl-live` (no exit), as a second column; the thesis is read against S |
| MTM drawdown | the walker's `m.f64`: the largest fall of the coin's 1-s marked equity, the WORST SINGLE COIN of the part, in % of that coin's one capital (the column the P5d / G56 tables use) |
| money | the part's net $ of the cell in % of S's net $ in the same part, **ex-UAI** (the convention of the G56 tables; the all-coins figure is printed next to it and the thesis must hold on both) |
| carried by ≥ 3 coins | see § 5, rule C |

## 2. What is built (the flags; defaults are the walker as it was)

`src/wickwalk/coin.rs` (new), a hook in `kernel::stack_walk_gate` (the old `stack_walk` calls it with no gate: the walker is byte for byte as it was), `alpha-wick walk --coin-cells FILE [--watch DIR]`. Rust only («всё в раст»); the walker keeps the research convention (one cache of the tape decoded once, a new cell = one more pass over cached prints, cells in parallel over coins).

Causality (the critic's warning: «a coin pause is a fit on PTB's 21 episodes»): a rule sees only what is closed and known before the fill's own time. A stack's result is folded into the gate only from `close print time + 4 ms` (the cancel of a resting order arrives 4 ms later); a fill at print time `t` is refused if the gate, folded up to `t - 4 ms`, says so. The floors read tables that hold data before the decision second. No coin name appears anywhere; the rules are the same for every coin.

Definitions:

* **stack** = the open same-side fills of the walker (opens with the fill that finds the side empty, closes with its last leg or at the end of the window's tape); net $ = Σ fills' net bps of the 500 $ position x 500 / 10 000, both fees in (= the sum of column 4 of its rows);
* **R** = `r_pct` % of the coin's one capital in $ (default `r_pct` = 1: R = 25 – 50 $ at capitals of 2 500 – 5 000 $; the stack stop `stk-stopcap2` was 2 % = 2 R). R is a unit chosen here, before the run, not fitted;
* **(a) trade stop**: after `N` lost stacks in a row (net < 0; a stack with net ≥ 0 resets the count), or after the UTC day's realised stacks of the coin sum to ≤ -`k` R, the coin takes no fill for `H` hours from the close print of the stack that fired it; both counters restart at a firing; fills open at that moment run to their exit (a pause cancels resting orders, it does not close positions);
* **(b) stop list**: once the coin's running realised sum (its stacks since the first window of the month) is ≤ -`x` R, no further fill of that coin for the rest of the month;
* **(c) shortlist**: a fill is refused when the coin's trailing 24-h quote volume at the hour boundary at or before the decision second is < the floor (A2; the same `q24` table the selector's rank was built from, `alpha-wickfit watch`; no table or NaN = refused, as the rank table does), or when the fill's own NATR (`natf`: the 180 candles before the decision minute, a fraction of the price) is < the NATR floor (NaN = refused).

A refused fill keeps its row as `-1, 0, 0, -1, 0, 0, 0, 0` (the G56 convention), so every gated cell has the same rows as its base. `gate.f64` holds, per cell and coin, the refusals by reason, the number of pauses, the time of the bar, the stacks closed, the lost stacks and the running $.

Pre-run checks (unit tests, on srv: `wickwalk` module): a gate that never fires gives the rows of the old walker bit for bit; N lost stacks in a row / a win in between / the day loss in R / the bar and its carry to the coin's next window / the A2 and NATR floors / a close seen only after close + 4 ms / the UTC day reset / the file readers.

## 3. Cells and the count of looks

All cells are S plus one gate (no combination of levers). Control cells:

| cell | what | use |
|---|---|---|
| `S` | `stk-rgk0.25-offw`, no gate | the base of the thesis |
| `S+off` | S with an all-zero coin-cells line | must equal S row for row (bit check; if not, STOP and fix) |
| `S+A2-1M` | A2 floor 1 M$ | the base's rank gate already holds 1 M$ (`levers.VOL_MIN`), so it must refuse **0** fills; if it refuses some, the table or the hour convention differs from the selector's: STOP and amend before the other cells are read |

Lever cells (13 looks):

| id | lever | parameters | n |
|---|---|---|---|
| L1 – L4 | (a) N lost stacks in a row | N ∈ {2, 3} x H ∈ {4, 24} h | 4 |
| D1 – D4 | (a) the day's loss | k ∈ {2, 4} R x H ∈ {4, 24} h | 4 |
| B1 – B2 | (b) stop list | x ∈ {3, 6} R (= 1.5 and 3 times the 2 % stack stop) | 2 |
| Q1 – Q2 | (c) A2 floor | 3 M$, 10 M$ (1 M$ is the control) | 2 |
| V1 | (c) prior NATR | `natf` ≥ F, F = the round number (steps of 0.1 %) whose share of the base's fills below it is closest to 50 %, counted on the fills file's `natf` column ALONE before any run, one F per base (written into an amendment before the run) | 1 |

Grid values are the ones the brief names (N = 2, 3; k = 2, 4; H = 4, 24); the bar levels and A2 floors are round multiples fixed before the run. None was chosen after reading a coin's outcome. **Count: 13 lever cells x 8 parts = 104 cell-parts, 13 looks at the thesis** (the thesis says «at least one»). The multiple-look penalty (§ 4) is computed for 13.

## 4. Null (the existing random refusals, matched on money)

The null is the one the stop cells were read against (`alpha-wicknull`, the random-refusal null of the P5d / G56 tables): for each lever cell and part, refuse fills of S **at random** (200 draws, seed 7), the number of refusals chosen so that the draw's money matches the lever cell's money in that part, and record the draw's largest MTM drawdown (the worst single coin, % of capital). The question it answers: does the lever cut the drawdown MORE than refusing the same money's worth of fills with no rule. (The stored P5d / G56 nulls ran 1 000 draws; 200 is the brief's figure; the draw count is a parameter and the critic may raise it.)

Per lever cell: `below-null parts` = the parts in which the cell's drawdown is below the 5th percentile of its 200 draws (0 – 8).

**Multiple-look penalty.** Apply rule A (§ 5) to every random draw of a cell (each draw plays the part of the cell, its own money, the other parts of its set drawn the same way): `q_c` = the share of draws that would pass the thesis counts for that cell. The chance that at least one of the 13 cells passes by luck is `1 - Π(1 - q_c)` (cells treated as independent; they are not: the same fills, so this is an upper bound). A cell is read as selective only when its own `q_c` is below 0.05 AND the all-13 figure is below 0.20; otherwise the label «within luck of 13 looks» is printed next to the count.

## 5. Reading rule (a label for each outcome; no closure)

Computed per lever cell from the 8 parts (S's numbers are the denominators):

* **A (the thesis counts)**: the part passes when (i) the cell's worst-coin MTM drawdown < S's in the part and (ii) the cell's money ≥ 90 % of S's (ex-UAI and all coins). `A = number of passing parts`; the thesis needs A ≥ 5.
* **C (carried by coins)**: per coin the drawdown fall = S's coin MTM drawdown - the cell's, in pp of the coin's capital (`m.f64`, capitals from the fills file). **Carriers** = the coins with a fall ≥ 1 pp in at least 3 of the passing parts. The thesis needs ≥ 3 carriers and, with PTBUSDT removed from both sides, A' ≥ 5 on the remaining coins' worst-coin figure.
* **K (what it costs)**: money % of S (min – max over the 8 parts), fills refused % (by reason), refusals per coin (the top coin's share of the refusals must be printed; > 50 % on one coin = «one-coin rule»).
* **N (null)**: below-null parts of 8 and `q_c` / the 13-look figure (§ 4).

Labels (printed by the report script; the first that applies, in this order):

| label | when | meaning (a direction, not a verdict) |
|---|---|---|
| **«carried and selective»** | A ≥ 5, ≥ 3 carriers, PTB-out A' ≥ 5, below-null parts ≥ 5 of 8, 13-look figure < 0.20 | the lever cuts the drawdown by a rule, not by losing money; goes to a second month (the R7 window) as a pre-registered cell, not to the engine |
| **«cuts, within luck»** | A ≥ 5, ≥ 3 carriers, PTB-out A' ≥ 5, but the null or the 13-look figure does not separate it | the cut is what random refusals of the same money give; not a lever on this count |
| **«one coin»** | A ≥ 5 but < 3 carriers, or PTB-out A' < 5, or one coin has > 50 % of the refusals | a fit of PTBUSDT / LYNUSDT / QUSDT's episodes (the critic's warning), not a lever |
| **«cuts by cost»** | the drawdown is below S's in ≥ 5 parts but money < 90 % of S's in more than 3 of them | the cut is paid for in money; printed with the money range |
| **«not shown»** | the drawdown is below S's in 3 – 4 parts, or any of the above fails and none of the others applies | no direction on this month |
| **«worse»** | the drawdown is above S's in ≥ 5 parts | the lever adds drawdown (a pause releases the price that comes back after the stop) |

The report also prints, per cell and the 8 parts: the fills refused, the pauses fired, the coins barred and when, the money ex-UAI and all coins in $ and % of S and of `ctrl-live`, the largest realised drawdown (the P5d column), the ten worst episodes. Whatever the label, the report names the part that goes the other way and the coin that carries it.

## 6. Run recipe (after the critic's PASS, on srv, under `/data/p42-engine.lock`)

1. `alpha-wickfit watch --out /data/tk1125/watch` (the directory does not exist yet; the `q24.f64` table; it is the one the base's rank came from: check `rank.i16` equals the stored `watch.npz` rank on the 57 coins).
2. For the 8 parts (listed in `/data/tk1125/wickwalk/g56/runs.tsv`): the stored fills `/data/tk1125/wickwalk/in/fills-{r2,r3}-ph{0,250,500,750}.tsv` and the caches `/data/tk1125/wickwalk/cache/{r2,r3}-ph*.bin` (r2 = `W10s10`, r3 = the R0 gate cell); the cell file = G56's S row (`stk-rgk0.25-offw`, `/data/tk1125/wickwalk/g56/cells-g56.tsv`) repeated under the 16 names (3 controls + 13), the coin-cells file = the 16 gate lines (a small glue script writes both; written after the critic fixes the cells).
3. `alpha-wick walk --fills F --cache C --cells CELLS --coin-cells COIN --watch /data/tk1125/watch --out OUT --threads 3` once per part (8 calls); all 16 cells in one call. Measured base: a walker month run ≈ 40 s per call (the lever: cells in parallel over coins, ≤ 3 threads); expected wall for the 8 calls with 16 cells: not measured; report `Wall:` and `Slow:` if over 2 x.
4. Controls first (`S+off` bit-equal to S, `S+A2-1M` refuses 0); only then the tables and the null.

## 7. Known weaknesses (for the critic to attack)

1. **Fixed fills.** The walker refuses stored fills; the entry engine's ledger (exposure cap, re-entry) is not recomputed, so a refused fill does not free a slot for another fill. The cut a pause gives is an upper bound for fills that would have been rejected anyway and a lower bound otherwise. An entry-engine run with the gate inside is the exact test and is not in this draft.
2. **One month, seen data, R is mine.** R = 1 % of the capital is a unit, not a result; k = 2 and 4 R mean 2 and 4 % of the coin's capital. The grid is 13 looks on a month every earlier pass has read.
3. **A2 may be a no-op.** The base already filters at 1 M$ through the rank; Q1 / Q2 raise the floor, they do not add one. The NATR floor V1 is set from the distribution of `natf` in the month's fills (counts only, no money); a stricter reading takes F from a period before 14.10, which the stored fills do not cover.
4. **Realised, not marked.** Pauses and the bar read closed stacks; a coin that bleeds on open marks is not paused until the stack closes (the PTBUSDT case: its drawdown is the open stack).
5. **Windows.** A coin's windows are walked in start order; a stack closed at the end of a window's tape is folded at that print time; windows overlapping in time (a window starting less than the 11-minute slice tail after the previous one) fold in time order within the pending list, so a decision never sees a close from its own future.
6. **No book.** A pause assumes resting orders can be cancelled at 4 ms; there is no queue or message-limit model (gap 14 / 28).

## 8. Outputs (names fixed before the run)

`kb/task/TK-1125/data/wick-only/coin-levers/` — `README.md` (result with the label of § 5, the tables of § 5, the null, the controls), `tables.md`, `tables.csv` (every cell x part), `logs/` (the walk JSON, `gate.f64` summaries, the unit-test and bit-check output), the commands. Raw outputs on srv: `/data/tk1125/wickwalk/coin-levers/out/<part>/`. A Chronicle entry only after a critic record.

Every outcome ends in development paths: the best working lever first, the one caveat that changes the decision, what part works, why, what to try next (a lever inside the entry engine; a causal NATR floor from a period before the month; the same cells on the R7 second month). None closes the idea.
