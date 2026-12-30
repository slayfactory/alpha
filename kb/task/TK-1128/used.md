# TK-1128: what the live chain uses, and what is left (30.12; the list as counted before the removals, then what was cut)

`В-404`: the breakout engine stays. Slice 5 is dropped; slice 6 (collector) is not removed either.

Method: the live entry points by command, then a static reach by item (`tools/p42/tk1128/reach.py`: `use` / `mod` / paths / subcommand arms; arms and flags of finished studies cut). Not proven by a build: the gate (§ 5) and CI are the proof for each slice. Per file (lines, used lines, entry, first / last commit, made by, the arm that reaches an unused file): `reach.tsv`.

## Totals (`src/` + `looks/`, 489 428 Rust lines, tests included)

| | lines |
|---|---|
| used: items reached | 50 405 |
| stays with them: their tests 26 415, unreached items inside kept files 25 845 | 52 260 |
| **not used** | **262 100** |
| **in doubt**: `breakout` 89 986, `collector` 28 253, `fastturn` 4 920, on unmerged branches only 1 504 | **124 663** |

## 1. The live chain, by command

| job | run by | binaries and subcommands |
|---|---|---|
| new day (data, list, engine, gate, walk, read, count, export, stage, publish) | `tools/p42/tk1125/new-day/{wait,day,run,read,count,export,stage,publish,back}.sh` | `alpha-wickentry blow-list`, `retune run --stage dump-site`, `book warm / walk / stop-news`; `alpha-look bounce-grid --stage crossed`, `assembly` (`--gaps`, `--site`, `--size`); `sitecount-cli`; `dec28` |
| 3 - 5 % sticks | `tk1125/small-sticks/{engine,reader}.sh` | the same engine and judge, `assembly --sticks` |
| doubled set (H-639, В-402; branches, not merged) | `tk1125/double-{set,days}/*.sh` | the same plus `assembly --sticks double-*` |
| 2025 pre-registration PS-1575 | `tk1125/clean-2025/{srv,set-seen}.sh` | pinned binaries by `pins.md5`: engine, `alpha-look` (`forward` / `widths` / `clean`), `sizeplan` |
| the site's books and page | `tk1125/site-sets/{srv.sh,publish.py,wasm.sh}`, `macd_site/{index.html,volumes.py}`, `site-6ms/rows_check.py` | `sitecount` (wasm), Python: `wick_trades_export.py` and its imports (`wick_*`, `setups`, `levers*`, `coin_fit*` in `tk1125/`), `tools/p42/{bars42.py,tk727_lib.py}`, `tk986/ev_tape.py` |
| engine lock | `/data/tk1125/all-coins/engine-lock.sh`, `engine_lock.py` on srv | byte-equal to `tools/p42/tk1054/` (md5) |
| repository | hooks, agents, CI | `tools/chron.py` (+ `chron_metrics.py`), `kb.py`, `land.sh`, `portable-workflow/`, `srv-wait.sh`, `vps-check.sh`, `.github/workflows/{gc,quality}.yml` |

Robot (`TK-1125/launch.md`): replaces the walk (`blow.rs`, `engine.rs`, `macd.rs`, `book/walk.rs`) and reads the same rules; all of these are in "used". It needs raw `@trade` on `/public`; `src/collector/binance.rs` takes `aggTrade`.

Pinned on srv and not rebuilt from master: `/tmp/tk1125-br/bin-engine/alpha-wickentry` and `/data/tk1125/newdays/alpha-wickentry.b48be59a` (new-day engine and book). `/tmp` is on `/`: a clean-up of `/tmp` breaks new-day.

The CI compiles three files outside `src/`: `tools/p42/engine_keys.json`, `tools/p42/trades-app/src/ctor/catalog.json` (breakout tests), `kb/task/TK-1125/retune/v4/t2_exposure.tsv` (wickwalk test).

## 2. (a) Used

Modules with 250 used lines or more; the rest in the last row. Last commit is December.

