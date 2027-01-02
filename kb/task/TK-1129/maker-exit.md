# TK-1129, H-661: the colour exit asks a maker's price first (2.01.2027)

**Best working variant: the main cell (post-only at our best price, 100 ms, then market), and it is worth nothing to build: +22 | +10 $ a year on the base below, which is since replaced (its exchange stop sold at the bounce; right base: [stop-further.md](stop-further.md)).**
**On the repaired-anchor base (replaced too) the registered rule is not met: February - July 3375.6 -> 3372.8 $ (v4), 6974.4 -> 6964.1 (C), dealt +13 | +3 $ a year. Not recounted on the right base.**
Backtest, 1.02 - 31.12.2026, one 500 $ deposit with growth, four grids, launch brake, door 4 / 11 ms at 294 prints, engine's exits, limit stop.
Cells: largest fall % / risk-reward / $ / lots. Both base rows equal `money-by-ms.md`'s to the cent. Registered before the run: PS-1581; entry L-1244.
## Ceiling, by the same dealing
| | colour lots | every one filled at once at the ask | 1 bp on them | spread at the decision, mean |
|---|---|---|---|---|
| version 4 | 52 % | +444 $ (9.6 % of the year) | 25 $ | 34 bps (Feb - Jul 21, Oct - Dec 30) |
| C | 52 % | +640 $ (7.7 %) | 55 $ | 24 bps (16, 28) |

The fee difference is 2.1 bps; the spread is the last buyer's print against the last seller's before the bar's end.
## What the order met (year)
| | T | lots filled whole / part / refused | coins filled | gained on the filled, bps | lost on the missed, bps |
|---|---|---|---|---|---|
| v4 | 50 | 17 / 9 / 2 % | 20 % | 5.1 | 0.2 |
| v4 | **100** | 25 / 10 / 2 % | 28 % | 6.4 | 0.4 |
| v4 | 250 | 37 / 11 / 2 % | 41 % | 8.6 | 3.5 |
| C | **100** | 18 / 11 / 2 % | 22 % | 4.3 | 0.2 |

Against today's market sale, the 2.1 bps of fee in. A filled order gains 4 - 9 bps, not the ceiling's 18 - 24: our reading - it fills when the price comes to us, where the market does nearly as well (not measured apart).
## All cells
| version 4 | February - July (chosen on) | 1.10 - 18.12 (check) | year |
|---|---|---|---|
| today: market | 7.24 / 1.80 / 3096 / 1274 | 7.92 / 1.71 / 738 / 368 | 8.27 / 1.80 / 4615 / 2153 |
| **100 ms, best price (main)** | 7.24 / 1.80 / 3101 / 1274 | 7.91 / 1.73 / 745 / 368 | 8.24 / 1.80 / 4637 / 2152 |
| 50 ms | 7.24 / 1.79 / 3092 / 1274 | 7.92 / 1.73 / 740 / 368 | 8.24 / 1.80 / 4619 / 2152 |
| 250 ms | 7.25 / 1.80 / 3100 / 1274 | 7.90 / 1.74 / 755 / 368 | 8.17 / 1.80 / 4635 / 2154 |
| a step nearer, 50 ms | 7.24 / 1.79 / 3093 / 1274 | 7.92 / 1.73 / 740 / 368 | 8.24 / 1.80 / 4618 / 2152 |
| a step nearer, 100 ms | 7.24 / 1.80 / 3100 / 1274 | 7.91 / 1.73 / 744 / 368 | 8.24 / 1.80 / 4637 / 2152 |
| a step nearer, 250 ms | 7.25 / 1.80 / 3094 / 1274 | 7.90 / 1.73 / 752 / 368 | 8.18 / 1.80 / 4629 / 2154 |
| upper bound: a print AT the price, 100 ms | 7.24 / 1.80 / 3105 / 1274 | 7.91 / 1.73 / 746 / 368 | 8.23 / 1.80 / 4648 / 2152 |
| fees 0.02 / 0.05: market \| main | 2993 \| 3001 $ | 743 \| 742 $ | 7.97 / 4493 \| 7.85 / 4506 |

