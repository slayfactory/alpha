# TK-1125 / H-585: small at the tip, the rest after the return (a look, 26.12.2026)

Owner: «где купить в конце палки так чтобы ебало себе не сломать если что». Seen days (1 October - 18 December 2026); the rows «half, 1 stop» and «none, stays» redone by the verifier (`docs/research/reviews/tk1125-verifier-2026-12-26-small-first.md`), not the rows with a quarter, the months, «without 3 best coins»; no word.

**It cuts the bill by 18 of 100 and the gain by 83 of 100: half at the tip and half after a return by the stop's distance (the row named before the run, stop to our own price once added) 151 $ and minuses -866, against 911 $ and -1 051 of the whole lot at the tip. The part bought after the return is not told apart from zero: +22 [-271 .. 333] / -46 [-348 .. 244] / -84 [-329 .. 145] $ a grid at 0.5 / 1 / 2 stop distances. The price does go on (+580 $ by the middle at 1 stop, 68 bp); the costs of buying and selling at the market eat it (-314, -252, fees -60).**

Two thirds of the tip's money in these blows is the place of the limit. A lot already back by a stop 0.1 s after the fill moves on by 30 bp, one not yet back by 72: the turn is no reason to pay the market.

Thesis. See: the blows that go 1 % beyond the tip lose 603 $ a grid, those that turn before it earn 1 515 $ (`deeper-limit.md`). Do: a small lot at the tip, the rest by the market when the price has come back. Why: the going-on blows would meet the small part only, the turned ones the whole. If false: the price of the buy and of the sale take what is left of the way. They do.

**How.** As `deeper-limit.md`: 3 491 orders of the live cell on the fine step, four grids / 4, order's life 5 s, news 4 ms and flight 4 ms each way, stop a quarter of the largest 1-s move, way out else 10 s after the fill, every market order at the worst print of its side in its ms, 0.014 / 0.035 %. The second part is a market order (0.035 % twice). The whole lot has live's size, so a second part with the first one's stop risks more than 5 $ (worst -25 $). The return is any print at the level from the fill on: 180 of 278 buys land within 8 ms of the fill, in the burst itself; these lose 140 $, the other 98 make +94, so «after the turn» does not fit most of them.

Columns 7 - 17 in the order of `small-first/fine.txt`; the main ones:

| first part | the second at a return of | stop after it | $ | minuses | won | plus / minus | fall | lots with a second part | its own $ | less live, 95 % by coin-days | less live at the first part's size |
|---|---|---|---|---|---|---|---|---|---|---|---|
| whole | - | - | 911 | -1 051 | 56 | 1.49 | 64 | 0 | 0 | 0 | 0 |
| half | 0.5 stop | stays | 466 | -1 037 | 50 | 1.47 | 72 | 319 | 11 | -445 [-586 .. -303] | +11 [-148 .. 169] |
| half | 1 stop | stays | 433 | -976 | 49 | 1.52 | 68 | 278 | -23 | -479 [-633 .. -324] | -23 [-171 .. 125] |
| **half** | **1 stop** | **to our price** | **151** | **-866** | 37 | 1.99 | 133 | 278 | -164 | -760 [-1 004 .. -515] | -304 [-489 .. -119] |
| half | 2 stops | stays | 413 | -766 | 51 | 1.45 | 67 | 183 | -42 | -498 [-673 .. -322] | -42 [-161 .. 76] |
| half | 2 stops | to our price | 274 | -790 | 47 | 1.52 | 75 | 183 | -112 | -637 [-854 .. -421] | -182 [-352 .. -12] |
| none | 0.5 stop | stays | 22 | -1 121 | 50 | 1.03 | 169 | 319 | 22 | -890 [-1 173 .. -607] | +22 [-295 .. 338] |
| none | 1 stop | stays | -46 | -1 014 | 51 | 0.90 | 178 | 278 | -46 | -957 [-1 266 .. -648] | -46 [-342 .. 250] |
| none | 2 stops | stays | -84 | -607 | 50 | 0.87 | 124 | 183 | -84 | -996 [-1 347 .. -644] | -84 [-321 .. 153] |

- The stop drawn to our own price once the second part is in costs in every pair of rows: 466 -> 157, 433 -> 151, 413 -> 274 $.
- Rows looked at: 18 and live.
- What it leaves: outside the burst a market buy is +156 $ [-44 .. 353] (back by 1 stop, looked at from 0.1 s on) to +248 $ [-16 .. 510] (0.1 s after the fill, no return asked), the better ones of some 200 rows on seen days, not told apart from zero, against 911 $ at the tip. The size of what a cheaper second entry could keep is the 314 $ of the buy's price; a post-only second part is not looked at.

## Not checked
- The colour exit in place of the 10 s clock (H-553: 865 against 950 $); a longer clock is looked at by the verifier and is worse (30 s -313, 60 s -257 $ for the part bought after the return). The deposit's limit; every contract; equal risk of the rows; the book itself (the middle is a measure, not a price one gets).

Source `small-first/add.rs`, table `small-first/fine.txt`, on srv `/data/tk1125/add/`, half a minute.