| module | used / lines of its used files | entry | last commit |
|---|---|---|---|
| `src/wickentry/retune/driver` | 3580 / 3639 | engine | 12-28 |
| `looks/src/assembly/rows` | 3332 / 4180 | reader | 12-30 |
| `looks/sitecount` | 3268 / 3268 | engine, reader, site | 12-30 |
| `looks/src/assembly/forward` | 3196 / 3295 | reader | 12-29 |
| `src/wickentry/engine` | 2859 / 2961 | engine | 12-27 |
| `src/wickentry/macd` | 2031 / 2031 | engine, reader | 12-27 |
| `src/wickentry/book/mod` | 1757 / 1757 | engine, reader | 12-28 |
| `src/wickentry/book/walk` | 1615 / 1615 | engine, reader | 12-30 |
| `src/wickentry/blow` | 1454 / 1454 | engine | 12-26 |
| `looks/src/assembly/site` | 1263 / 1286 | reader | 12-30 |
| `looks/src/bgrid/quote` | 1198 / 1198 | reader | 12-29 |
| `looks/src/assembly/read` | 1132 / 1157 | reader | 12-29 |
| `src/wickentry/run` | 1056 / 2438 | engine | 12-27 |
| `looks/src/riskset/split` | 1028 / 1028 | reader | 12-27 |
| `src/wickentry/book/store` | 1025 / 1025 | engine, reader | 12-24 |
| `src/wickentry/riskexit` | 867 / 867 | engine | 12-27 |
| `src/wickentry/scan` | 747 / 747 | engine | 12-22 |
| `src/wickentry/book/warm` | 732 / 990 | engine | 12-28 |
| `looks/src/bgrid/rows` | 709 / 709 | reader | 12-27 |
| `src/wickentry/retune/book` | 679 / 684 | engine | 12-20 |
| `src/wickentry/keep` | 618 / 618 | engine | 12-22 |
| `looks/src/bgrid/touch` | 600 / 600 | reader | 12-27 |
| `src/wickentry/walk` | 558 / 790 | engine, reader | 12-27 |
| `src/wickentry/book/recheck` | 543 / 1878 | reader | 12-29 |
| `src/wickentry/marks` | 542 / 731 | engine | 12-22 |
| `src/wickentry/blowlist` | 515 / 515 | engine | 12-28 |
| `looks/src/fastturn/load` | 480 / 490 | reader | 12-28 |
| `src/wickentry/book/stopnews` | 470 / 470 | engine | 12-27 |
| `src/wickentry/book/pipeline` | 446 / 449 | engine | 12-22 |
| `src/wickentry/retune/rr_tables` | 442 / 442 | engine | 12-22 |
| `looks/src/assembly/levers` | 429 / 429 | reader | 12-29 |
| `src/wickentry/book/hour` | 425 / 638 | engine, reader | 12-26 |
| `src/wickentry/retune/risk` | 418 / 493 | engine | 12-22 |
| `looks/src/assembly/mod` | 410 / 572 | reader | 12-30 |
| `looks/src/assembly/exits` | 409 / 412 | reader | 12-28 |
| `looks/src/bgrid/near` | 409 / 409 | reader | 12-27 |
| `looks/src/assembly/gone` | 380 / 383 | reader | 12-29 |
| `looks/src/riskset/money` | 376 / 770 | reader | 12-28 |
| `src/wickentry/grid` | 363 / 408 | engine | 12-22 |
| `src/wickentry/retune/margin` | 358 / 358 | engine | 12-21 |
| `src/wickentry/book/stopat` | 337 / 337 | engine | 12-27 |
| `src/wickentry/macd_events` | 332 / 332 | engine | 12-22 |
| `src/wickentry/retune/overlay` | 306 / 306 | engine | 12-21 |
| `src/wickentry/filter` | 304 / 344 | engine | 12-20 |
| `src/wickwalk/tape` | 277 / 301 | engine, reader | 12-28 |
| `src/wickentry/coinban` | 274 / 619 | engine | 12-21 |
| 53 smaller: `src/stepchange/steps` 238, `wickentry/book/taker` 200, `src/fastturn/saw` 199, `src/assembly/extras` 196, `src/bgrid/load` 192, `wickentry/markgate` 191, `wickentry/io` 190, `src/riskset/exitwalk` 188, `wickentry/crossed` 188, `wickentry/book/entry` 180, `breakout/xgrid` 179, `src/riskset/books` 170, `wickentry/retune/barsdump` 161, `src/longline/deal` 152, `src/bgrid/mod` 149, `src/riskset/late` 149, `wickentry/book/fetch` 147, `src/longline/mod` 146, `src/assembly/gaps` 145, `src/riskset/mod` 141, `src/assembly/falls` 138, `src/riskset/lots` 138, `src/longline/still` 134, `wickentry/retune/lotdrop` 121, `src/stepchange/moment` 117, `src/stepchange/bars` 116, `src/fastturn/mod` 115, `wickentry/mod` 111, `wickentry/retune/stageclock` 111, `src/riskset/walk` 98, `wickentry/fillcap` 96, `src/fastturn/money` 87, `wickwalk/month` 77, `wickentry/cell` 72, `breakout/store` 71, `wickwalk/num` 61, `wickentry/msgs` 59, `wickentry/book/newdays` 58, `alloc_count` 51, `breakout/bars42` 49, `src/riskset/row` 48, `wickentry/book/tsv` 48, `wickentry/retune/axes` 48, `wickentry/book/quotes` 46, `wickentry/book/meta` 44, `wickentry/book/risktables` 43, `wickwalk/calmonth` 35, `wickentry/book/read` 34, `wickwalk/mtm` 30, `src/behind` 29, `lib` 26, `wickwalk/kernel` 26, `wickentry/drops` 18 | 5856 / 21360 | | |

