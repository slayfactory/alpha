# TK-1125 — pre-registration DRAFT v3: the coin levers on the best stop (trade stop, stop list, shortlist)

Status: **DRAFT v3 for the critic's re-read (G1 – G2), written BEFORE any run of these cells.** No walk of a gated cell exists on real data (the code is unit-tested on srv; the block null was timed on synthetic blocks only, § 4); the stored month 14.10 – 13.11.2026 is seen data (every number below that names it comes from earlier passes). Nothing here is a verdict; every outcome ends in development paths (the rule at the bottom). v1 was read by the critic (`docs/research/reviews/tk1125-critic-2026-12-18-coin-levers.md`: FIX, F1 – F9), v2 re-read: FIX, G1 – G6; each edit is marked «F#» / «G#» where it lands. Executor, 18.12.2026.

Owner words (brief): «ты тестил стоп торговлю, шортлист, стоп лист, снижение объёма, смена весов в сетках трейлов, зависимость объёма от натра, цель по достижению прибыли рискревард» · «всё в раст» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости». This draft is the coin half of that list (trade stop, stop list, shortlist); the size half is another card.

**Scope (F7).** The owner listed seven levers. This draft covers three. The size draft (`t3/tk1125-size-levers`) covers volume cut, trail-grid weights and volume from NATR. **«цель по достижению прибыли рискревард» (a profit target by risk-reward) is in neither of the two drafts — the coordinator places it.** Reading chosen here: «шортлист» and «стоп лист» are DYNAMIC in-month rules (a volume / NATR floor read from tables before the decision second; a bar after a running loss). **«цель по достижению прибыли рискревард» was run as a description in E2** (`kb/task/TK-1125/data/wick-only/e2-exit-grid/`: families RR, NAT `nrr_*`, RR+CU) on the E1 base, **NOT on S** (`stk-rgk0.25-offw`); a re-run on S is the coordinator's call. The owner's words also fit a NAMED list of coins chosen on the previous month (causal now: month B, 14.09 – 13.10, is prepared for R7); that list is NOT a cell here — the coordinator decides whether it becomes one.

## 1. Thesis (verbatim from the brief)

> at least one coin lever lowers the MTM drawdown below the base's in ≥ 5 of 8 parts, carried by ≥ 3 different coins (not PTBUSDT alone), while keeping money ≥ 90 % of the base's in those parts.

Reading of the words (fixed here before the run):

| word | meaning in this draft |
|---|---|
| 8 parts | 2 bases (the R0 gate cell, `W10s10`) x 4 grid phases (+0 / +250 / +500 / +750 ms) of the month 14.10 – 13.11.2026, the stored fills of P4 / P5 |
| the base | **S = `stk-rgk0.25-offw`** (the rung stop 0.25 x D beyond the deepest rung, ladder off for the rest of the window = the best stop so far, G56; its cell and walker code are on master). Every count is ALSO printed against `ctrl-live` (no exit) as a second column; the thesis is read against S |
| MTM drawdown | the walker's `m.f64`: the largest fall of the coin's 1-s marked equity, the WORST SINGLE COIN of the part, in % of that coin's one capital (the column the P5d / G56 tables use). **The worst coin is read ex-UAI (the G56 convention: UAIUSDT is out of the max); the all-coins worst coin gives `a_all`, printed beside `A` (G2c)** |
| money | the part's net $ of the cell in % of S's net $ in the same part, **ex-UAI** (the G56 convention; the all-coins figure is printed next to it and the thesis must hold on both). **When S's money in the part is ≤ 0 the condition is «cell money ≥ S money»** (F5: a percentage of a non-positive number flips sign) |
| carried by ≥ 3 coins | § 5, rule C |

## 2. What is built (the flags; defaults are the walker as it was)

