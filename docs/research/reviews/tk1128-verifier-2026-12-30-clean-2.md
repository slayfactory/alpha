# TK-1128 verifier: the second cleaning (slice 4), 30.12

**RETURN t3/tk1128-clean-2 46bb1c9234f069c60af989e92ff3689fe71fd42b.** One cause: the slice drops the only tests of four more functions the live scripts use (section 3), the condition of item 3 of the brief. Everything else passes: no live command, flag, rule or number has moved. The repair is tests only; then the gate below stands and a second reading needs the diff and CI.

Scope vs owner words: «надо уже шлифовать проект на мусор» and «пробойный движок не трогаем их еще развивать и развивать» - finished flags and readers only; the breakout engine is untouched.
Speed first: no build and no pass of mine; the gate's stored folders, CI logs, static scans on the PC; 31 Python tests in 53 s on four workers.

Base: master af3c070d5; 84 files, +413 / -23 365. Master has since moved to df90f4e31 (documents only); the head merges with it without a conflict.

## 1. Commands and flags

- Every script of `new-day`, `double-days`, `double-set`, `small-sticks`, `clean-2025`, `site-sets`, `site-6ms` (head) and `double-2025` (its branch): each `assembly` and `bounce-grid` line passes only flags the head has. `assembly` goes from 53 to 26 flags, `bounce-grid` 24 = 24, `fast-turn` 27 = 27; no kept flag changed its name, form or default.
- `--variants` now needs `--gaps`: all its live callers pass both.
- `macd_site/febjul.sh:38` and `line4.sh` call commands that left (`risk-set`, `book flight`); the README says so now.

## 2. What must be untouched

- Empty diff: `src/breakout`, `src/collector`, `src/main.rs`, `src/bin/alpha-feat.rs`, `pages`, `looks/lots`, `looks/sitecount`, `.github`, `.claude`, the manifests. `tools`: one README.
- Breakout tests by name and result, CI logs of 53b3a1804 (the code of master af3c070d5) and 46bb1c923: 994 = 994 ubuntu, 993 = 993 windows, 994 = 994 one worker. Collector 190 = 190. All tests 1 848 -> 1 807, 0 failed.

## 3. The tests

**The tests that came back do check their functions.** By hand, one break each:

| function | break | what fails |
|---|---|---|
| `last_day_for` | no lower bound `DAY1`; or `ms1` in place of `ms1 - 1` | the second line; the 18.12 line |
| `CoinTape::with_last_day` | the tape's own last day ignored | three prints in place of two, and `ok` |
| `sum_usd` | `<=` in place of `<` at either end | 6.0 becomes 4.0 or 14.0 |
| `window_closes` | the first print of a second in place of the last | 2.0 becomes 1.0 |
| `Month::parse`, `ms0_f` | the last day not included; no check of order, length or date | the bounds of 14.09 - 13.10; the four refusals |
| `book::store::bound_usd` | the bound excluded, or the sides swapped | 200, 101 and 495 $ |
| `run::share_of` | no guard of a zero range | NaN becomes infinity |

`window_closes` has no print exactly on a second's edge, so `<` against `<=` there is not caught; the old test had the same hole.

**The cause: these are in live use and no test calls them any more, directly or through another function.**

| function (head) | live use | the test that left (path in master af3c070d5) |
|---|---|---|
| `bgrid/quote.rs:67 crosses`: does the best quote refuse our order at its arrival | the crossed list of every new day: `new-day/run.sh:58`, `double-days/engine.sh:88`, `double-2025/srv.sh:132` | `bgrid/tests.rs::the_quote_crosses_on_what_the_prints_left` |
| `bgrid/quote.rs:35 sends`: the stored sends of an order | the same calls; the slice also edited it | `bgrid/quote/tests.rs::the_sends_are_the_dropped_pieces_and_the_one_that_stayed` |
| `assembly/rows/earlier.rs:19, 42 Variant::parse, check_cells`: the guard that a cell was run at the bounce and road its name says | `--gaps --variants`: `double-days/reader.sh:65`, `double-set/reader.sh:89`, `double-2025/srv.sh:191` | `earlier/tests.rs::a_variant_that_is_not_its_cells_bounce_and_flight_is_an_error`, `a_variant_is_read_and_set_beside_...` |
| `bgrid/load.rs:20 cells`: the words of `--cell` | the crossed calls; the slice also edited it | `bgrid/tests.rs::the_cells_and_their_names` |

`crosses` is the one that matters: it decides which orders the engine counts as refused, and a wrong sign there would pass CI. It is byte-equal to master; its five lines left only because the same test also checked the removed `short_of`. `used.md` § 6 names none of the four.