### The big four

| directory | lines | used | by what |
|---|---|---|---|
| `src/breakout` | 97 349 | **299** (needed: yes, to read data) | `bars42::{decode_day, MAGIC_STORE}` (`stepchange/bars::each_day`); `xgrid/xcols::{Day, DayBuf, read_day_into, date_of_day}` (`wickwalk/tape::CoinTape`, so the judge, stop news and the engine driver); `store::{get, get_multi}` under them. The engine `breakout::tick`: 0 |
| `src/collector` | 28 253 | **0** | nothing in the live chain |
| `src/wickwalk` | 41 642 | **506** (needed: yes) | `tape` (the tick tape: days, `CoinTape`), `month`, `num`, `mtm::window_closes` (`wickentry/marks`), `kernel::POS`, `calmonth::civil_from_days` (`wickentry/keep`) |
| `src/wickfit` | 13 133 | **0** | nothing |

`wickwin` and `wicknull`: 0.

## 3. (b) Not used

Code + test lines (files). Verdict: the Chronicle's word for the study's main entry; "—" = not looked up or no entry. Makers: `TK-1125` unless named.

| family | code + tests (files) | verdict |
|---|---|---|
| `wickentry/book/*` studies (touch, meta, followtables, elsewhere, newlist, rings, line, flight, late, ...) | 34 279 + 4 377 (76) | mixed: touch descriptive L-1083, flight no L-1205, line works L-1215 (the rule; its reader is not live) |
| `wickwalk` studies (per-coin, regimes, size labels, retune readers) | 29 899 + 7 213 (66) | — (per-coin BLIND, L-1023) |
| `wickentry/retune/*` tables (combos, ladder, two-set, natr, volcut, macd, offstop) | 16 432 + 6 897 (32) | ladder unclear L-1075, two-set unclear L-1074, volcut no L-1053, offstop descriptive L-1073 |
| `looks/tipquotes` | 14 304 + 470 (20) | unclear L-1175 |
| `looks/markevent` | 12 575 + 759 (42) | unclear L-1144 |
| `wickfit` (TK-1125, 19.12) | 9 126 + 4 007 (31) | — |
| `looks/assembly` finished readers (delay-tail, adds, brake road, score, second, after-fill, versions) | 8 761 + 0 (20) | adds no L-1221; brake works L-1213 (the site has its own count) |
| `wickentry/newhighs` | 6 884 + 484 (23) | unclear L-1192 |
| `wickentry/bybit` | 5 917 + 387 (18) | unclear L-1112 |
| `looks/markspot` (TK-1127) | 5 735 + 187 (20) | no L-1146 |
| `looks/notices` (TK-1127) | 4 942 + 594 (14) | unclear L-1160 |
| `wickentry/otherex` | 4 845 + 371 (15) | unclear L-1150 |
| `wickentry/beforewall` | 4 673 + 267 (11) | — |
| `looks/fundsec` (TK-1127) | 3 937 + 269 (13) | — |
| `wickentry/lagtake` | 3 527 + 428 (8) | — |
| `src/bin/alpha-{wick,feat,wickfit,wicknull,wickwin}` | 3 317 (5) | — |
| `looks/usdcpair` | 3 107 + 133 (13) | — |
| `wickwin`, `wicknull` | 4 918 + 3 375 (22) | — |
| `looks/`: markwho 2 726, buildleave 2 384, splitentry 2 353, forced 2 266, spotmarket 2 258, settle 2 269, markmech 2 093 | 16 349 with tests | buildleave unclear L-1192, forced unclear L-1150 |
| `looks/`: upbitpast, exit_ahead, openloss, wallfive, nextwall, openlot, clock, spent, december, riskset part, pulled, upbit, longline, bouncelead, stepchange, behind, fillcap_tables | 22 645 with tests | exit_ahead unclear L-1163, openlot no L-1156, openloss descriptive L-1177, spent unclear L-1129, pulled unclear L-1130, december descriptive L-1183, upbit unclear L-1153 |
| `wickentry` others (stickend, explosion, fillreal, liquidity, openint, secondorder, whoblow, blowmoney, rank, gridrun, blowgate, coinban, macd_ref) | 17 173 with tests | stickend unclear L-1144, openint no L-1117 |

### Slices, by gain per risk

Lines are code + tests. "Not compiled" = non-test lines a build of `alpha-look` no longer reads; its crate `alpha` has 254 691 such lines, `looks/` 123 073. Build time saved: not measured.

