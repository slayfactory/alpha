# TK-1125 / H-587: how fresh the return is, prints alone, all stored days

**Result: on the fine step, the one live trades, the mark shows nothing here (stopped within 1 s 0.98 [0.73 .. 1.47] times as often; not shown, which is not «no effect»: the five days had 3.20). Over all rows 1.22 [1.03 .. 1.48] (34 of 100 filled against 28; bar 1.5, not met), and that is the coarse step's, mostly its shorts. The left-out lots earn +235 R of +412 R a grid: skipping by this mark loses money on both steps.** Freeze: b488e199b (mark, borders, bar, item 3b) and 204f16792 (blind counts), both before the reading.

Mended after the verifier (`docs/research/reviews/tk1125-verifier-2026-12-26-tip-quotes.md`): the fill is the run's own (`t_gone`), not a print of the arrival's own ms, which in the engine is before the order (937 of 5 003 filled lots differed). It moved 1.24 to 1.22 and the item 3b lost fills; no conclusion changed.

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

## Blind counts (no print after a send's arrival read; `return-speed/speed-blind.md`)

Test days, a grid: **775 lots left out, 454 kept** (787 / 467 different sends), 22 with no mark. No stored order is refused (0 of 3 124 a grid). Under the second border 613 left out, 616 kept. At a kept share of 0.2 (model) 80 % power shows a ratio of **1.35 (1.43 with clustering x 1.5)**: the 1.5 bar is within reach on all rows, long and short about 1.5 - 1.6, fine step 1.6 - 1.8, one month 1.6 - 1.9.

The code gives the five seen days back: by the own blow prints leave out 133 lots / 33 stopped and keep 116 / 8, +56.7 and +93.6 R, the verifier's figures.

## Reading (`return-speed/speed-read.md`; per order `/data/tk1125/return-speed/speed-lots.tsv`)

Test days, a grid (sum of four grids / 4). 1 R = 5 $.

| under 0.244 against the rest | filled, left out / kept | stopped <= 1 s of 100 | ratio [95 %] | money left out / kept, R |
|---|---|---|---|---|
| all | 775 / 454 | 34 / 28 | 1.22 [1.03 .. 1.48] | +235 / +172 |
| long | 395 / 222 | 33 / 31 | 1.06 [0.84 .. 1.37] | +161 / +94 |
| short | 380 / 232 | 36 / 26 | 1.41 [1.11 .. 1.88] | +74 / +78 |
| fine step (< 0.01 %) | 226 / 146 | 28 / 29 | 0.98 [0.73 .. 1.47] | +87 / +71 |
| coarse step | 549 / 308 | 37 / 28 | 1.32 [1.09 .. 1.65] | +149 / +101 |
| without the two best coin-days | 759 / 423 | 34 / 27 | 1.26 [1.05 .. 1.53] | +222 / +146 |
| border 0.01, all | 613 / 616 | 34 / 30 | 1.14 [0.96 .. 1.36] | +179 / +228 |

- **Months** (all): 1.22, 1.27, 1.16; no month's left-out part loses money.
- **Different sends** (the four grids repeat a send): 787 left out with 270 stopped, 467 kept with 130.
- **Neighbours, not chosen from:** 2 / 6 / 8 / 16 ms give 1.20 / 1.21 / 1.16 / 1.08; borders 0.1 and 0.366 give 1.13 and 1.25. No cell of them leaves out money-losing lots. Thirds of the mark: stopped 34 / 34 / 26 of 100.
- **Not only the age of the extreme:** age alone (young against older) 1.09 [0.93 .. 1.29]; inside each age the left-out part still dies more (34 / 29 and 36 / 27).
- **What the rule loses:** of the left-out lots 381 won money (+3 232 $, 54 of them stopped later) and 394 lost it (-2 056 $, 212 stopped within 1 s, -1 167 $). The skip gives up 1.6 $ of gain for each 1 $ of loss saved.

## Item 3b, wait instead of skip (counts from prints only)

| held orders, a grid | sent at the same extreme | sent at a further one (further by: median / 90 %) | never | wait, ms (median / 90 %) |
|---|---|---|---|---|
| 1 615 | 995 | 620 (0.51 / 2.83 %) | 0 | 4 / 106 |

- **Lost fills** (a fill in the ms the held order arrives counts as lost): 353 stored filled lots a grid fill before the held order stands; they earned **+375 $ (+75 R)**, 139 of them stopped within 1 s (of 394 stops in all).
- The median wait is 4 ms: with no new print the return is 4 ms old 4 ms later, so most held orders are only late, not filtered.
- **What waiting earns is not counted:** the 620 orders at a better price and the later fills need their own exits. No replay of one order exists; the blow engine needs a key that holds the bounce send until the print-only return 4 ms older reaches 0.244.
- **A robot cannot do all of these counts** (the verifier, a grid): 333 of the 1 615 held sends leave in silence (no print in that ms), 49 would be refused (counted here as sent), and half wait just 4 ms, which is only a slower robot.

**What the replay fixes beforehand** (the verifier's five points; the definition for the next run):
1. **Refusal.** The held order also flies 4 ms; beyond the price at the arrival, post-only refuses it, the robot learns it 4 ms later and goes on (the engine's `bx=2`; 49 cases, 22 on the fine step).
2. **Silence.** A robot cannot tell silence from a late line (37 of 100 prints of our sends come later than 4 ms). Send only in a ms that has a print (the engine's `bn`), or pay the lateness. The verifier's counts for print-only sends: 919 same / 677 further / 19 never, wait 4 / 441 ms (half / 90 %), lost fills 399, +559 $.
3. **A control.** The same low sends held a plain 4 ms without the mark, beside the wait: the stored delay curve has 200 % at 4 ms and 115 % at 8 (`delay-curve.md`), so the wait must not be blamed or praised for the delay.
4. **The life.** The order ends by the wave's close, not 60 s after the last extreme (2 sends differ).
5. **The fill** by the engine's rule (the run's `t_gone`), not a print of the arrival's own ms.
- A filter over stored fills is not the engine: a send not made or made later changes which sends follow.

Money in $ = `usd` x `net` of the stored fill (a grid, the 500 $ deposit: 1 R = 5 $ = 1 %). A filter over stored fills is not the engine: a send not made changes which sends follow (one try a stick after a fill).

Code `looks/src/tipquotes/speed.rs` (`alpha-look tip-quotes --stage speed-blind|speed-read`), tables `return-speed/`.
