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

In the launcher: the owner's full set, fine step and every contract (`read/full.tsv`); $ taken 413 000 and more; 50 000 / 100 000 / 200 000 $ in the book; first / repeated, rises alone and both; model price; without the coin that adds most; the worst of three prices; blocks of 13 days; months above zero; mean R (`read/rows.tsv`); 2 ms in and out (cell 9402), P13 (9413), the order's life 1 s (9430), each with its paired $ against live (`read/pairs.tsv`) - three keys of the same engine pass; one clock (`one-clock/`, `stop-news` 3404 and its own walk, paired against live at the same exit prices); the volume ceiling and «filled up to 1 s from the first print» on the one clock (`one-clock/rows.tsv`).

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
3. § 5 (5) names no sample and no seen share. The launcher's: at 1 s before every blow that filled, the last print of the second before against the book's best bid and ask; the seen share is the rehearsal's (`seen-outside.txt`).
4. § 5 (3) «the blows of the engine»: every order row of cell 1504, filled or not, one a coin, side and print.
5. § 5 (2) is counted against the archive; the engine's coin list `symbols-crypto.txt` is of November 2026. A contract listed later stands in `missing.tsv` only if the store lacks its files; if the store has them and the list does not, it is silently out. Refresh the list before stretch (b).
6. § 4 «size by the money behind» and others are «read once, as written» and have no command: a yes on a stretch does not give them without new code.