| C | February - July | 1.10 - 18.12 | year |
|---|---|---|---|
| today: market | 7.67 / 1.69 / 6368 / 2750 | 7.74 / 1.75 / 880 / 593 | 9.69 / 1.68 / 8334 / 4277 |
| **100 ms, best price (main)** | 7.67 / 1.69 / 6370 / 2750 | 7.70 / 1.75 / 882 / 592 | 9.77 / 1.69 / 8344 / 4278 |
| 50 ms | 7.67 / 1.69 / 6370 / 2750 | 7.72 / 1.75 / 878 / 592 | 9.61 / 1.68 / 8339 / 4276 |
| 250 ms | 7.67 / 1.69 / 6374 / 2750 | 7.70 / 1.75 / 885 / 592 | 9.61 / 1.69 / 8353 / 4278 |
| a step nearer, 100 ms | 7.67 / 1.69 / 6369 / 2750 | 7.70 / 1.75 / 883 / 592 | 9.80 / 1.69 / 8351 / 4278 |
| upper bound, 100 ms | 7.67 / 1.69 / 6375 / 2750 | 7.70 / 1.75 / 885 / 592 | 9.77 / 1.69 / 8357 / 4278 |
| fees 0.02 / 0.05: market \| main | 6230 \| 6233 $ | 842 \| 851 $ | 9.92 / 8109 \| 9.80 / 8140 |

Year, long | short: v4 today 7.11/1.92/3366 | 11.07/1.58/1249, main 7.11/1.92/3392 | 11.14/1.58/1245; C today 11.39/1.77/6369 | 12.86/1.50/1966,
main 11.19/1.78/6385 | 13.08/1.50/1959 (long 1326 and short 826 lots for v4, 2857 | 1420 for C).
By month of exit (fall % / R:R / $), today -> main (August, September, late December: shown only):

| month | version 4 | C |
|---|---|---|
| 02, 03 | 5.61/1.77/256 -> 5.57/1.77/255; 5.09/2.07/286 -> 5.23/2.02/285 | 6.10/1.75/339 -> 6.03/1.74/339; 5.49/1.66/432 -> 5.40/1.65/432 |
| 04, 05 | 6.85/1.66/814 -> 6.87/1.66/824; 3.86/1.89/681 -> 3.83/1.87/681 | 5.67/1.67/1628 -> 5.66/1.67/1630; 4.20/1.75/1411 -> 4.23/1.74/1412 |
| 06, 07 | 5.88/1.68/689 -> 5.98/1.71/684; 7.24/1.92/371 -> 7.24/1.91/371 | 5.61/1.64/1664 -> 5.61/1.64/1660; 7.67/1.71/895 -> 7.67/1.71/897 |
| 08, 09 | 6.29/1.53/500 -> 6.29/1.53/504; 7.76/1.79/111 -> 7.77/1.81/116 | 8.39/1.46/862 -> 8.39/1.48/872; 9.69/1.31/38 -> 9.77/1.34/36 |
| 10, 11 | 7.92/1.83/321 -> 7.91/1.84/322; 3.42/1.77/179 -> 3.38/1.81/181 | 5.82/1.96/475 -> 5.81/1.95/472; 7.74/1.61/155 -> 7.70/1.62/157 |
| 12 | 5.22/1.73/408 -> 5.24/1.75/413 | 5.35/1.64/436 -> 5.29/1.64/436 |
## What a live bot would need
1. A post-only sell (buy for a short) at the book's best price on our side, reduce-only, for the lot's rest (`GTX`).
2. After 100 ms: cancel; the market order takes the quantity the cancel's answer says is left. The model sends the rest at T itself; the bot waits for the cancel's answer, about 7 ms more, not counted.
3. A refused post-only -> market at once; the exchange stop stays and must not sell the filled part twice.
4. Our order's fills from the account stream; journal words for asked / refused / part / cancelled.
5. Orders per exit: 1 if filled whole, 3 (limit, cancel, market) in about 75 % of exits; today 1.
## Not checked, and what next
- The engine's exit difference by parts: [exit-gap.md](exit-gap.md). The +74 ... +179 $ of the maker's share were raw lot $ added by hand, neither dealt nor registered: no claim.
- The queue at our price is covered only by «a step past»; our own order's pull on the price is not modelled. Next: split the engine's difference into book walk and timing on the stored colour exits; live dummies of one post-only order at the exit.

How: `xdoor money ... 4,11,294:maker` + `xdoor maker-sum` (`looks/src/bin/xdoor/maker.rs`, 7 tape tests), glue `tools/p42/tk1129/maker-exit.sh`,
`maker-exit-page.py`; rows `maker-exit/rows.tsv` are the old anchor's (commit 7f185f297): this head gives another base. The repaired years' lot tables are gone from srv: a re-run traces 5289 | 9466 $.
