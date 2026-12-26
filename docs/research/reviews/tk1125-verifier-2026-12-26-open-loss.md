# TK-1125 verifier: H-600, live's open lots taken together (26.12.2026)

Branch `t3/tk1125-open-loss` @ 2bd68671400d8df26eb89b4937585d06c7801016, from master b622bc8e5. **Verdict: RETURN, for five texts. Every number and the code stand; no run is needed.**

Scope vs owner words: «то есть 2 плечо берем и у нас 64% просадка? то есть ликвидация» is answered (at 2x 21.2 %, 27 % from the paper high; no liquidation). «где купить в конце палки так чтобы ебало себе не сломать если что»: the page's lead for the next step points at the wrong thing (text 1). «поверхностные выводы ложно положительные ложноотрицательные не нужны»: the liquidation sentence holds on live's coins under a harder test, not in every row of the table (text 3).
Speed first: the page's pass is 30 s. Mine: 25 s for the lots, 65 s once for every stick of the 79 days, no engine run.

My own code, no crate of the project: `kb/task/TK-1125/open-loss-verify/` (`ol.rs`, `slip.rs`, `jump.rs`; outputs `ol.txt`, `jump.txt`; `tiers-live.tsv`). Input `orders.tsv`, the run's `blow-orders.tsv`, the tick store, the stored mark rows. All figures are a grid (mean of the four copies of one market), seen days, measured unless called a model.

## 1. The marking: returns

| | page | mine |
|---|---|---|
| income, 79 days | 948.9 $ | 948.9 $ |
| fall by closed trades | 52.4 $, 24.10 01:30:47 | 52.4 $, the same second, every grid |
| marked under the closed high | 52.9 $, 1 long IRYS | 52.9 $, 1 long IRYS, high at 23.10 19:49:25 |
| from the marked high | 67.5 $ | 67.5 $ |
| most open at once | 1 long, 2 short, 0.9 of the deposit | 1 long, 2 short, 2 together, 437 $ at the fill |
| worst open lot | -19.7 $ AIN 09.11 10:08:08 | the same |
| all contracts, 500 $ rule / no rule | 104.3 / 126.4 $ | 104.3 / 126.4 $ |

- `t_gone` is the fill for all 1 625 fine lots: the first print through the price strictly after the order's arrival (send + 4 ms), none earlier. The same for all 3 631 coarse ones.
- `t_out` is the end: after `t_gone` in every row, with a print of the way out in its own ms in every row. In 986 of 1 625 the end price is that print; in 639 it is the walked book (median 0.04 % apart). `live` = `net` x `usd` everywhere. The longest life is 58.3 s.
- **The page's headline measure is not the plan's.** The plan (7250f3175) counts the fall of «500 + closed + open», which gives 67.5 $ against 52.4 $: deeper by 15 $. «Under the closed high» came with 6d00e50df, after the plan. It is a fair measure for «can the deposit die», but the page has to say so (text 2).

## 2. Liquidation: at 2x safe to say for live's coins, and only for them

