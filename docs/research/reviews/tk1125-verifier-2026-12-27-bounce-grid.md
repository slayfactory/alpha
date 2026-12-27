# TK-1125 verifier: the bounce, the near limit, the quote test (`t3/tk1125-bounce-grid` @ abe5d481b) - RETURN

Against origin/master 90fe9615d. Read: the diff, the seven files of `looks/src/bgrid/`, the page, every stored table the page quotes, `blow-orders.tsv` of the kept lots on srv (short reads). No engine run, no lock.

Scope vs owner words: «поэкспериментируй с вот этими 2 процентами. попробуй поменять размер от 1 с небольшим шагом» and his small grid are both answered; the fill rule and the quote test serve «нужна максимальная правдоподобность движка».
Speed first: n/a - nothing was run by the verifier; the repair needs no engine run, one quote pass from the kept lots.

## What holds

- **The critic's eight texts: eight of eight in**, with the numbers the critic asked for (73 not 86 and 6 not 19; the jump split by range; one blow in five; the first ms recounted 572 / 342 and 534 / 484; 637 against 252 refusals; PS-1515; every contract at 0.1 %; the lots kept).
- **The page against its tables: no difference found.** Result, second limit, controls, bounce, distance, grids, takes, months, near misses, touch test, quote test (live 2 013 / 78 and 757 / 53, near 2 857 / 77 and 801 / 54, all four readings, long and short apart, every contract).
- **No knowledge past the send.** The book is the last message at or before the arrival (`store.rs:996`), corrected by prints up to the arrival's own ms; a fill needs a print after it. The robot's resend learns of a refusal one flight later (`quote.rs:304`).
- **`newonly`** stands in no reading: only in Attack and `tables.md`, there called a split of the sum that cannot be traded.
- Card: no line of either side lost. Merge with master: no conflict. CI on abe5d481b: GC and Quality success. `kb.py check`: 0 errors.

## Why it goes back

**1. The quote test does not see all refused sends, and nothing says so.** The engine keeps the last eight refusals of an order and forgets the older ones (`src/wickentry/blow.rs:273`, `DROPS_KEPT`). The reader takes the first *kept* send the quote passes as the first send (`quote.rs:47`, `fate` `:367`) and never compares the pieces with the `rejected` column it has already read (`near.rs:96`).

| the near limit, a grid, every contract | refusals the engine counted | kept, so judged | orders cut |
|---|---|---|---|
| FJ, 4 ms | 603 | 427 | 3 |
| OD, 4 ms | 600 | 330 | 3 |
| FJ, 8 ms | 696 | 561 | 2 |
| OD, 8 ms | 363 | 292 | 3 |

Live loses none (at most four refusals an order). All cut orders are filled near lots. In four of the eight different blows (grid 0) the first kept send already stands at a price 5 - 14 % worse than the stored fill (AZTECUSDT 0.02246 against 0.0236, OUSDT 0.6967 / 0.7315, CTUSDT 0.3649 / 0.3998, IOTXUSDT 0.00229 / 0.00266), so where the quote passes it the lot moves a lot. The forgotten sends are earlier still, and an earlier extreme is an equal or a worse entry: the error, if any, is in the near limit's favour. Its $ are not counted. (The other orders cut, 4USDT, COAIUSDT, XNYUSDT, SLXUSDT, differ by 0 - 0.8 %.)

Asked:
- Count and print the orders whose `rejected` is above the pieces; mark them.
- Give near less live with those orders left out of both rows, or with their refused sends replayed on the prints from the bounce (`Replay` does it already).
- Page `:337` - `:345`, `:378`: say that the near rows count kept refusals only, and give the engine's own 603 / 600.

**2. The rules that make the page's main number have no test.** +844 rests on: the first send the quote passes is the one that rests (`fate`), the resend (`Replay::run`), an order with no lot that now fills (`early`), the queue eaten before us (`touch.rs:47`, `:55`). By reading, each can be reversed and every test still passes. `tests.rs:101` is named «a send is read from the dropped column» and never calls `sends`. The critic's repaired mistake (the first ms by the lot's own order, `rows.rs:316`) has no test either.

Asked, small made-up tapes, one test each:
- `sends`: two pieces and the final send; a broken piece is an error, not skipped.
- `fate`: refused by the print and passed by the quote on send 1 of 2 = moved to send 1's price; passed only on the last = same; none and no refill = lost.
- `Replay`: a second send not before one flight after the refusal; after a new extreme only at the next bounce.
- `eaten` / `ahead`: takers exactly equal to the queue plus our size do not fill, one $ more does; trades between the picture and the arrival come off the queue.
- `lot_of`: two cells on one blow, each with its own arrival, keep their own first-ms mark.

**3. Missing input is passed over in silence.**
- `near.rs:68`, `:73`: a run without the `dropped` column gives empty strings, so the quote test would report no refusals at all. The quote stage must stop there.
- `quote.rs:51`: a piece that does not parse is skipped.
- `quote.rs:230`, `touch.rs:140`, `load.rs:149`: no price step for the coin's day = a millionth of the price. It happens on 0 of 1 525 touches; the quote test and the lots do not count it. Count it and print it.
- `near.rs`, the near-miss table: a cell that was not read writes 0.00 $ and 0 lots (`fj/near.tsv` at 0.05, `fj2/near.tsv` at 0.15 and further). The page takes the right file each time, but `tables.md` prints them as results («0 / 0 (0)», `:511`, `:539`, `:1069`). Leave them empty.

## Texts

- `:15` «about 100 - 120 orders a grid»: that is every contract at 4 ms (115 / 120 on FJ, 98 / 99 on OD); at 8 ms 219 / 231 and 98 / 99. The rows beside it are the fine step.
- `:15` «about 8 % less on FJ and 21 % less on OD»: near on OD is 22 % (1 033 to 801).
- `:7` «it can stand beside live» about blows live never fills: `:147` says such a row cannot be traded. One of the two needs a word.

## Not checked

- How many $ item 1 moves; whether the cut orders are on the fine step.
- The critic's own counts in `bounce-grid-critic/` (Python, marked as the critic's on the page; no reading of the page rests on them).
- The book warm-up and the stored book itself.
