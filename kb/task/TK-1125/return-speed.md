# TK-1125 / H-587: how fresh the return is, prints alone, all stored days

**Result: not read yet. This commit freezes the mark, the bar and the prediction before any outcome of the test days.**

Owner: «тардис … го» · «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «только если пробуешь не упарывайся жестко. сначала мвп собирай» · «проверь еще с ебаным шагом цены монеты».

**Thesis.** A send whose return was made inside the last 4 ms is one sale into a hollow book, the stick still flies; a return that already stood 4 ms earlier is a turn. False if the share stopped within 1 s is the same on both sides on the days this was not found on.

**Found on** five days, after looking (`tip-quotes.md` § 5): left out 125 lots / 29 stopped within 1 s, kept 116 / 8 (four grids).

## Frozen

- **Mark** (exactly the control of § 5, `flight::print_back`): the return of the print known 4 ms before the send, from the farthest print the stick had reached by then (prints since `t0` - 1 s), over the return of the send's print (our price less the last print at or before the send). `t0` and the reference price are the **order's own blow** (`t_blow_ms` of the run's `blow-orders.tsv`), not a stick matched from `marks25.tsv` (the verifier: 8 of 253 lots were matched to a wrong stick). Under **0.244** = left out. No mark (no own blow, or the last print is at our price) = apart, counted.
- **Refused orders** (the last print at or before send + 4 ms is strictly beyond our price: a post-only exchange refuses it) stand apart, in neither side.
- **Second border, named now:** under **0.01** (nothing of the return stood 4 ms earlier), the one border where the left-out lots lost money on the five days (-13.1 R, 16 sends, the verifier's count). Same bar.
- **Neighbours, beside and not chosen from:** 2 / 6 / 8 / 16 ms instead of 4; borders 0.1 and 0.366.
- **Every row** carries lots, different sends (the four grids repeat a send), stops and R.
- **Days:** 1 October - 18 December 2026 without 1 Oct, 1 Nov, 1 Dec, 8 Dec, 9 Dec. LYNUSDT out; the bans as stored in the orders. The orders: live's stored ones, `exit-ahead/out/orders.tsv`, four grids, sum / 4.
- **Bar** (both named borders): the share of filled lots stopped within 1 s of the fill in the left-out part at least **1.5 times** the kept part, the 95 % band (by coin-days) above 1.0, **and** the left-out lots' money at or under **0 $**.
- **Prediction (guess):** the share ratio about 1.5 - 2 (under the 3.4 of the five days, which were looked at first); the left-out lots earn money all the same (they did on the five days, +66 R), so the bar fails on its money half.
- **Item 3b, wait instead of skip** («не входили с лимитками там, где палка ещё летит»). A send with a low mark (under 0.244, not refused) is held. At every later ms the held order goes if the price stands 2 % or more back from the running extreme (live's own rule; a new extreme asks for a new 2 %) **and** the mark there (the return as of 4 ms earlier over the return now) is 0.244 or more; it is sent at that extreme and stands 4 ms later. Given up 60 s after the last new extreme. Counted from prints: held sends sent later at the same extreme, at a further one and by how many %, never; the wait; stored fills that fall before the held order stands (lost fills), their money and stops. **No new fill or exit is computed** (no replay of one order exists): a further key in the blow engine would be needed (hold the bounce send until the print-only return 4 ms older reaches 0.244).
- These days are not unseen: live's lots on them have been read many times for other marks. They are unseen for this one.

Money in $ = `usd` x `net` of the stored fill (a grid, the 500 $ deposit: 1 R = 5 $ = 1 %). A filter over stored fills is not the engine: a send not made changes which sends follow (one try a stick after a fill).

Code `looks/src/tipquotes/speed.rs` (`alpha-look tip-quotes --stage speed-blind|speed-read`), tables `return-speed/`.
