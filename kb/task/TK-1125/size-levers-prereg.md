DRAFT written 18.12.2026 BEFORE the month run, for the critic. Status: not run; the walker code is built and unit-tested, no size-lever cell has been walked on the month (the default-identity check below walks only cells with every lever at 0). Owner words: «ты тестил стоп торговлю, шортлист, стоп лист, снижение объёма, смена весов в сетках трейлов, зависимость объёма от натра, цель по достижению прибыли рискревард» · «всё в раст» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости». This draft is part 1 of 2 (the size levers: «снижение объёма», «зависимость объёма от натра», «смена весов в сетках трейлов»); the coin levers (stop trading, stop list, shortlist) are part 2, a later task. The risk:reward take is not in this draft.

## 1. VESSELS row

The wick strategy of TK-1125 (buy limits on the ladder under a coin's 30-s centre, exit at the centre or on a stack stop). Vessel touched: **size** (the position in $ per fill and the stack's open size), not the entry, not the exit level. A size lever changes how much of the same fill is held, never which fills happen: the stored fills of each part are the fixed input, the entry engine is not re-run (limit: a larger limit would fill later or partly; the walker does not model that).

## 2. Question and decision

Does holding less size when a stack is already losing (the size cut), sizing a fill smaller where the coin is more volatile (the NATR size), or tilting the ladder's size toward its shallow or its deep rungs (the rung weights) lower the largest marked drawdown without giving up the money?

- Outcome by § 11 label → what the next task is; every outcome ends in development paths, none closes a lever.
- Decision for the owner after the critic: whether the money-matched null of § 8 is the right comparison for the re-weighting levers (open point 1) and whether part 2 starts.

## 3. Thesis (verbatim from the coordinator's brief)

At least one size lever lowers the MTM drawdown below the base's in ≥ 5 of 8 parts, carried by ≥ 3 different coins, while keeping money ≥ 90 % of the base's in those parts.

Operational reading, fixed here (my choice, flagged for the critic, § 12 point 2): see § 6.

## 4. Hypothesis and what would show it wrong

- H1: the marked loss of a stack that has already lost 1 – 2 % of the coin's capital is the part of the drawdown that smaller size removes cheaply: the losing stacks are the ones that keep filling lower rungs while the price runs away (p5d: «the losing stacks sit inside the ladder, the money is made beyond it»), so a cut that acts only after the loss exists takes size from the tail and leaves the wick winners at full size.
- H2: the NATR size and the rung weights move size between coins and between rungs at the same total, so any drawdown change is the allocation, not less exposure.
- Shown wrong at this definition: the thesis count of § 6 is ≤ 4 of 8 for every one of the 18 lever cells, or a counted cell is inside its money-matched null (§ 8). Label of the reading, not a verdict; the lever and its numbers stay.

## 5. Data and cells

Data: the 8 parts of the base month 14.10 – 13.11.2026 = 2 bases (`r3` = the R0 gate cell, `r2` = W10s10; the file tags of the earlier walker runs, `/data/tk1125/wickwalk/in/fills-<tag>.tsv`, caches `/data/tk1125/wickwalk/cache/<tag>.bin`) × 4 grid phases (+0 / +250 / +500 / +750 ms). **Seen data** (every pass of TK-1125 read this month): the pre-registration fixes the cells, the counts and the reading before the numbers are looked at, it does not make the month unseen. The second month is the R7 task.

Hosts (the cell a lever sits on; the control is the host itself, walked in the same run):

| host | parameters (kernel `P_*`) | meaning |
|---|---|---|
| H0 `ctrl-live` | all 0 | the base: no exit, maker exit at the centre |
| H1 `stk-rgk0.25-offw` | `P_RGK` 0.25, `P_OFFD` -1 | the best stop so far: stop 0.25 × D beyond the deepest rung, the coin's ladder off for the rest of the window after a stop executes |

Levers (9 per host, `tools/p42/tk1125/wick_size_cells.py` writes the cells file; names `<host>-<lever>`):

| lever | cells | parameters |
|---|---|---|
| size cut in loss | 6 = trigger R ∈ {1, 2} × fraction f ∈ {0.25, 0.5, 0.75}; names `-scut1-f0.25` … `-scut2-f0.75` | `P_SCUTR` = R, `P_SCUTF` = f |
| NATR size | 1; `-natrsz` | `P_NATRSZ` = 1 |
| rung weights | 2; `-rwF` (front-loaded, a = +0.5), `-rwB` (back-loaded, a = -0.5); the equal weights are the host itself | `P_RWT` = a |

**Count of cells: 18 lever cells + 2 hosts, each on 8 parts = 160 cell-parts; 18 trials for the multiple-look penalty (§ 7).** No other cell is read; no cell is added after the first number is seen (a new cell is a new trial in a new section).

