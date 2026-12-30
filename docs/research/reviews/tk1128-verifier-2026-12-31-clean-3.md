# TK-1128 verifier: the third cleaning, `t3/tk1128-clean-3` @ 9320fd9f8

**LAND t3/tk1128-clean-3 9320fd9f812be522bb7885cdb04d8e5c828df582.** Nothing of the breakout line or of the collector left, no pinned file moved, no live call lost its script or flag, and the tag holds every deleted file byte for byte. Six small texts below.

Scope vs owner words: «надо уже шлифовать проект на мусор» - 385 scripts and 1 923 net lines of Rust that nothing live calls. «пробойный движок не трогаем их еще развивать и развивать» - `src/breakout`, `src/collector`, `src/main.rs`, `src/bin`, `pages`, `tests`, `.claude`, `.github` and all of `tools/p42` outside `tk1125` / `tk1128` have an empty diff against master a84590319.
Speed first: n/a - names by git and the CI logs, no run and no build.

Read against master a84590319: 418 files, +102 / -27 099; 385 deleted, 33 changed, none added.

## 1. The border

| deleted group | files | what it is, by its content |
|---|---|---|
| `tools/compute/archive` | 213 | the old wall-bounce engine: `lob bounce-grid / touches / levels / archive`; the protocols of its time, the DEX - CEX banks |
| `tools/p42/tk1125` | 93 | the stick research; each calls a command that left (`alpha-wick*`, `book flight / recheck / new-days`, `risk-set`, `exit-clock`, `mark-open`) |
| `tools/arb_stats/archive` | 65 | arbitrage |
| `tools/turbo`, `p40stats`, `typesafe`, `tools/archive`, `tools/compute/tests` | 14 | load ladder, pair statistics, judges, verdicts and touches of `lob`, two tests |

- The word `breakout` stands in none of the 385; `p42-daily`, `tk856`, `tk861`, `tk891`, `c5n` in none. The word `p42` stands in 54, all of `tk1125`, as a path.
- `lob` stands in 41. It is the wall-bounce engine, removed by `В-270`, whose card keeps `src/breakout` as another thing. One script prints «пробой» (`excursion-sigma.py`): the outcome of a wall's touch there.
- `level` stands in 26: ladder levels, margins, account level. `wall` is a book wall (compute) or a wall clock (tk1125).
- The collector: seven arbitrage scripts read `/data/collect` or name a page's path; none is a part of it.
- srv, read only: 48 units and timers, cron, and the code directories of seven live tasks (`p42-daily`, `tk855`, `tk856`, `tk891`, `tk926`, `tk939`, `tk962`) name no deleted file.
- 3 447 kept scripts and code files: no call and no import of a deleted script. Control: the same pattern finds 243 such names among the deleted scripts themselves. Four archive notes (`alpha-b16t-pgo.info`, `alpha-e17b-pgo.info`, `alpha-b17r1eflag`, `alpha-b19r1flag`) name one as their origin.

## 2. Rust

- The compiler is the proof for calls: GC and Quality are green on the head. What it does not see: no `Display`, `FromStr`, serde field or macro was removed (one `impl`, `Centre`). 35 clap attributes left in two files: `book new-days` (its command left in slices 1 - 3) and `bounce-grid`.
- `bounce-grid`: all 14 kept scripts that call `--stage crossed` pass none of the 11 removed flags, and all name the stage. `bounce-grid/{asm,quote,read}.sh` pass some, for stages that left in slice 4: a pinned binary only.
- Added code, all of it: 14 lines (`load_priced`, `load_pooled`, `load_on_base` lend the days and return the lots alone; imports; two clap lines). Read: the same calls in the same order.
- Tests-only items: those listed as references in `used.md` are there. `untested.py a84590319 9320fd9f8`: 0 functions lost a test. The items gone with their tests (the report of `msgs`, `ban_blocks`, the profile cells, the risk helpers) were compared with nothing live.
- `mix`: I computed `mix(1, 2)` from its definition outside Rust: `0x532b1c3bf229dcfd`, the number in the test. A changed constant, shift or word order fails it; dropping the second word fails the first half.
- The four dependencies of `looks`: no use. **There is a fifth**, `bytes`: only `str::bytes` and a variable carry the word.

## 3. Tests by name (head against master, from the CI logs)

| job | all | breakout | collector |
|---|---|---|---|
| ubuntu | 1 819 -> 1 803 | 994 = 994 | 190 = 190 |
| windows | 1 628 -> 1 612 | 993 = 993 | 0 = 0 |
| one worker | 1 819 -> 1 803 | 994 = 994 | 190 = 190 |

18 left and 2 came on each job. One is renamed (`reading_quantile_interval_drawdown` -> `reading_interval_drawdown_and_wins`), the 17 others tested only items that left; the other one that came is `mix`.

Python (no CI): six test files left. `test_loss_atoms.py` and `test_p02_g86_analyze.py` failed on master already (their scripts had moved). The four of `compute/archive/tests` passed there, 21 tests: **two of them tested scripts that stay**, `kpi-newhigh.py` and `p07-h9r-h14.py`. The rest of `tools/compute/tests`: 13 failures and 2 collection errors before and after, the same ones.

## 4. The live chains and the pins

- `pins.md5` of `double-2025` and `clean-2025`: `srv.sh` (f3750720..., b96fac26...) and `rows.txt` (fa321831...) at the head equal the pins. The binaries are not in git. **No pinned file changed.**
- `new-day`, `site-sets`, `week-dec28`, `double-2025`, `clean-2025`, `double-days`: 37 scripts, all unchanged; each script they name exists. `macd_site`, `looks/lots` (`alpha-rows`), `looks/sitecount`: empty diff.
- Flags: outside `bounce-grid` no live command's arguments are touched; `assembly`, `fastturn`, `longline`, `riskset`, `crossed`, `blow-list`, `walk`, `warm`, `pipeline` have an empty diff.

## 5. The tag

385 of 385 deleted files are in `archive/before-clean-2026-12-30` (4f77121cf, on origin) at the same path with the same blob. None is missing.

## Small texts (a list)

1. `looks/Cargo.toml`: `bytes = "1"` is unused too. The comments «TK-1125 `mark-spot`: ...» and «TK-1127 `mark-spot --stage alpha-*`: ...» speak of a command that left: drop both.
2. `src/wickwalk/position.rs:13`: «the 1-s marks are the position's own (`pos_mtm_add`)» names a function that left. End the sentence at «reads an `onepos` cell».
3. `src/wickentry/book/warm.rs:724`: «`lots.tsv` of `book new-days --dump-lots`»: add «(the command left; a stored file)».
4. `used.md`, round 5 totals: Rust is 28 files with `Cargo.lock`, 1 786 lines net from `3465115ce` (1 778 in `.rs`), not 29 and 1 773.
5. `tools/compute/archive/tests`: bring back `test_kpi_newhigh.py` and `test_p07_h9r_h14.py`, or say in `used.md` «two tests of kept archive scripts left: `kpi-newhigh.py`, `p07-h9r-h14.py`; both are in the tag».
6. `kb/task/TK-1125.md`, «Next»: old recipes name `exittape_tables.py`, `run_wickwin.sh`, `wickwin_pybase.py`, `monthc_chain.sh`, `ctx_gate.sh`, `run_onepos.sh`. Add one line: «scripts named here and not in the tree: `git show archive/before-clean-2026-12-30:<path>`».

Not checked: no gate of outputs is recorded for this round (`В-403` asks for the same numbers before and after). I read the 14 added lines instead; the first new-day run on a new build is the place to compare. The pages in a browser.
