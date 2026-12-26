# TK-1125 / H-585: small at the tip, the rest only after the turn (a look, 26.12.2026)

Owner: «где купить в конце палки так чтобы ебало себе не сломать если что». Seen days (1 October - 18 December 2026), not verified, no word.

**It does not cut the bill, it cuts the gain: half at the tip and half after a return by the stop's distance (the row named before the run, stop to our own price once added) 151 $ and minuses -866, against 911 $ and -1 051 of the whole lot at the tip. The part bought after the turn earns nothing by itself: +22 / -46 / -84 $ a grid at a return of 0.5 / 1 / 2 stop distances.** So the money of the rule is the place of the limit; that the price has turned is no news worth buying at the market.

Thesis. See: the blows that go 1 % beyond the tip lose 603 $ a grid, those that turn before it earn 1 515 $ (`deeper-limit.md`). Do: a small lot at the tip, the rest by the market when the price has come back. Why: the going-on blows would meet the small part only, the turned ones the whole. If false: the return is already paid for in the price of the second part. It is.

**How.** As `deeper-limit.md`: 3 491 orders of the live cell on the fine step, four grids / 4, order's life 5 s, news 4 ms and flight 4 ms each way, stop a quarter of the largest 1-s move, way out else 10 s after the fill, every market order at the worst print of its side in its ms, 0.014 / 0.035 %. The second part is a market order (0.035 % twice). The whole lot has live's size, so a second part with the first one's stop risks more than 5 $ (worst -25 $).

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
- What it leaves: nothing that waits for the turn and buys at the market; a second part by a post-only limit after the turn is not looked at (it gets the returns that fail, as the deeper limit does).

## Not checked
- The colour exit in place of the 10 s clock (H-553: 865 against 950 $), for the second part above all, which may want longer; the deposit's limit; every contract; equal risk of the rows.

Source `small-first/add.rs`, table `small-first/fine.txt`, on srv `/data/tk1125/add/`, half a minute.
