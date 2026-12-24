# H-544 / H-545, part A: the coordinator's brief, saved for a fresh executor (24.12.2026)

State: branch `t3/tk1125-mark-event` = `origin/t3/tk1125-behind` (73f25e832 is in it) with `origin/master` merged in. No code written, nothing run, no number seen. Pushed by an executor whose thread was over the 265k context limit.

The brief, both messages as sent:

```
Child: executor
Type: run
Owner words: «так. доделываем марк и прогоняем все необходимые гипотезы» · «ивент дривен марк даже гипотеза похож на взлом?» · «сначала мвп собирай»
Split: none — 1 part, one reader over one set of rows
Speed: base 54 s (measured) the critic's pass over the tape and the liquidations of the same days, 36 s his pass over the mark rows; lever: one pass per coin-day, tape read only around the rows needed, coins in parallel
Thesis: the mark's printed row calls a wave of liquidations 50 - 250 ms after the whole second; a row foretold from the one before lets us act before it. If false, the price has already gone before the wave.
Drops: kb/task/TK-1125/mark-event-draft.md § Drop basis

Task, PART A ONLY (blind): a new reader `alpha-look markevent` in `looks/` for the page `kb/task/TK-1125/mark-event-draft.md` (H-544, H-545). The critic is passing the page now; small changes to test 2 may come, so keep the groups and the control easy to change. No mean, no $, no R of test 1, 2 or 3 is printed or looked at before I send the registered page. The spread of the zero is allowed (it is on the page).
Read first: the page, and the critic's code and outputs in `kb/task/TK-1125/own-mark/critic/` (`told.rs` = the definition of a foretold row, keep it to the letter; `phase.rs`, `capliq.rs` = how he reads the tape, the stamps and the liquidations).
Data on srv, all stored, nothing to fetch: mark rows `/dev/shm/tk1125-mark/<SYM>.mk` (24 bytes: stamp ms, mark, index) and `.hours`; tick store `/data/p42-tk599/tick-store`; blows `who-blow/marks25.tsv`; the live lots of cell 3404 in `/data/tk1125/one-clock/` (say where the lots of every contract of that cell stand; if they are not stored, take 1504's and say so); delisting notices as H-537 read them.
1. The reader with the three tests built in and the results behind a flag that is off.
2. Gate: his table to the row before the delisting cut: 2 893 rows, 2 049 first of a run, 235 coins, 664 coin-days, 900 / 1 281 / 712 by size, 81.2 % the right way.
3. The page's «Before any money», items 1 - 3: counts of rows, coins, coin-days in every group of tests 1 - 3 and in the zero; $ of our side's prints in the 50 ms after our arrival (p10, p50, p90) and the best levels where books are held; the spread of the zero and the smallest mean each test can see in 80 of 100.
4. Three foretold rows of your own choice by hand on raw prints and raw mark rows: stamps, foretold and printed move, our send, arrival, the first print of our side after it, the way out (times and prices only, no result).
Rules: Rust only; build on Sofia or by the crate's own fast way (27 s); srv `/` has 14 GB free, write tables only (a few MB) under `/data/tk1125/mark-event/`; no engine run; push at once, do not wait for CI. Card item 35 in `kb/task/TK-1125.md` («blind counts, money not opened»), tables in `kb/task/TK-1125/mark-event/`.
Final report at most 5 lines: status · the gate and the smallest mean each test can see · branch + full SHA · card · deviations.
```

The second message:

```
New order of the owner: «оч сильно изучи марк. поверхностные выводы ложно положителные ложноотрицательные не нужны. нужно прям исследование». For your part A: nothing is dropped, two additions. (1) Every table is made with a filter of days given on the command line (a list of dates), so that a half of the days can stay closed: until I send the cut, print counts for all days but never a result. (2) The reader keeps one row per event in a table (coin, stamp, last / printed / foretold move, index move, gap futures less index at the stamp, price move of the last 1 s and 10 s, seconds since the first 1 % and 5 % of the blow, run number, the arrival, first print of our side after it, prices at + 0, 50, 100, 150, 200, 250, 300, 500, 1 000 ms after the next stamp and + 5, 10, 60 s) written to srv only and not looked at beyond counts and the hand check: later questions are answered from this table and not by a new pass. Same report form.
```

Pointers for the build: `looks/src/main.rs` (one `mod`, one variant, one arm; `looks/src/behind/` is a neighbour that reads the tape), `docs/COMMANDS.md` «A new study reader», `BIN_NAME=alpha-look bash tools/p42/build-srv.sh <BIN_OUT on srv> build`.