## 6. Definitions (frozen)

**Size cut in loss** (`P_SCUTR`, `P_SCUTF`; kernel `stack_walk_sized`). 1 R = 1 % of the coin's one capital in $ (`cap` of the fills file; the unit of the existing `stk-stopcap`: `stk-stopcap2` = 2 R as a stop). At every print where at least one leg of the stack has its order arrived, if the stack's marked loss `upl` (the open units × side × (print − entry), gross of fees, with the sized legs) is ≤ -R × 1 % × capital, and this stack has not been cut, an order is sent: it arrives `lat` (4 ms) later and reduces EVERY open leg of the stack by the fraction f at the first print at or after arrival, at that print's price, taker fee (3.5 bps), exit code 18. One cut per stack life; fills admitted later join at full size; the cut order lapses when the stack closes. A coin with capital 0 never triggers. This is the existing `stk-cut2` cut mechanism with a loss trigger instead of «the 2nd open fill», **plus the marked path**: `stk-cut2` cut the realised drawdown and not the marked one because `mtm_add` kept marking the full position (gap list row 22); the new cut books the cut piece at the cut second and marks the rest at (1 - f) of the position, the entry fee in proportion (`mtm::mtm_add_sized`; unit tests `marks_follow_the_size_cut_and_the_realised_pieces_add_up`). The old `P_CUTK` cut is untouched (its numbers stay).