`src/wickwalk/coin.rs`, a hook in `kernel::stack_walk_gate` (the old `stack_walk` / `stack_walk_off` call it with no gate: the walker is byte for byte as it was), `alpha-wick walk --coin-cells FILE [--watch DIR]`; the block null `alpha-wick blocknull` (`src/wickwalk/blocknull.rs`, § 4). Rust only («всё в раст»); the walker keeps the research convention (one cache of the tape decoded once, a new cell = one more pass over cached prints, cells in parallel over coins).

Causality (the critic's warning: «a coin pause is a fit on PTB's 21 episodes»): a rule sees only what is closed and known before the fill's own time. A stack's result is folded into the gate only from `close print time + 4 ms` (the cancel of a resting order arrives 4 ms later); a fill at print time `t` is refused if the gate, folded up to `t - 4 ms`, says so. The floors read tables that hold data before the decision second. No coin name appears anywhere; the rules are the same for every coin. The stack that the walker force-closes at the END of a window's tape is folded as realised at that print time (the market position would still be open); the firings it causes are COUNTED (`eot_fires`, F8) and printed.

Definitions:

* **stack** = the open same-side fills of the walker (opens with the fill that finds the side empty, closes with its last leg or at the end of the window's tape); net $ = Σ fills' net bps of the 500 $ position x 500 / 10 000, both fees in (= the sum of column 4 of its rows);
* **R** = `r_pct` % of the coin's one capital in $ (default `r_pct` = 1: R = 25 – 50 $ at capitals of 2 500 – 5 000 $; the stack stop `stk-stopcap2` was 2 % = 2 R). R is a unit chosen here, before the run, not fitted;
* **(a) trade stop**: after `N` lost stacks in a row (net < 0; a stack with net ≥ 0 resets the count), or after the UTC day's realised stacks of the coin sum to ≤ -`k` R, the coin takes no fill for `H` hours from the close print of the stack that fired it; both counters restart at a firing; fills open at that moment run to their exit (a pause cancels resting orders, it does not close positions);
* **(b) stop list**: once the coin's running realised sum (its stacks since the first window of the month) is ≤ -`x` R, no further fill of that coin for the rest of the month;
* **(c) shortlist**: a fill is refused when the coin's trailing 24-h quote volume at the hour boundary at or before the decision second is < the floor (A2; the same `q24` table the selector's rank was built from, `alpha-wickfit watch`; no table or NaN = refused, as the rank table does), or when the fill's own NATR (`natf`: the 180 candles before the decision minute, a fraction of the price) is < the NATR floor (NaN = refused).

