# TK-1125 / H-497: the delay curve of the live rule (PS-1518; rows, no word)

Owner: «почему 50мс. у нас же задержка 4мс расширенная и можно подумать над снижением до 2 мс если это чето даст» · «рассчет на то что после тестов я встану в колокацию. и 4мс даже длинная задержка для колокации» · «запрещено пользоваться пересидкой как взломом системы».

## What d is, and what is not modelled (as in PS-1518)
- d = the exchange's own time at which our order arrives less the trade time of the print that sends it: the feed, the program and the way in together. It is not the ping nor half of it. A server shows it only by orders: their time at the exchange less the trade time of the bounce print. Listening alone shows the feed's part.
- Our stamps are whole milliseconds: neighbours at 1, 2 and 3 ms are not told apart by this tape. These rows are never quoted as what the rule earns; the headline stays 4 ms.
- Not modelled: who is first in the queue at our price; the refusal of an order by the exchange in a rush; a delay that differs between the order and its cancel; the feed's lateness in a rush, but for row 4 (b). One print of the tape joins fills of up to 100 ms under the time of the first, so a fill after our arrival may be missing at any d. A longer delay also filters blows whose extreme does not stand; the curve does not part the two.
- No word: seen days, no choice is made by these rows, no trial is added to the bar of the search. Which delay is good enough for a paid server is the owner's border, from the table.

## Which key moves which delay (from the code)
| delay | key of the cell | where |
|---|---|---|
| entry order (arrival, the learning of a refusal, the cancel) | `bf` | parsed `src/wickentry/run.rs:551`; a send arrives `at + bf`, `src/wickentry/blow.rs:796` |
| stop and MACD exit, one key for both | `ml` | `run.rs:419`; the live cell's exit is `riskexit::walk` (`rx=b`), `src/wickentry/riskexit.rs:504` |
| stop only, on top of `ml` (not used) | `sl` | `run.rs:422`, `riskexit.rs:506` |

- **The stop waits for our way**: it does not rest at the exchange. The trigger is the first print through the level, the order fills at the first print of its own side `ml` later. Row 3 is «stop and MACD exit at d, entry at 4 ms».
- **The stop is watched from the fill's own print** (`riskexit.rs`, the scan starts at the fill): we are taken to know of the fill at once, in every cell and at every d. A stop that triggers within `bf` of the fill (625 of 2 724 stop lots of the 4 ms cell, four grids) is earlier than a robot would know it holds a lot. Not moved by any key.
- The engine's 4 ms `LAT` (`run.rs:53`) is not on this exit path.

## The delays on the tape (every lot of every cell, four grids; `delay-curve/delay-blind-arrive.tsv`)
- Entry: arrival = send + `bf` on every order with a send, 0 mismatches; 0 fills at or before the arrival; 0 prints of the fill's side beyond the price between arrival and fill.
- Stop: 100 % of stop lots leave at the first print of their side from trigger + `ml`; none earlier, none without a trigger.
- MACD: 100 % of signal exits are the first such print from a 250 ms bar boundary + `ml`.
- One lot by hand, `delay-curve/delay-hand.tsv` (1000000BOBUSDT, long): send ...440, arrival ...441 / ...444 / ...480 at d = 1 / 4 / 40; stop trigger ...357, exit ...379 / ...379 / ...412 (no print of its side between).

## Commands
`tools/p42/tk1125/delay/run.sh` (engine, gate, blind), then `money.sh` (walk, tables), both on srv under `/data/tk1125/delay/`.
