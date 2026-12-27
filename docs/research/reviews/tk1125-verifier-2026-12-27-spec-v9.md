# TK-1125 verifier: spec v9 (`t3/tk1125-spec-v9` @ 68543911084a537483c4dcac53cd78f90fdef355) - RETURN for four rules and three table rows

Scope vs owner words: «чек спеки. калибровка» - the page is the right work and most of it holds; four sentences do not give the engine's trade.
Speed first: n/a - code read by `git show`, short nice reads of stored tables on srv; no engine run, no lock.

`E:` / `L:` as in the spec (d39ea9f8c). Text only: no engine line has to change.

## Rules that give another trade: the line to write

1. **11.4, when the colour exit leaves.** The page: «Sent when the first print of a later bar proves the close, 4 ms of flight». The code counts the flight from the **bar's end by the clock**, not from the proving print (`E:macd.rs:420 end_of`, `E:riskexit.rs:581 signal_at`). The second engine does the same (`sim.rs`: `market(bar close + flight)`), and its exit ms equal the stored ones. How many exits the page's reading moves: not counted.
   Write: «Sent at the bar's end by the clock. It takes the first print of the exit's side at or after bar end + 4 ms; that may be the very print that proves the bar over. The order's life (12.1) also ends at the bar's end, + 4 ms.»
2. **9.5, which price decides that the stored sale stands.** `L:assembly/read.rs:190` compares the walk's `p_out`: the engine's **print** at trigger + 4 (or fill + 8) **less two steps**, not the book's price. By 11.4 a reader takes the book's. The two disagree on **398 of 2 184** listed stops (February - July) and **155 of 753** (October - December), cell 7101, four grids.
   Write: «If the print this sale takes, made two price steps worse, is at the level or better, the stored sale stands (the book's price is not asked).»
3. **9.4, the price of a stop's market order is missing.** It is priced as a colour exit is, by the book (`E:book/recheck.rs:price`, line 570, every exit alike). The page gives only its time. By the second engine's record this is 243 and 197 $ of version 4.
   Write at the end of 9.4: «Its price: 11.4.»
4. **12.2, the first start of the life.** When the extreme is older than the blow (3.1), the life starts at the **blow's print**, not at the extreme's (`E:blow.rs:1101`, `anchor: i`; restarted only by an extreme after the blow, line 1258). After a refusal it does start at the extreme's print. Rare, not counted.
   Write: «It starts at the blow's print; every new extreme after the blow starts it again.»

Beside, 11.4 «without a book» needs three numbers a stranger cannot guess: a book older than **2 000 ms** is none (`E:book/walk.rs:24, 612`); the volume bands are **5 / 20 / 70 / 850 M$** of the day before (`E:book/recheck.rs:68`); the gaps are those of cell **1504**, every contract, whatever version is priced (`L:fastturn/load.rs:19`). 535 of 12 445 exits of cell 3404 on February - July have no walked price.

## The BABYUSDT fill: the answer

**It touches no number of versions 1 - 4 at 4 ms.** Fill 0.01369, step 0.00001 = 0.073 % of the price: not listed. It is a short, and the still line takes longs only. Cells 3404 and 7101 alike.

**At 8 ms it does, and the other way.** The same ban (coin, short, 1 500 ms) catches the 8 ms fill of that stick: 0.32 (7108: 0.31984), where the step is 0.003 % and the lot **is** listed. That lot is a **plus of 94.7 $** a grid, walked. So the 8 ms rows are lower by it: `flight-feb-jul.md` has 1 505 $ with it and 1 411 $ without.

«Optimistic» is wrong in both cases. Write the row: «no number at 4 ms (a coarse short); at 8 ms a listed lot of +95 $ is out: harsh».
In 0.3 add: «not listed at 4 ms, so versions 1 and 4 do not feel it».

## Known only afterwards, what is missing

- `LYNUSDT` out of every list (0.2) was also decided after its trades were seen (`В-356`, thin volume). Add the row; direction not counted here.
- 0.1: **30 September is read** for the lots of 1 October (`L:assembly/read.rs:374`, floor = first day - 1), as 31 January would be without its own floor. No lot of version 4 on grid 0 rests on it: no still long fills before 04:00 UTC that day. Say it, the August - September pass opens that day.
- The other rows: direction right.

## Ours, not the exchange's

- **«5 $ at the stop, fees in: his» gives him more than he said.** `В-368`: «чтобы например мы тратили при этом стопе 1 или 2%». The 1 % and the fees inside it are ours; no word of his for either was found in `kb/decision` or the task card. Write: «1 or 2 % of the deposit his, as an example (В-368); the 1 % and the fees in it ours».
- `LYNUSDT` has no row: his (`В-356`).
- The other quotes stand word for word in their cards or pages; the 500 $, 4 ms and fees are his (`В-364`, `В-372`, `В-269`).

## What holds

- Read against the named functions and equal: 0.2 - 0.4, 1.1 - 1.6, 2, 3, 4, 5, 6.1 - 6.5, 7, 8, 9.1 - 9.3, 10, 11.1 - 11.3, 12.1, 12.3, 13. 6.3 against a6524e963.
- R4 is real: 1e-9 in `stop_limit`, 1e-12 in `stop_hit`.
- **The second engine's record equals its files.** All four md5 as written. The lots joined again by my own script: 3 339 of 3 369, 1 388 of 1 395, 3 091 of 3 116, 1 320 of 1 328, the same $ within 1. Section 4's rows of mine and blind, the look-ahead counts (134 023 and 62 876 decisions, 0 differ) and the placebos equal the logs.
- **«Blind» holds by the order of commits**: engine and readings 6a2baede8 at 18:04 (GMT+4), blind files 18:15, the comparison code first in 2beeb4998 at 18:36; `readings.md` has one commit. It names itself what it had seen (two search lines, one DFUSDT trade).
- Not found in the kept files: the planted look-ahead row (1 565 + 1 565) and 1 605 $ / 414 lots with 1 October in; the log has 1 556 / 407 without it.
- No file of `src/`, `looks/` or `tools/` is touched. GC and Quality green on the head. `kb.py check` on the merged tree: 0 errors. The merge with master 90fe9615d is clean.

## Not checked

- How many colour exits point 1 moves: it needs a pass over the tape.
- The coin list of the tick store (592): whether delisted coins are in it.
- The stored sections of the record that come from the site's set (section 3, version 4 by classes) were not joined again.
