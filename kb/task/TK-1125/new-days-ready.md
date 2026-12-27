# The honest look as one command (TK-1125)

Owner words: «пока не надо делать форвард на другие месяцы. я еще почти не видел сделки мне надо провалидировать вообще то что у нас есть» · «у нас все быстро делается?» · «брат у нас конвенция скорости. все долэно быть на раст за исключением мелких скриптов который не влияют ни на что».

The rule, the words and the borders are `new-days-freeze.md` (its § 2a, the two struck rows of § 4 and stretch (b) from 26 December are of 26.12, before any new day is opened). By this work no day after 18 December and no day of February - July was read: archive and store FILE NAMES only. 19 - 25 December were opened on 26.12 by the owner's word «по вчера догрузи сделки глянем статку» (В-380), in another task.

## The command

`bash tools/p42/tk1125/new-days/run.sh <from> <to>` (from the repository, any branch).

1. The lock on dates (`lock.sh`, shown by `lock_test.sh`): inside 1 October - 18 December it passes. Outside, only the two whole stretches of § 1 (`2026-02-01 2026-07-31`, `2026-12-26 2027-04-05`), and only when `kb/task/TK-1125/new-days-open.md` on origin/master holds the exact line `OPEN <from> <to>`. `srv.sh` and the reader refuse other days by themselves (`open.ok`, `--opened`). Outside the seen days the warm-up is 90 minutes whatever `WARM_MIN` says.
2. Outside the seen days the gate of § 2 runs first (the same chain on the seen days); not 1 000.70 $ / 406 / 52.4 $ = stop. Books there are the warm ones only.
3. The chain and the counts of § 5, no $ joined; a count that stops, a NaN or a missing file leaves the days unread. The counts and the coin list are committed and pushed. Until then nobody opens `walk.summary`, `fills.tsv` or `walk.tsv` of a new range: they hold $.
4. The words of § 3 in their order, once (a second run refuses), pushed at once, also when a row after them dies; then the full set and the rows of § 4. Tables -> `kb/task/TK-1125/new-days-run/<from>_<to>/` (warm books on the seen days: `-warm`).

`BOOK=warm` runs the seen days the new days' way. Server side: `srv.sh` under `systemd-run`, `MemoryMax=20G`, the engine lock for the context lists and the engine pass. Once before the first run: `BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/newdays/alpha-wickentry`. The frozen engine and walk make the lots; this binary makes the warm books, the counts, the words and the mended walks.

## Inventory: § 2, § 3, § 5

| what | command that makes it | state before this task |
|---|---|---|
| coin lists, contexts, days | `alpha-wickentry blow-list` (frozen engine) | exists, any dates; the coin list was a file of November 2026 → now made from the archive's names for the range (`list/symbols.txt`) |
| price step of the day before | `thin-window/ctx_db.py` | seen blocks built in; `new-days/ctx_db.py` takes any |
| § 2 rule, engine pass | `retune run --stage dump-site`, engine `1ac79503` | exists, any dates; `thin-window/run.sh` had the dates built in |
| § 2 walk through the vendor's book | `book walk`, binary `4716ddab` | exists, any dates; books before 15 September 2026 have no snapshots → **missing** `book warm` (`src/wickentry/book/warm.rs`) |
| § 2 deposit, fine step, full set | `book flight --all-days` (`flight-run-db/all-deposit.tsv`) | **seen days only**: 1 Oct / 18 Dec / oct-nov-dec built into `flight.rs`, `all_coins.rs`, and it needs the list's run |
| § 3 word 1 | the same reader, column `usd`, `lo`, `hi` | **missing** for other dates |
| § 3 word 2 | `blow-money` / `open-int` readers hold the mark (deep = 100 000 $) | **missing**: `whoblow::LAST_OPEN_DAY` = 18 Dec, blocks of 79 days |
| § 3 word 3 | `book meta calm` holds the mark (`blew`) | **missing**: days built in |
| § 3 order and shut doors | none | **missing** |
| § 5 (1) gate | `flight --all-days` on the seen days | exists |
| § 5 (2) archive against the days the engine read | none | **missing** → `coverage.sh` + `read_share.py`; stops under 99 % or on a listed name with no day read |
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
| «Список» | the list's tables do not exist outside the seen days: the row is shut (§ 4 «if its tables exist») |
| size by the money behind the extreme (H-540) | a new reader (the seen one is hard-wired to the seen days) |
| the mark's state before the order (H-571) | mark rows of the new days fetched, `mark-gate` reader wired to dates |
| against the mark's wave, and with the stop of 2 pushes (H-549, O1) | mark rows fetched, its own walk; `mark-fade-trade.sh` wired to dates |
| the stick's end at a mark row (H-561) | `stick-end-turned/verifier-v*.rs` are one-off sources: a reader with dates |
| the fast stick that still stands (H-568) | `fast-stick-critic/fast.rs` likewise |
| a take of 2.5 % on live's clock (H-581) | `alpha-look exit-ahead` over raw-trade cuts of every order: days and paths wired, raw files fetched |
| the order's life, the share of fills in the last third by both tips; the $ without live's largest fall (§ 4 says what it is) | a reader over the orders (`life-flight.md`), dates wired |

