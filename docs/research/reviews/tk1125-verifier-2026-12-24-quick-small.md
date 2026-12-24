# TK-1125, H-539: quick fills at a smaller blow - verifier, 24.12.2026

`t3/tk1125-quick-small-run` @ 720b371709fdf75d7f26c9c212c2db29a8026abf, page `quick-small-draft.md` @ 33840cfc4, result `kb/task/TK-1125/quick-small.md`.

**Verdict: LAND, with the five texts of section 8.** Every number I recounted is right, and «no» is the right word. One sentence is wrong and it is the one about the network: **the order does not stand shorter at 8 ms, it stands the same 18 ms, 4 ms later.** The fall from 1 128 to 192 $ is the market: the best fills are gone 4 ms later. The main beats live only at 5 ms and less.

Scope vs owner words: «почему именно 5%» - answered on these days: 3 % with a short life is not shown to be better. «надо как то придумать чтобы не втыкаться посередине палки если она еще летит» - the quick order does not solve it: 48 % of its lots are stopped, 40 % within a second. «таймер мне совсем не нравится» - the 20 ms are a timer, and the page says so. «высокое соотношение риск прибыль удобнее держать при сбалансированном стопе» - mean win / mean loss 1.54, as live's 1.53: no gain there.
Speed first: the engine turn 5 minutes for four cells and four grids, walk 4, reader 5. My replay: 722 coin-days, 13 flights, under 4 minutes on 3 threads; live's orders 3 minutes more. No engine.
CI of the head: GC success, Quality success (read, not rerun).

## 1. Gates

Counted again from the stored runs: 1504 equal to the stored lots and orders on all four grids, 3300 equal on all four (422 of 422). The engine is H-536's binary by its checksum (2f06fdbd...).

## 2. One grid from raw prints

Own code, grid 0, fine step: arming at 3 %, 60 s of quiet, the end of the ms, flight, refusal, the next send, taking back, stop and MACD 12/104/42.

| | orders | the same end | fills equal in ms, price, arrival, refusals | exit ms equal |
|---|---|---|---|---|
| main, 4 ms | 4 822 | 4 822 | 407 of 407 | 407; with one clock 407 of 407 |
| main, 8 ms | 4 822 | 4 822 | 284 of 284 | 284 |
| live, 4 / 8 ms | 1 234 | 1 233 | 505 of 505 / 457 of 457 | 504 / 456 |

407 is before the note's own cut of the step (341 lots). One blow of 4 823 I do not arm. The coin choice is the engine's list, not recounted. The other contracts are not replayed.

## 3. The fall at 8 ms

**Not our clock.** The taking back also flies: decided 20 ms after the border, it arrives after 24 ms at 4 and after 28 ms at 8. Orders that were taken back stood 9 / 18 / 20 ms (10th, median, 90th) in both cells.

1 128 -> 192 $, lots of one blow side by side (book prices):

| | lots a grid | $ at 4 ms | $ at 8 ms | change |
|---|---|---|---|---|
| fill lost | 177 | 687 | - | **-687** |
| - of these: never refused, the price had been there and did not come back | 92 | 639 | - | -639 |
| fill changed (100 later at the same price, 37 at another) | 137 | 353 | -87 | **-440** |
| the same fill, other exit | 27 | 90 | 93 | +3 |
| new fill | 76 | - | 187 | +187 |

The 92 lost lots are the best of the book: +1.39 R a lot. 36 lots get a price nearer to the market: +1.39 R becomes -0.78.

By cause (own replay, tape prices, 1 447 -> 418 $): the entry alone 4 ms later -914, the exit alone -159. If the refusal were known after 4 ms and not 8: +43.

**It is a slope, not a step** (one clock, tape prices, fine step, one grid):

| flight, ms | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 10 |
|---|---|---|---|---|---|---|---|---|
| main, lots | 512 | 418 | 341 | 313 | 274 | 262 | 240 | 199 |
| main, $ | 2 684 | 1 880 | 1 447 | 1 243 | 786 | 649 | 418 | 248 |
| live, $ | 1 954 | 1 477 | 1 321 | 1 029 | 924 | 803 | 714 | 578 |
| main better than live at an equal drawdown, share of draws | 0.83 | 0.76 | 0.46 | 0.90 | 0.60 | 0.48 | 0.08 | 0.09 |

From 3 to 8 ms every ms costs the main about 290 $ and live about 150. In plain $ the main is ahead up to 5 ms and behind from 6 ms on. **For colocation:** the quick order at small blows needs 5 ms or less; live loses half of its $ from 4 to 8 - 10 ms too, but stays the better one there. Seen days, tape prices, and our own order moves nothing: a direction, not a forecast.

## 4. The draws

