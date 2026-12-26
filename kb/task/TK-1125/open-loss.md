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
