# TK-1128 verifier: slices 1 - 3 of the cleaning, 30.12

**LAND t3/tk1128-clean 00c60580c41509c235c3cd0eff20a2d8b0317a1c.** I tried to break the list of what is kept and found no live command, import, flag or rule that has gone. The gate repeats by my own count. Six functions in use lost their only direct test (section 3): a list, not a cause.

Scope vs owner words: «надо уже шлифовать проект на мусор» and «пробойный движок не трогаем их еще развивать и развивать» - finished studies only; `src/breakout`, `src/collector` and `pages` have an empty diff, `tools` only gains `tk1128/reach.py`.
Speed first: no build and no engine pass of mine; the two stored output folders, the two CI logs and static scans on the PC. The slowest step was 25 Python tests, 56 s on four workers.

Base: master 4f77121cf, also the merge base. 584 files gone (all `.rs`), 34 changed, 6 new; `.rs` lines -262 130 / +131. Tag `archive/before-clean-2026-12-30` is on origin and points at 4f77121cf.

## 1. Nothing in use has gone

| path | how | result |
|---|---|---|
| `new-day`, `double-days`, `double-set`, `small-sticks`, `clean-2025`, `site-sets`, `double-2025` | binary + subcommand of every script line, on each branch | 9 subcommands: `blow-list`, `retune run`, `book walk / warm / stop-news`, `bounce-grid --stage crossed`, `assembly`, `breakout store-fill / bars-add`; all kept |
| the same + CI, hooks, `land.sh`, `chron.py`, `kb.py` and every repo script they name (368 files at the head) | search for every removed command name and the four removed binaries | no call from a live step; the hits are comments, words in Python, and `fill_cap.sh` (a finished study, named in a comment) |
| flags | `--help` of A against B on srv, 11 kept commands | identical |
| srv timers | `ExecStart` of 8 units and their scripts | none builds from the repository or names a removed binary; they use pinned binaries |
| `docs/COMMANDS.md` | every script and source path in it | all exist; the six readers it lists are the six of `looks/src/main.rs` |
| Python tests that name this area | `test_wick_moves`, `test_rbuild_cache_inputs`, `test_rbuild_cache`; `kb.py check` | 6 passed; 24 passed, 1 skipped; 0 errors |

## 2. The breakout engine (В-404)

- `git diff` over `src/breakout`, `src/collector`, `src/main.rs`, `src/bin/alpha-feat.rs`, `pages`, `Cargo.toml`: empty.
- Tests by name and result from the CI logs of 4f77121cf and 00c60580c: ubuntu 994 = 994, windows 993 = 993, one worker 994 = 994. Collector 190 = 190.
- From `src/` outside itself it imports `alloc_count` and `wickwalk::tape::{ROOT, CoinTape}`: both kept.

## 3. The changed files

31 of the 34 are Rust. I compared every function, struct, enum, constant and impl left in them with its text in master: 530 of 545 are byte-equal. The other 15 are:

- 8 dispatch items: `Cmd` twice, `RetuneCmd`, `BookCmd`, three `main` / `run`, `mod replay` (now test-only); arms removed, the kept arms are as they were;
- 7 test items: two tests that lost a call to a removed function (`boot`, `usd()`; the second counts the same sum by hand), one moved test, its random-number helper.

No rule and no number changed in `src/wickentry`, `src/wickwalk` or `looks/src`. `looks/src/{assembly,bgrid,longline,riskset,stepchange,fastturn}`, `looks/sitecount` and the engine's own files (`engine`, `blow`, `macd`, `driver`, `walk`, `store`, `warm`, `stopnews`, `blowlist`, `riskexit`, `run`) are not touched at all.

**Tests that left while the code they check stays and is in use.** `used.md` § 6 names only `share_of`. By name, these lost their only direct test too:

| kept function | used by | the test that left (path in the tag) |
|---|---|---|
| `book::store::bound_usd` | `riskset`, `longline` | `book/stophole_tests.rs::the_money_to_a_bound_counts_the_levels_from_the_best_to_it` |
| `wickwalk::tape::last_day_for` | the engine driver, `blow-list` | `wickwalk/tests.rs::last_day_follows_the_month_but_never_below_the_old_bound` |
| `CoinTape::with_last_day` | `assembly` | `book/outside_tests.rs::a_missing_next_day_leaves_the_day_readable` (it goes through a removed helper) |
| `wickwalk::tape::sum_usd` | `tape.rs` itself | `wickentry/liquidity_tests.rs::sum_usd_is_half_open` |
| `wickwalk::mtm::window_closes` | `wickentry/marks.rs` | `wickwalk/tests.rs::window_closes_and_drawdown` (its second half checks a removed function) |
| `wickwalk::month::Month::parse`, `ms0_f` | `blow-list`, the blocks of the engine driver | `wickwalk/tests.rs::month_parses_the_first_and_the_last_day` |

