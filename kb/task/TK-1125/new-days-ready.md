# The honest look as one command (TK-1125)

Owner words: «пока не надо делать форвард на другие месяцы. я еще почти не видел сделки мне надо провалидировать вообще то что у нас есть» · «у нас все быстро делается?» · «брат у нас конвенция скорости. все долэно быть на раст за исключением мелких скриптов который не влияют ни на что».

The rule, the words and the borders are `new-days-freeze.md`; nothing in them is changed here. No day after 18 December and no day of February - July was read: archive and store FILE NAMES only.

## The command

`bash tools/p42/tk1125/new-days/run.sh <from> <to>` (from the repository, any branch).

1. The lock on dates (`lock.sh`): inside 1 October - 18 December it passes; any other date is refused unless `kb/task/TK-1125/new-days-open.md` on origin/master holds the owner's words («…») and the same two dates. Shown by `lock_test.sh`.
2. Outside the seen days the gate of § 2 runs first (the same chain on the seen days); not 1 000.70 $ / 406 / 52.4 $ = stop.
3. The chain and the counts of § 5, no $ joined; a count that stops leaves the days unread. The counts are committed and pushed.
4. The words of § 3 in their order, the full set, the rows of § 4. Tables -> `kb/task/TK-1125/new-days-run/<from>_<to>/`.

Server side: `srv.sh` under `systemd-run`, `MemoryMax=20G`, the engine lock for the context lists and the engine pass. Once before the first run: `BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/newdays/alpha-wickentry`.

## Inventory: § 2, § 3, § 5

| what | command that makes it | state before this task |
|---|---|---|
| coin lists, contexts, days | `alpha-wickentry blow-list` (frozen engine) | exists, any dates |
| price step of the day before | `thin-window/ctx_db.py` | seen blocks built in; `new-days/ctx_db.py` takes any |
| § 2 rule, engine pass | `retune run --stage dump-site`, engine `1ac79503` | exists, any dates; `thin-window/run.sh` had the dates built in |
| § 2 walk through the vendor's book | `book walk`, binary `4716ddab` | exists, any dates |
| § 2 deposit, fine step, full set | `book flight --all-days` (`flight-run-db/all-deposit.tsv`) | **seen days only**: 1 Oct / 18 Dec / oct-nov-dec built into `flight.rs`, `all_coins.rs`, and it needs the list's run |
| § 3 word 1 | the same reader, column `usd`, `lo`, `hi` | **missing** for other dates |
| § 3 word 2 | `blow-money` / `open-int` readers hold the mark (deep = 100 000 $) | **missing**: `whoblow::LAST_OPEN_DAY` = 18 Dec, blocks of 79 days |
| § 3 word 3 | `book meta calm` holds the mark (`blew`) | **missing**: days built in |
| § 3 order and shut doors | none | **missing** |
| § 5 (1) gate | `flight --all-days` on the seen days | exists |
| § 5 (2) archive against store | none | **missing** → `coverage.sh` (file names) |
| § 5 (3) blows raw against engine | `blowlist::Detector`, no command for it | **missing** → `--stage counts` |
| § 5 (4) lots without a walked exit | `walk.summary` | exists |
| § 5 (5) prints outside the vendor's bid / ask | none, and no seen share was stored | **missing** → `--stage counts` |
| § 5 (15 %) lots without a book before the blow | `book quotes` answers, no count | **missing** → `--stage counts` |

So the words had no command for new days. One new reader, `alpha-wickentry book new-days --from --to` (`src/wickentry/book/newdays.rs`), makes them from the stored lots. It takes lots, prices, the charge of an exit without a book and the deposit from `book recheck`, the blow detector from `blow-list`, the book and the money of a blow from `blow-money`, the repeated-blow mark from `book meta calm`. It is a new reader file, not a new computation of a lot.

## Inventory: the rows of § 4

