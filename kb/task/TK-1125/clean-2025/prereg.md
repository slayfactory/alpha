One reading of 28 June - 11 December 2025, TK-1125: frozen sets and marks. Full page: `kb/task/TK-1125/clean-2025.md`. No print, book, bar or price of these days was read before this section.

**Days.** 29 June - 11 December 2025 count (166 days); 28 June only warms books, bars and price steps. One pass at 4 ms (headline) and 8 ms (beside), one reading. No second pass except for a technical fault written before the rerun.

**Common.** The rules of `spec-v9.md` with the post-only order of H-621, `bx=4` with the crossed list. Every contract of the store, `LYNUSDT` out. List: price step / our price < 0.0001 (step = the day before's; coarsest {1,2,5}x10^k, at most a tenth of the day's first print, with >= 80 % of prints on it). Blow 5 % against the last print >= 1 000 ms old, one a coin and side in 60 s. Extreme = the furthest print; 2 % back. One post-only limit, refused only if the other side's best quote crosses or equals, sent again at once if the bounce was already seen; filled by a print beyond by more than half a step with the taker against us. Size min(500, 5 / (s + 0.00049)) $, not over the takers' $ at our price or past it in [fill, fill + 1 000 ms). Stop s = a quarter of the blow, in [0.3 %, 5 %], sent no earlier than the fill's news. Exit MACD 12/104/42 on 0.25 s bars (warmed 1 040 s), book walk for our size; no book = our side's print, 2 steps worse, less the worst quarter of the walk's gap in the coin's volume band (cell 1504). Order life MACD 6/52/21. 500 $ a grid, 4 grids (125 / 187 / 0 / 62 ms), $ and fall = mean of four, 10 lots a side, one a price, no reinvestment. Fees maker 0.014 %, taker 0.035 %; funding not read.

**Sets.**

| set | 1 live | 2 version 4 | 3 v4, limit 0.25 % better | 4 autumn's choice | 5 v4, third at 1.5 R |
|---|---|---|---|---|---|
| limit | at the extreme | 0.05 % short of it, rounded to the extreme | as 2 | at the extreme | as 2 |
| long on a coin off the list | no | 240 min range before the stick's minute < 10 % | as 2 | 480 min, < 15 % | as 2 |
| 1 s of life, list lots | no | yes | yes | no | yes |
| size x min(1, book $ extreme..stop / border), list lots; border 35 425 $ long, 50 067 $ short | no | yes | yes | no | yes |
| stop's sale | market | limit at the stop, 100 ms, then market | limit 0.25 % better, 100 ms | limit 1 % better, 100 ms | as 2 |
| early take, long, list lots | none | a third at 2.5 % | as 2 | none | a third at 1.5 R |
| early take, short, list lots | none | a third at 2.5 % | as 2 | the whole lot at 1.5 R | a third at 1.5 R |

The stop's limit: level = the stop's price moved by the set's offset, arrives trigger + flight, waits 100 ms, fills a whole step past on takers' coins at the maker fee, the rest to market; if the stored market sale is already at the limit or better for us, that sale stands. The early take: limit rounded away to the step, standing from fill + 2 flights, filled a whole step past by the other side's takers, strictly before the stored exit; R = s.

**Columns beside the sets:** 2n (set 2 without the still coin), 6 (limit 0.25 % better and third at 1.5 R), 7 (2n with the limit 0.25 % better), 8 (2n with the third at 1.5 R), 9 (2n with both), and F = set 2 with both borders doubled, for every lot, the still coin's longs included.

**Print for every set and column:** $ and % of 500 $, largest fall $ and %, risk / reward, longest losing run, lots, lots without a book, the one-in-twenty bad case (the largest fall one draw in twenty exceeds, 4 000 draws of 3-day blocks); by month, long / short, list / still.

**Absurd price, applied by code to all alike:** a lot any of whose sales, under any set, is priced more than 10 % away from the median price of its contract's prints in the 1 000 ms before the sale's arrival (none: the last print before) leaves every set and column; each is listed; every mark is also printed with the rule off, and a mark that changes with it off is «too few to say».

**Open lots:** a lot with no exit before 11 December 24:00 UTC is sold at the last print before that time, taker fee; listed.

**Marks** (4 ms; thresholds compared unrounded; order A, B, C, D, F, E; between keep and drop = too few to say: nothing changes and these days are not read again for it). A and F against set 2 as frozen. B, C, D are steps: M0 = set 2; B: M0 against M0 without the still coin, M1 = the kept one (M0 on too few); C: M1 with the limit 0.25 % better against M1, M2 = the kept one; D: M2 with the third at 1.5 R against M2.

| mark | keep | drop |
|---|---|---|
| A: version 4 - live | $ >= +450, fall not above live's, risk / reward not below | $ <= 0, or fall above live's by > 4 points with risk / reward below |
| B: still coin, with - without | $ >= +390 and fall not larger by > 4 points | $ <= 0 |
| C: limit 0.25 % better | $ >= +60 and fall not larger | $ <= 0 |
| D: third at 1.5 R | risk / reward higher, fall not larger, $ not lower by > 40 | risk / reward lower and fall larger |
| F: border x 2 | largest fall and bad case not above set 2's, risk / reward not below, $ x (set 2's bad case / F's) not below set 2's $ | any one fails |
| E: autumn's choice - live | $ >= +450 | $ <= 0 |

Fall points are % of 500 $. At 8 ms: a lever kept at 4 ms whose $ difference is <= 0 at 8 ms is kept «at 4 ms» only. A - E are also printed for 1 October - 11 December alone, with no mark of their own.

**Said, not a mark:** $ under set 2's column; version 4's fall over 20 % of 500 $; its risk / reward under 1.6; longest losing run over 12.

**Trials.** The sets and marks were chosen on February - July and October - 18 December 2026. This is their first reading on other days; the absurd-price threshold and the order of marks were fixed before it.

## Drop basis

Left out: `LYNUSDT`; contracts with price step / our price >= 0.0001 from the list (their lots are read only as the still line's where the set has it); 28 June's lots; lots the 500 $ deposit refuses; absurd-price lots by the rule above (listed). Kept and charged: lots without a book. Their counts are not known before the run and are printed by the pass.
