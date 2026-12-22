# TK-1125: another list for the blow entry, at the real price — protocol

Written 22.12.2026, before any real price of an added trade was read. Comes from `blow-elsewhere-reading.md`; the model $ of these trades is seen, the book and the queue are not. Critic: `docs/research/reviews/tk1125-critic-2026-12-22-new-list-prereg.md`, FIX, its five edits are in.

Owner: «искать взлом рынка в другом месте» · «туда в любом случае не получится ни заходить ни выходить хорошо, но на бумаге давать будут хорошо» · «желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» · «не забывай проверять себя в спеке на хуйню».

## 1. Question
The engine's list (a wick known in 24 h, 72 h for the top 20, hour rank 1 – 25) leaves out blows that pay on paper. **How much of the plus of the added trades do the real entry queue and the real exit take?** Nothing here proves the list on new days: the days are seen, other months are closed (В-358).

## 2. Lists
Known wicks come from `events.tsv` (`/data/tk1125/win/in-c18/`, 388 coins, since December 2025), not from the windows.
- **A, fresh wick:** a known wick of the coin in the last 24 h, any rank. Reason: the coin has just shown that its shots come back.
- **B:** none in the last 30 days or ever. **An object of the cost test, not a rule:** the loss of these days sits 1 – 7 days after a wick (1 – 3 days −0.96 $ a trade, 3 – 7 −0.61, under a day +1.74, 7 – 14 +1.54), we have no reason for it. All three months are read.
- **Added = (A or B) and not in the old list.** The neighbour is the old list at the same real price and by the same fill rule.
- C (last wick 1 – 30 days ago, not in the old list) at the model price only, for the record: −138 $ on 262.5 trades. No book is fetched and nothing hangs on it.

Cells: X3 with 5 % and more, `a-be4-w1000`, and the twin `q-be5-w1000-bb2` (no blow lost to our quiet minute). The stored run of PS-1477, no engine run. **5 % is read at the bounce print**, what the bot knows when it sends the order (added +248 $ on 237 trades); the order's own column runs 50 ms longer and gives +246 on 238, printed beside.

Known before (model, one deposit): added +246 $ [44..462] on 238 trades (X3), +331 [5..676] on 240 (`a`), twin +224 [45..416] on 263; A alone +83 on 60, B +206 on 182; months +21 / +75 / +151; win / loss 1.39 and 1.51.

## 3. Price
1. **The fill.** From the arrival of the order until it is taken away or the lot is closed. Filled when the $ printed **beyond** our price reach our lot, or when the $ printed **at** our price reach what rested at our price on arrival plus our lot. Exit moment and price stay. An order that is not filled by this rule holds the deposit until it is taken away. Printed: the share not filled, their model $, the share filled in part. (The fills in doubt are the best ones: where the price goes less than 0.1 % beyond, 3 % of X3's added trades with +8.38 $ each.)
2. **The exit** of every trade, stops and signals, the lot's own size through the book of its second; missing book hours are fetched, walked, thrown away. No book: the model less the worst quarter of the gaps of its volume band; more than 15 % of a row unknown → «не посчитано». Beside the $: the share of exits where less than our lot rests within 0.5 % of the best price, by volume band, and the $ of these lots. A lot the stored depth cannot take whole is priced at the last level seen and counted, never at the model.

## 4. Reading
Four grids / 4, one 500 $ deposit by the first order, 3-day blocks, 4 000 draws.
- **MAIN: the cost, real less model, $ a trade, in pairs, on the added trades (A and B together), X3 and `a`; beside it the same for the old list.**
- **Stop line:** the added trades by the fill rule and the book not above 0 on X3 or on `a` → «на бумаге», the list stays. Above 0 on both → «держит стакан (виденные дни)», the trades go to the site as a second list, A and B marked apart.
- Win / loss is printed against 1.5 and decides nothing: in the model it is 1.39 and 1.51, so the bar of В-369 is not expected.
- Beside: A, B, old; long / short; months; 4 December and the last 72 h of a contract out; price step bands with model and real side by side; volume bands; wins, worst loss, МПП / МПУ, drawdown; trades at the same time.

## 5. Our own rules that remove a trade, with the count
From `new-list-rules.tsv` (`t3/tk1125-new-list` @ 2256a589f, the reader's own count on the stored run; orders and fills are the sum of four grids / 4, model fills; X3. `a` is near it, its deposit row is 64.5 of 300).

| rule | orders before | fills before | orders it removes | fills it removes |
|---|---|---|---|---|
| 5 % within 1 s (base: 4 %) | 5 598 | 1 477 | 2 652 | 633 |
| list A (known wick in 24 h) | 2 947 | 844 | 2 037 | 562 |
| list B (none in 30 days) | 2 947 | 844 | 2 005 | 596 |
| A or B, that is without C | 2 947 | 844 | 1 096 | 314 |
| the engine's arming (old list) | 2 947 | 844 | 2 202 | 616 |
| the order taken away by the second MACD | 2 947 | 844 | 2 102 (71 %) | no fill to count |
| first order takes the deposit, old list | 745 | 229 | 17 | 7 |
| **first order takes the deposit, added** | 1 139 | 309 | 192 | **72 (23 %)** |
| one blow a coin and side a minute (base: the twin) | 3 314 | 1 016 | - | 175 (17 %) |

What it says before the money:
- **The added fills come in crowds.** One deposit costs the old list 3 % of its fills, the added ones 23 %. Each list by itself: A loses 1.5 of 61, B 67 of 248. So B is partly «the whole market shoots at once»; the row without 4 December and the row of trades at the same time are read for B by themselves.
- The second MACD takes away 71 % of the orders. It is the largest rule we have, its replacement was not told apart from it (PS-1476), and nothing here tests it.
- The quiet minute is ours, not his: the twin is read beside X3 in every row.
- Removed by the engine before any of these: coins with fewer than 1 000 prints in a window (32 windows, about 8 fills, all GUAUSDT in its last two days). No coin-day inside a contract's life lacks a file (814 before the first day, 455 after the last, of 41 233).

The reader equals the critic's count: added +246.34 $ on 238.0 trades, `a` +331.28 on 237.5, twin +223.64 on 262.75, C −138.22 on 262.5 (`new-list-check.tsv`).
