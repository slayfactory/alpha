# TK-1108 · turbo-critic · a plug-in interface for the grid engine (15.12.2026)

Owner words: «а можно сделать ультра турбо движок в который если докидывать тоже будет турбо?» · «турбо критика ебанми и пусть он скажет делай» · «сперва мы прокачиваем движок сильно».

Object reviewed: `src/breakout/xgrid/` on master 5160d3756 (rung 7), card `kb/task/TK-1108.md`, part cards `kb/task/TK-1108/{batch-lines,xcols-lines,format}.md`, the engine's external inputs (`src/breakout/tick/xe.rs`, `src/breakout/ftab.rs`, `src/breakout/tick_cli/ext.rs`). A design review before a build: no trading result, no variant table.

## Verdict

**DO, 4 parts.** The answer to his question is yes for every hypothesis that can be written as a per-signal column, and no for a hypothesis that changes the position state machine or reads the portfolio state inside a trade. The interface is columns, not kernel hooks. Two parts start now beside rung 8 and touch neither `kernel.rs` nor `eval.rs`; one part chains after rung 8 in the same files; one part chains after the mask part.

Cell of the brief's own claim («rule exits and entries already plug in at full speed»): false+ in two places (below, F1 and F2). Cell of the design claim («a plug interface makes a new idea turbo at once»): true+ for three column kinds, true− for a kernel hook. A label, not a closure.

Scope vs owner words: his words ask for an engine where what is added stays turbo; the minimal version is three column kinds on the files the engine already reads plus one mask axis; left out on purpose — a kernel hook, a portfolio-rule trait, sizing — none of them has a named hypothesis behind it today.
Speed first: n/a — a design review, nothing was built or timed; three read-only commands on srv (two `ls`, one read of 16 `xcols.json`). In the plan rung 8 is not delayed: parts A and B stay out of `kernel.rs` and `eval.rs`, part C is itself speed work and goes into the rung-8 chain.
False positive: n/a — no variant and no leader in this review; the one money-side risk, best-of-many on 615 / 528 trades, is answered in section 4.
False negative: n/a — no variant was dropped; the three hypothesis classes left outside the interface are kept open in Development with what each would need.

## Framing check (his / ours)

| condition | whose | note |
|---|---|---|
| «ультра турбо движок» | his | |
| «если докидывать тоже будет турбо» | his | what is added is not named by him |
| added thing = a new hypothesis kind (signal, rule, filter, data) | ours | his word also covers a new month or coin (one table build at engine speed, then turbo) and more axes (already true for portfolio keys); the design covers all three readings |
| «no new speed work per idea» | ours | reachable for column kinds only |
| «one function plus one spec key» | ours | reachable for column kinds; a spec key is not needed at all for a new column, the name of the column is the value of an existing key |
| trait / kernel hooks as the form | ours | rejected below: a hook is blind, not only slow |
| zero-alloc hot path | ours | holds per walk and per lot; per exit config `Source::exit_at` clones `Params` and parses strings (`spec.rs:311–323`) — a few microseconds against 1.6 ms, visible only after rung 8 |
| bit parity against `alpha breakout tick` | ours, from the project's measurement rule | consequence: an idea the engine cannot execute has no reference; the engine's three external inputs give one to every column kind |
| «≈650 trades» | ours | the card's reader numbers: 615 trades on K0N with first come, 528 on K5N; the tables hold 1 589 signals and 2 423 lots |
| «сперва мы прокачиваем движок сильно» | his | read as: rung 8 first in its files; nothing in this plan waits on him and nothing blocks rung 8 |

No «ours» changes the object of his words, so no question blocks the start. One question is worth asking him through the coordinator, and the four parts do not wait for the answer: what does he plan to add first — a filter, an exit rule, a new signal, or a rule on past trades? The last one is outside the four parts.

## Findings (file:line → change)