In the launcher: the owner's full set, fine step and every contract (`read/full.tsv`); $ taken 413 000 and more; 50 000 / 100 000 / 200 000 $ in the book; first / repeated, rises alone and both; model price; without the coin that adds most; the worst of three prices; blocks of 13 days; months above zero; mean R (`read/rows.tsv`); 2 ms in and out (cell 9402), P13 (9413), the order's life 1 s (9430), each with its paired $ against live (`read/pairs.tsv`) - three keys of the same engine pass; one clock (`one-clock/`, `stop-news` 3404 and its own walk, paired against live at the same exit prices); the volume ceiling (over 850 M$, under 70 M$, 70 - 850 alone) and «filled up to 1 s from the first print» (fine step, every contract, off the fine step) on the one clock (`one-clock/rows.tsv`). The rows added on 24.12 take the mended book price (`mended/`: the order's life of 1 s is read there).

Not in the launcher:

| row | what it needs |
|---|---|
| the lot held to 5 % of the $ in the book | a reader that resizes lots by the stored book; none takes dates |
| «Список» | the list's tables do not exist outside the seen days: the row is shut (§ 4 «if its tables exist») |
| wall on the fine step (H-537) | `beforewall/run.sh` exists; mark rows and `exchangeInfo` of each new day fetched, its paths and dates (`--first/--last`) wired |
| size by the money behind the extreme (H-540) | a new reader (the seen one is hard-wired to the seen days) |
| the mark's state before the order (H-571) | mark rows of the new days fetched, `mark-gate` reader wired to dates |
| against the mark's wave, and with the stop of 2 pushes (H-549, O1) | mark rows fetched, its own walk; `mark-fade-trade.sh` wired to dates |
| the stick's end at a mark row (H-561) | `stick-end-turned/verifier-v*.rs` are one-off sources: a reader with dates |
| the fast stick that still stands (H-568) | `fast-stick-critic/fast.rs` likewise |
| a take of 2.5 % on live's clock (H-581) | `alpha-look exit-ahead` over raw-trade cuts of every order: days and paths wired, raw files fetched |
| the order's life, the share of fills in the last third by both tips; the $ without live's largest fall | a reader over the orders (`life-flight.md`), dates wired |

## Holes and contradictions found (the frozen page is not changed)

1. § 2 «a contract without a day before is out that day» against the gate's own run: the step of 1 October (and of a coin's first day) is that day's own (`thin-window.md`, `ctx_db.py`). The launcher does what the gate did; on a new range the first day's step is its own.
2. § 3 does not say which lots words 2 and 3 are read on. The seen numbers (0.55 and 0.41 R, the critic's `critic-recheck/n1.py`) are of every fine-step lot, before the deposit; the launcher reads them so. Word 1 is the deposit's.
3. § 5 (5) names no sample and no seen share. The launcher's: at 1 s before every blow that filled, the last print of the second before against the book's best bid and ask; the seen share is the rehearsal's (`seen-outside.txt`). 36.66 % of prints outside the bid / ask on the seen days means the stop fires only above 73.3 %: the check is weak.
4. § 5 (3) «the blows of the engine»: every order row of cell 1504, filled or not, one a coin, side and print.
5. § 5 (2) is counted against the archive; the engine's coin list `symbols-crypto.txt` is of November 2026. A contract listed later stands in `missing.tsv` only if the store lacks its files; if the store has them and the list does not, it is silently out. Refresh the list before stretch (b).
6. § 4 «size by the money behind» and others are «read once, as written» and have no command: a yes on a stretch does not give them without new code.
7. § 2's gate of 1 000.70 $ charges a lot without a walked exit by the worst quarter of model-minus-walk over cell 1504 AND the list's cell 504 (`book flight` pooled every lot of its two runs). Cell 504 needs the list, which exists on the seen days only. So the launcher pools the stored 504 lots on the seen range, and on any other days charges from cell 1504 alone: on the seen days that reads 1 000.45 $ (-0.25 $; `short-of-extreme.md` met the same).
8. «Filled up to 1 s from the first print»: the clock starts at the print the engine sees the 5 % move at (`t_blow`), as the order's life does; not at the blow's first moving print (that reading gives +0.25 instead of +0.48).

## Rehearsal on the 79 seen days (measured)

`run.sh 2026-10-01 2026-12-18`, one command, commit 025ffc9a4; tables in `new-days-run/2026-10-01_2026-12-18/`. Counts of § 5: coverage 1.00000; blows raw 3 641 against 3 639 (0.055 %); lots without a walked exit 1.003 %; lots without a book 0.871 %; prints outside bid / ask 0.36660. All pass.

**Gate of § 2: 1 000.7038 $, 406.25 trades, drawdown 52.41 $ - to the cent.**

Fine step unless said. «Page» = the number its own page holds.

| row | launcher | page | difference |
|---|---|---|---|
| $ on the deposit, months, long / short | 1 000.70 (band 615 .. 1 444); 615 / 277 / 108; 545 / 456 | 1 000.70; 615 / 277 / 108; 545 / 456 (`thin-window.md`) | none |
| Sharpe, worst trade, every contract | 10.53; -17.53; 1 334.50 | 10.53; -17.53; 1 334.49 (`other-exchange.md`) | rounding |
| word 2, R | +0.545 (0.28 .. 0.79) | +0.55 (`critic-recheck`) | rounding |
| word 3, R | +0.407 (0.07 .. 0.78) | +0.41 | rounding |
| model price; worst of three | 1 296.59; 799.93 | 1 296.59; 799.93 (`all-deposit.tsv`) | none |
| live at the mended price | 1 009.34, fall 52.4 | 1 009, 52 | none |
| one clock (3404) | 954.39, fall 52.4 | 954, 52 (`reject-news.md`) | none; `one-clock/words.tsv` says 954.86 (no-book charge from 3404's own lots) |
| 2 ms (9402), $ and less live, fine / every | 1 519.32; +519 (112 .. 964) / +1 219 (781 .. 1 687) | 1 519; +518 (112 .. 964) / +1 219 (781 .. 1 687) (`delay-curve.md`) | +1 $ rounding |
| P13 (9413), fine: $, fall, less live; every | 990.37, 57.1, -10 (-121 .. 153); -269 (-622 .. 18) | 990, 57, -10 (-118 .. 143); -270 (-613 .. 15) (`critic-recheck/n1.txt`) | bands: blocks counted from another first day |
| order's life 1 s (9430), mended | 936.62, fall 34.6, 286 trades | 937, 35, 286 (`order-life.md`) | rounding |
| early fills less later, one clock, fine | +0.48 (0.18 .. 0.79), 290 / 123 lots | +0.51 (0.21 .. 0.84), 290 / 126 | the page is one grid (H-574's verifier, grid 0), the launcher the mean of four |
| the same off the fine step | +0.23 (-0.07 .. 0.44) | +0.21 (-0.03 .. 0.44) | same cause |
| over 850 M$ | 27 lots, -46.45 (-134 .. 41) | 27, -46 (-138 .. 43) | band: block origin |
| under 70 M$ | 102 lots, +305.92 | 102, +306 | none |
| 70 - 850 M$ alone | 278 lots, 686 | 278, 685 | +1 $ rounding |

No stored number was found on a page for: the blocks of 13 days, without the best coin, $ taken 413 000, 50 000 / 200 000 $ in the book, first / repeated on rises alone. The mark-based and other rows of the second table above are not in the launcher.

## What a yes costs

Measured on the 79 days (second rehearsal, books already fetched), s: coverage 151, lists 101, engine 218 (four grids, four cells), walk 60, books 2, counts 84, read 26, mended 76, one clock 97 = 815 s (14 min). First fetch: walk 217 s, books 162 s for 700 coin-hours. Engine: 53 - 58 s a grid for 4 cells against the base 85 s for 12.

| | 181 days, Feb - Jul (model) | 108 days, 19 Dec - 5 Apr (model) |
|---|---|---|
| wall, gate on the seen days included | about 1 h | about 40 min, after the store is extended |
| books to fetch (stored; downloaded) | about 17 GB; 41 GB | about 10 GB; 25 GB |
| contract-days missing in the tick store, by file name | 0 of 96 277 (measured) | 19 - 25 Dec: 3 605 of 3 605 (measured); later days do not exist yet |

The 79 days asked for 1 099 coin-hours of books (6.9 MB stored each); the models scale by days and assume none of the new hours is in the book store. `/` has about 7 GB free and `/dev/shm` 1.9 GB (shared, 95 % full): neither holds 10 - 17 GB, so the run needs `SCRATCH=` on the Storage Box mount (`/box`, not tried with the book readers). Stretch (b) also needs the tick store filled from the archive (not part of this command) and a fresh `symbols-crypto.txt`, and cannot start before 6 April 2027.

The rehearsal left its scratch `/dev/shm/tk1125-newdays` (2.4 GB of fetched books) in place.