Repair, all from master af3c070d5: the five `crosses` lines; the `sends` lines without `forgotten`; the whole `check_cells` test and the refusal of `8104:4`; the `cells` lines without `single`. While there: `quote.rs:229 filled` (`--sends-within`, `clean-2025/srv.sh:56`) was reached only by the removed tests of `early` and `fate`; one line would hold it.

## 4. The changed code

- 652 functions, structs and constants stand in the changed files, 592 byte-equal to master. I read the line diff of the other 60: 8 are test items, 52 live code.
- Each is the removal of a branch, field or argument of what left. Checked one by one where a rule could move:
  - `assembly::run`: the kept modes run in the same order on the same ranges and cells; `carry_of` without variants is «the range before», as written now.
  - `read::range`, `reads`, `walk_rows`: with the removed flags off, the conditions reduce to the new ones.
  - `sim.rs::deal_in`: without paper closes and the half / stop / chosen rules, the loop is the same close-by-time.
  - `longline::deal::Rule`: `LIVE` had every removed field at «off».
  - `bgrid::cases`: called with no lots before too, so the end of the prints read is the same.
- No new lint exception (`allow`): 5 -> 4 in `looks/src`.

## 5. The gate, recomputed

- The build: all 444 Rust files on srv are the head's; code has not changed since 7dd6e1668.
- 102 files of the first gate's A against the new B: 99 equal, 3 differ (`engine.err`, `engine.json`, `engine/run.json`: times). The 88 of the list: 88 equal.
- New calls, before = the doubling's pinned reader (md5 dfa4801d..., as in its `pins.md5`): 28 = 28 and 11 = 11 files with logs, 0 differ. They hold `--clean` on two ranges, `--size` and `--sticks double-days-months`; the tables are not empty.
- **`--forward` and `--forward --widths` prove nothing**: both readers stop with the same error (`no column s1_t_ms`, `no range from 2026-02`). `forward.rs` and `widths.rs` have an empty diff.
- Of the live path it still does not run: `--gaps` with and without `--variants` (`run.sh:153`, `reader.sh:65`), `--clean` with `--health` or a second range, `--sticks` with `double-dump`, `double-h642`, `count`, `bar` or `tables`, `--sends-within`, `book warm`, `dec28`, `sizeplan`. The proof for these is section 4.

## 6. The merge with `t3/tk1125-double-2025`

- bac818dfb and its new head d81d32a9d: one conflict, `looks/src/assembly/read.rs` (in `reads`). Keep the doubling's six lines (`faults_of` for `double-dump`), drop the `if a.delay_tail` block under them.
- **One more place, with no conflict shown:** `looks/src/assembly/rows/sticks/double/dump/tests.rs:77-78` sets `extras` and `refused`, fields that have left; the merge does not compile until both lines go. `used.md` § 6 says it.
- After these two edits: 5 508 module paths, none unresolved that either branch does not have already; no removed name in what the doubling brings; the calls of `deal_in`, `Item::new` and `Rule` have the new form. Control: seven removed files put back give 19 unresolved paths. Names only, not a compile.
- Order: this branch, then `double-2025`, which takes master in and needs CI green on that head.

## 7. CI

GC (run 52812099175: ubuntu, windows, one worker) and Quality (run 52812099091) are a success on 46bb1c923.

## Small texts (a list)

1. `looks/src/bgrid/quote.rs:102`: an empty `impl Judged {}`; the header (lines 1 - 4) still tells of the resend replay and of rows dealt again, which have left.
2. `kb/task/TK-1128.md`, Next 3: «slices 4 - 7 and the disks wait for the owner», while slice 4 is this branch. Say whose word opened it.
3. `used.md` § 6, slice 4: the count is 84 files, +413 / -23 365 with the documents; name the tests that left kept files.

Not checked: the pages in a browser; a compile of the merge with `double-2025`.

# Second reading @ ff2b53e97

**LAND t3/tk1128-clean-2 ff2b53e9711e3a5365160bcfe9197611b3fe0e15.** The cause of the return is gone: every function I named has a test that fails when it is broken. Read: only the delta over the clean merge of 46bb1c923 with df90f4e31 (tree 600ec8732): 11 files, +349 / -9.

Scope vs owner words: «надо уже шлифовать проект на мусор» - tests back, one check script, texts; nothing else. «пробойный движок не трогаем их еще развивать и развивать» - the breakout engine, its command, tests, tools and pages have an empty diff against master.
Speed first: n/a - a reading, no run.

