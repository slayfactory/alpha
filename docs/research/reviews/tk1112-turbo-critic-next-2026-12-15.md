# TK-1112 · turbo-critic · what plugs in next: the four kinds left outside, the signal null, the order (15.12.2026)

Owner words: «а можно сделать ультра турбо движок в который если докидывать тоже будет турбо?» · «турбо критика ебанми и пусть он скажет делай» · «сперва мы прокачиваем движок сильно. потом все остальное».

Object reviewed: `src/breakout/xgrid/` on master adf014b03 (rung 10, parts A–D landed), card `kb/task/TK-1112.md`, notes `kb/task/TK-1112/part-b.md` and `part-d.md`, the earlier record `docs/research/reviews/tk1108-turbo-critic-plugin-2026-12-15.md`, the sweep plan in `docs/research/reviews/tk1110-turbo-critic-2026-12-15.md` (step 2, 161 280 exit configs). A design review before a build: nothing was run, no trading result, no variant table. Every hour figure below is this record's estimate («модель»), not a measurement.

## Verdict

**DO, 3 parts.** Two start now beside rung 11 and open none of `kernel.rs` / `blk.rs` / `eval.rs`: N (repairs of the signal null, 7 h) and S (sizing: a reading, then weights, 7 h). The third, P (a rule on past trades in the first-come pass, 6 h), chains after S in the same files and starts on its counted ceiling. New exit mechanics go to the rung-11 executor as one note and no build. An exit that reads the portfolio is not built now: at the deposit model of the sweep it has nothing to read. The whole-sweep signal null is not built now: the generator it would stand on gives a biased best-of-K today (F2, F3).

Cell of the brief's claim «the per-cell null plus the sign-flip null cover the next sweep»: true+ for K = 1 (the house definition, `RULEBOOK.md` §3, is per action), false+ for every K > 1 reading of rule cells until F2 and F3 are in. Cell of «a short-N draw is labelled done»: true+ (F1). A label, not a closure.

Scope vs owner words: his words ask for an engine where what is added stays turbo; the minimal version is one more plug kind, a fold over the trade list (sizing, first-come rules), plus the repairs of the null already built; left out on purpose — a state slot in the inner walk with an engine twin key, kernel groups for new mechanics, a state-switched exit, a mark series for forced closes, the 4 h whole-sweep null — none has a named hypothesis in the next sweep.
Speed first: n/a — a design review, nothing was built or timed, local file reads only. In the plan rung 11 is not delayed: parts N and S stay out of its three files, and no part asks for a long run under the engine lock (the checks of N and S are seconds to minutes).
False positive: n/a — no variant and no leader in this review; the instrument's own lean toward a false plus is F3 (the null's best-of-K runs over fewer cells than the selection did).
False negative: n/a — no variant was dropped; the instrument's own lean toward a false minus is F2 (part D's numbers: per-cell p 0.33–0.47, best of 8 p 0.985; eight independent trials at p 0.4 give 1 − 0.6^8 = 0.983).

## Framing check (his / ours)

| condition | whose | note |
|---|---|---|
| «ультра турбо движок», «если докидывать тоже будет турбо» | his | what is added is not named by him |
| «сперва мы прокачиваем движок сильно. потом все остальное» | his | read as: rung 11 first in its files; nothing here waits on it except the kernel-side kind |
| the four «outside kinds» as the list to answer | ours | the earlier record's own list; his word «докидывать» is wider |
| next research step = sweep 2 of 161 280 exit configs and the `П-42` hypotheses | ours | the TK-1110 record's step 2 and the brief's wording |
| bit parity against `alpha breakout tick` | ours, the project's measurement rule | consequence: the engine has no stake key (`trade.rs:16`, `NOTIONAL_U` = 500 $) and no portfolio-dependent exit key, so two of the four kinds have no engine reference today |
| the first-come pass as the portfolio of the sweep | ours | `walk.rs:602–617`, «the reader's `fc`»: one counted position at a time, across windows |
| «one place, 500 $ deposit, no leverage» | the card's (TK-1110) | decisive for sizing (a weight above 1 is leverage) and for portfolio exits (one counted position) |
| the whole-sweep signal null | ours | the earlier record §4; `RULEBOOK.md` §3 defines the null per action («AFFECTED setups vs a same-count month-stratified null (400 draws)»), not per sweep |
| «loss per stop −1.6 % or −3.3 % of the deposit» | ours | the TK-1110 record's question to him; no answer of his was read here |