Struck in § 4 for stretch (a): the lot held to 5 % of the $ (no depth and no seen number written) and the wall H-537 (it asks for that day's `exchangeInfo`, none that old is held).

## Holes and contradictions found (answered in § 2a of the frozen page)

1. § 2 «a contract without a day before is out that day» against the gate's own run: the step of 1 October (and of a coin's first day) is that day's own (`thin-window.md`, `ctx_db.py`). The launcher does what the gate did; on a new range the first day's step is its own.
2. § 3 does not say which lots words 2 and 3 are read on. The seen numbers (0.55 and 0.41 R, the critic's `critic-recheck/n1.py`) are of every fine-step lot, before the deposit; the launcher reads them so. Word 1 is the deposit's.
3. § 5 (5) names no sample and no seen share. The launcher's: at 1 s before every blow that filled, the last print of the second before against the book's best bid and ask; the seen share is the rehearsal's (`seen-outside.txt`). 36.66 % of prints outside the bid / ask on the seen days means the stop fires only above 73.3 %: the check is weak.
4. § 5 (3) «the blows of the engine»: every order row of cell 1504, filled or not, one a coin, side and print.
5. The engine's coin list `symbols-crypto.txt` is of November 2026: it lacks 44 contracts of February - July that died (TON, IP, DENT, COS, LRC among them), 3 190 contract-days; counted against it § 5 (2) reads 96.7 % and stops. Now the list is made from the archive's file names for the range, the dead ones included, with their rows in the listing table; § 5 (2) counts against the days the engine really read. On the seen days: 526 names, 41 075 contract-days, read share 1.00000, gate unmoved.
   The coverage step alone was run on `2026-02-01 2026-07-31` (file names only, no price): 573 names, 96 277 contract-days, 0 missing in the store, 44 names not in the listing table, each given its row (its first archive file), no stop. Until 26.12 that step died at the first of them (`head -1` closing a pipe under `pipefail`); no script of the launcher pipes into `head` or `grep -q` now.
   That the engine reads those 44 contracts' days on February - July was NOT counted: it cannot be without reading those days. It is left to the look, where § 5 (2) stops loudly under 99 % (all 44 are 3.3 %) and on any one listed name with no day read. Shown on seen days (1 - 3 November): a name new to the listing table and to the stored coin numbers (a copy of AGTUSDT's files) takes the next free number and gives the same days and blows.
6. § 4 «size by the money behind» and others are «read once, as written» and have no command: a yes on a stretch does not give them without new code.
7. § 2's gate of 1 000.70 $ charges a lot without a walked exit by the worst quarter of model-minus-walk over cell 1504 AND the list's cell 504 (`book flight` pooled every lot of its two runs). Cell 504 needs the list, which exists on the seen days only. So the launcher pools the stored 504 lots on the seen range, and on any other days charges from cell 1504 alone: on the seen days that reads 1 000.45 $ (-0.25 $; `short-of-extreme.md` met the same).
8. «Filled up to 1 s from the first print»: the clock starts at the print the engine sees the 5 % move at (`t_blow`), as the order's life does; not at the blow's first moving print (that reading gives +0.25 instead of +0.48).

## Rehearsal on the 79 seen days (measured)

`run.sh 2026-10-01 2026-12-18`, one command, commit d144809eb; tables in `new-days-run/2026-10-01_2026-12-18/` and `-warm/`. The warm side below is of db09cc398 (books and readers run again over the same engine lots); the usual gate read again by it: 1 000.7038 $ / 406.25 / 52.4083. Counts of § 5: read share 1.00000; blows raw 3 641 against 3 639 (0.055 %); lots without a walked exit 1.003 %; lots without a book 0.871 %; prints outside bid / ask 0.36660 (warm 0.36725, stop at 0.7332). All pass, both ways.