## 1. The returned tests (six tests, seven functions)

Read against the bodies; all six are `ok` in the ubuntu log of the head. Which break each assert catches:

| function | caught | not caught (small) |
|---|---|---|
| `crosses` | prints ignored (both sides), the side's sign lost, equality let through, the half step made one and a half | - |
| `sends` | a wrong field for the arrival, a piece lost, the order that stayed lost, a bad number, no column | price and extreme are the same number in the made-up rows, so a swap of the two passes; the `not sent` order; an arrival held twice |
| `Variant::parse` | two words taken; flight and bounce swapped (through `check_cells`) | four words |
| `Variant::check_cells` | either of `bb`, `bf` not compared, a missing cell let through | - |
| `cells` | live not first, a wrong id, two words taken | a bounce that is no number |
| `filled` | at our price taken as beyond, the arrival's own ms taken in, the end of the window taken in | - |
| `spans` | six words taken, the gate or the last day misplaced | the bar on days outside the study |

None is vacuous. The three beyond my four: `filled`, `spans`, and `check_cells` counted by itself.

## 2. `untested.py`

- af3c070d5 -> 46bb1c923: 7 functions: my five (`crosses`, `sends`, `parse`, `check_cells`, `cells`), `spans` (I had missed it) and `along`. `filled` is not listed: it had lost only a test through its callers.
- af3c070d5 -> ff2b53e97: one left, `along`. True: `lateness` is its only caller, and `the_news_lateness_is_the_tables_own_at_its_shares` checks four points of it, one between two shares.
- Planted losses in a scratch repository. Found: a plain function, a call inside a macro, a method of our own trait, a default method. **Missed:** a function passed by name (`.map(f)`), `Display` / `FromStr` reached by `to_string` / `parse`, a function under a tested caller (the caller is listed), a test that calls and asserts nothing.
- **From the tag it lists 28, not 1:** `used.md` runs it from af3c070d5, so slices 1 - 3 (on master already) are not in its answer. My first record named six of that round and missed the rest. By a trace of calls from the remaining tests, 24 of the 28 are still reached through a caller (two only by the wide reading of a method call). Four are not: `retune::book::mix` (live: the engine driver's draws), and `hour::trades`, `recheck::load`, `Stored::first_from`, for which I find no live caller by name: leftovers for a later slice. No cause against this branch.

## 3. `--forward` and `--widths`

True, missing input. `forward/all.sh:19-24` walks with `--stop-at 0,1,...` and so writes `s1_t_ms`, then calls the reader at line 40. `set-seen.sh:54-56` gives the February - July range that `range_from("2026-02")` asks for. Neither was run on this head.

## 4. The merge with df90f4e31

- Outside the 11 files the tree equals the clean merge, so nothing of the landed branch is lost. Of the files slice 4 deleted two paths are back, both returned tests: `assembly/tests.rs`, `assembly/rows/earlier/tests.rs`.
- Tests by name, head against master df90f4e31: breakout 994 / 993 / 994 equal on ubuntu, windows, one worker; all 1 848 -> 1 813, 45 left and 10 came. Of the 45 one is renamed (`the_cells_and_their_names`), each other is named in `used.md` or sat in a file that left whole.
- CI on the head: GC (run 52816511989) and Quality (run 52816511987) success. Master has since moved to 15b76cc52 (documents and one script): the merge is clean.

## 5. The fix for `t3/tk1125-double-2025`

It applies to the present head 1da47984f: its Rust code is that of d81d32a9d, the conflict is the one in `reads`, and the two dead lines are still `dump/tests.rs:77-78`. I resolved `read.rs` as written: no marker, no removed name, `rustfmt` clean, `faults_of` and its fields are there. Names only, not a compile: CI on the merged head decides.

## Small texts (a list)

1. `looks/src/bgrid/mod.rs:69`: the doc of `--stage` names six stages, only `crossed` is taken. Text: «/// `crossed`, the one stage left (it must be given)». The default `tables` and the three `required_if_eq("stage", "tables")` (lines 33, 36, 48) are dead with it.
2. `used.md`, «Tests brought back»: add «From the tag `archive/before-clean-2026-12-30` the same check lists 28: slices 1 - 3, 24 of them still reached through a caller; `retune::book::mix` is live and reached by no test, `hour::trades`, `recheck::load` and `Stored::first_from` have no live caller».
3. `untested.py`, header: add «Not seen: a function passed by name, `Display` / `FromStr`, a function tested only through a caller, a call with no assert».

Not checked: a compile of the merge with `double-2025`; the two forward commands on full input.