**A refused fill is DROPPED, as a ladder-off fill is on master** (walker `P_OFFD` convention: no row in `rows.f64`, no marks in the MTM). So a gated cell has fewer rows than S. (v1 said the row stays with `-1, 0, 0, -1, 0, 0, 0, 0`; master's walker removes it, the code follows master.) A refused rung also moves the deepest-rung reference of `rgk0.25`, so the lever cell RE-WALKS S with a different stop; this is not the same mechanics as thinning stored rows (§ 7, F9).

Outputs of a gated walk: `gate.f64` (12 columns per cell and coin: refusals by reason, pauses, bar time, stacks closed, lost stacks, running $, `eot_fires`) and `blocks.f64` (5 columns: cell, coin, kind 1 = pause / 2 = bar / 3 = floor coin-hour, start ms, length ms), written only when a cell is gated.

Pre-run checks (unit tests, srv, `wickwalk` module): a gate that never fires gives the rows of the old walker bit for bit; N lost stacks in a row / a win in between / the day loss in R / the bar and its carry to the coin's next window / the A2 and NATR floors / a close seen only after close + 4 ms / the UTC day reset / the file readers / the sparse drawdown scan of the block null equals the dense scan bit for bit / a block's start is a function of (draw, coin, j) alone and wraps / the exact two-sided sign test / the thesis counts (parts, carriers, risers, the money rule).

## 3. Cells and the count of looks

All cells are S plus one gate (no combination of levers). Control cells:

| cell | what | use |
|---|---|---|
| `S` | `stk-rgk0.25-offw`, no gate | the base of the thesis |
| `S+off` | the whole G56 cells file walked with an all-zero coin-cells line (F9) | its `rows.f64` and `m.f64` must equal the STORED G56 output (`/data/tk1125/wickwalk/g56/out/g56-<tag>/`) byte for byte on the 8 parts (`cmp`); not S of this branch, so a merge error cannot hide in both. If not equal: STOP and fix |
| `S+never` | N = 1000 lost stacks in a row, H = 1 h: a gate that is present and never fires | rows of S byte for byte (checks the gate path on the real month) **and `gate.f64` shows 0 pauses, 0 bars and 0 refusals, and `blocks.f64` is empty** (a never-firing gate is checked as never firing, not only as equal rows); both are printed |
| `S+A2-1M` | A2 floor 1 M$ | the base's rank gate already holds 1 M$ (`levers.VOL_MIN`), so it must refuse **0** fills; if it refuses some, the table or the hour convention differs from the selector's: STOP and amend before the other cells are read |

Lever cells (13 looks):

| id | lever | parameters | n |
|---|---|---|---|
| L1 – L4 | (a) N lost stacks in a row | N ∈ {2, 3} x H ∈ {4, 24} h | 4 |
| D1 – D4 | (a) the day's loss | k ∈ {2, 4} R x H ∈ {4, 24} h | 4 |
| B1 – B2 | (b) stop list | x ∈ {3, 6} R (= 1.5 and 3 times the 2 % stack stop) | 2 |
| Q1 – Q2 | (c) A2 floor | 3 M$, 10 M$ (1 M$ is the control) | 2 |
| V1 | (c) prior NATR | `natf` ≥ F (F4, below) | 1 |

**V1's floor (F4).** F = the round number (steps of 0.1 %) whose share of fills below it is closest to 50 %, counted on the `natf` column of the **month B fills** (14.09 – 13.10, the R7 context) ALONE, no money read; one F per base; written into an amendment before the run. Month B's fills file does not exist yet (R7's entry run makes it): **V1 is not run until the amendment holds F.** The same quantile taken on the base month's own fills is printed only as a sensitivity column (it is a quantile of the future of the decision: it is never the V1 cell). If month B's fills are not there when the other cells are run, the other 12 are run and V1 waits; the count of looks stays 13.

**Pre-count of the floors before any money is read (F7).** From the `q24` table alone: the fills of the walker's input and the coins that Q1 (3 M$) and Q2 (10 M$) refuse, counted from the `gate.f64` refusal columns of a walk whose money files are not opened (a count, no money; the numbers go into the amendment first). If Q2 refuses more than 50 % of S's fills, the sentence «money < 90 % of S is near-certain for Q2 in advance» is written next to the result before it is read, and Q2 is read only as a cost of the floor.

Grid values are the ones the brief names (N = 2, 3; k = 2, 4; H = 4, 24); the bar levels and A2 floors are round multiples fixed before the run. None was chosen after reading a coin's outcome, but the family was named after PTBUSDT's episode was seen (the previous critic's warning). **Count: 13 lever cells x 8 parts = 104 cell-parts, 13 looks at the thesis** (the thesis says «at least one»). The multiple-look penalty (§ 4) is computed for 13.

## 4. Null: random coin-periods of the same shape, in the coin's active time (F1, F2, G1)

A lever that refuses whole coin-periods is compared with refusing RANDOM coin-periods of the same shape, not with refusing random fills (the P5d / G56 null thins fills over all coins and all time, and the metric is the worst single coin's drawdown: it credits the lever with what any block would do or fails to see a block).

**Block null** (`alpha-wick blocknull`, Rust, over stored rows). Per draw, per coin, every refusal block of the lever cell (`blocks.f64`) is re-placed, and the fills of S's STORED rows entering inside the re-placed blocks are refused, with no re-walk; the worst single coin's MTM drawdown, the money (ex-UAI and all coins) and the thesis counts are recomputed.

* **Where a block is placed (G1).** A coin trades only inside its selected windows, and a lever's own blocks start where the coin trades (a pause starts at a stack close; a floor block exists only for an hour in which a fill was being decided). A block drawn uniformly over the calendar month would land on S's fills with the coin's active share of the month, refuse far fewer fills than the cell, put the null's p5 near S's drawdown and push `q_c` toward 0 for every cell. So the start of block j is a **uniform random point of the coin's ACTIVE time of the part** (the union of the tape spans of its windows, from the cache), a function of (draw seed, coin symbol, j) alone; the block keeps its calendar length from that start (the bar keeps the remaining-month length it had at its own fire time), and wraps at the end of the month. **The floors' consecutive refused coin-hours are merged into runs and the runs are re-placed**, not single hours (a low-volume stretch is contiguous).
* **One pattern per draw for all 8 parts:** the start is a fraction of the coin's active time keyed on (draw, coin, j), mapped into each part's own active spans, because the 8 parts are the same month, the same coins and nearly the same fills (two bases x four phases 250 ms apart); drawing per part would give a `q_c` that is too small (the critic: about 0.06 against about 0.3 for a 5-of-8 pass, a model). The number and the lengths of a coin's blocks come from each part's own `blocks.f64`, so block j can differ in length across phases (pauses: the same H; floors: the counts can differ). Draw `i` uses the seed 7 + i.
* **The refused fills of the cell and of the null are printed side by side, per part** (`block-null-parts.csv`: `cell_refused` = the sum of the pause / bar / A2 / NATR refusals of the cell's `gate.f64`; `null_refused_p5 / p50 / p95` = the S fills the re-placed blocks refused over the 1 000 draws; `active_share_p50` = the median over the coins of the active share of the month). **A part where the null's p50 of refused fills is below half of the cell's refused fills is printed «size unmatched» and does not count toward below-null** (written now, before the run); `parts_size_unmatched` is in the cell row. Since «carried and selective» needs below-null in ≥ 5 of 8 parts, at most 3 parts may be size-unmatched.
* An optional stricter column — start each pause / bar at a RANDOM stack close of the coin (any sign), to separate «after losses» from «after a close» — is NOT built; it can be added after the critic's re-read if the coordinator wants it.
* **Draws: 1 000** (F2; the stored nulls ran 1 000; 200 resolves `q` in steps of 0.005 and `0.05 / 13` is 0.004; 1 000 draws resolve 0.001, so 0.0038 is 4 draws).
* The base cell is walked once per part and its drawdown is checked equal to the walker's `m.f64` of the stored G56 walk (printed `eq_max_diff_usd`, must be 0), the marks of every fill are made once, and a draw scans only the seconds some fill touches (unit-tested equal to the dense scan). The placed intervals of a coin are sorted and merged, and a fill is tested by binary search (the floor cells place one block per refused run, G3). **One call reads the caches and the fills once and runs all 13 cells** (`--test` is a comma list; the result of a cell is in `OUT/<cell>/`).
* **Timing (G3), srv, 3 threads, under `/data/p42-engine.lock`, synthetic blocks (no lever result is read; измерено):** binary md5 `0b0731d09b2a8ed103ea5c84c3ef4fec` (commit 2500d6b26), one call over 13 cell names x 8 parts x 1 000 draws. **5 pauses of 4 h per coin: null 1.77 s per cell (564 draws/s over the 8 parts), wall of the call 70.9 s for all 13 cells. 300 blocks of 1 h per coin (an upper bound for a floor's runs): null 5.9 s per cell (170 draws/s over the 8 parts), wall of the call 118 s for all 13 cells, memory peak 5.5 GB.** The 13 separate calls of the earlier form cost about 13 x 49 s = 10.6 min; the one call costs about 1 – 2 min (the 42 s of reading is paid once). The active share of a coin (median over coins) is **0.8 – 1.1 % of the month** in the 8 parts (`active_share_p50`): a block placed uniformly over the calendar month would have landed on a coin's tape in about 1 case of 100 (G1 confirmed on the data); with the active-time placement a 5 x 4 h pattern refuses 253 – 313 fills per draw (p50, all coins) of S's stored fills. The base re-walk equals the stored G56 `m.f64` on all 8 parts (`eq_max_diff_usd` = 0.000000; committed: `logs/timing-synthetic-5x4h-block-null-parts.csv`, `logs/blocknull-timing-synthetic-13cells.log`).
* **Money is not matched** (the lever cell's money can exceed S's, a random refusal cannot raise it on average): the null matches the refused coin-time, and the money gap (cell vs null p5 / p50 / p95) is printed per part. Matching the refused fills is the printed check above.
* **Money-matched thinning stays as a second printed column**: the existing `alpha-wicknull` fill-thinning null, run as the P5d / G56 recipe for the lever cell's money, 1 000 draws; it is not rebuilt here and its draws are not the block null's.

Per cell and part: `below-null` = the cell's drawdown is below the 5th percentile of the block null's drawdowns in that part AND the part is not «size unmatched». Per cell: **`q_c`** = the share of the 1 000 draws that pass the thesis counts of § 5 (rule A, rule C and the money rule applied to the draw exactly as to the cell). **Family figure = Σ q_c over the 13 cells** (Bonferroni: it bounds the chance that at least one of 13 passes by luck under any dependence; `1 - Π(1 - q_c)` is an upper bound only for positive association, so it is not used). A cell is read as selective only when its own `q_c` < 0.05 AND Σ q_c < 0.20; otherwise «within luck of 13 looks» is printed next to the count. `q_c` is meaningful only where the null's size is matched (the refused-fill columns above): a cell with ≥ 4 size-unmatched parts has its `q_c` printed as «not read».

**This is a screen for the second month (R7), not a result.** The best label sends a cell to a pre-registered second month, not to the engine; the 8 parts are about 2 effective units (2 bases), and the independent units of this question are the coins (about 57), which § 5 rule C counts.

## 5. Reading rule (a label for each outcome; no closure)

Computed per lever cell from the 8 parts (S's numbers are the denominators):

* **A (the thesis counts)**: the part passes when (i) the cell's worst-coin MTM drawdown < S's in the part and (ii) the money rule (§ 1) holds on ex-UAI and on all coins. `A` = the number of passing parts; the thesis needs A ≥ 5. A part with a drawdown EQUAL to S's is **«unchanged»**: it counts neither as below nor as above (F5).
* **C (carried by coins)**: per coin the drawdown fall = S's coin MTM drawdown − the cell's, in pp of the coin's capital (`m.f64`, capitals from the fills file). **Carriers** = the coins with a fall ≥ 1 pp in at least 3 of the passing parts. The thesis needs ≥ 3 carriers and, with PTBUSDT removed from both sides, A' ≥ 5 on the remaining coins' worst-coin figure.
* **F3 (the coins, not only the worst one; G2)**: per cell, over ALL 8 parts (not only the passing ones): `n_fall` / `n_rise` = the number of coins whose MEAN change over the parts (S's coin drawdown − the cell's, pp of the coin's capital) is a fall / a rise of **≥ 1 pp**; an exact two-sided sign test over those coins (`sign_p`); `risers` = coins whose drawdown rises ≥ 1 pp in at least 3 parts (any part, so a lever that hurts the middle coins is visible even when no part passes); **carriers net of risers** = carriers − risers. Printed next to A. A lever that cuts the middle coins but not the single worst coin is visible here, not on the max metric.
* **K (what it costs)**: money % of S (min – max over the 8 parts; the all-coins figure beside), fills refused % (by reason), refusals per coin; the top coin's share of the refusals is printed (**«top coin ≤ 50 % of refusals»** is a condition of the first two labels).
* **N (null)**: below-null parts of 8, `q_c` and Σ q_c (§ 4).
* **F8 (when the cut happens)**: per pause / bar cell and part, on the part's worst coin (S's worst), the time the gate FIRED vs the time of that coin's MTM trough in S (`trough_ms`, `fires_before_trough`, `fires_after_trough` in `block-null-parts.csv`); and `eot_fires` = the firings caused by an end-of-tape forced close. A gate that fires after the trough cannot have cut it; this is printed whatever the label.

Labels (printed by the report script; the first that applies, in this order):

| label | when | what the count shows | next step |
|---|---|---|---|
| **«carried and selective»** | A ≥ 5, ≥ 3 carriers, PTB-out A' ≥ 5, top coin ≤ 50 % of refusals, below-null parts ≥ 5 of 8, `q_c` < 0.05, Σ q_c < 0.20 | the drawdown falls in a rule's way, not in what random blocks of the same shape give | the cell goes to R7's month as a pre-registered cell (not to the engine) |
| **«cuts, within luck»** | A ≥ 5, ≥ 3 carriers, PTB-out A' ≥ 5, top coin ≤ 50 % of refusals, but the null or Σ q_c does not separate it | the cut is the size random blocks of the same shape also give on these 8 near-identical parts | the same cell on R7's month, where a second month tells chance from rule |
| **«one coin»** | A ≥ 5 but < 3 carriers, or PTB-out A' < 5, or one coin has > 50 % of the refusals | the cut sits on PTBUSDT / LYNUSDT / QUSDT's episodes | read the cell on the coins outside the three; a lever over more coins is the next cell |
| **«cuts by cost»** | the drawdown is below S's in ≥ 5 parts and A < 5 (money below the rule in the others) | the cut is there and is paid for in money; the money range is printed | a smaller `H` or a higher `N` (a lighter lever) on R7's month |
| **«worse»** | the drawdown is above S's in ≥ 5 parts | the lever adds drawdown here (a pause releases the price that comes back after the stop; a refused rung moves the rung stop) | the F8 columns say why (fired after the trough / the rung stop moved); the lighter variant (larger N, shorter H) on R7's month |
| **«does not reach»** | the cell refuses no fill of the part's worst coin in ≥ 5 parts (the drawdown is «unchanged» there) | the lever does not touch the coin that sets the metric | a lever that reaches the worst coin earlier (a lower N, a floor on its own volume) |
| **«not shown»** | the explicit residual: none of the above applies (for example the drawdown is below S's in 3 – 4 parts, or a mixed 3-and-5 split) | no direction on this month; counts only | the next cell of the family on R7's month |

The report also prints, per cell and the 8 parts: the fills refused, the pauses fired, the coins barred and when, the money ex-UAI and all coins in $ and % of S and of `ctrl-live`, the largest realised drawdown (the P5d column), the ten worst episodes. Whatever the label, the report names the part that goes the other way and the coin that carries it.

## 6. Run recipe (after the critic's PASS, on srv, under `/data/p42-engine.lock`)

1. `alpha-wickfit watch --out /data/tk1125/watch` (the directory does not exist yet; the `q24.f64` table; it is the one the base's rank came from: check `rank.i16` equals the stored `watch.npz` rank on the 57 coins).
2. For the 8 parts (listed in `/data/tk1125/wickwalk/g56/runs.tsv`): the stored fills `/data/tk1125/wickwalk/in/fills-{r2,r3}-ph{0,250,500,750}.tsv` and the caches `/data/tk1125/wickwalk/cache/{r2,r3}-ph*.bin` (r2 = `W10s10`, r3 = the R0 gate cell); the cells file = G56's S row (`stk-rgk0.25-offw`, `cells-g56.tsv`) repeated under the cell names (3 controls + 13 lever cells), the coin-cells file = their gate lines (a small glue script writes both; written after the critic fixes the cells).
3. `alpha-wick walk --fills F --cache C --cells CELLS --coin-cells COIN --watch /data/tk1125/watch --out OUT --threads 3` once per part (8 calls); all cells in one call. Measured base: a walker month run ≈ 40 s per call (the lever: cells in parallel over coins, ≤ 3 threads); expected wall for the 8 calls with 17 cells: not measured; report `Wall:` and `Slow:` if over 2 x.
4. Controls first: **`S+off` equals the STORED G56 S rows, not the branch's own S** (F9, § 3); `S+never` equals S; `S+A2-1M` refuses 0; the floor pre-count (§ 3). Only then the tables and the nulls.
5. `alpha-wick blocknull --runs RUNS --cells CELLS --base stk-rgk0.25-offw --test <cell1>,<cell2>,… --out OUT --seeds 1000 --seed 7 --threads 3`, ONE call over the 13 lever cells (the caches and the fills are read once per part), RUNS = the 8 parts with their walk dirs (`blocks.f64`, `gate.f64`); the result of a cell is in `OUT/<cell>/`.

## 7. Known weaknesses (for the critic to attack)

1. **Fixed fills.** The walker refuses stored fills; the entry engine's ledger (exposure cap, re-entry) is not recomputed, so a refused fill does not free a slot for another fill. The cut a pause gives is an upper bound for fills that would have been rejected anyway and a lower bound otherwise. An entry-engine run with the gate inside is the exact test and is not in this draft.
2. **One month, seen data, R is mine.** R = 1 % of the capital is a unit, not a result; k = 2 and 4 R mean 2 and 4 % of the coin's capital. The grid is 13 looks on a month every earlier pass has read.
3. **A2 may be a no-op.** The base already filters at 1 M$ through the rank; Q1 / Q2 raise the floor, they do not add one. The pre-count of § 3 says in advance how much they refuse.
4. **Realised, not marked.** Pauses and the bar read closed stacks; a coin that bleeds on open marks is not paused until the stack closes (the PTBUSDT case: its drawdown is the open stack). F8 prints how often the gate fires after the trough.
5. **Windows.** A coin's windows are walked in start order; a stack closed at the end of a window's tape is folded at that print time (`eot_fires` counts it); windows overlapping in time fold in time order within the pending list, so a decision never sees a close from its own future.
6. **No book.** A pause assumes resting orders can be cancelled at 4 ms; there is no queue or message-limit model (gap 14 / 28).
7. **The null thins stored rows, the levers re-walk (F9).** The block null refuses S's stored fills inside the blocks; a lever cell re-walks, and a refused rung moves the rung stop (`rgk0.25` reads the deepest filled rung). So the null can under- or over-state what the same blocks do inside the walker. The blocks the null re-places are the cell's own, so the shape is matched, the mechanics are not.
8. **The worst-single-coin metric on 8 near-identical parts** lets one coin's trough decide all 8 parts at once; rule C and F3 are the guard, and the coin count (about 57) is the independent unit.
9. **The 90 % money rule** with a floor that refuses most of the fills (Q2) is not a test of the floor; § 3's pre-count says so before the result.

## 8. Outputs (names fixed before the run)

`kb/task/TK-1125/data/wick-only/coin-levers/` — `README.md` (result with the label of § 5, the tables of § 5, the null, the controls), `tables.md`, `tables.csv` (every cell x part), `block-null/<cell>/{block-null.csv, block-null-parts.csv, block-null-draws.csv}` (the parts file holds `eq_max_diff_usd`, `cell_refused`, the null's refused-fill percentiles, `size_unmatched`), `logs/` (the walk JSON, `gate.f64` summaries, the unit-test and bit-check output, the `blocknull` timing lines), the commands. Raw outputs on srv: `/data/tk1125/wickwalk/coin-levers/out/<part>/`. A Chronicle entry only after a critic record.

Every outcome ends in development paths: the best working lever first, the one caveat that changes the decision, what part works, why, what to try next (a lever inside the entry engine; a causal NATR floor from month B; the same cells on the R7 second month; a month-B named coin list as a cell if the coordinator opens it). None closes the idea.
