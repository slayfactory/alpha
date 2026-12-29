# TK-1125 verifier: the launch page at the 6 ms road - LAND with texts

Branch `t3/tk1125-launch-2` @ db035e70ede05e496972f24901cf6325685dfca9 against `origin/master` 3a2f78910 (the merge base, so the merge is the tree CI built). GC and Quality: success on that SHA, read by me. Seen days only, no engine run, nothing sent to an exchange.

Scope vs owner words: «Да под реальнуб задержку» -> the page and the switch-off line move to 6 ms; «меня интересует всегда просадка и риск ревард» -> every row is fall / risk-reward / $; «думать над запуском в прод» -> ladder, exchange rules, a plan of timed orders that sends nothing.
Speed first: the critic's stored lot dumps (srv `/tmp/tk1125-crit6/dump`), one small Rust program of mine, 39 s for all roads on 3 threads, 17 GB free; `alpha-look` was not rebuilt.

## 1. The count behind the line: holds

Mine = one queue of closes, sends and fills in time order (a send reads only what has closed), the brake written again from the page's words, my own random numbers. Half and quarter lots are the full lot scaled. 4 000 histories a grid, mean of four grids.

| called within 300 lots, % | page | mine, the page's blocks | mine, 3 days from any day |
|---|---|---|---|
| sound, 6 ms, new line, both ranges | 4.9 | 5.0 | 3.5 |
| the same, February - July / October - December | 3.0 / 25.3 | 3.1 / 25.2 | 1.8 / 23.5 |
| sound, 6 ms, old line, both ranges | 25.1 | 24.9 | 21.4 |
| the same, February - July / October - December | 18.0 / 64.0 | 17.7 / 63.6 | 14.4 / 66.5 |
| sound, 6 ms, 0.495 / 7.9, both / October - December | 8.2 / 4.3 | 8.1 / 4.4 | 6.0 / 9.2 |
| sound, new line, 4 / 8 ms | 0.2 / 31.4 | 0.2 / 31.4 | - |

- The stored path by the new line: October - December lot 163 on all four grids (old line 122), February - July never. Mine is the same.
- Lots of the 6 ms cell: 1 434 / 1 435 / 1 432 / 1 433 and 451 / 451 / 451 / 450 a grid, as in `road-live.tsv`; `LYNUSDT` 0.
- Rows from the lots: with the brake 7.9 / 1.87 / 3 468 and 8.0 / 2.01 / 846; without 12.4 / 1.83 / 3 789 and 11.4 / 1.98 / 1 011. The page prints the critic's 7.8 / 1.86 / 3 469 and 8.0 / 2.01 / 848.
- Read in the code: the brake is a fresh `Replay` in each redraw, its times moved with the lots; a size is read at the send from what closed at or before it; the look is after every closed piece from the 20th lot; blocks are 3 days, a range drawn by its days. No look ahead found.

## 2. Half of the fast fills missing: holds

Median lot 205 on the page, 207 mine; 8 in 10 by 366, mine 366; 2 / 14 / 71 / 95 % by 50 / 100 / 300 / 600 lots, mine 2 / 14 / 71 / 95. By range the median is 248 and 137 (`road-soon.tsv`), mine 253 and 137. All cells of both tables of section 5 equal `road-called.tsv` and `road-soon.tsv`.

## 3. The exchange's rules: hold

- All eight rows of `road-quota.tsv` recounted with my own script: orders, fills, cancels, under 5 s, 15 a symbol, 37 and 262 - 263 in all, symbol-windows with no fill: equal. The last column checked on grids 0 and 750: equal (0, 0, 54, 55).
- Resting at once in cell 8506: 8 and 16 at most, so 5 000 / 1.2^15 = 325 stands.
- The official text, read by me from the exchange's own article feed (the page itself answers 202 to a script): [Binance Futures Trading Quantitative Rules](https://www.binance.com/en/support/faq/4f462ebe6ff445d4a170be7d9e897272), last changed 31.08.2026. Every threshold, N, answers 3 and 6, the 5 minutes, 2 hours, 10 symbols, 50 contracts and -4400 are as quoted.

## 4. Other numbers

- 7 ms is named a mix of the 6 and 8 ms lots, one toss: yes. Section 1's «three additions» and row 1a agree with the critic of the road and the table.
- AWS Tokyo, price file of 28.12.2026: 0.0054 / 0.0061 / 0.0068 / 0.0136 $/h: equal; 0.25 $ a day and 8 - 14 $ a month follow. The 0.005 $/h of the address was not re-read.
- **45 blows of 3 % a day is wrong: it is the count of 5 % blows.** Stored sends, grid 0: 5 % and more 44 | 46 a day (cell 8506); 3 % and more 188 | 166 a day (cell 8706), 166 | 143 with one order a coin in 60 s. The number came from the critic of the road, section 4. It helps the plan: about 150 orders in one day, not 45.

## 5. Bounds and code

Last send read 18 December 2026; no day of 2025 read; no key; nothing sent. The new option's conflicts name real options; no unused function found. One caveat of master was lost (text 2).

## Texts (none blocks; exact words)

1. `timed-order.md:11`: «one day: about 145 - 165 blows of 3 % a day at one order a coin in 60 s (stored sends, one grid; blows of 5 % are about 45); on the quiet side one order an hour on a quiet coin (24), the same day». Below, instead of «with 45 orders the 99th of 100 is one order»: «with about 150 orders the 99th of 100 is one or two orders».
2. `launch.md`, after «After lot 300 the line has no count, as before.», the caveat master had, at the new line: «The unseen days' one lot (57.5 $, 64 by the book) is 11 - 13 % of 500 $: **at full size it alone crosses the 8.6 % line of a sound robot.**»
3. `launch.md:182` and `:189`: a blank line before each. Without it both paragraphs, the main caveat among them, are drawn as a row of the table above.
4. `launch.md:14` and `timed-order.md:20`: «3.7 | 3.3 ms». 3.7 is February - July (358 sends), 3.3 autumn (106); the page's order is February - July first.
5. `launch.md:8`: «(about five weeks)» for «(about a month)»: such a robot fills 6.4 | 4.7 lots a day, so 205 lots are about 35 days.
6. `launch.md:127`: «(their cancel ratio is taken as 1.0, the upper edge)»: under 5 s are 1 767 - 1 792 of about 3 900 stored cancels.
7. `launch.md:20`: bad case of October - December at 4 ms «(7.5)» beside 1 372 $ (`brake.md:26`); 7.7 belongs to the critic's 1 381 $.
8. `timed-order.md:25`: «more $ on both ranges, more $ per $ of bad case on February - July only; to be re-counted before any reading».
9. `brake.md:13` and `:127` still give 0.575 / 7.5 as the launch line: add «replaced on 29.12 by 0.540 / 8.6 at 6 ms, `launch.md` §5».
10. `В-396` and `В-397` stand only on `t3/tk1125-delay-tail`: land it first or name the branch beside them.

## Not checked

The choice of the line (the critic's). The rule that found 0.540 and 8.6: I recounted the calls of the found numbers, not the search. The tables of section 3 on the 10-second limits and rows 2 - 14 of section 4, unchanged from master. The executor's srv outputs are gone, so the git tables were compared with my count, not with their files.