| # | slice | lines | not compiled | risk, and what shows nothing changed |
|---|---|---|---|---|
| 1 | `looks/src/` study directories (all but `assembly`, `bgrid`, `longline`, `riskset`, `stepchange`, `fastturn`) + their arms of `looks/src/main.rs` | 78 766 + 4 307 (244 files) | 78 766 of `looks/` | lowest: no used file imports them. CI; gate 5, 6 |
| 2 | `src/wickentry` study modules + arms of `alpha-wickentry`, `book/mod.rs` | 91 914 + 15 033 (223) | 91 914 of `alpha` | after 1 (those looks import them). CI; gate 1 - 4 |
| 3 | `wickwalk` rest, `wickfit`, `wickwin`, `wicknull`, their 5 bins | 47 295 + 14 595 (125) | 43 943 of `alpha` | after 2. CI; gate 1 - 6 |
| 4 | finished flags and readers inside `assembly`, `longline`, `riskset`, `stepchange`, `bgrid` | 10 116 + 74 (26), plus 3 464 lines inside kept files | 10 116 of `looks/` | edits in live files; only after the double-set / double-days branches land. CI; gate 5, 6 |
| 5 | **dropped, `В-404`**: `src/breakout` (move about 300 data-reading lines to a small module first), `src/main.rs` | 52 853 + 37 133 (166) | about 57 000 of `alpha` | owner question (c1). CI; all gates |
| 6 | `src/collector` | 18 983 + 9 270 (54) | 18 983 of `alpha` (Linux) | proposal only, parked task В-166 (c2) |
| 7 | `looks/src/fastturn` (all but `load`, `money`, `mod`, `saw/turns`) | 4 743 + 177 (16) | 4 743 of `looks/` | question (c3) |

Slices 1 - 3: 251 910 lines with tests; 135 857 of `alpha`'s 254 691 lines (53 %) and 78 766 of `looks/`'s 123 073 (64 %) no longer compile.

## 3b. (c) In doubt

1. **`breakout` (answered by `В-404`: it stays).** srv timers `tk856-base`, `tk861-b25`, `tk891-c5n` run every 10 min and succeed (old-strategy pages; pinned binary `alpha-live.417ab984`). `p42-daily-day` failed on 30.12 11:20 UTC (exit 1; its script calls `breakout convert` of a pinned binary; cause (verifier, 30.12): `/data/p42-tk710/code/tools/p42/tk621_list.py` and its directory are missing on srv, the script now sits in `tools/p42/archive/`; nothing changed on srv, the breakout stays as it is). Removing source does not stop them. `AGENTS.md` still calls `breakout::tick` the only strategy. Question: is the breakout strategy over, and do these four timers stop?
2. **`collector`** (В-166): the robot needs `@trade`, this code takes `aggTrade`. Proposal: decide at the robot's step whether it is reused; do not remove now.
3. **`fast-turn`**: the brief names it as a counter of the site; the live scripts use only its `load` / `money` through `assembly`; the subcommand's only caller is the finished H-602 study. Question: may it go?
4. `assembly/rows/brake/{tail.rs, gas/deal.rs}` are unused on master and used by the unmerged H-639 / В-402 / H-643 / fast-rows branches: keep until they land or are dropped.
5. `engine-lock` runs from a srv copy, the repository copy sits in a closed task's directory (`tk1054`): move it to `tools/` before `tk1054` leaves.

## 4. Beside it (counts)

- `tools/p42/`: 158 task directories; live scripts call 3 (`tk1125`, `tk986`, `tk1054`) + this one. Not called: 155, 1 395 files, 12 MB (plus 230 files at the root of `tools/p42/`, of which `bars42.py`, `tk727_lib.py` are live). Of the 155, srv copies of these still run on timers: `tk855`, `tk856`, `tk861`, `tk886`, `tk887`, `tk891`, `tk803`, `tk1047` (also `tk926`, `tk939`, `tk962` services).
- Tables over 1 MB in `kb/task/`: 70 files, 141 MB, 130 MB of them `TK-1125` (npz 28, gz 21, csv 13, md 4, tsv 3, json 1).
- `docs/archive/`: 2 248 files, 61 MB. The tree: 17 368 files, 544 MB.
- Remote branches already in `origin/master`: 244 (`tk1125` 148, `bb/*` 60, `t3/*` other 22, `tk1127` 10, 4 others). Not in it: 109 (`tk1125` 69, `bb/*` 27, `dependabot` 6, 7 others).
- Worktrees: 87; head in master 43; with unsaved files 14:

