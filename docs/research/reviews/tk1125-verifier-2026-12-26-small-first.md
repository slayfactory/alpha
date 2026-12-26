# TK-1125 / H-585, verifier: small at the tip, the rest after the turn

Branch `t3/tk1125-looks-27` @ f962d9fd0625b6aaf4c656d239acff2af94be9a6, page `kb/task/TK-1125/small-first.md`. 26.12.2026. Seen days 1 Oct - 18 Dec 2026, $ of one 500 $ deposit, a mean of four grids; «stop» = the live stop's distance.

**RETURN, texts only. Every number asked for is right; the reason the page gives is not the one the tape shows.**
1. **The move after the return is not zero: +580 $ a grid by the middle [270 .. 907], 68 bp. The costs eat it: the price of the buy -314, of the sale -252, fees -60 = -46 $.**
2. **Most of these buys do not wait for a turn: 180 of the 278 returns by one stop come so fast that the buy lands within 8 ms of the fill, in the burst itself.** They pay 241 of the 314 $ and lose 140; the other 98 lots make +94.
3. The conclusion, that the turn is no news worth paying for, stands on another count: 0.1 s after the fill a lot already back by a stop moves on by 30 bp, one not yet back by 72. No second part comes near the limit at the tip.

- Scope vs owner words: «где купить в конце палки так чтобы ебало себе не сломать если что» - the look answers «buy small first, add after the turn»: no better than the whole at the tip. No extra run or page.
- Speed first: no engine turn; stored orders and the tick store, own reader, 3 threads beside another run: 12.9 s for 10 ways in x 4 clocks x 5 stops (the page's own look: half a minute).

## How
Own Rust `kb/task/TK-1125/small-first-verify/add_v.rs` (plain `rustc`, own `.tk` decoder), output `av.txt` beside it. «Middle» = half the sum of the last buyers' and the last sellers' print before the ms; since one of the two may be old, the same move by buyers' prints alone, by sellers' prints alone, and by the first prints after: +509 / +650 / +545. Bands: coin-days, 2 000 draws.

## 1. `deeper-limit.md`
The three texts are in and right; the bank's H-584 (notes, next step H-585) agrees with the numbers. The branch holds `looks-26` whole. `add.rs` and `fine.txt` in git equal those on srv.

## 2. The rows
| row | lots | $ page / mine | own band | minuses page / mine | fall | less live, page | mine |
|---|---|---|---|---|---|---|---|
| whole at the tip | 405 | 911 / 911 | 537 .. 1 281 | -1 051 / -1 051 | 64 / 64 | 0 | 0 |
| **half, 1 stop, to our price** | 405 | 151 / 151 | -121 .. 445 | -866 / -866 | 133 / 133 | -760 [-1 004 .. -515] | -760 [-969 .. -543] |
| half, 1 stop, stays | 405 | 433 / 433 | 138 .. 737 | -976 / -976 | 68 / 68 | -479 [-633 .. -324] | -479 [-619 .. -348] |
| none, 0.5 stop, stays | 319 | 22 / 22 | -271 .. 333 | -1 121 / -1 121 | 169 / 169 | -890 | -890 [-1 138 .. -660] |
| none, 1 stop, stays | 278 | -46 / -46 | -348 .. 244 | -1 014 / -1 014 | 178 / 178 | -957 | -957 [-1 238 .. -696] |
| none, 2 stops, stays | 183 | -84 / -84 | -329 .. 145 | -607 / -607 | 124 / 124 | -996 | -996 [-1 313 .. -678] |

«Half, 0.5 stop» and «half, 2 stops», stays: 466 and 413, equal.

## 3. «Earns nothing by itself»: what of it is the clock, the price, the stop
The whole lot bought after a return by 1 stop (278 lots a grid), $ net:

| changed | net | gross by the middle |
|---|---|---|
| the page | -46 [-348 .. 244] | +580 [270 .. 907] |
| its own 10 s / 30 s / 60 s | -81 / -313 / -257 | +520 / +345 / +427 |
| buy at the last print before | +5 | |
| buy and sale at the last print before | +66 [-224 .. 347] | |
| its stop half way (-0.5 stop) | -267 [-545 .. -7] | +304 |
| its stop one stop under its own price | -288 [-552 .. -25] | +305 |
| no stop (a probe of the cause, no proposal) | +355 [-62 .. 823] | +766 |

A longer clock and a nearer stop make it worse; the price rule moves it by 50 - 110 $. At 0.5 and 2 stops the same picture: gross +684 and +299, net +22 and -84.

**When the second part is called** (1 stop, the page's rules):

| the buy lands after the fill | lots | gross | price of the buy | net |
|---|---|---|---|---|
| to 8 ms | 180 | +334 | -241 | -140 [-386 .. 106] |
| 9 - 100 ms | 21 | +19 | -17 | -24 |
| 0.1 - 1 s | 47 | +183 | -40 | +99 [-47 .. 279] |
| 1 - 10 s | 30 | +44 | -16 | +19 |

8 ms is the earliest the rule allows (news 4, flight 4): the print at the level came within 4 ms of the fill. At 0.5 stop 220 of 319 lots land within 8 ms, at 2 stops 81 of 183. Counted only by prints one could sell into, 149 of 267: it is not just the gap between the two sides.

**Without the burst** (stop and clock as on the page):

| way in | lots | gross | price of the buy | net |
|---|---|---|---|---|
| back by 1 stop, looked at from 0.1 s after the fill on | 226 | +361 [137 .. 608] | -63 | +156 [-44 .. 353] |
| back by 0.5 stop, the same | 275 | +430 [173 .. 698] | -72 | +168 [-81 .. 401] |
| **no return asked, 0.1 s after the fill** | 325 | +611 [338 .. 916] | -111 | +248 [-16 .. 510] |
| no return asked, 2 s | 266 | +297 [110 .. 495] | -31 | +119 [-56 .. 298] |

None is told apart from zero, and they are the better ones of some 200 rows on seen days: a direction, not a proposal.

**Is the turn news?** The same moment after the fill, by where the price stands (last print one could sell into):

| moment | not back by 1 stop: lots, gross, bp, stopped | back by 1 stop or more |
|---|---|---|
| 0.1 s | 244, +536, 72, 37 % | 81, +75, 30, 16 % |
| 0.5 s | 193, +234, 41, 38 % | 118, +100, 27, 14 % |
| 2 s | 133, +164, 42, 27 % | 133, +133, 32, 6 % |

The turn does say something, fewer stops, but the way that is left is shorter; paid by the market it is not worth more. The difference has no band of its own.

**Where the tip's money is.** In the same 278 blows the lot at the tip makes 1 428 $: about 1 140 from our price to the middle at the buy, 580 after it, less some 290 of the sale and fees. (The 1 140 is what is left of the sum, not measured by itself.) So the place is two thirds of it, the way after the return a third, not nothing.

## 4. Texts to change
1. Bold, «It does not cut the bill, it cuts the gain»: the bill does fall, -1 051 to -866. «It cuts the bill by 18 of 100 and the gain by 83 of 100: …».
2. Bold, «The part bought after the turn earns nothing by itself: +22 / -46 / -84 $»: «The part bought after the return is not told apart from zero: +22 [-271 .. 333] / -46 [-348 .. 244] / -84 [-329 .. 145] $. The price does go on (+580 $ by the middle at 1 stop, 68 bp), the costs of buying and selling at the market eat it (-314, -252, fees -60).»
3. «So the money of the rule is the place of the limit; that the price has turned is no news worth buying at the market»: «Two thirds of the tip's money in these blows is the place of the limit. A lot already back by a stop 0.1 s after the fill moves on by 30 bp, one not yet back by 72: the turn is no reason to pay the market.»
4. How, add: «The return is any print at the level from the fill on: 180 of 278 buys land within 8 ms of the fill, in the burst; these lose 140 $, the other 98 make +94.» The name «after the turn» does not fit them.
5. Thesis, «the return is already paid for in the price of the second part. It is.»: «the price of the buy and of the sale take what is left of the way».
6. «What it leaves: nothing that waits for the turn and buys at the market» (В-282, and the bank's next step): «What it leaves: outside the burst a market buy is +156 (1 stop, from 0.1 s on) to +248 $ [-16 .. 510] (0.1 s after the fill, no return asked), not told apart from zero, against 911 at the tip; the size of what a cheaper second entry could keep is the 314 $ of the buy's price; a post-only second part is not looked at.»
7. «Not checked», the clock: looked at now, 30 and 60 s are worse (-313, -257).
8. Bank H-585: notes and next step by texts 2 and 6.

## Not checked
- The colour exit for the second part; the deposit's limit; every contract; equal risk of the rows; the book itself (the price of the buy is by prints: the middle is a measure, not a price one gets).
- The rows with a quarter at the tip, the months, «without 3 best coins», the pairs «to our price» other than the named one.
- All of it is on blows whose limit at the tip was filled: a stick that turns without touching the tip again is in neither reader.

## Second reading: 9266c814f96ecf84f9daecc07ac00126e89c883c (26.12.2026)
Texts right: all eight of section 4 are in, the numbers agree with `av.txt`; my records, readers and outputs came over unchanged; the bank's H-585 (notes, next step) agrees. The branch adds ten files under `docs/research/reviews` and `kb/task/TK-1125`, no project code, and merges into master without a conflict. No new pass.

- Scope vs owner words: «где купить в конце палки так чтобы ебало себе не сломать если что» - the page answers it: the whole at the tip stays best (911 $), a second part by the market does not pay for itself on these days.
- Speed first: texts only, no pass; the wait is GitHub's.

**LAND.** GC success, Quality success, both on 9266c814f.