**Gate of § 2: 1 000.7038 $, 406.25 trades, drawdown 52.41 $ - to the cent.**

## The book without snapshots

February - July has changes only. `book warm` fetches the hours from 90 minutes before each asked moment, builds the asked windows in one replay and keeps only them; raw hours stay in memory, none on a disk. Bars named before the run: word 1 within 20 $, words 2 / 3 within 0.05 R, under 5 of 100 lots change the side of 100 000 $, the shares of § 5 pass. All met.

A change the vendor did not hear leaves a level that is gone, and the book is crossed. The first warm run (kept in git) had such books: word 2 +0.575 against +0.545, all of the move from 8 lots of two AGT blows (the verifier). Now, where the best bid of a warm book stands at or over the best ask, the one changed longer ago is dropped (§ 2a).

| the seen days | usual books | warm books |
|---|---|---|
| word 1, $ (band) | 1 000.70 (615 .. 1 444) | 1 000.67 (615 .. 1 444) |
| word 2, R (band); lots in / out | +0.545 (0.28 .. 0.79); 199 / 210 | +0.545 (0.28 .. 0.79); 199 / 210 |
| word 3, R (band) | +0.407 (0.07 .. 0.78) | +0.406 (0.07 .. 0.78) |
| live at the mended price, $ | 1 009.34 | 1 009.31 |
| 2 ms / P13 / order's life 1 s, $ | 1 519.36 / 998.97 / 936.62 | 1 530.76 / 998.94 / 936.59 |
| one clock (3404), $ | 954.39 | 954.36 |
| lots without a walked exit | 1.003 % | 1.003 % |

Lot by lot, usual against warm (`warm-diff`, `-warm/diff.tsv`): exit price apart, half / 90 / 99 of 100 / worst: 0 / 0 / 0.06 / 3.4 bps (fine step 0 / 0 / 0.07 / 2.4). $ in the book apart, within 2 %: half 0, 90 of 100 0, 99 of 100 0.2 %, worst 9 % (fine step: 0.4 %, 8 %). Lots that change the side of 100 000 $: none. No lot lost its book.

Breaks of the update numbers on the seen days (`-warm/warm.tsv`): 118 of 2 609 windows stand on a warm-up with one; 27 windows were crossed and mended (3 114 levels dropped). Of the lots, 4.6 % (every step; 33 of 413 a grid on the fine step) have the book before their blow on such a warm-up; their R less the rest -0.19 (-0.65 .. 0.38) on the fine step, +0.10 (-0.16 .. 0.36) on every: not told apart (`-warm/read/rows.tsv`). On February - July breaks are about twice as frequent (the verifier: 16 of 166 files against 8 of 168), so about twice that share is to be expected (a guess, not counted).

Against the vendor's full books (Tardis, from a snapshot; run before the mending, and none of the crossed moments is in these days), 1 - 10 November, 495 lots walked all three ways: exit price apart from the full book, half / 90 / 99 / worst: 0 / 0 / 2.2 / 4.4 bps for both ways; the side of 100 000 $ the same as the full book's on every lot for both; $ a grid 219.59 usual, 219.59 warm, 219.64 full. Neither is nearer: both equal the full book to that. Ten days of 54 coin-days: not a proof for every month.

## Against the pages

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
| «Three risk levers in one book» (stage `risk`, warm books): live / LS / LST $ at a fall | 955 at 52 / 923 at 32 / 912 at 32 | 949 / 915 / 905 (`risk-set.md`, stored books) | under 1 %; every contract apart, see below |

No stored number was found on a page for: the blocks of 13 days, without the best coin, $ taken 413 000, 50 000 / 200 000 $ in the book, first / repeated on rises alone. The mark-based and other rows of the second table above are not in the launcher.

## The risk row: «Three risk levers in one book» (stage `risk`, added 27.12 before any new day was fetched)

Owner: «я про новое. что снизит рисковую нагрузку». The row is in § 4 of the frozen page; `run.sh` reads it by itself after the words are pushed (warm books only; its death prints the words and ends non-zero).

**Alone, on a range whose read stage has run** (the look was run from master, without this stage), from a checkout of `t3/tk1125-risk-row`:

`ONLY=risk bash tools/p42/tk1125/new-days/run.sh 2026-02-01 2026-07-31`