- `alpha` (465): ?? .claude/handoff-archive/, ?? disk-usage.log, ?? docs/research/reviews/tk1125-critic-2026-12-19-per-coin-prereg-3.md, ?? docs/research/reviews/tk1125-critic-2026-12-20-stage3-choice.md …
- `alpha` (1): M tools/p42/tk956/walls.py
- `base-tree` (2): M src/commands/lob/bounce_grid/tests/mod.rs, ?? src/commands/lob/bounce_grid/tests/diff_parse.rs
- `t3-3606952a-c44f52b02715ecf2` (8): ?? docs/research/reviews/tk1125-verifier-2026-12-28-one-score.md, ?? docs/research/reviews/tk1125-verifier-2026-12-29-clean-2025.md, ?? docs/research/reviews/tk1125-verifier-2026-12-29-small-sticks.md, ?? docs/research/reviews/tk1125-verifier-2026-12-29-spec-v10.md …
- `t3-5a38314c-e202642592a820a8` (5): ?? docs/research/reviews/tk1125-verifier-2026-12-28-launch.md, ?? docs/research/reviews/tk1125-verifier-2026-12-29-dec28.md, ?? docs/research/reviews/tk1125-verifier-2026-12-29-delay-tail.md, ?? docs/research/reviews/tk1125-verifier-2026-12-29-launch-2.md …
- `t3-6f5e3938-06d4e751bb9525ee` (1): ?? kb/task/TK-1125/site-check/
- `tk1125-brake-verify` (1): ?? docs/research/reviews/tk1125-verifier-2026-12-28-brake.md
- `eng` (2): M src/wickentry/blow.rs, M src/wickentry/run.rs
- `agent-a2c545eff293f2ad2` (3): ?? kb/runbook/p42-fast-run.md, ?? kb/task/TK-1054/, ?? tools/p42/tk1054/
- `agent-a60461d42d30f5215` (1): ?? tools/p42/tk1055/
- `agent-a76968da8017651fb` (1): ?? tools/p42/tk968/boostfill.py
- `agent-a8ffb1591ffb039b7` (2): ?? kb/task/TK-1056/, ?? tools/p42/tk1056/
- `agent-ab66f3b448a8b9650` (1): ?? docs/research/reviews/tk1007-critic-2026-12-11.md
- `alpha-wt-pagetext` (1): M tools/p42/tk1125/wick_page/app.js

## 5. The gate for the removals

Two builds on srv by `new-day/build.sh`: `A` = master head, `B` = the slice's branch (32 min a build under load, from the card). Both run on the same stored inputs; every `cmp` must pass. Walls: measured on the 29.12 run (`/dev/shm/tk1125-day29/day.log`, box shared). One engine at a time (engine lock).

```bash
D=/dev/shm/tk1125-day29; N=/data/tk1125/newdays; T=$D/store; U=/data/p42-tk621/universe; G=/dev/shm/tk1128-gate
BIN=<bin of A or B>; X=<A or B>; O=$G/$X; mkdir -p $O
BL=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-29
ENG=$BIN/alpha-wickentry; LOOK=$BIN/alpha-look; P="$D/pass/run2/p0 $D/pass/run2/p500 $D/pass/run2/p250 $D/pass/run2/p750"
# 1 blow-list, 172 s
$ENG blow-list --root $T --symbols $U/symbols-crypto.txt --blocks $BL --ids-ctx /data/tk1125/retune-v3/ctx/one --contracts $U/contracts.csv --out $O/list --threads 8
# 2 engine cells, December 1 - 29, 101 s
$ENG retune run --root $T --stage dump-site --cells $D/pass/run2/p0/cells.in --ctx-root $D/range/ctx-db --blocks 2026-12:2026-12-01:2026-12-29 --phases 0 \
  --threads 8 --d0 10000 --marks --dump-fills --no-overlays --crossed-file $D/pass/list1.tsv --timeout-s 1800 --out $O/engine
# 3 stop news, 11 s
(cd $D/pass/new && $ENG book stop-news --run run/p0 run/p500 run/p250 run/p750 --cell 3404:1504:4:4 --cell 7101:6101:4:4 --ticks $T --out $O/sn --threads 6 > $O/stop-news.tsv)
# 4 walk of the two live cells, 398 s or less (measured beside the second walk)
(cd $D/pass/all && $ENG book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --cells 3404,7101 --store store --stored-only --tape $T \
  --stop-at 4,108 --ticks $T --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" --grid-mo 0:125,250:187,500:0,750:62 --threads 3 \
  --out $O/walk-site.tsv --quotes $O/quotes.tsv > $O/walk-site.summary)
# 5 judge, 47 s
$LOOK bounce-grid --stage crossed --dir $D/range --from 2026-12-01 --to 2026-12-29 --runs $P --cell 2504:2:0 9101:2:-0.05 --tape $T --out $O/crossed --books $D/pass/all/store
# 6 the months rows and the site's feeds of the four books, 1205 s
$LOOK assembly --bars $D/m42 --range $N/2026-02-01_2026-07-31 2026-02-01 2026-07-31 /tmp/tk1125-po/fj/new4 0 0 0 \
  --range /data/tk1125/augsep 2026-08-01 2026-09-30 /tmp/tk1125-exam2/B/new 0 0 0 --range $D/range 2026-10-01 2026-12-29 $D/pass/all 0 0 0 \
  --site-flight 4 --tape $T --threads 4 --out $O/site --site 4 3 2 1 \
  --quotes /tmp/tk1125-site/site/quotes-fj.tsv /tmp/tk1125-site/site/quotes-augsep.tsv $D/pass/all/quotes-oct.tsv
# 7 the counter, seconds (13 s with the page check)
printf 'all 0 1 f 0 0 500 100 0.5\n' > $O/spec
for b in 1 2 3 4; do zcat $O/site/$b/feed.tsv.gz > $O/feed$b.tsv; $BIN/sitecount-cli $O/feed$b.tsv $O/spec > $O/rows$b.tsv; done
# compare, after both X = A and X = B
cd $G; for f in $(cd A && find list engine sn crossed site -type f ! -name '*.json' ! -name '*.log' ! -name '*.err' ! -name '*.gz') stop-news.tsv walk-site.tsv quotes.tsv {rows,feed}{1,2,3,4}.tsv; do cmp A/$f B/$f || echo "DIFF $f"; done
```

