# TK-1125 / H-600: live's open lots taken together

Owner words: «мы щас ищем взлом для вот этой стратегии где купить в конце палки так чтобы ебало себе не сломать если что» · «то есть 2 плечо берем и у нас 64% просадка? то есть ликвидация» · «поверхностные выводы ложно положительные ложноотрицательные не нужны» · «проверь еще с ебаным шагом цены монеты».

## Plan, frozen before any result was read (26.12.2026)

**Thesis.** Sticks come in crowds, so 1 % of risk a lot may not bound the deposit: marked by the price every moment the fall may be deeper than the closed trades show, and the lots taken late in a crowd may add more to the fall than they earn.

**Data.** `/data/tk1125/exit-ahead/out/orders.tsv`: live's stored orders (cell 1504), four grids 0 / 250 / 500 / 750, each a deposit of its own; `fine` 1 = live's coins (price step under 0.01 %), all contracts beside. 1 October - 18 December 2026, seen days. LYNUSDT is not in the file. For a filled order `t_gone` is the fill (`exit_ahead/orders.rs` keys the lot by it) and `t_out` the end; `live` is the stored $. Prints: the tick store, between a lot's fill and its end. Code `looks/src/openloss/` (`alpha-look open-loss --stage blind | read`).

**First number.** The stored fine lots must give 857.3 $ a grid on the 69 days (79 days without 1 - 10 November); else the reading stops.

**Mark (step 2).** Each open lot at every print of its coin, at the last print of the side it would go out to (a long: a sale into the bids), less the maker fee of the entry and the taker fee of the way out; at its end the stored $. Deposit = 500 + closed + open, taken after every ms; the prints of one ms also in the worst order. Sizes 1x, 2x, each with and without reinvesting (the lot grows with the closed deposit). Liquidation, a stated rule in place of the venue's tier table: cross margin, the deposit at or under 2.5 % (also 5 %) of the open notional at the mark plus the closing fee. Last prints stand in for the venue's mark price (harsher inside a stick). At 2x the 500 $ standing rule is doubled with the lots.

**Crowd (step 3).** R = stored $ over the $ this lot risks to its stop, fees in. By lots of its side open at its fill and orders of its side resting at its send (0, 1 - 2, 3 - 5, 6+); 95 % bands by chains of fills (gaps under 60 s; the four grids' copies are one chain).

**Cap (step 4), the one with a word.** At most 3 lots of one side at once, fine step: the fill that makes three takes the side's resting orders back (4 ms of news, 4 ms of flight; fills before stay), and no order of that side is sent while three are known open. Word = income over the marked largest fall (means of the four grids) less live's, 95 % band over 2 000 draws of 7-day blocks: **better** (band above 0), **worse** (below), else **not told**. Beside, no word: caps 1, 2, 5, 10; 5 $ split over the side's resting orders; both sides counted together (3 and 5); all contracts with one 500 $ deposit, and without the 500 $ rule.

**Attacks (step 5).** Without each grid's worst window (the chains of the lots open at live's trough); without 4 December; each grid; prints of one ms in the worst order; live cut to the cap's income or fall (size alone); rows read.

**What is not modelled.** The 27 fine fills the stored run refused for the 500 $ deposit are not in the file, so a cap cannot win them back. A withdrawn order is not sent again. No rule of ours removes a trade from live's reading.

## Blind counts, known before any result (`open-loss/blind.md`, times, sides and $ only)

- **Fine step (live's coins): at most 1 long and 2 short lots open at once, $ standing at most 0.9 of the deposit (1x, no leverage).** No window of 3 lots a side on any grid in 79 days.
- **So the named cap of 3 takes away no lot, fine step or all contracts under one 500 $ deposit: live's 500 $ rule already is the tighter cap. Its word will be «not told» with a difference of exactly 0, and that is known now.** The named cap is kept as the brief has it. Caps that do bind there: 1 a side (1 lot a grid fine, 28 all).
- All contracts with no 500 $ rule: up to 14 lots a side and 20 together, $ standing up to 12.7 deposits (99 of 100 of the busy time: 3.5); 3+ lots a side in 15 - 22 windows each way on 4 days; cap 3 takes 84 lots a grid from 4 chains.
- Power (model): step 3 on fine has 4 lots with a lot already open (1 chain) and 34 with orders resting (6 chains): nothing under 1.7 R a lot is seen; all contracts under 1.2 R. Step 4: the ratio's band cannot be sized from counts; the $ a cap changes are seen only above the sizes in `blind.md`, cap 3 no rule 887 $ a grid. Expected unclear.

## Result (26.12.2026, one pass after the plan; seen days; a reading, not a closure)

**No: on live's coins the open lots do not take the deposit deeper than the closed trades show: 52.9 $ (10.6 % of 500) under the highest closed balance, against 52.4 $ (10.5 %) by closed trades** (measured; mean and worst of the four grids are the same). The lowest the deposit ever stood is 494 $. The fall of 67.5 $ (13.5 %) from the marked high counts open paper profit that the way out did not keep. Full tables: `open-loss/read.md`. The plan's own measure is the 67.5 $ (deeper than the closed trades by 15 $); the fall under the closed high was added after the plan, because only closed money can be lost.

**Why.** At most 1 long and 2 short lots are open at once and at most 0.9 of the deposit stands: a lot is about 5 $ over its stop, and live's rule refuses a fill on top of 500 $. A lot lives 58 s at most.

| one 500 $ deposit, mean of the four grids | income $ | under the closed high, 1x | the same, 2x | from the marked high, 1x / 2x | least left over a 5 % margin at 2x, started at the worst moment |
|---|---|---|---|---|---|
| live's coins | 949 | 52.9 $ (10.6 %) | 105.8 $ (21.2 %) | 13.5 % / 27.0 % | 363 $ |
| all contracts, 500 $ rule | 1 634 | 104.3 $ (20.9 %) | 208.5 $ (41.7 %) | 21.5 % / 42.9 % | 241 $ |
| all contracts, no 500 $ rule | 2 241 | 126.4 $ (25.3 %) | 252.8 $ (50.6 %) | 26.4 % / 52.8 % | 47 $ |

- **Liquidation at 2x: none on live's coins** (model, verifier: the venue's tiers of 26.12, last and mark price). Started flat at the closed high the deposit dies at 7.3x (by the mark 9.0x); with the worst jump of any stick of the 79 days on top at 3.3 - 3.6x, so 3x is the edge. All contracts with the 500 $ rule: none on this path (3.9x), but a 1 s delay in the worst jump kills it at 1.8x. Without the rule the row cannot be traded at 2x: the venue asks up to 1 088 $ to open it. No row reaches the owner's «64%».
- **A lot's stop slips.** Risk 5 $, the worst closed lot on live's coins is -17.4 $ (IRYS), worst open -19.7 $ (AIN, -3.9 R); all contracts -36.2 $ and -37.0 $ (-7.4 R).
- Worst inside live's coins: minute -30.8 $ (13.10 15:20), day -29 $ (07.11 or 13.10), the fall's trough 24.10 01:30:47 with one long (IRYS).
- Reinvested (% of the peak, marked): live's coins 12.7 % at 1x, 23.8 % at 2x; all contracts with the rule 20 - 37 %. The reinvested $ are arithmetic (lots up to millions on small coins), not money the book gives.