**NATR size** (`P_NATRSZ` = 1). A fill with NATR fraction n (the fills file's `natf`) is sized m = K / n, with K = N / Σ(1 / n) over the N stored fills of that part that have a NATR; so the sum of the multipliers over the part's stored fills is N (the base's count: total exposure matched, mean multiplier 1). A fill without a NATR keeps size 1. No clamp (the smallest and the largest multiplier of every cell are written to `size.tsv` and read before the numbers, § 10). m scales the fill's size everywhere: the stack's sums, the loss trigger, the stack stop, the net $ and the marks.

**Rung weights** (`P_RWT` = a). A fill on rung j of a ladder of L rungs (ascending multiples = shallow to deep; the driver refuses a descending ladder) is sized w_j = 1 + a (1 - 2 j / (L - 1)); the weights of one ladder sum to L (the same total size when every rung fills), a > 0 front-loaded (shallow rungs heavier), a < 0 back-loaded, |a| < 1. The realised exposure differs from the base wherever the deep rungs fill less often than the shallow ones; it is measured (`size.tsv`, mean multiplier of the fills taken) and reported beside every dd.

**Metrics** (as `alpha-wick tables`, % of the coin's ONE capital, from `m.f64` and `rows.f64`): the largest MTM drawdown of a single coin, `all` (every coin) and `ex` (without UAIUSDT), `w5` (the sum of the five largest coin drawdowns ex-UAI); money = Σ net $ ex-UAI (and all coins, reported); per-coin MTM drawdown; fills; `size.tsv`: fills, mean / min / max multiplier, fills cut, mean cut fraction.

**The thesis count of a lever cell** (the verbatim thesis, per cell, against its own host): a part COUNTS when all three hold
1. «below the base's»: the cell's `all` and its `ex` are both lower than the host's in that part (strictly);
2. «money ≥ 90 % of the base's»: the cell's money ex-UAI ≥ 0.90 × the host's (a part whose host money is ≤ 0 is not counted and named);
3. «carried by ≥ 3 different coins»: at least 3 of the host's five largest-drawdown coins (ex-UAI, in that part) have a lower MTM drawdown in the cell than in the host.
The cell passes the thesis when it counts in ≥ 5 of 8 parts. The thesis is true when at least one of the 18 cells passes. **The material count** is the same count with a margin: every «lower» above must be lower by ≥ 1 pp of capital (my margin, no seen number behind it); it is read beside the thesis count, so a pass by a hair is visible.
Comparator: the host of the cell (H0 cells against `ctrl-live`, H1 cells against `stk-rgk0.25-offw`), so that a lever is not credited with the stop's own gain. Beside it, for the H1 cells, the count against `ctrl-live` is reported (the literal «base» of the thesis); H1's own money is 86 – 91 % of `ctrl-live`'s (p5d, `stk-rgk0.25`), so the 90 % of that count is partly the stop's price.

## 7. Trial budget and the multiple-look penalty

18 lever cells (6 cut + 1 NATR + 2 rung weights, on 2 hosts) = 18 trials; the 2 hosts are controls, not trials. The count of «parts» is not 8 independent looks: the 8 parts are 2 bases × 4 grid phases of the same month and largely the same fills (the phases shift the 1-s grid by ≤ 750 ms).
Model, not measured: if a cell had no effect and each part were a fair coin, P(≥ 5 of 8) = 93 / 256 = 0.363 per cell and about 6.5 of 18 cells would reach 5 of 8 by chance (independent looks; the real cells are correlated, so the spread is wider). So **a thesis pass on the count alone is expected from luck**; the count has to be read with the material count, the null (§ 8) and the second month.

## 8. The null (the existing 200 random refusals matched on money)

`alpha-wick selnull` (`src/wickwalk/selnull.rs`): per part, refuse n RANDOM fills of the host cell, re-walk the affected coins (the stops, the marks and the series follow from the walker), 200 draws, `Pcg64` seeded 7 + draw, statistics `all`, `ex`, `w5` and the money of the draw; the observed cell is read against the draws' p5 and its rank (`below` count). For a size lever n is fixed by money: n = the number of fills whose mean host net (host money ex-UAI / host fills) equals the money the lever gave up (host money - cell money, ex-UAI), rounded, never below 0; the drawn money is written per draw so the reading sees how well it matched. **Not built in this step**: `selnull` takes n from the fills the test cell removes (0 for a size lever); a `--refuse-money` option (about 20 lines in `selnull.rs`, same draws and statistics) is built after the critic keeps this null. If the cell's money is ≥ the host's (the lever added money) the null is not defined: label `NO-NULL (lever adds money)`, the cell is read on the count only.
Reading of the null: «below the null» in a part = the cell's `all` (and `ex`) below the p5 of the draws; k = the number of parts of 8.

## 9. What the bar can see (seen data; model, no number measured for the new cells)

- The comparable seen numbers (p5d, 8 base-phases, host `ctrl-live`): largest MTM dd 20.1 % (worst 24.2 %); `stk-cut2` (a half cut at the 2nd rung, realised only) 11.2 % realised and 19.6 % marked, 0 of 8 weak domination; the rung stops `stk-rgk0.25` 17.8 % at 89.0 % of the money. A new cut that shows in the marks can lower the marked number by construction wherever it fires before the tail, so 5 of 8 in the count is not surprising for the cut cells; the question is the price (§ 6 point 2) and the null.
- The NATR size and the rung weights move size at the same total: the marked dd of the largest coin falls only if the largest-dd coins are the high-NATR ones or sit on the heavy rungs. Expected: unclear.
- Expected: unclear (not computed; the walker has not seen a size lever on the month).

## 10. Analysis plan, speed and blind checks

Run (after the critic): `alpha-wick walk` per part with `cells-size.tsv` (20 cells), `--threads 3`, under `/data/p42-engine.lock` on srv, one `systemd-run` unit (MemoryMax 40G), then `alpha-wick tables`, `alpha-wicknull`'s per-coin table, `size.tsv`, then `selnull`. Speed: base 40 s for a walker month run (measured, the brief); the walker at 3 threads walks 47 cells on one part in 21 – 28 s (measured, the identity run of this step, 8 parts), so 20 cells × 8 parts ≈ 8 × 12 s ≈ 100 s of walk plus the tables (модель: linear in the cells); the null (§ 8) is the longer stage (200 draws × 8 parts, the earlier selnull: about 10 min, measured by its author). `Wall:` of the run is measured and reported.
Before any number is read:
1. **Default identity** (done in this step, result in § 13): every cell with the new parameters at 0 equals the stored output byte for byte: `wick_lintci_verify.sh eq` (102 + 5 cells, r3-ph0) and `g56` (47 cells, 8 base-phases), and the two host rows of `cells-size.tsv` equal their stored counterparts.
2. **Marks add up**: for every cell the sum of the realised series equals Σ x[4] (the net $); for a cut cell `acc_s` at the cut second is the cut piece (unit test; on the month, the walker's `m.f64` realised drawdown must equal the one of `rows.f64` re-summed: the check of the P3 kernel used so far).
3. **Exposure**: `size.tsv` mean multiplier per cell and part next to the dd; a cell whose mean multiplier is < 0.9 is read as «less size» first (label `LESS-SIZE`, § 11).
4. **NATR multipliers**: the min / max multiplier of every `-natrsz` cell and part; any multiplier above 5 or below 0.2 is named with its coin before the dd is read.
5. The artefacts to attack: the single-coin cases (UAIUSDT, AGTUSDT, PTBUSDT carry the host's drawdown in p5d), the host being itself a selection on this month (`stk-rgk0.25-offw` was picked on these same 8 parts), the 8 parts being one month.

## 11. Reading rule (labels; no label kills or crowns; the first that applies, in this order, per lever cell)

- `NO-NULL (lever adds money)`: cell money ≥ host money → read on the count only; the dd comparison says what the allocation does, no «selectivity» claim.
- `LESS-SIZE`: mean multiplier of the fills taken < 0.9 of the host's → «the drawdown fell with the size; compare dd per unit of size with the host before any other reading».
- `SIGNAL-BY-COUNT`: thesis count ≥ 5 of 8 and material count ≥ 5 of 8 and below the money-matched null in k ≥ 5 of 8 → «a size lever lowers the marked drawdown more than losing the same money at random on this month»; next: the second month (R7), then titrate the fraction / trigger / tilt; still no verdict.
- `COUNT-ONLY`: thesis count ≥ 5 but the material count < 5 or k < 5 → «lower by a hair or not shown to be selective»; next: the null decides, the size of the margin goes to the report.
- `DD-BOUGHT-WITH-MONEY`: dd lower in ≥ 5 of 8 but money ≥ 90 % fails in ≥ 4 of those → «the drawdown was bought with money»; next: the price per pp against the stop cells (p5d: `stk-rgk0.25` 2.3 pp for 11 % of the money).
- `CARRIED-BY-FEW`: dd and money hold in ≥ 5 of 8 but fewer than 3 carrying coins in ≥ 4 of them → «a one- or two-coin effect»; next: name the coins.
- `NO-DD-EFFECT`: thesis count ≤ 4 and material count ≤ 4 → «this lever at these settings did not lower the marked drawdown on this month in ≥ 5 of 8 parts»; the sign and size of the change per part are reported; next: titrate toward the side that moved it; the lever stays open.
The development paths (what part works, why, the next settings, outsiders included) are in the report. Beside any label: the same count with the comparator `ctrl-live` for the H1 cells; the counts per base (`r2` / `r3`) and per phase.

## 12. Open points for the critic

1. **Null for the re-weighting levers.** Refusing random fills is the null the brief names (money-matched), but NATR size and the rung weights do not lose fills, only move size; the natural null for them is the same multipliers permuted at random among the host's fills (200 draws; about 40 lines in the walker driver). Not built; keep, replace or add?
2. **My operational choices in § 6**: 1 R = 1 % of the coin's capital (the stack stop's unit; the other candidate, R = the stack's distance to its own stop, makes the trigger coincide with the stop and is not usable on the stop host); `all` AND `ex` both lower; the top-5 coin rule for «carried by ≥ 3 different coins» per counted part (the looser reading, the union over the counted parts, is reported beside it); the 1 pp material margin; the host as the comparator.
3. **Cut as a taker order after the trigger** (not a resting limit): a resting reduce-only limit would pay a maker fee and might not fill; the walker's stop and cut orders are takers throughout (`lat` 4 ms), so the cut has no gap advantage the stop lacks.
4. **Size fixed at the fill**: the fills are the stored ones; a larger multiplier is not made to wait in the queue (the NATR size gives up to the largest multiplier in `size.tsv` on a small-NATR coin).
5. The rung weights use the rung INDEX of the fills file's `lad` (ascending multiples); the tilt is linear, ±0.5 only (weights 1.5 … 0.5); a stronger tilt is a new trial.

## 13. Build state and pre-checks (18.12.2026, srv; measured)

- Code: branch `t3/tk1125-size-levers`, on top of `t3/tk1125-mtm-selection-null-ci` (c3644499e: the stop modes, `wicknull`, `selnull`; master has none of them yet, so this branch lands after that one). Kernel `P_SCUTR` / `P_SCUTF` (size cut in loss, with the marked path), size multipliers in `stack_walk_sized`, `mtm_add_sized`, `P_NATRSZ` / `P_RWT` read by the driver, `size.tsv`; cells files of 18, 22 or 26 parameters are read (the shorter ones padded with 0).
- Tests: `vps-check.sh <tree> test wickwalk` on srv: 30 passed, 0 failed (6 new: the cut at its trigger and fraction, the cut that waits, the multiplier on net and trigger, the marks and the realised pieces adding up, the NATR constant and the rung weights, the cells validation). `clippy` (-D warnings, the project's flags): green. `vps-check.sh <tree> gate` (cargo fmt --check, clippy -D warnings on all targets, `tools/lint-gate.sh` against the budget 8, the whole test suite in release with debug asserts): exit 0, 1 239 passed, 0 failed, 7 ignored.
- Default identity (the golden check of the walker): `wick_lintci_verify.sh eq g56` with the new binary (md5 e683b4e9…) against the stored outputs of the earlier binaries: 107 cells on r3-ph0 and 47 cells on 8 base-phases, rows.f64 / m.f64 / cells.txt, tables.csv / tables.md: 32 of 32 byte-identical, differing=0. The two host rows of `cells-size.tsv` equal the `ctrl-live` / `stk-rgk0.25-offw` rows of `cells-g56.tsv` (padded with 0).
- Not run: any lever cell on the month. No dd, money or count of a lever cell has been seen.

## 14. Deviations

Filled in along the way.
