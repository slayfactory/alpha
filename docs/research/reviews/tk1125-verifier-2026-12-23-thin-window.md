# TK-1125 verifier: `t3/tk1125-thin-window` @ e5a54bf3e (PS-1510 part C, windows with few prints)

LAND. The rule that looked ahead is gone for the cells without a ladder and only for them; no stored lot went, three real lots a grid came; every $ of the note is equal to my own count. Four remarks, none blocks: the costly lot loses 5.2 R by the book, not 2.8, and its book is asked 231 ms after the stop's order would arrive; seven trades without a book are not charged (about 8 $ a grid in both 1 334 and 1 001); two texts.

Scope vs owner words: «не забывай проверять себя в спеке на хуйню» - the look-ahead is taken out, nothing new is added to the rule. «сделай перепроверку спеки нет ли дебильных синтетик ради синтетик» - the change makes the base simpler (one condition less), no synthetic was added.
Speed first: stored outputs and raw prints; 9 own scripts, the longest 27 s on 2 processes; no engine run, no lock, nothing downloaded.

## 1. Code
- `short` (under 1 000 prints, or a tail past the block's end) is read once a window; inside the loop over cells `if short && !reads_no_ladder(cell) { continue; }`. So the skip is by cell. `reads_no_ladder` = blow on and `ba=1`.
- Beside each other: stored pass of 17 cells, grid 0: the six cells without a blow are byte-equal, cells 6, 14, 15 gain one EVAAUSDT short of 30 Nov. That pass has 4 windows cut by the block's end and **none under 1 000 prints**; the thin case beside a ladder cell rests on the unit test (999 prints: the free cell has orders, the other none), which is enough.
- Few prints: `phase_base_with` leaves by `?` on an empty tape, 8 prints pass a test. In the run 32 such windows a grid (Nov 6, Dec 26) went through without a panic.
- Last day: the second tape is bounded by the largest last day of the run's blocks, 20805 = 18 December in `run.json`; the one window of 18 December that needs the 19th is still dropped.
- The tail on the decision path: the price step comes from the table for all 18 429 windows (no window without a row, so the fallback that reads the slice is never taken); blow, bounce and order use prints up to the window's end; the tail is read by the exit alone. The last bit of proof is the gate: every stored lot stayed.
- The same rule of 1 000 prints still stands in `run.rs:1931` and `gridrun.rs:260`. Neither makes the numbers here.

## 2. Gate, by my own comparison
| grid | stored | new | gone | came | blow orders, stored -> new, gone |
|---|---|---|---|---|---|
| 0 | 1 322 | 1 325 | 0 | 3 | 3 628 -> 3 639, 0 |
| 250 | 1 320 | 1 323 | 0 | 3 | 3 628 -> 3 639, 0 |
| 500 | 1 314 | 1 317 | 0 | 3 | 3 628 -> 3 639, 0 |
| 750 | 1 315 | 1 318 | 0 | 3 | 3 628 -> 3 639, 0 |

`fills.tsv` in every column but `ep`, `pos`, `lot`; `rr-lots.tsv` in every column but `pos`; `blow-orders.tsv` in every common column.

The three lots on the raw prints of GUAUSDT (ms from the blow):

| lot | 1 s before -> extreme | bounce of 2 % | order | filled by |
|---|---|---|---|---|
| short 16 Dec 14:47:08 | 0.00215 -> 0.00230, 6.98 % | 0.00221 in the same ms | +4 | +11, prints to 0.00232 |
| short 17 Dec 08:00:13 | 0.00182 -> 0.00192, 5.49 % | 0.00185 at +199 | +203 | +636, 0.00194 |
| long 17 Dec 08:00:16 | 0.00196 -> 0.00186, 5.10 % | 0.00190 at +757 | +761 | +1 462, 0.00185 |

All three are real by the rule, each filled by a print beyond our price. The 11 new blow orders are 2 EVAAUSDT and 9 GUAUSDT; 8 have no fill (4 «wave», 4 not sent). My earlier count of «about four» lots took a 15 s wait: the fourth (17 Dec 08:09:25, long) is taken back by the end of the wave 1.4 s after the order. Three is right.

The coin's last print of the store is 17 Dec 09:00:23: the lots stand in the last 18 hours of a contract that stops trading. 13 lots of 16 - 17 December on GUAUSDT give -37.5 $ on grid 0, 21 lots of the whole period -24.5 $.

## 3. Money
| base, mean of four grids | $ | drawdown | trades | the note |
|---|---|---|---|---|
| stored, full books | 1 361.13 | 155.9 | 1 139 | equal |
| new | 1 334.36 | 155.9 | 1 142 | equal |
| new, engine step of the day before | 1 334.49 | 155.9 | 1 142 | 1 334.50 |
| stored, fine step | 1 000.71 | 52.4 | 406 | equal |
| new, fine step | 1 000.67 | 52.4 | 406 | equal |

The choice by step and the 500 $ deposit are mine; the $ of a walked lot equals my own within 0.0001 $, a lot without a book has the reader's charge.

**The 27 $ are one lot.** Short of 16 December -26.17 $, the other two -2.44 and +2.02, the changed mean charge of the lots without a book -0.2. No stored lot is pushed out of the deposit.

**Is the loss honest?** The arithmetic is, the moment is late, and the size is told too small.
- The note says R -2.77. That is the model (-13.47 $). By the book it is **-26.17 $ on a 5 $ risk, 5.2 R** (exit 0.002515 against a stop at 0.00234). Second worst trade of the base after AIOTUSDT (-31.46 $).
- The stop is crossed by a print of 0.00236 2 ms after the fill, so its order is in the book at +6 ms. The engine takes the first print of our side after that, which comes at +237 ms, and the walk reads the book of **that** moment (age 25 ms, not 17). A real order would meet the book 231 ms earlier, with sellers' prints at 0.00234 and 0.00236 at +7 and +31 ms. The loss there: not counted, this coin-hour of the book is not kept on disk and I download nothing.
- It is a convention of the walk, not of this branch, and it hardly matters elsewhere. 680 stops of grid 0, the wait from the order's arrival to the book asked:

| wait, ms | stops | $ | $ a stop |
|---|---|---|---|
| 0 | 352 | -1 755 | -4.99 |
| 1 - 10 | 195 | -1 110 | -5.69 |
| 11 - 50 | 68 | -361 | -5.31 |
| 51 - 200 | 41 | -205 | -5.00 |
| over 200 | 24 | -76 | -3.16 |

So 1 334 $ is likely the careful side for this lot; with no loss on it at all the base would be about 1 360 $.

## 4. The step of the day before in the engine
14 lots a grid, none goes or comes; model -4.73 $ on three grids and -4.61 on grid 750. The change is where the decision is made: on grid 0 the limit price of 5 blow orders and one bounce time change; two of the 14 lots have another entry, stop and size (DOSUSDT 0.04799 -> 0.04795, AGTUSDT 0.068852 -> 0.06885). In the other 12 only the model's slippage of two steps moves; the walked exit has none, so the deposit moves by 0.13 $. No stop fires at another time.

## 5. What the silence could hide
- `flight.rs:490` and `pipeline.rs:172` (order's arrival): full books against the stored reading change 46 lots of 5 271, all of them lots **without** a book at the exit, by their mean charge: +1.14 $ a grid. No walked trade changes, none is dropped or added. Under `--all-days` this is now loud.
- `flight.rs:441` (resting $): only the tables «does the book give the lot» read it, not the deposit. Stored reading 29.25 lots / 178 $ not given, full books 26.25 / 152 $. Two lots a grid of the new base still have no resting $, without a word.
- **Still in both numbers:** an hour the vendor does not have counts as covered. Seven CTUSDT lots of 1 October 07:45 (four grids) have the status `no_book` and are charged nothing, while the 46 frozen ones are charged 73 - 139 bps. Charged as the frozen ones the base is about 1 326 $ and the fine step about 993 $: 8 $ less in each. Known since the record of site-step; the coordinator's choice, not this branch's.

## 6. Merge and diff
GC and Quality are a success on the full SHA. The head holds master ca734c5d8, which is still the tip, so CI compiled the merged tree. Eleven files, all of the task; `JobCtx` is built in three places, all have the new field. Python is glue by its own first line.

## Remarks (text, may go into a later commit)
1. The note: «R -2.77» -> add «by the book -26.17 $, 5.2 R; the book is asked 231 ms after the stop's order arrives».
2. The note: «Stored pass spec6 grid 0: ... each gain one» is true against the binary before the rule (`spec6-ref.log`), not against the stored pass: there eight blow cells (0, 2, 5, 6, 7, 8, 9, 14) also have one or two lots with another exit, from an older change of the stop's fill. One word: «the binary before the rule».
3. `all_coins.rs:896`: the doc comment of `covered` now stands over `moments`; `retune/tests.rs`: that of `tape_job` over `FREE`.

Not checked: the book of the three GUAUSDT exits itself, the one-off count on AINUSDT, the November five beyond their blow orders.

LAND t3/tk1125-thin-window e5a54bf3ef44a5cf178709a3661fe6d2b655c521
