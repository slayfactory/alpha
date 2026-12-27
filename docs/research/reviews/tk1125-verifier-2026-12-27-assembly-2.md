# TK-1125 verifier, H-616: the assembly, second look (`t3/tk1125-assembly` @ d39ea9f8c) - RETURN for the bounce grid alone

Only the change since 8709b8a9d, against origin/master 90fe9615d. First look: `tk1125-verifier-2026-12-27-assembly.md`.

Scope vs owner words: «делай валидацию всего что есть потому что это выглядит супер подозрительно» - the assembly's own three gaps are closed; the bounce grid it carries is not.
Speed first: n/a - git, CI and one short read of stored logs on srv; no engine run, no lock.

## Why it goes back

The branch carries `t3/tk1125-bounce-grid` @ abe5d481b (its reader differs by one line, `pub(crate) mod rows;`), returned today: `tk1125-verifier-2026-12-27-bounce-grid.md`. Way out: land the repaired bounce grid, merge master here, CI green on the new head. The assembly takes only `band` from that reader, so none of its $ move by it. **Nothing of its own holds it back.**

## The three gaps of the first look

1. The older bounce-grid page: replaced by abe5d481b, the critic's eight texts in.
2. Tests, judged by reading (no `cargo` on this PC); CI runs them green.

   | rule | what makes the test fail |
   |---|---|
   | the limit at the stop | a wait other than 100 ms (1 304 would fill), no flight before it (1 203 would fill), another moment of the walk's sale than 100 + 2 x 4 ms |
   | the book at the send less 1 ms | the arrival, or the send itself, instead of 1 999 |
   | the still window | the stick's own minute let in (0.30 instead of 0.01), a window one minute longer |
   | the 1 s life | 1 001 ms kept |
   | the line outside the risk set | its lot sized, given a part or dropped by the 1 s life; the row that puts it under the risk set is held too |

3. A missing crossing: `--gaps` and the reading stop on it, `counts.tsv` has the column.

## The executor's three deviations

- **(a) With `--no-crossing-ok` the gap is still 0: accepted.** Nobody gets it without asking, the help and the error say it. A real 0 looks the same (33 and 20 rows of live's cell), so a pass made with the flag must quote its count.
- **(b) `PATH` holds our own numbers: accepted.** They equal the stored logs (`read.log`, `read-am.log`) in all eight places. Six equal the critic's own rounded numbers. The two others (3 436.9 / 48.3 and 3 489.5 / 47.1) differ from the critic's 3 307 and 3 360 by the 37 coins without minute bars; the step from A2 to AM is 53 $ in both counts. It is a gate against a change of the code, not a second proof of the numbers.
- **(c) Tests proven by reading: the reading holds**, table above.

## Small, not reasons

- `assembly.md:7`, card `:25`: near on October - December loses 22 % by the quote (1 033 to 801), live 21 %.
- No test: the limit filled in part, the stop crossed before the news of the fill (`trigger`), the new stop in `gaps.rs`.
- How many stops had no crossing in the stored pass is in no log; the next pass will say. The page should say «not counted», not only that the table is older than the column.

## What holds

GC and Quality success on d39ea9f8c. `kb.py check`: 0 errors. No conflict with master or with abe5d481b. No line of master's or the bounce grid's card lost. `src/` is master's. The post-only line is on the page's first screen and in the card; the exit-split record's branch is named and exists.

RETURN t3/tk1125-assembly d39ea9f8c9cd2d22538400d927e021bd03053f69
