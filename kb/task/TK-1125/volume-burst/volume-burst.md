# TK-1125 / H-531: the burst of volume (PS-1539)

Page: `kb/task/TK-1125/volume-burst-draft.md`. Branch `t3/tk1125-volume-burst`. Reader `alpha-wickentry book burst` (`src/wickentry/book/volumeburst.rs`), run by `tools/p42/tk1125/burst.sh`. No engine run. Seen days 1 October - 18 December 2026.

Owner: «также мне кажется можно что то поделать со всплеском объёма» · «а что там по поводу задержек? ты составил нормальную гипотезу?».

## Inputs
- Lots: cell 1504 as stored in `/data/tk1125/thin-window/run-db` (four grids), walk with the mended exits `/data/tk1125/zone/read/walk.tsv`; fine step = price step of the day before under 0.01 % of the entry.
- Prints: the tick store. Orders not filled: `blow-orders.tsv` of the same runs.

## How the page was read (choices the page leaves open)
- **The stick starts before the engine's `t_blow`.** `t_blow` is the first print 5 % from the reference, not the start of the move. The stick and the blow are read from the reference print (the last one at or before `t_blow` less 1 s, the engine's window). That print equals the stored `ref_price` on 406 of 406 lots. 336 of 406 sticks start before `t_blow`.
- T = fill less 4 ms; the window of `alive` is (T - D, T], D = max(stick length, 10 ms); `rate` = $ of the side in the stick / its length (at least 1 ms).
- `at once`: fill at or under 4 ms after the order's arrival. No `alive`, never taken back.
- `back` and `alive` by count are read at T. `peak past`: the largest 10 ms by $ of the side from the reference to the extreme holds the extreme's print (`at`) or not (`before`).
- Take-back: the least `alive` over the moments from the send to T; border 0 = the window is empty.
- `burst`: the hour of the norm ends at the reference; a blow in the first hour of 1 October has none.

## Blind step (no R). Fine step, all, a grid
| row | value |
|---|---|
| lots / with a mark / coins | 406.25 / 406.25 / 53 |
| at once | 183 |
| stick length ms, p25 / 50 / 75 / 90 | 5 / 12 / 25 / 637 |
| sticks under 10 ms (of them 1 ms) | 167 (20) |
| `alive` p25 / 50 / 75 / 90 (223 lots not at once) | 0.002 / 0.024 / 0.378 / 0.826 |
| `burst` p25 / 50 / 75 (log10) | -0.36 / 0.09 / 0.59 |
| signal to fill ms, p25 / 50 / 75 | 5 / 14 / 978 |
| rank corr `alive` x time from signal to fill | -0.32 |
| rank corr `alive` x stick length | 0.74 |
| rank corr `alive` x `alive` by count | 0.97 |
| rank corr `burst` x $ of the blow / depth / day volume | 0.17 / 0.23 / -0.25 |
| rank corr `burst` x time from signal to fill | -0.27 |
| lots a take-back drops, border 0.5 / 0.2 / 0.1 / 0.05 / 0 | 183.25 / 167.25 / 154.5 / 147.75 / 107.5 |
| lots the clock of 20 ms drops | 196.25 |
| latest print read by a mark, ms over T / by `burst` over the send | 0 / 0 |

`alive` third against the clock (lots a grid, fill within 20 ms / 21 ms - 1 s / over 1 s): low 0 / 34 / 40.5; mid 6 / 33 / 36; high 19 / 32.5 / 22.25; at once 183 / 0 / 0.

Orders sent and not filled, fine step (466.5 a grid), `alive` at the end of their life by the lots' thirds: low 320.5, mid 97.75, high 48.25.

**Seen blind, before any R:** `alive` goes with the length of the stick (0.74). A stick under 10 ms read over 10 ms can hold at most length / 10 of its own rate, so without new $ it starts low; the borders take out short sticks first.

Tables: `burst-blind.tsv` (fine and every contract, long / short), `burst-lost.tsv`.