- F1. `src/breakout/xgrid/kernel.rs:1435` (`if li.rule.is_some() { return Err(0); }`) and `kb/task/TK-1108.md:84` → the brief's «14 rule columns at full speed» is not what the code does. 115 fire columns run; 14 are checked against the engine; every config with `xr` leaves the decomposed kernel for the event kernel: 3.7–4.1 ms CPU per exit config against 1.6–1.7 ms without a rule («измерено», the card). Change: part C.
- F2. `src/breakout/xgrid.rs:164–165` and `src/breakout/xgrid/batch.rs:481` → the in / drop masks exist on disk, but the evaluator takes one entry config per run through a copied view; an entry axis is not a grid cell, and each entry config pays the table read (2–5 s) and the whole exit work again although the lots are the same union rows. Change: part B.
- F3. `src/breakout/xgrid/xcols.rs:392` → the 12 value columns are produced and have no reader in the evaluator; `src/breakout/xgrid/spec.rs:124` pins every filter key except `fu`. A filter on market state does not plug into the grid today. Change: part B.
- F4. `src/breakout/xgrid/xcols.rs:201` and `:914` → the column order of `fire_names()` and the push order inside the 300-line `compute` are tied by position only; a column added in one place and not the other shifts every later column silently. Change: part A (named registration, a count assert).
- F5. `kb/task/TK-1108.md:74` → the rule parity is not bit-exact today: 3 of 11 200 trades differ (takes at the exit's own ms, max |Δ| 0.087 $). A generic gate that tolerates «a few different» lets every later column through. Change: part C closes the case before the gate becomes generic.
- F6. `kb/task/TK-1108.md:92` → 101 of 115 fire columns are sweepable with no mark that they were never compared with the engine. Change: part A (`checked` per column in the meta, the count of unchecked columns used in `run.json`).
- F7. `src/breakout/xgrid/xcols.rs:153` → «known at the signal» is a note in a string. Checked on srv: `n_ref_after_sig` = 0 in all 16 windows (0 of 1 589 rows), so the note holds on the K0N tables. The other 10 value columns (`bc*`, `age_*`) are known only after the entry; a generic mask key over «any column» would accept them as an entry filter — pure look-ahead. Change: part A (`known_at` per column), part B (the mask key refuses a column that is not `Signal`).
- F8. To the rung-8 executor now (live on srv: `/data/tk1108/src-r8`, binaries r24–r26): keep `xr` as an axis group of its own in the axis-aware evaluation and do not fold `rule` into the per-config key; otherwise part C redoes rung 8's inner loop.

## 1. What plugs in at full speed today, and what does not

The engine's speed has four different meters; «turbo» for a plugged idea is one of them, depending on where the idea lives.

| hypothesis kind | where it lives | today | meter that applies |
|---|---|---|---|
| portfolio keys of the supported set (`c m mm s_glob w ww p reentry busy fu`) | walk + margin boxes | full speed | cells: 1.42–1.50e8 variants/s; one walk stood for ~10 600 cells on K0N |
| exit keys of the supported set (`s n_tp t_low t_high q tpg tpk be bm tr a rr rf rk w2`) | decomposed kernel | full speed | 2.4 thousand exit configs/s, 1.6–1.7 ms CPU each |
| exit rule as a fire column (`xr`) | column + event kernel | runs, not full speed (F1); one rule per variant; 14 of 115 checked | 3.7–4.1 ms CPU per exit config; rules × exit configs multiply |
| entry filter of the engine (`fa fo fv`, night, hot) and signal keys (`nc24`, `e`, `natr_min`) | batch superset | table stage shared (N = 32: 175–216 walked rows against 1 633–2 259); evaluation one config per run (F2) | table build at engine speed, then one run per config |
| filter on market state from a value column | — | not wired (F3) | — |
| new entry signal (any source) | engine `--ext-entries` → table | by reading: the table hook sits in the same per-variant loop (`tick_cli/compute.rs:342`); not run | one table build per source, then exit × portfolio at full speed |
| new data (order book, other exchange, another timeframe) | only as a column or a signal list | one data source is wired by hand (BTC 1-min closes, `xcols.rs:734`); no import path | producer once (93.8 s for all 127 columns of 16 windows, «измерено»), then as its column kind |
| new exit mechanics (a new stop / trail / breakeven form, `bm = 3`, `rs`) | 4 kernels + `ExitC` + fingerprint + `search` | code per idea, speed work per idea | not pluggable by design |
| entry that depends on past trades (path-dependent) | walk state | 6 built-in rules (cooldown, coin stop series, common stop series, level used up, places, busy); a new one is code in `walk` and in the margin recorder | walks: 7–8 thousand walks/s, no box merge across its values unless it is a threshold key |
| exit that depends on the portfolio (close all at a drawdown, exit when another position opens) | breaks «a lot's outcome does not depend on the portfolio» | not expressible | none: the factorisation the whole ladder stands on is gone |
| sizing | stake is a constant (`NOTIONAL_U` in the engine, `net / 5.0` in `walk.rs:394`) | only the lot split `w2` | no engine reference exists |

Order book and other exchanges: whether the history for the 16 windows is on disk was not checked («не проверено»); the collectors are stopped, so a column on data that does not cover the windows has rows «unknown», and the meta must count them (the `n_missing_days` pattern).

## 2. The minimal interface

**A plug is a per-signal column computed once, before the evaluation. The hot path only reads arrays by row index.** No trait call and no allocation enters `walk` or `sig_out`.

Why not a kernel hook: the table keeps only R / A / T ticks (29.9 M stored ticks for 2 423 lots), so a callback inside the kernel cannot see the tick a timer or a flow window needs — that is why a fire column carries its own fill today (`xcols.rs:8–9`). And the event and decomposed kernels are fast because they do not visit ticks; a per-tick callback sends every plugged rule to the reference kernel (12.5 ms per exit config at rung 2 against 1.6–1.7 ms).

Three column kinds, each with an engine input that already exists — so the same file feeds the engine (reference) and the grid (column), and parity needs no second implementation of the idea:

| kind | spec key | engine reference | state |
|---|---|---|---|
| Fire (a moment after the entry) | `xr = <column>` | `P42_XE` file + `xx` (`tick/xe.rs`) | wired; export `--xe-cols` exists |
| Value known at the signal (mask `value OP threshold`) | `fa = <column>`, `fo`, `fv`, `fu` — the engine's own names, so one cell line is valid in both | `--ftab <csv>` + `fa fo fv` (`ftab.rs`) | engine side exists; grid side missing |
| Signal list | `--entry` / entry axis `en` | `--ext-entries <csv>` (`tick_cli/ext.rs`) | engine side exists; through the table hook by reading |

The Rust side of a native column family (one function + one registry line):

```rust
pub enum ColKind { Value { scale: i64 }, Fire }
pub enum KnownAt { Signal, Entry, Fire }          // the look-ahead class; the spec compiler checks it
pub struct ColDef { pub name: String, pub kind: ColKind, pub known_at: KnownAt, pub note: &'static str }
pub struct FamOut<'a> { pub v: &'a mut [i32], pub f: &'a mut [Option<i64>] }   // sized by defs()
pub struct Family {
    pub defs: fn() -> Vec<ColDef>,
    pub compute: fn(&SigCtx, &mut Scratch, &mut FamOut),   // a fire is a moment; the framework adds the fill (`Ctx::fire`, xcols.rs:881)
}
pub const FAMILIES: &[Family] = &[/* bars, ages, btc_bounce, absorb, dies, burst, stuck, timers, … */];
```

For an idea computed outside Rust (Python over an order book or another exchange) the plug is a file in one of the engine's two CSV forms, imported beside the table: `sym,sig_ms,<feature>…` (value columns) or `cell,sym,sig_ms,t_ms` (fire moments; the importer computes the fill from the raw tape). Each imported column carries `known_at` and an `asof_ms` column (the time of the last datum used); the loader refuses a row with `asof_ms` later than the signal (mask) or the fire (rule).

What changes in the code:

- `xcols.rs`: `compute` (lines 914–1216) split into family functions registered by name; the output slices sized by `defs()`; `known_at` and `checked` in `ColSpec`; sidecar column files merged by name under the `rows_key` check; importers `--from-ftab` / `--from-xe`; exporter `--ftab-cols` (the twin of `--xe-cols`).
- `walk.rs`: `View` gets `masks: Vec<Vec<u64>>` (one bitset pair in / drop per mask value); `PortC` gets `mask: u16`; `walk` skips a row that is not in the mask before anything else (before the margin recorder, so `cells` stay equal to the view run) and treats a drop bit as `F_DROPPED`.
- `pgrid.rs`: one more exact axis (`PKey::Mask`), the same class as `reentry` / `busy` / `fu`; the id layout and `describe` come for free. `eval.rs` is not touched.
- `spec.rs`: `fa fo fv` and `en` routed to the mask axis; `check_supported` lets them through; a column that is not `KnownAt::Signal` is refused by name.
- `batch.rs` / `xgrid.rs`: the superset (`Batch::sup`) loaded as the view with the `inm` / `drp` words as masks; the per-entry `params_debug` check compared on the batch's common part.
- `kernel.rs` (part C, after rung 8): the rule as an axis — the unruled trigger from the result cache, one compare with `fire_ms`, the rule result kept by (ladder fingerprint, column); the fill trade's index in the column for the same-ms takes; `xr = a|b` as the earlier of two columns, derived at load.
- `xgrid.rs`: `run.json` and one ledger line per run — spec hash, cells, walks, distinct result vectors, columns used by family, unchecked columns used.

The parity check against the engine, per part:

1. Refactor (A): `xcols.bin` of the 16 K0N windows byte-identical before and after the split (md5 per window); round trip `--xe-cols` export → `--from-xe` import gives the three arrays of each column byte-equal to the native ones.
2. Mask from a batch (B): `top.csv` of the mask run for entry id X byte-identical to today's `--entry X` run on the same spec, every column including `cells`; `--verify-boxes 2` 0 different; rung 2 and rung 7 byte-identical on a spec with the mask axis. Today's view path is itself trade-by-trade equal to the engine, so the chain closes.
3. Mask from a value column (B): the column exported as an ftab CSV; `breakout tick --ftab` with `P42_XCELLS` writes `xref-<cell>.csv` for cells with `fa fo fv` at both `fu = 0` and `fu = 1`; `tools/p42/tk1108/parity_run.sh` → missing 0, extra 0, different 0, max |Δ money| 0. The engine's rule «no value → the candidate passes» is part of the comparison.
4. Rule (C): the 224 cell-windows of the rule parity go from 3 different to 0; the rule sweep (32 472 576 variants) byte-identical to rung 6; the first count of `fell_back_why_rule_degenerate` in `run.json` = 0.
5. Every column: the gate prints how many trades the column changed against the no-rule / no-mask cell, and a column that changed 0 trades is not marked `checked` — a parity that had nothing to differ on is not a yes.

## 3. Cost, parts, order

| part | what | files | executor-hours | starts |
|---|---|---|---|---|
| A | column registry, `known_at`, `checked`, sidecar files, the two importers, the ftab exporter, the run ledger line | `xcols.rs`, `xgrid.rs`, `format.md` | 7 | now, beside rung 8 |
| B | mask axis: batch entry configs and value-column filters as grid cells | `walk.rs`, `pgrid.rs`, `spec.rs` (port keys only), `batch.rs`, `xgrid.rs` | 10 | now, beside rung 8 |
| C | rule exits in the decomposed kernel as an axis, the same-ms takes, `a\|b` | `kernel.rs`, `eval.rs`, `xcols.rs` (format v2) | 12 | after rung 8 lands, same executor |
| D | the null on the mask and rule axes, the leader's place in it | `xgrid.rs`, `select.rs`, `out.rs` join | 6 | after B |

35 executor-hours in 4 parts. Independent: A and B (the 12 native value columns are already in `xcols.bin`, so B does not wait for A's importer). Chains: rung 8 → C; B → D. In parallel with rung 8, not after it: A and B do not open `kernel.rs` or `eval.rs`; `spec.rs` is touched in different functions (port keys against exit axes). Two limits on the parallel run: the engine-lock parity runs of B share srv with rung 8's timing pairs (srv rule: one run engine at a time), so rung 8 compares by `perf stat` instructions while B's parity runs; and F8 goes to the rung-8 executor today.

## 4. Selection bias: is the counter and the null part of the interface?

Yes to both, in different places.

- **The trial counter is inside the interface (part A), not optional.** The role text names it among the rigid measurements, and RULEBOOK §2 says «Trial counter starts now: every cell». A plug interface multiplies cells by construction: 398 131 200 cells stood on 37 584 distinct walks on spec C («измерено»), and a mask or rule axis multiplies the distinct walks, not only the cells. The ledger line therefore keeps three counts — cells as written, walks, distinct result vectors — plus the columns used by family. Cost: counters that already exist plus one hash per emitted record.
- **The null is part D, built on the house definition, not a new one.** RULEBOOK §3 already fixes it: the affected setups against a same-count, month-stratified null of 400 draws, the twin beside it, rank by affected Δ − null p50 (`В-267`, `tools/p42/affected.py`). In column form this is cheap exactly because the engine is turbo: a draw is one more mask column (the same count of dropped signals per month, drawn at random) or, for a rule, the timer column of the same age (`timer_ent_*`, 8 of them already exist) — the kernels' work is shared, each draw costs walks only. The output is the place of the sweep's best row among the best rows of the 400 draws, for the whole sweep and not per cell.
- What the owner should know, in one line: the best of N noise variants grows without bound as N grows (textbook, not a project measurement), and 615 / 528 trades do not grow; a top row of a billion-cell sweep without its null line says nothing about money, and `top.csv` stays «seen, not pre-registered» until part D prints that line.
- Not built in on purpose: no automatic cut. The null orders what to develop first and cuts nothing (`В-282`).

## Development

What works and why: the engine is fast because a variant factorises — a lot's outcome depends on the exit config only, the walk on the outcomes and the portfolio keys only. Everything that respects the factorisation plugs in as data; that is the part to grow.

Next variants, outsiders included, none closed:

1. **Columns (parts A, B, C, D)** — the path taken. After B a threshold axis of a value column can become a margin axis (a kept signal raises the lower bound of the threshold, a dropped one lowers the upper bound), so neighbouring thresholds that drop the same signals share one walk; not built in B, where the mask is an exact axis.
2. **A rule on past trades** (an entry that depends on earlier results: skip after N minuses in X hours, re-arm after a plus) — lives in the walk. Nearest-to-working form: a monomorphised rule slot in `walk` treated as an exact axis (one walk per value, exact by construction, 7–8 thousand walks/s) and promoted to a margin axis only when it is a threshold on a walk quantity. Waits for the first named hypothesis; the margin recorder is the delicate place, and `--verify-boxes` is a sample, so the rule ships with a full re-walk of its first spec.
3. **Sizing** — a per-signal weight from a value column is the cheapest plug of all (decisions do not change; one walk, the weights applied to the accepted trades), but the engine has no stake key (`NOTIONAL_U`), take lots are integer-rounded, so a weighted sum is not the engine at another stake. It needs either a stake key in the engine first or an explicit «ours» definition written into the card. Sizing that depends on the running result is variant 2.
4. **Exit mechanics inside the kernel** — stays code per idea. The escape that works today: any exit rule that does not depend on the variant's own exit keys is a fire column. A rule that does depend on them («after take 1 tighten the stop to X») is a kernel key; rung 8's per-axis tables are the place where such a key would cost one more axis group and not a new kernel.
5. **An exit that reads the portfolio** — outside the factorisation. The nearest form that stays inside: a fire column computed from market-wide data (the common drawdown of the universe, BTC) and not from our own positions.
6. **Rows shared across `e`** (the batch card's own path: 43 % shared across `nc24` / `e` today, 100 % across filters) and batching phase 1 — the entry-side speed that B does not touch.
7. **A resident engine** (tables read and indexed once; a fifth of a run's instructions today) — what turns «add a column, see the sweep» from seconds plus the table read into seconds.
8. Not checked here and worth one look each: `--ext-entries` through the table hook on one window; which order-book history covers the 16 windows; the gain of the mask axis on a 32-config batch («не посчитано»: the exit part is ~80 % of the CPU on spec C and would be paid once per union row).

Report line: PASS with FIX F1–F8 · development: columns now (A, B beside rung 8; C after it; D after B), walk rules / sizing / kernel keys kept open with what each needs · `C:\visual projects\alpha\docs\research\reviews\tk1108-turbo-critic-plugin-2026-12-15.md`