A slice that touches `--size`, `dec28` or `sizeplan` adds `read.sh`'s `assembly --size` (762 s) and `dec28` (800 s with it). Run as a gate on 30.12 (slices 1 - 3): 88 files, A = B byte for byte, so none of them carries a clock (`TK-1128.md`).

Inputs are not durable: `/dev/shm` (lost on reboot) and `/tmp` (about 700 MB together); `/` has 266 MB free, so no copy fits there. Before slice 1 they need a place (Storage Box or freed disk: owner's word on disks).

## 6. What was cut

The last full tree: tag `archive/before-clean-2026-12-30` (`git show archive/before-clean-2026-12-30:<path>`).

**Stayed for the breakout engine (`В-404`):** `src/bin/alpha-feat.rs` (the breakout's feature binary, called by `tk634_feat.py`, `tk638_feat.py`, `tk639_feat.py`, `rustfeat_run.py`); it was among slice 3's bins. `src/breakout`, `src/main.rs`, the breakout tools and the srv timers import or call nothing else from slices 1 - 3 (`breakout` reaches `wickwalk::tape` in one test; `tape` stays).

**Slice 1** (`looks/src/`): 27 study directories and their arms of `main.rs`; 230 tests left with their modules, 0 moved (none was the only test of kept code: the engine's detector has `wickentry/blowlist/tests.rs`). Stayed because kept modules import it: `behind::fetch_hour` (`riskset`), `exit_ahead/orders` re-export of `sitecount::{DEPOSIT, MAKER, TAKER}` (`assembly`, `riskset`). The unmerged `double-set`, `double-days`, `fast-rows`, `stick-wait` import nothing that left.

**Slice 2** (`src/wickentry/`): 217 study files and 292 items inside 18 kept files, with the arms of `alpha-wickentry` (`book walk|warm|stop-news`, `blow-list`, `retune run` stay). 496 tests left with their modules; 1 moved (`a_price_string_is_read_to_1e8`, from `newhighs/wall_tests.rs` to `book/tests.rs`). Kept although no live command reaches them, because a kept test reads them as its reference: `tape.rs`, `macd_ref.rs`, `book/replay.rs`, `book/moments.rs`. `run::share_of` lost its test (it was the oracle of the removed `gridrun::share_mask`). Nothing stayed for the breakout engine. The open decision `В-352` (liquidity label) pointed at `liquidity.rs`, a finished measure that left; the card now points at its report and the tag. The unmerged branches import `wickentry::tape::DAY_MS` and `wickwalk::num` only; both stay.

**Slice 3:** `src/wickfit/`, `src/wickwin/`, `src/wicknull/`, their four bins (`alpha-wick`, `-wickfit`, `-wickwin`, `-wicknull`) and the rest of `src/wickwalk/`; 63 116 lines with the cuts, 367 tests left with their modules, 0 moved. Left of `wickwalk`: `tape`, `month`, `num`, `mtm`, `calmonth` (live: `civil_from_days`), `kernel`, `position` — the last three partly only as the reference that kept engine tests compare with (`span_row`, `grid_filter`, `centre_tau`, `position_walk`). `t2_exposure.tsv` of the three outside files stays in place; its only test (`wickwalk/retune_tests.rs`) left. Nothing stayed for the breakout engine beyond `alpha-feat` and `wickwalk::tape`.

**Totals against `origin/master` (CI green on `f0994af45`):** 262 130 lines of `src/` + `looks/` gone; test attributes 2 899 -> 1 788; 1 test moved. After the first CI run of slices 2 - 3, more dead code left inside kept files: `book meta` (all but `calm::blew`), the reading of `recheck` and of `risktables` (only `par_map` stays) with their tests, two walker tests that compared with the removed `kernel::stack_walk`; `book/replay.rs` is now test-only. Breakout tests in the CI logs, same names before and after: 994 ubuntu, 993 windows, 994 one worker.

**Tests brought back (second round, the verifier's § 3):** the slices had also dropped the only direct test of `book::store::bound_usd`, `wickwalk::tape::last_day_for`, `CoinTape::with_last_day`, `tape::sum_usd`, `mtm::window_closes`, `Month::parse` / `ms0_f` and `run::share_of`; all seven have one again (`wickwalk/tests.rs`, `wickentry/book/tests.rs`, `wickentry/tests.rs`).

**Slice 4** (branch `t3/tk1128-clean-2`; at `46bb1c923`, documents included: 84 files, +413 / -23 365; tests ubuntu 1848 -> 1807 there, breakout 994 / 993 unchanged by name). Kept = what these call (script:line): `double-days/reader.sh` 65, 114, 128 and `engine.sh` 88; `double-2025/srv.sh` 130, 189, 205 (it calls `clean-2025/srv.sh` 116, 191, 199, 213, 243); `new-day/count.sh` 10, `read.sh` 10, `run.sh` 58, 153; the site: `site-sets/srv.sh` 51, `week.sh` 79; `stick-wait/run.sh` 44; `double-set`, `small-sticks` engines and readers; `clean-2025/set-seen.sh` 32, 49, 54. Out: the commands `risk-set`, `step-change`, `long-line`; `bounce-grid`'s stages but `crossed`; of `assembly` the flags `--only --exits --no-levers --few-lever-draws --versions --stored-range --second-cells --second-fates --score --signs-file --brake* --delay-tail --old-range --mid-range --slow-range --road-* --silent-only --gas-ceil --add* --after-fill` and the run with no mode; `--variants` now needs `--gaps`. Their old scripts run by the tag or a pinned binary.

**Tests that left kept files** (by name): `assembly/read/tests.rs` `how_far_the_book_stood_is_read_…`, `a_colour_exit_read_at_a_later_delay_…`, `the_far_stop_stands_from_the_fill_and_two_roads`; `rows/brake/tail.rs` `the_measured_way_is_its_table`, `a_flight_between_two_cells_takes_one_by_chance`, `the_worst_first`; `rows/earlier/tests.rs` `a_variant_is_read_and_set_beside_…`, `sticks_are_won_lost_and_priced_…`, `a_second_holds_the_sends_…`; `assembly/tests.rs` `a_variant_is_carried_from_the_days_before_its_own_…`; `bgrid/quote/tests.rs` `the_first_send_the_quote_passes_…`, `a_replayed_send_waits_a_flight_…`, `a_new_extreme_holds_the_resend_…`, `an_order_with_no_lot_fills_by_an_earlier_send_only`; `bgrid/tests.rs` `a_short_waits_above_and_a_long_below`, `the_take_stands_our_way_…`, `a_distance_with_no_cell_prints_dashes_…`, `two_cells_on_one_blow_…`, `a_step_is_fine_on_the_blow_own_day_only`, `a_touch_counts_the_takers_…` — each of a function or branch that left too.

**Tests brought back (third round, the verifier's RETURN of `46bb1c923`):** the only direct tests of `bgrid::quote::crosses` and `sends`, `rows::earlier::Variant::parse` / `check_cells` and `bgrid::load::cells` (now `the_cells_of_cell_stand_behind_live_s`), and one line each for `quote::filled` and `assembly::spans`. The check: `python -I tools/p42/tk1128/untested.py af3c070d5` (functions of `looks/`, `src/wickentry`, `src/wickwalk` a test of `af3c070d5` called and none calls now, live code still calling them; names and paths, no compile): one left, `rows/brake/tail.rs` `along` — its removed test read the order's table, which left; `lateness`, its only caller, is tested at the table's shares.

From the tag `archive/before-clean-2026-12-30` the same check lists 28: slices 1 - 3, 24 of them still reached through a caller; `retune::book::mix` is live and reached by no test, `hour::trades`, `recheck::load` and `Stored::first_from` have no live caller (the verifier's second reading; for the next slice).

**`--forward` and `--forward --widths` in the gate:** both missing input, no dead flag. `--forward`: the stored `walk.tsv` has no `s1_t_ms`; `tools/p42/tk1125/forward/all.sh:40` walks it itself. `--widths`: no February - July range was given; `tools/p42/tk1125/clean-2025/set-seen.sh:54` gives it. Both flags stay.

**Whoever merges second, this branch or `t3/tk1125-double-2025` (read at `d81d32a9d`):** (1) conflict in `looks/src/assembly/read.rs`, `reads`: keep the doubling's six lines (`faults_of` for `double-dump`), drop the `if a.delay_tail` block under them; (2) no conflict shown, but it does not compile: delete the `extras` and `refused` lines of `looks/src/assembly/rows/sticks/double/dump/tests.rs:77-78`. Then CI green on the merged head.

To merge into another branch that edits `assembly/read.rs` (`stick-wait`): keep its hunk, drop `delay_tail`, `tail::`, `held_only`, `refused` and `extras` (also in a new test's `Cell`); it also drops the `gone` field.

Gate of slice 4 (srv `/dev/shm/tk1128-gate/s4/`, `cmp.sh`, `gate.log`; B = `7dd6e1668`, one build 497 s): the 88 files 88, differ 0. New calls, before = the doubling's pinned `alpha-look-dump`: `--clean` on two ranges 7 + 7 files, `--size` 8, `--sticks double-days-months` 3 — differ 0, stdout the same. Not run for lack of stored inputs: `--forward` (no column `s1_t_ms`) and `--forward --widths` (no range from 2026-02); both readers fail with the same line.

**Tail of slice 4** (branch `t3/tk1128-clean-3`): out, with no live caller (by name across `src/`, `looks/`; a library function is called by no script) - `book::hour::trades` with `TradeRow`, `book::recheck::load` with `load_based` (its one test now calls `load_on_base`), `book::store::Stored::first_from`. `retune::book::mix` has its test. `bounce-grid --stage` has no default: every live call passes `crossed`.

**Round 5, the Rust rows** (branch `t3/tk1128-clean-3`). Out: the items no live or test code names, `hour::clocks` / `marks` / `MarkRow` / `e8_of`, the args of `book new-days` with its lock, `recheck::grant`, and the test-only items whose tests checked nothing live: the report side of `msgs` (`write_report`, `account_series`, `ratio_cols` …), `coinban::ban_blocks` / `read_q_days`, `book::read::quantile` / `ratio_usd` / `twin_exits`, `retune::risk::worst_day` / `without_worst_day` / `dd_episode_days` / `ret_at_dd`, `axes::control_cells` / `profile_cells` / `write_cells`, `cell::grid_gates`, `num::u32_from_f64` / `f32_from_f64`, each with its tests; 11 `bounce-grid` flags (the ten of the table and `draws`, unread too); `parquet`, `reqwest`, `serde_json`, `tokio` of `looks`.

Test-only items that stay, a test compares or drives live code with them:
- `walk::walk_centre*` - wrappers of the live `*_bm` walkers; the walk tests go through them.
- `engine::gen_counted`, `driver::phase_base` / `run_cell` / `memo_stats`, `run::run_phase` - how the engine tests drive live code.
- `position::position_walk` / `avg_exit` - wrapper of the live `position_walk_with`, and the mean it is checked against.
- `scan::build_cands`, `filter::filter_from_y`, `run::phase_arrays` / `phase_arrays_with`, `marks::finalise_before`, `mtm::mtm_add` - the "equals the plain one" references.
- `risk::compose` - checked against the live `label`.
- `axes::control_levels` - the fixture of the live `base_spec_ov` test.
- `run::parse_plain_base`, `cell::cell_spec` - the round trip of the live parsers.
- `coinban` writer (`coin_rows`, `table_text`, `parse_rules`, `DEFAULT_RULES`) - the round trip of the live `read_table`.
- `month::DEFAULT` / `ms0_f` - the expected values of the live `Month::parse` test.

**Round 5, the tools rows.** Out: scripts of the `archive/` directories and scripts calling a command that left, when they belong to the stick research, arbitrage or another experiment, no kept script (an index - README, report template - is no caller), live page, unit or workflow names them, and the file equals the tag's. Stayed of the 547 for the border: named by a kept script or code 95 (`tools/analyze/p17-g81-thresholds.py`, named by `registry/p17_scope.py`), breakout line in `tools/p42` 49 (`p42/archive/charts.py`), collector 12 (`tools/archive/chain-day.sh`), named by a live page 6 (`compute/archive/day-cells.sh`).

**Round 5, the data of TK-1125.** Out: nothing, so no `data-out.tsv`. All 463 non-md files over 100 KB (234 MB) of `kb/task/TK-1125/` are named: by file name 202, by their directory 254, by a glob 7 (markdown bold is not counted as a glob). If a directory mention did not count, 22 files (4.6 MB) would be named by nothing. A file of the tag comes back by `git show archive/before-clean-2026-12-30:<path> > <path>`.

**Round 5, totals** (from `3465115ce`):

| group | files gone | lines gone | MB gone |
|---|---|---|---|
| Rust (28 files edited, `Cargo.lock` with them) | 0 | 1 786 net | 0.07 |
| tools scripts | 385 | 25 132 | 1.57 |
| data of TK-1125 | 0 | 0 | 0 |

Two tests of kept archive scripts left: `kpi-newhigh.py`, `p07-h9r-h14.py`; both are in the tag. For the next Rust change (the verifier, `tk1128-verifier-2026-12-31-clean-3.md`): `bytes` in `looks/Cargo.toml` is unused too, and two comments there name a command that left; so do `src/wickwalk/position.rs:13` and `src/wickentry/book/warm.rs:724`.
