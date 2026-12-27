# TK-1125 verifier, H-616: the assembly of the levers (version 4 on the site)

`t3/tk1125-assembly` @ 8709b8a9dc331502ccc6d50daf18eceb2db38154, page `kb/task/TK-1125/assembly.md`, reader `looks/src/assembly/`, against origin/master 6855b734f.

**Verdict: RETURN. The page's numbers and its twelve texts are right; three things around them are not ready to land.** No $ of A3 is moved by any of them, as far as I can see.

Scope vs owner words: «делай валидацию всего что есть потому что это выглядит супер подозрительно» asks that what lands can be trusted; the branch also lands an older bounce-grid page whose critic's FIX is open.
Speed first: git, stored tables and three short reads of stored logs and gap files on srv (under 1 min each); no engine run, no lock.

## What must change

1. **The branch carries the bounce-grid page and reader from before their critic.**
   - It merged `t3/tk1125-bounce-grid` at f07f4a730. The critic's record (FIX, 8 texts) and the repairs came later on that branch; its head 66ade9ccc is green in GC and Quality.
   - `bounce-grid.md:46` still says 86 exact touches (73 after the repair), without the row «if a touch filled live». The first screen gives +954 $ without the quote rule.
   - `looks/src/bgrid/rows.rs`, `arrivals`: the key is grid, coin, side and fill time, without the cell, so another cell's order can answer. This is the critic's text 4; it is repaired on the source branch.
   - `assembly.md` cites `bounce-grid.md` @ 36f3b7b20 for +910 [677 .. 1 164] and +326. That commit is not in this branch, and neither number is on the page that would land beside it.
   - The assembly takes only `band` from that reader, so its own numbers do not depend on the bug.
   - Way out: land `t3/tk1125-bounce-grid` first with its own verifier, then bring master in here. That head adds about 4 200 lines (`touch.rs`, `quote.rs`), which nobody has verified.
2. **No test holds the assembly's own rules.** `looks/src/assembly/` has 1 241 lines and no test.

   | rule | a test that fails without it |
   |---|---|
   | the take stands from fill + 2 flights, a print a full step beyond | yes, `riskset/tests.rs` |
   | the limit at the stop: from the trigger + flight, 100 ms, then the market (`read.rs`, `stop_limit`) | none, here or in `fastturn/slip` |
   | the book read at the send less 1 ms (`riskset/books.rs`, `Ask::of`) | none |
   | the still window ends before the stick's minute (`longline/still.rs`, `windows`) | none |
   | the 1 s life, the line outside the risk set (`rows.rs`, `prepare`) | none |

   `path_gate` prints the critic's numbers beside ours and never stops the run.
3. **A missing print is replaced without a word in the stored tables.**
   - `gaps.rs:119` writes a gap of 0 when no crossing is found; the count goes to stdout alone.
   - `read.rs`, `stop_limit`, first two returns: a stopped lot without a crossing keeps the stored exit and is counted nowhere.
   - It does not look as if it fired. Gap 0 stands on 33 of 5 983 stops of live's cell February - July, where the earlier replay found a crossing for every stop, and on 33 of 6 105 of the near cell; October - December 20 of 2 724 and 20 of 2 748.
   - Ask for a `no_crossing` column in `counts.tsv`, or stop the run when it is not 0.

## A text to add, not a reason

The line on the old post-only rule is missing on the page and in the card. The fill table even says «the exchange refuses it» of a send judged by the last print. Proposed for the first screen of both:

> All $ here stand on the engine's old post-only rule: it refuses a send by the last print, an exchange by the quote (H-621 repairs it). On the bounce-grid page live and the near limit each earn about 8 % less on February - July and 21 % less on October - December when judged by the quote; the assembly is not recounted.

Two smaller ones:

- The rows at x 1.5 and x 2 keep the limit's filled share and the market exit's price of the x 1 size (`rows.rs`, `dealt`); say so beside the table.
- `reviews/tk1125-critic-2026-12-27-exit-split.md`, cited for the gate of AM, is neither here nor on master.

## What holds

- **The twelve texts: all in, as asked.** Each number in them equals the critic's record.
- **The tables:** 784 numbers of the page's row tables compared with `assembly/rows.tsv`, 0 differ. By eye: the size table, months, SIRENUSDT, 16 ms, the refused sends and the bands of AM on A4, S1 and S2. The band of A3 less live is the critic's own draw; `bands.tsv` has [1 814 .. 2 794] and [132 .. 751].
- **Look-ahead, by reading: none.** Book at the send less 1 ms; still window over whole minutes before the blow's minute; take from fill + 8 ms at 4 ms of flight; the limit from the trigger + flight, the market order 100 ms later and one flight on its way.
- **The part at 2.5 % is a half in A3**, two thirds for a short in AM only; the brief says «the third».
- **Other missing input is said:** `unwalked` 0 on all 20 cells, `no_step` 0 in the log, lots without a book counted (`no_behind`) and named on the page.
- **Merge with master 6855b734f** has no conflict. GC and Quality are green on the head. `kb.py check`: 0 errors, 5 old plan-date warnings.

Not checked: the $ by an own count (the critic's), the tests by removing a rule, `bgrid/near.rs` line by line, `chron.py check`.

RETURN t3/tk1125-assembly 8709b8a9dc331502ccc6d50daf18eceb2db38154