Today's numbers do not depend on them (section 4). They guard later edits of code that goes to production, so I would bring them back from the tag with slice 4. Tests that left kept test files, by count: `book/tests.rs` 33, `recheck_tests.rs` 7, `retune/tests.rs` 6, `position_tests.rs` 4, `blowlist/tests.rs`, `calm_tests.rs`, `wickentry/tests.rs`, `looks/src/behind.rs` 2 each, `coinban_tests.rs` 1.

## 4. The gate, recomputed

- sha256 of all 102 files in each folder: 99 equal, 3 differ (`engine.err`, `engine.json`, `engine/run.json`: times, speeds and peak memory only). The 88 files of the list: 88 equal by `cmp`.
- The list covers blow-list, engine, stop news, book walk with quotes, judge, months, the four site feeds and the counter. The tables are not empty (41 030 blows, 1 303 fills, 12 382 walk rows, 2 209 - 3 202 lots a book); the six empty files of the list are `rank.tsv` and `tk.tsv` of the three months, empty on both sides.
- Two real binaries: `alpha-look` c58fb5dd / 6a6157b2, `alpha-wickentry` 7f5720c3 / e5b120d8. A names the removed studies (49 strings), B none. `dec28` and `sitecount-cli` have the same sha256 on both sides, as they must: their sources did not change.
- The sources on srv are the two commits: all 1 079 files of A and 495 of B equal git, but for `Cargo.lock` (the same file in A and B) and the line ends of `breakout/keys.tsv`. B was built from f0994af45; its `src/` and `looks/` are those of the head.
- Not run by the gate: `book warm`, `assembly` with `--sticks`, `--size`, `--forward`, `--clean`, `--widths` or `--gaps`, `dec28`, `sizeplan`. For these the proof is section 3: their files, and every kept item they reach in a changed file, are byte-equal.

## 5. The other branches

Trial merges of the head with `t3/tk1125-double-days` (946505756 and its new head 5ce591bd5), `t3/tk1125-double-2025` (bd4fd2cd1 and its new head 875c5c81f), `double-join`, `double-set`, `fast-rows` and `stick-wait`: no textual conflict.
Names: about 6 270 module paths in each of the two merged trees, none unresolved that master does not have as well; no removed function is called in what the two branches add. Control: two removed studies put back into the head give 54 unresolved paths. This is a static check, not a compile.

**Order: the cleaning first, then `double-days`, then `double-2025`; the last two conflict with each other, not with this branch, in `looks/lots/src/main.rs` and `looks/lots/src/tests.rs`.** Each takes master in and needs CI green on that head, which is the compile this record does not have.

## 6. CI

Head 00c60580c: GC (run 52793825117: ubuntu, windows, one worker) and Quality (run 52793825316) completed with success. Tests 2 899 -> 1 788 on ubuntu, 0 failed.

## Small texts (a list)

1. `src/wickwalk/mod.rs:15-38` still describes removed modules (`blocknull`, `run`, `agg`, `selnull`, `sizenull`, `percoin`, `exit*`, `retune*`, `tables`) and `alpha-wick` commands; `src/wickentry/io.rs:3` and `src/wickwalk/calmonth.rs:5,556` do the same.
2. `tools/p42/tk1125/macd_site/README.md:44-52` and `line4.sh:39` rebuild the old site books («4 мс» and others) by `book flight --lots`, which has left. The daily chain only links those books, so nothing breaks; the README should say that the rebuild needs the pinned binary on srv or the tag.
3. `used.md` § 6: add the six tests of section 3 beside `share_of`.
4. Not of this branch: `p42-daily-day` fails because `/data/p42-tk710/code/tools/p42/tk621_list.py` and its directory are missing on srv (in the repository it sits in `tools/p42/archive/`). `used.md` § 3b says «cause not looked at».

Not checked: the pages in a browser; the 155 old task directories of `tools/p42` one by one (192 files under `docs` and `tools` name a removed command; those I opened are finished studies).
