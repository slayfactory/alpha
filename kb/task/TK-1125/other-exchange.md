# TK-1125 / PS-1517 — did Bybit move too when Binance had its blow

Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом».

## Blind counts (written and pushed before any $ or R by mark)

The floor of the test is **met**: smaller group (`both` under 0.5) 108.5 fine lots a grid, 24 coins, 16 of the 27 blocks (floor 100 / 15 / 10).
The other group (`both` 0.5 and more): 193.25 lots a grid, 33 coins, 26 blocks.

| lots a grid (a class per column; `holed` and `silent` may overlap) | all | not listed | no vendor file | holed | silent | in the test |
|---|---|---|---|---|---|---|
| every contract | 1 320.75 | 189.75 | 231.5 | 4 | 36 | 860.5 |
| fine step | 413 | 7 | 91.25 | 1 | 12 | 301.75 |

- Events 3 331 (all four grids), 2 830 on contracts Bybit lists; 2 115 in the test.
- **The vendor has less than the critic counted on:** 22 coins with a Bybit name have no hour file at all (553 events; the largest AGTUSDT 265, AINUSDT 109), 6 more have files for part of the period (33 events). The loss is heaviest in October (68.75 fine lots a grid), December 1.
- `holed`: 29 of 20 206 minutes (0.14 %); 8 events have the blow minute holed (0.28 %, under PS-1516's stop at 5 %).
- Not knowable (Binance had not made half the blow 40 ms before the send): 1 107 events of 3 331, 505 lots a grid; at 70 ms: 1 156 events, 529 lots. These stay in the test (`both` is up to the send).
- Filled later than 44 ms after the send: 799.5 of 1 320.75 lots, 193 of 413 on the fine step.
- Age of Bybit's last print at the reference: median 3 ms, 90 % 405 ms, 99 % 28.5 s. Events without a reference or extreme on the Binance tape: 0.
- Clocks: the day median of (Bybit's half-move time − Binance's) is about +20 ms up to about mid-November and +2…6 ms after; early days rest on 1–5 events.

Tables by kind and month: `other-exchange/blind-{counts,floor,late,holes,clocks}.tsv`.