No «ours» changes the object of his words; nothing blocks the start. One question for him through the coordinator, not blocking (both rows are computed either way): «Ставку на сделку меняем? Сейчас всегда 500 $. Считать ли рядом вариант: при широком стопе ставка меньше, чтобы убыток на один стоп оставался 1,6 % депозита?»

## Findings (file:line → change)

- F1. `src/breakout/xgrid/signull.rs:897` (`status: "done"`) with `:108–114` (`Pool::short`) and `:121–123` (`min(need, pool)`) → a cell whose pool is shorter than `need` in a stratum is drawn with fewer signals than the real action changes: not the same count, yet the run says «done» and prints a bare p. Change: a label per cell — `short N` when `short > 0`, `degenerate` when the pool equals `need` in every stratum (p = 1 by construction, part D's timer case) — printed beside p in `run.json` and the text; the run status becomes «done, k of n cells short, j degenerate». One test per label.
- F2. `signull.rs:141–145` (`draw_seed` takes the key) with `:567` (`cell: cells.len()` inside `Act::Rule`) → every rule cell is a key of its own, so two neighbour cells of one rule draw unrelated signals. The real top cells are plateau neighbours and nearly one object; the null's best-of-K is the best of K independent trials. Part D's numbers agree with that to the third digit (per-cell p 0.33–0.47, best of 8 p 0.985). Change: one uniform number per (seed, draw, window, table row); in each stratum the `need` pool rows with the smallest numbers are taken — uniform without replacement as now, and the same signals across cells wherever their pools overlap. `tools/p42/tk1112/signull_reference.py` changes with it; the generator is re-proved on stored panels with the seed-shifted control. Mask cells are already coherent (the key is the entry; part D: per-cell p 0.16, best of 8 p 0.18).
- F3. `signull.rs:536–580` (`pick_cells`: the K best rows by the real score) → the real best is the best of the whole sweep, the null's best is the best of K cells chosen for their real score: fewer cells than the selection ran over, a lean toward a false plus. Change: `--signal-null-sample K` — cells drawn by the seed, stratified by rule column and entry, blind to the score; the real best of the sample against the draws' best of the same sample. With F2 this is the whole-sweep reading on a sub-sweep, exact for that sub-sweep at any K.
- F4. `kb/task/TK-1112/part-d.md:88–89` → the pools (`mask_pool`, `rule_pool`) are compared with hand-set flags and hand-built columns; on the real windows only the draws were re-walked. Nothing independent says that `need` on real data is the set of signals the action changes. Change: for the 14 engine-checked rule columns on the rule-parity cells, `need` per window equals the count and the identity of the engine trades that differ between the `xx` run and its no-rule twin (the per-trade files the parity already writes); the donor's `pool` the same way; for a `from=` entry, `need` equals the rows the engine's `--ftab` run drops. A cell where the two differ is listed, not folded into a total.
- F5. Note to the rung-11 executor, no build (the twin of F8 of the earlier record): keep the trigger groups of `blk.rs` (stop, trail, return, ladder, rule) in one named table with the three things a group owns — its key out of `ExitC`, its per-lot search, its result class — so that a new mechanic is one more entry and not a change of the config loop.

## 1. The four kinds: can each be «turbo when plugged», and how

The columns of parts A–D are one plug kind: data computed before the evaluation. The kinds left outside need three more places to plug into, each with its own speed meter.

| plug place | what lives there | meter | state |
|---|---|---|---|
| a per-signal column | filters, rule exits, signal lists | exit configs a second | built (A–D) |
| a fold over the trade list (the second pass of `walk_rows`, where first come already lives) | sizing, rules on past trades at the first-come level | walks: ≈ 0.06–0.07 ms CPU a walk («модель»: spec C against spec E at rung 10, 1.53–1.68 against 1.18–1.24 ms per exit config, 37 584 against 5 832 records over 5 184 exit configs) | not built; parts S and P |
| a state slot in the inner walk | rules on past trades that change levels, cooldowns, places | walks × distinct trajectories; a threshold key is a margin axis and costs no cells | 6 rules built in; a new one needs a twin key in the engine's `Book` |
| a trigger group in the block tables | exit mechanics that depend on the variant's own keys | exit configs a second | code per mechanic, rung-11 files |

### 1a. Sizing — yes, the cheapest of the four; a fold over the trade list

A weight changes no decision of the walk: the accepted trades, their exits and the margin box stay as they are, the money of each trade is multiplied. Three steps, each usable alone.

- **S-A, a scalar per exit config (2 h; `xselect.rs`, `select.rs`, their tests).** The stake of a config is scaled so that its loss per stop equals the base's: either by the keys alone (stop key of the base ÷ stop key of the config) or by the measured loss per stop of the row. All 17 month nets of the row scale by one number, the counts stay. No engine work and no walk. This is the «sizing» that the next sweep has a use for: it puts the wide stop `s 6` and the base on one loss per stop and shows whether core A is a gain or an exposure dial, the reading that placed LOT in the TK-1110 record. Check: arithmetic against the stored dump on 10 rows by hand; a scale of 1 gives the report byte-identical to today's. Parity against the engine: none exists, the engine has no stake key; the row is labelled «stake scaled, not an engine run».
- **S-B, a weight per signal (5 h; `walk.rs`, `pgrid.rs`, `spec.rs` port keys, `plug.rs`, `xgrid.rs`).** A value column or the table's own unit (`table.rs:65–66`, `unit_tp` / `unit_tr`) becomes a weight array on the view; a port key `wt = <column>` is one more exact axis of `pgrid` (the class of `en`), `Tr` carries the weight, `Acc::add` takes `net × w`. The walk is const-generic over «weights on» as it is over `MASKED`, so the plain path keeps its machine code. `plug.rs` refuses a column that is not `known_at = signal`: the stake is set when the order is placed. Cost in the sweep: one more walk per weight value per exit config, about +5 % CPU a value at the base portfolio («модель» from the walk figure above). `eval.rs` is not opened: the weight stays inside `walk`.
  Parity: (1) `wt = one` (every weight 1) gives `top.csv` and the dump byte-identical to the run without the axis; (2) `wt = two` gives every money field exactly doubled and every count equal (a power of two is exact in `f32` and `f64`); (3) the instruction count of a spec without `wt` equals master's; (4) against `alpha breakout tick`: the engine's per-trade file of the cell, each trade multiplied by the weight of its (coin, signal ms) from the exported ftab CSV in an independent script, summed per month in the walk's order — missing 0, extra 0, 17 of 17 month nets equal to the bit. Step 4 proves «engine trades × weight». It does not prove «the engine at another stake»: lots are integer micro-USD and there is no minimum order size in the model. That is an «ours» definition and goes on the card in those words, with the cap: weights are normalised to ≤ 1, above 1 is leverage.
- **S-C, a weight from the running result (+4 h after S-B; `walk.rs`).** Stake as a share of equity, half stake after N stops: a fold over the same trade list in time order. Reference: the reader over the engine's trade list. Waits for a named hypothesis.
- A stake key in the engine (a true reference; 6–8 h in `trade.rs`, `orders.rs`, `tick/plan.rs`, `tick/pos.rs`, `portfolio.rs`, with a `guard.py equiv` record at the key's default) — only after he names sizing as a direction.

### 1b. Rules on past trades (path-dependent entries) — yes, in two tiers

- **P-1, in the first-come pass (6 h; `walk.rs` the `fc` loop and `Scratch`, `pgrid.rs`, `spec.rs` port keys, the reader tool).** The pass at `walk.rs:602–617` already is a rule on past trades: a trade enters only if the previous counted one has exited. A new rule is a few scalars of state beside `busy_until` and one compare: skip after N minuses in X hours, re-arm after a plus, no entry after a day's loss of X. A skipped trade does not take the place, so the knock-on on the next trade is exact inside the pass. The key is an exact axis first (one more walk per value); a margin recorder for it is a later step. The state lives in `Scratch` and resets when `fc.busy_until` is at its start value, so `eval.rs:247` and `:813` (the two `Fc { … }` literals) are not opened.
  Parity: the engine's trade list is per-trade equal to the grid as today; the rule is then compared with the reader — the tool behind the 615 / +50.47 base row (gate G1 of TK-1110) — given the same rule: the accepted set and the 17 month nets equal; the key at «off» gives `top.csv` and the dump byte-identical to master. Two links, not one engine run: the engine has no first-come pass.
  Before the build, a count on the stored engine lists (0.5 h, no engine): how many of the 615 / 528 base trades enter within 60 / 120 / 240 min after a minus of any kind, same coin and any coin, and what they net. The card has this for stops only: 5 / 8 / 14 of 615 and none is a stop, so a stop-series rule has almost nothing to act on at the base; minuses are 140 of 368 test trades and were not counted. The count orders the work and cuts nothing.
- **P-2, a state slot in the inner walk (12 h for the slot and the first rule, 3–4 h a rule after; `walk.rs`, `pgrid.rs`, `spec.rs`, `params.rs`, `tick/run.rs`).** For a rule that must change the inner state (a level used up, a cooldown, a place). The rule is one function over the walk's events, called by the engine's `Book::reject` (`tick/run.rs:452`) and by `walk_rows` from one shared module; its threshold is a margin axis (`NAX` grows by one), so neighbouring thresholds cost no cells. Parity: the engine with the new key, per trade — missing 0, extra 0, different 0; `guard.py equiv` at the key's default; the first spec of the rule re-walked in full, since `--verify-boxes` is a sample and the margin recorder is the delicate place. Not now: it changes the engine, and no named rule needs the inner state.
- The engine's own keys the walk refuses (`walk.rs:37`: `zn`, `sre`, `pr`, `pw`) are a different thing: a re-entry is a trade that is not in the table. Not a plug.

### 1c. New exit mechanics — in part; three sub-kinds

- A rule that does not read the variant's own exit keys is a fire column: turbo today, 0 engine hours, 2–3 h per producer family with its `P42_XE` round trip. The caps named for sweep 2 (a time cap, burst and absorb exits on the wide stop) are all of this kind.
- A mechanic the engine already has and the kernel refuses (`kernel.rs:83` `rs`, `:86` `bm 3`; outside the supported set also the adaptive trail `tw`, the time exit `tx`, the short stop `zs`): one more trigger group in the block tables — its key, its per-lot search, an existing result class. 6–10 h a key; `kernel.rs`, `blk.rs`, `spec.rs` (exit axes), `blk_tests.rs`. Parity as rung 10 did it: the engine per trade on the cells with the key, the digests of every spec without the key byte-equal to the rung before, single-line mutants turned red. The engine reference exists already, which is why this is cheaper than a mechanic the engine lacks.
- A mechanic the engine lacks: engine key first, then the group.
- Now: F5 only. Sweep 2 uses `s rf rk t_low t_high n_tp w2 xr`, all in the kernel.

### 1d. An exit that reads the portfolio — not as a plug; one form stays inside

- At the deposit model of the sweep there is one counted position at a time (first come). «Close all when another opens» has nothing to close; «close at a portfolio drawdown of X» is the position's own stop. What is left of the kind there is an exit that depends on past CLOSED trades: after N stops switch to the tight exit. That stays inside the factorisation: two exit configs, the walk picks the column of the block matrix by its state (the `stride` / `col` of `LazyOuts` already address a column per config). 14 h in `walk.rs`, `eval.rs`, `blk.rs` — rung-11 files, so after rung 11 — plus an engine key for the reference (8 h; the engine's `sre`, «the second trade runs without the rule», is the precedent). Read from the code, not run.
- With more than one counted position, a forced close in the middle of a trade needs the price at a moment the table does not hold (it keeps R / A / T ticks only) and makes a lot's outcome depend on the walk. Minimal mechanism: a portfolio replay, a per-lot fill table on a minute grid in the table format, a kernel entry «close at T», and an engine reference by iterated `P42_XE` files. 30–40 h across `table.rs`, `xcols.rs`, `kernel.rs`, `blk.rs`, `eval.rs`, `walk.rs`; the meter becomes walks with kernel calls inside. Not turbo in this engine.
- The form that is turbo today: a fire column from market-wide data (BTC, the drawdown of the universe), not from our own positions.

## 2. Order by value to the next step (speed first)

0. Rung 11 in its three files stays first: sweep 2 is exit-bound. At rung 10 it is ≈ 15–24 s a line («модель» from the card's ER and E rows: 149 760 ruled configs at 7.3e3–1.11e4 a second, 11 520 plain at 4.5e3–6.0e3) against the 7 s target.
1. **N — the null repairs F1–F4 (7 h).** Sweep 2 has 13 rule columns on 11 520 exit shapes; the per-cell null will print for its top ruled cells in the first run, and a short pool, a degenerate timer cell and the K > 1 reading are all live there.
2. **S-A, then S-B (2 h + 5 h).** S-A answers the one open question of the TK-1110 record on the sweep's leading object (the wide stop at the base's loss per stop) with no engine work. S-B is the fold that makes every later weight idea one column.
3. **P-1 (0.5 h count, then 6 h)** — after S-B, same files. Its value at the base is «не посчитано»; the stop-series count says small, the minus count is missing.
4. Exit mechanics: F5 now, a group per key when a hypothesis names one.
5. Portfolio exits: the state-switched pair after rung 11 when a hypothesis names it; the replay last.

## 3. The whole-sweep signal null: not now

- What the next sweep already has: the trial counter of the ledger (N, distinct result vectors); the sign-flip null with re-selection over every row (the correction for the pick, 4.6 s on 745 200 boxes); the per-cell same-count null with its twin, which is the house definition of `RULEBOOK.md` §3; and the sweep's own controls (`xr none` and the price-alone twin of every burst / absorb column).
- What the whole-sweep draw would add: the correction for choosing the best ruled cell among shapes × columns, in signal space. It can only raise a per-cell p. On the five real windows part D saw p 0.16–0.47 per cell: nothing there for it to change.
- What it costs: one sweep a draw — ≈ 4 h for 400 draws on R1 (38 s a draw, part D), 1.5–2.3 h a line on sweep 2 at rung 10 («модель»), under the engine lock, against rung 11's timing pairs.
- Why not even at that price today: F2 and F3. Built on the present generator it would be the best of 149 760 independent trials against a best of correlated cells.
- The order that keeps it alive: F1–F3 first; then the blind sample of F3 (K of a few thousand cells; the cost beyond 32 cells is «не посчитано», 32 cells took 0.35–1.28 s on five windows); the full draw sweep only when a ruled or filtered pick has a per-cell p at or below 0.05, stands on the sign-flip best row and beats its twin. The 0.05 orders the work, it cuts nothing.

## 4. What runs beside rung 11

| part | files | opens `kernel.rs` / `blk.rs` / `eval.rs` | beside rung 11 |
|---|---|---|---|
| N (F1–F4) | `signull.rs`, `signull_tests.rs`, `mask/tests.rs`, `tools/p42/tk1112/signull_reference.py`, `xgrid.rs` and `cli.rs` (one option) | no | yes |
| S-A | `xselect.rs`, `select.rs`, their tests | no | yes |
| S-B | `walk.rs`, `pgrid.rs`, `spec.rs` (port keys), `plug.rs`, `xgrid.rs` | no | yes, one condition below |
| P-1 | `walk.rs`, `pgrid.rs`, `spec.rs` (port keys), the reader tool | no | yes, after S-B (same files, same executor) |
| P-2 | `walk.rs`, `pgrid.rs`, `spec.rs`, `params.rs`, `tick/run.rs` | no | not now |
| exit mechanic as a group | `kernel.rs`, `blk.rs`, `spec.rs` (exit axes) | yes | no — the rung-11 executor, after rung 11 |
| state-switched exit | `walk.rs`, `eval.rs`, `blk.rs`, engine | yes | no |
| portfolio replay | `table.rs`, `xcols.rs`, `kernel.rs`, `blk.rs`, `eval.rs`, `walk.rs` | yes | no |

Shared files, named: `walk.rs` is not on rung 11's list, but a speed rung has edited it before (rung 8 changed the outcome the walk reads, commit 937a194be). S-B and P-1 stay below the `outs.get(i)` line of `walk_rows` (the trade list and the first-come loop) and leave `Wo` and `LazyOuts` alone; the rung-11 executor is told so today. `spec.rs`: port keys against exit axes, different functions, as in parts B and C. `xgrid.rs`: N and S-B each add an option and a ledger field; N lands first. N and S are two executors; S-A and S-B are one. The server: one run engine at a time — the checks of N and S are short and take the lock between rung 11's pairs; rung 11 compares by instruction counts while they run.

## Development

What works and why: a variant factorises twice — a lot's outcome depends on its exit config only, the walk on the outcomes and the portfolio keys only — and since part D a null draw is itself a column, so a judgement of a cell costs 0.05–0.3 s. The second pass over the trade list is a third place where the factorisation is untouched: whatever only re-weights or re-filters the accepted trades costs walks, never kernel work. That is the part to grow next.

Paths, outsiders included, none closed:

1. **The fold over the trade list (S-A, S-B, S-C, P-1).** After S-B, W weights can share one walk with W accumulators instead of W walks; that opens `eval.rs` (the emit of one box per weight) and waits for rung 11.
2. **The null.** After F1–F3: the blind-sample best-of-K as the standing whole-sweep reading; a rule null that keeps the kind of rule (the real fire ages dealt again among the signals of a stratum — one drawn column valid for every exit shape, which is what makes a whole-sweep draw one column and not one per cell); the knock-on slots of `tools/p42/affected.py` for entry actions; the full draw sweep on its trigger.
3. **The inner-walk slot (P-2)** when a named rule needs the inner state; its threshold as a margin axis is where it becomes as cheap as `c` or `mm`.
4. **Kernel groups** — the engine keys the kernel refuses are the nearest mechanics, because their reference exists: `tx`, `tw`, `rs`, `bm 3`, `zs`. F5 keeps the door cheap.
5. **The state-switched exit pair** — the form of «the exit depends on the portfolio» that stays inside the factorisation; it needs an engine key first.
6. **The stake key in the engine** — turns S-B's «engine trades × weight» into an engine reference.
7. Outsiders that stay: the portfolio replay with a minute fill table (the only way to a forced close in the middle of a trade); market-wide fire columns as the cheap stand-in; the 4 h full whole-sweep null; a margin recorder for the first-come keys.
8. Not checked here, one look each: which tool is «the reader» and whether it takes a rule key today; whether rung 11 plans to touch `walk.rs`; the minus-count ceiling of P-1; the cost of the null beyond 32 cells; whether a weight below 1 should free the place for a second position (it does not in this plan).

Report line: PASS with FIX F1–F5 · development: the fold over the trade list (sizing, first-come rules) and the null repairs now beside rung 11; the inner-walk slot, kernel groups, the state-switched exit and the full whole-sweep null kept open with what each needs · `C:\visual projects\alpha\docs\research\reviews\tk1112-turbo-critic-next-2026-12-15.md`