It needs, on srv: the range's `run/`, `sn/`, `walk-news.tsv`, `warm-store/`, `list/` and `read/words.tsv` as the look leaves them; `/data/tk1125/newdays/alpha-wickentry`; the reader `/data/tk1125/risk-row/pool/alpha-look` (sha256 `9b7cc098…`: it charges an exit without a book from cell 1504, § 2a; the first February - July reading used `efe24df6…`, which charged from the cell's own lots; the new one is not yet read by a verifier; built by `BIN_NAME=alpha-look bash tools/p42/build-srv.sh <path>`); the tick store (the take's raw prints are the ones the engine pass read, nothing of them is fetched); the vendor's key. The lock on dates is the launcher's. It writes to `/data/tk1125/risk-row/<range>/`, touches no file of the look but `wall.tsv` (its wall times are appended), takes no engine lock, and commits `new-days-run/<range>/risk/` (`row.tsv`, `row-raw.tsv` = charged lots at the model's price, `falls.tsv`). LS is read before LST (`row.tsv`, column `answer`).

**Added wall (measured, 79 seen days, two runs): 7 - 11 min** (678 and 434 s: one-clock copy of the 1 s life 16 / 13, warm books 538 / 336, its walk 45 / 42, the reader 43; the second run gave `row.tsv` byte-equal). The warm books are the slow step: the size asks the book before each send, and 568 of 915 coin-hours had to be built again with that window (19.8 GB down); 347 were reused. February - July (model, by days): about 16 - 25 min, 45 GB down, 0.4 GB on `/data`.

**Seen days, warm against stored books** (the stored side equals `risk-set.md` to the cent: 949 / 915 / 905 $). Fine step: nothing apart by over 2 % ($, fall, mean of the five deepest, pluses over minuses, ratio to live's and its band ends). Every contract: the largest fall LS 68 -> 74 $ (+8 %), LST 80 -> 73 $ (-8 %), the mean of five 54 -> 55 and 47 -> 46. Cause: the $ behind the extreme as the warm books give it (a level not changed in the 90 min before is not in them), so other sizes on lots that lie on the fall. Shown by crossing the halves: stored lots with the warm size books give 74 / 73, the launcher's lots with the usual size books 68 / 80. Lot by lot not counted.

«The sell's arrival ms dead» is read as the frozen row says: the prints of that ms do not pay, later ones do (888 $ on the stored books). The critic's 865 $ dropped the whole take of a lot whose first take fell in that ms.

On a new range (the verifier's items, 27.12): `RISK_OUT` and `RISK_BIN` are ignored (one folder, so «read once» holds) and the reader's sha256 must be the one of the frozen page; before the reader every day of every lot's life up to `<to>` must have its tick file, the count is in `ticks.tsv`, not 0 = stop. Proven on 29 - 31 October taken as a new range: env ignored, second start refused, another reader stopped, a tape without 30 October stopped; LST 42.86 $ as the verifier's run.

In the column `months` of a new range a month after the last one («2026-08» for February - July) is the evening of the last day after 20:00 UTC; § 2a counts it to the last month.

Rehearsed on the seen days: the stage alone (tables `new-days-run/2026-10-01_2026-12-18-warm/risk/`), and a made-up failure (`RISK_BIN=/nonexistent`): the words printed, «the risk row of § 4 died», exit 1. The existing `risk-set --stage read` by the new binary: every table byte-equal.

## What a yes costs

Measured on the 79 days, s. Usual books (scratch emptied first): coverage 151, lists 107, engine 220 (four grids, four cells), walk 201, books 3, counts 87, read 25, mended 77, one clock 97 (16 min). Warm books (first build): coverage 289, lists 103, engine 222, warm books 424 (1 106 coin-hours, 2 450 raw hours, 32 GB down, 133 MB kept), walk 51, books 1, counts 86, read 23, mended 72, one clock 91 (23 min). Peak memory of the warm build 7.4 GB.

| | 181 days, Feb - Jul (model) | 101 days, 26 Dec - 5 Apr (model) |
|---|---|---|
| wall, gate on the seen days included | about 1 h | about 45 min, after the store is extended |
| download (streamed, nothing raw on a disk) | about 74 GB | about 41 GB |
| books kept on `/data` | about 0.3 GB | about 0.2 GB |
| contract-days missing in the tick store, by file name | 0 of 96 277 (measured), 3 190 of them of 44 dead contracts | those days do not exist yet |

The models scale the measured warm run by days and assume none of the new hours is in the book store. `/` had 6.2 GB free. `/box` makes no links (the overlay of the usual way fails there); the warm way needs none. Stretch (b) also needs the tick store filled from the archive (not part of this command) and cannot start before 6 April 2027.