**Tiers** (the venue's public table, read 26.12, so today's and not October's): 52 of live's 53 filled coins keep 1 - 5 % at our size, BULLA 10 % with at most 5x. The page's 5 % covers all but BULLA.

**Mark price** (stored rows, 1 620 of 1 625 lots): fall 52.4 $, the worst open lot -20.8 $ (grid 0). On live's coins it is kinder than the last price. **On other contracts it can be far worse:** TAIKO short 14.12 00:18:13, the mark +16.5 % over our price with the last print at +0.3 %: -53.4 $ by the mark, -4.80 $ stored. So «harsher inside a stick» is not a rule.

The multiple at which it dies, started flat at the closed high (a model: real tiers, taker fee, no liquidation fee):

| | our fills, last / mark | plus the worst jump of any stick: 8 ms / 1 s / 5 s to get out |
|---|---|---|
| live's coins, cross | 7.3x / 9.0x | 3.5x / 3.6x / 3.3x |
| live's coins, isolated, the lot's own leverage | 7.3x / 9.0x | 3.7x / 3.7x / 2.8x |
| all contracts, 500 $ rule, cross (the jump by hand: 104.3 $, the worst lot, its margin) | 3.9x / 4.1x | 2.2x / **1.8x** / not counted |
| all contracts, no rule, cross | 2.7x / 3.1x | not counted |

- The jump: for a stop put anywhere in the 75 s after each of the 2 766 sticks of 4.3 % and more on live's kind of coin (9 852 on all), the price before it against the worst price of the way out 8 ms, 1 s, 5 s later. Largest: 17.9 % (CT 19.10 07:40:03), 19.4 % (BTW 04.12 18:29:57), 28.9 % (CT); all contracts 24.9 %, 34.6 %, 35.3 %. The lot is sized by live's rule with that stick's stop, on top of the page's largest fall.
- The harshest reading, the whole 500 $ standing in one coin, that jump, after the 52.9 $ fall: 2.8x at 1 s, 2.2x at 5 s. Still over 2x.
- **3x is where it stops being safe:** the largest jumps of the 79 days kill it there if the 500 $ stand in that one coin.
- All contracts without the 500 $ rule at 2x: opening those lots asks up to 1 088 $ of margin at each coin's most leverage. A 500 $ deposit is refused, so «none in any row» says nothing of that row.
- Isolated at the coin's most leverage: 64 of 406 lots a grid would be taken before their end by the last price, 7 by the mark. At 5x none, at 10x 3 and 0.

## 3. The 27 refused fills

They are 7 moments copied over the grids, all found in the run's `blow-orders.tsv` and played by my replay (on the taken lots the replay gives 922 $ against the stored 950 $ for the same 1 581 lots). **+56.5 $ a grid at 1x lots (948.9 → 1 005.4), the fall unchanged: 52.4 / 52.9 $**; with every lot doubled +113 $. At most 3 lots and 845 $ stand at once. One moment of the seven loses (-1.86 $). Three of the seven are 23.10 19:24 - 19:30 and 4.12 22:47, so it is luck of few moments, not an income to promise.
They are taken only if the standing rule is let up to 1 000 $ while the lots stay at 1x, or up to 1 690 $ with doubled lots. The page doubles the lots and the rule together: there they stay refused.
By the mark one of them (IRYS 23.10 19:24:03) stood 9.78 % against us while the last price was +3.4 % for us: isolated at 10x it is taken, at 5x not.

## 4. The lead «the fall is one lot's slipped stop»: not so

- **The 52.4 $ are nine losing lots in a row with no winner, 23.10 19:55 - 24.10 01:30 (IRYS 3, AGT 2, BIRB 4). 40.9 $ are losses up to 1 R, 11.5 $ (22 %) lie beyond 1 R, 7.8 $ of them in one lot (IRYS, -2.56 R).** The -17.4 $ lot (-3.5 R) closed at 19:37, before the high the fall is counted from: it is not in it. Every loss cut at 3 R (arithmetic) leaves the fall at 52.4 $, at 2 R 49.6 $, at 1 R 40.9 $.
- In two smaller falls the slip does lead: 28.5 of 40.4 $ to 17.10, 28.7 of 30.0 $ to 11.12.
- **Of the income the slip is large:** 239.5 $ a grid beyond 1 R against an income of 948.9 $.

| lots worse than | a grid | moments / days | $ beyond 1 R |
|---|---|---|---|
| 1 R | 102.8 | 106 / 45 | 239.5 |
| 1.5 R | 33.2 | 35 / 27 | 183.8 |
| 2 R | 18.5 | 20 / 17 | 132.9 |
| 3 R | 2.0 | 2 / 2 | 24.2 |

- 108.8 $ of the 239.5 $ are lots stopped within 20 ms of their fill: the print that filled us ran through the stop too. No stop order helps there, only the place of the entry or the size.
- **Told apart before the entry (13 cuts at the middle, bands by days):** one of 13 has a band off zero, H-594's thin mark: 54 thin lots a grid lose 1.32 $ a lot beyond 1 R against 0.48 $, over 1.5 R 18 of 100 against 7; difference +0.85 $ [+0.20 .. +1.28]. The two other book cuts say the same thing (+0.41 [-0.01 .. +0.77], -0.40 [-0.80 .. +0.04]). The mark was found on these same days, and with 13 cuts one band off zero is near what chance gives (0.65): a lead, not a proof.
- Not told: price step, 24 h $ (matched for two thirds of the moments), way of the stick, stop, widest second, seconds since the coin's send before (first against repeated), side (short 10 of 100 over 1.5 R, long 5), hour.

## 5. Diff, merge, CI, language, card

- 13 files, +2 100 -2; outside `openloss/` only visibility and the subcommand. Merge with origin/master 490085ada clean. GC and Quality success on the head SHA. `kb.py check` 0 errors. Russian only inside «…» and contract names.
- Page and `read.md` agree; the -17.4 $, 363 $, 589 of 607 $ return from the tables. The crowd's bands and the caps were read, not counted again.

## Ready texts

1. Page, «Next (leads)», replace «What moves the fall here is one lot's slipped stop (up to 3.5 times its risk): the next look is the stop, not the count of lots.» with:
   «The largest fall is nine losing lots in a row with no winner (23.10 19:55 - 24.10 01:30): 40.9 of its 52.4 $ are ordinary losses up to 1 R, 11.5 $ lie beyond; the -17.4 $ lot closed before it. The slip costs the income, not this fall: 239.5 $ a grid beyond 1 R, 183.8 $ of it in 33 lots worse than 1.5 R, 108.8 $ in lots stopped within 20 ms of the fill, where no stop order helps. The next look is the entry of the lots whose book is thin (1.32 against 0.48 $ a lot beyond 1 R, one of 13 cuts, the same days).»
2. Page, first paragraph of «Result», add at its end:
   «The plan's own measure is the 67.5 $ (deeper than the closed trades by 15 $); the fall under the closed high was added after the plan, because only closed money can be lost.»
3. Page, replace the bullet «Liquidation at 2x: none in any row …» with:
   «**Liquidation at 2x: none on live's coins** (model, verifier: the venue's tiers of 26.12, last and mark price). Started flat at the closed high the deposit dies at 7.3x (by the mark 9.0x); with the worst jump of any stick of the 79 days on top at 3.3 - 3.6x, so 3x is the edge. All contracts with the 500 $ rule: none on this path (3.9x), but a 1 s delay in the worst jump kills it at 1.8x. Without the rule the row cannot be traded at 2x: the venue asks up to 1 088 $ to open it. No row reaches the owner's «64%».»
4. Page, «Not checked», replace from «the venue's mark price» to «(not in the file)» with:
   «funding, the tiers as they stood on each day, a delay over 5 s. The mark price is not always kinder than the last one: on TAIKO (14.12, not live's coin) it stood 16.5 % against us with the last price at 0.3 %. The 27 refused fills are 7 moments: +56.5 $ a grid, the same fall; they come back only if more than 500 $ may stand at 1x lots.»
5. Card line, replace «Lead: the slipped stop of one lot, up to 3.5 times its risk.» with:
   «At 2x none dies on live's coins; the first death is at 7.3x, at 3.3 - 3.6x with the worst jump seen. The fall is nine plain losers in a row (11.5 of 52.4 $ beyond 1 R); the slip costs 239.5 $ of income a grid. Lead: the entry where the book is thin.»

## Not checked

- One path of 79 seen days; a jump over those seen, or two coins jumping at once with 500 $ standing in each, is outside.
- October's tiers; the venue's liquidation fee; the 5 lots without mark rows (taken at the last price).