- Own code, 20 000 draws: 0.88 against live, 0.85 against 5 % / 20 ms, 0.01 at 8 ms. As written.
- Main less live +174 $: coin-days [-230; 564], 3-day blocks [-130; 470], by coins [-273; 699].
- **One coin carries it.** QUSDT gives 168 of the 174 $. Without it the shares are 0.69 and 0.70, at 8 ms 0.00. The largest day (19 October) gives 89 $.
- **The 0.88 hangs on the exit price.** The same lots at other prices:

| exit price | main $ / drawdown | live $ / drawdown | against live | against 5 % / 20 ms |
|---|---|---|---|---|
| mended book (the note) | 1 128 / 44 | 954 / 52 | 0.87 | 0.85 |
| first book after | 1 178 / 54 | 998 / 46 | 0.81 | 0.71 |
| the worse of the two | 868 / 68 | 789 / 60 | 0.67 | 0.60 |
| the engine's tape | 1 437 / 46 | 1 310 / 34 | 0.46 | 0.45 |

The mended price is the page's, and it is the kindest of the four to the main. So 0.88 is not a near miss of 0.9.

## 5. Read ahead

- Fine step: from the day before for every lot of the main. Live has 2 lots a grid (CTUSDT, 15 $) whose step is the same day's, because the contract has no day before.
- Size: 5 $ over stop and fees, at most 500 $; the cut to the next second's prints makes 10 lots smaller and none larger.
- The exit: the MACD reads closed bars, the stop leaves 4 ms after the fill at the earliest. The deposit refuses 1 lot a grid.
- Nothing found. The fine step itself was picked on these days, as the page says.

## 6. The word

The page: «Neither: no». Reading 2 is missed (0.88 of 0.9), reading 3 is missed (0.01 of 0.5). **«No» is right.** The page's «not shown, never worse» belongs to reading 2 alone. At 8 ms the main is worse than live: -382 $, 3-day blocks [-682; -70], coin-days [-768; +19]. Text 1 says both.

## 7. Rows of the note

Small lots, blows, sizes, stopped losses, months, long and short, every contract: recounted from the stored walk, equal to the rounding.

## 8. Texts

1. `quick-small.md`, replace the first paragraph up to «Mean win / mean loss 1.54 (passes).» by: «**Word, fine step, days seen: «no», not a candidate.** Both readings are missed, and not in the same way. The book at 4 ms: better than live at an equal drawdown in **0.88** of the draws (needed 0.9), than 5 % / 20 ms in 0.85 (needed 0.8, passes): «not shown», not «worse». The network: at 8 ms better than live at 8 ms in **0.01** of the draws, -382 $ (3-day blocks [-682; -70]): worse. Mean win / mean loss 1.54 (passes).»
2. The same, the bullet «8 ms», replace by: «**8 ms:** the order stands as long as at 4 ms (median 18 ms), only 4 ms later, because the taking back flies too. 177 of the 341 fills are lost (-687 $), 137 change (-440), 76 are new (+187), 27 stay (+3). The dearest: 92 lots of +1.39 R whose price had been there and did not come back. By tape prices $ fall evenly with the flight, 1 880 at 3 ms, 1 447 at 4, 1 243 at 5, 786 at 6, 418 at 8; live 1 477, 1 321, 1 029, 924, 714. From 6 ms on live makes more (verifier). Like for like live goes 1 009 -> 575 $, the main 1 081 -> 192.»
3. The same, under «Paired $», add: «The 0.88 is taken at the mended exit price. At the first book after it is 0.81 (against 5 % / 20 ms 0.71), at the worse of the two 0.67 (0.60), at the tape's price 0.46 (0.45). Without QUSDT 0.69 (0.70) (verifier).»
4. The same, «What it does not say», replace the second bullet by: «The fill rests on the 4 ms and on the refusal model: 221 of 341 lots fill in the first ms the order is there, and each ms of flight costs about 290 $ between 3 and 8 ms (verifier, tape prices).»
5. `kb/task/TK-1125.md`, item 29, after «(0.01)»: «; the fall is the market, not the clock: the order stands 18 ms at both; the main is ahead of live only at 5 ms and less (verifier)».

**Before it lands:** no conflict with master 4d2d69491. The branch carries `wall-stand-draft.md` of another page, the same file as on `t3/tk1125-wall-stand`. Item 29 of the card may be taken by H-537 too: look when the second one lands.

## 9. Not checked

- Every contract from raw prints; its rows are the stored walk's.
- The flight table at book prices: it is the tape's, 1 447 $ there stands for 1 128 at the book.
- Whether the refusal by the last print is the exchange's: open since H-536, only live orders show it.
- No other border and no other life was run, as the page asks.

Scripts: srv `/data/tk1125/vq-quotes/qk0.py` - `qk7.py`.
