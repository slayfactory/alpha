# TK-1125: the size plan (H-624 size by the stick, H-625, H-626)

Owner: «а сам как ты считаешь какой лучший расклад / какой компаунд или частичный компаунд или они вместе или туда фикс где то с частичным / плюс малое плечо? / или наоборот снижение плеча и вытягивание за счет компаунда? / короче покрути поищи взлом» · «меня интересует всегда просадка и риск ревард» · «13% просадка мне не нравится» · «у нас умная хуйня с объёмом».

Thesis: the book is limited by the sticks' thickness, not by the deposit; an order sized by what the stick carries takes the thick sticks' money without the thin ones' extra fall.

## Plan, written before any dollar of these rows

**Book.** Version 4, a third (cell 7101 at 4 ms, 7108 at 8 ms), share of the market 10 %, four grids, the site's counter (`looks/sitecount`), lots of `alpha-look assembly --site 4` over the final order rule. Fee 0.014 / 0.035 %.

**Gate.** At 500 $ fixed, 1x, no new rule, market 100 %: the page's totals of version 4 (grid 0: 7 201 $, February - July 4 470, August - September 1 347, October - 25 December 1 385; four grids: 4 393.97 / 1 336.21 / 1 381.01).

**The book's thinning at a bigger order.** Today: size x min(1, book $ / B), B = 35 425 long, 50 067 short, whatever the order is. Mended («grown»): B x k, k = the order / the order the same lot has at 500 $ 1x. At 500 $ 1x the two are the same number. Both are shown in item 1; the plans of items 2 - 4 are chosen on «grown», «today» stands beside.

**Also mended:** the other lots of the same position that leave at the same moment grow by the same k in the exit's walk.

**Item 1, capacity.** A constant working deposit W = 500, 1 000, 2 000, 3 000, 4 000, 5 000, 7 000, 10 000 $, 1x; 4 and 8 ms; both thinnings; lots turned away for want of deposit counted.

**Item 2, order ceilings** (on the order as it goes to the market), one at a time: one ceiling for every coin 500 / 1 000 / 2 000 / 4 000 $; a share of the book $ from the extreme to the stop at the send 0.5 / 1 / 2 / 4 %; a share of the coin's $ volume of the 24 h before the send 2.5 / 5 / 10 / 20 millionths. A lot with no book mark keeps the engine's rule.

**Item 3, growth:** fixed 500 $; full growth to W = 1 000 / 2 000 / 4 000 $, then fixed; a ceiling on own money per position 500 / 1 000 / 2 000 / 4 000 $ with full growth; reinvesting 10 / 25 / 50 / 75 / 100 %. Each at leverage 0.5 / 0.7 / 1 / 1.5 / 2 and without / with each order ceiling of item 2.

**Item 4** on the chosen plan of item 3: H-625 half size when the coin's last stick (the engine's order, filled or not, same direction) had not given back half of itself by the tape before this one and this one's extreme lies beyond; H-626 half size when two or more other coins have a lot open at the send. Each alone and both.

**Measures:** largest fall of closed $ in % of the account's peak (500 $ + the closed result at the peak); its one-in-twenty bad case (3-day blocks of entry days drawn again with replacement, the whole counting redone on the drawn order, 100 draws a grid, 400 in all); risk / reward (mean won lot / mean lost lot); income $ and % of 500; income % over the bad case %. Means of the four grids. All / long / short: the side's lots inside the one account.

**Reading rule.** Choose on February - July (500 $ on 1 February): among the plans whose bad case is under 13 %, the one with the largest income; none under 13 % - the one with the smallest bad case. Read on October - 18 December (500 $ on 1 October). Then the mirror: choose on October - 18 December, read on February - July. Beside it the plan with the largest income over the bad case. A rule of item 4 stays when on both ranges it raises income over the bad case. August - September and 19 - 25 December: the last table only, the chosen plan. No other day is opened. The number of plans tried is printed.