**Cap of 3 lots a side: not told, the difference is exactly 0** (known from the blind counts): on live's coins it takes no lot, and with one 500 $ deposit none on all contracts either. There cap 1 takes 1 lot a grid (ratio 14.07 → 14.09) and cap 2 none.

**Where a cap can act (all contracts, no 500 $ rule; beside, no word).** Cap 3 takes 84 lots a grid from 4 chains: income 2 241 → 1 979 $, fall 132.0 → 124.9 $, ratio less live's -1.13 [-6.34 .. +1.26]. Live cut to the same income would fall 116.6 $: the cap is no better than a smaller size. Its 262 $ of lots earned on 4 December (without that day 1 439 against 1 444); its 7 $ of fall is one window of 8 s on 13.10 15:20 (without it 107.4 against 108.3). The 5 $ split over resting orders: fall 107.4 $ for 1 877 $, ratio +0.50 [-9.7 .. +10.2], not told. **The 500 $ rule is the cap that acts:** without it +607 $, 589 $ of it on 4 December (without the day 1 444 against 1 426), at a fall of 126 against 104 $ and up to 6 189 $ standing (12x; 25x at 2x, above what many small coins allow).

**The crowd's lot (step 3): not seen that it earns less; mostly not told.** Live's coins (four grids, 1 625 lots): 4 were filled with a lot of its side open (one moment), 34 sent with orders resting. All contracts, no 500 $ rule: with 3 - 5 and 6+ lots open +0.62 and +0.68 R against +0.29 alone, on 4 and 2 chains; with 6+ orders resting at the send -0.03 R on 3 chains. With the 500 $ rule the crowded groups are not lower either in the pooled rows. The thesis (late lots add more fall than they earn) has no support here, and two to four chains cannot reject it.

## Attacks and limits

- Without each grid's worst window: live's coins fall 65.6 against 67.5 $ (the next place is as deep). Without 4 December: 921 $, the same fall. Prints of one ms in the worst order: the same figures to 0.7 $. The four grids are one market four times, not four proofs.
- Rows read: 13 221 orders, 5 256 lots, 11.4 M prints; every fill has a print through its price in its ms; the stored total returns (857.3 $).
- One path of 79 seen days: a fall is one realization; a crowd worse than 13.10 is not in the data.
- Not checked: funding, the tiers as they stood on each day, a delay over 5 s. The mark price is not always kinder than the last one: on TAIKO (14.12, not live's coin) it stood 16.5 % against us with the last price at 0.3 %. The 27 refused fills are 7 moments: +56.5 $ a grid, the same fall; they come back only if more than 500 $ may stand at 1x lots. A withdrawn order is not sent again here either. All-contract $ of the coarse steps are the engine's model exits, not a walked book.

**Next (leads).** A crowd rule is worth a test only where the 500 $ rule is lifted or the deposit grows; on live's coins at one 500 $ deposit there is nothing for it to cut. The largest fall is nine losing lots in a row with no winner (23.10 19:55 - 24.10 01:30): 40.9 of its 52.4 $ are ordinary losses up to 1 R, 11.5 $ lie beyond; the -17.4 $ lot closed before it. The slip costs the income, not this fall: 239.5 $ a grid beyond 1 R, 183.8 $ of it in 33 lots worse than 1.5 R, 108.8 $ in lots stopped within 20 ms of the fill, where no stop order helps. The next look is the entry of the lots whose book is thin (1.32 against 0.48 $ a lot beyond 1 R, one of 13 cuts, the same days).

