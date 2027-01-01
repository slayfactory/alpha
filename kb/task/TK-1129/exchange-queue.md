# TK-1129: the exchange's queue - version 4's year with entry E ms and exit X ms (1.01.2027)

Owner: «и я думаю что уже в целом на основе одной сделки можно анализировать rtt и поведение кода» · «Тут нет ошибки?» ·
«Или лага» · «Надо просчитать риски роста бекпрешура и других метрик расширяющих ртт и как их либо избежать либо частично
нивелировать хотяб».

The live trade MAGMAUSDT 1.01 14:08:00.790 UTC: our limit received at +2 ms after the signal print, in the book not before +10,
filled at +13; stop print +22, sale received +24, matched +30.

## First numbers (1 February - 29 December 2026, one 500 $ deposit, mean of four grids, launch brake, filled orders)

Fall % / risk-reward / $. **E** = the entry acts E ms after its print, **X** = the exit. The engine holds one delay for both and
no run of 11 ms is stored, so (11,8) is a pair of bounds from the 8 ms lots: **low** = only lots that filled after send + 11 ms
(a fill at 8 - 11 ms is taken as lost), **high** = every 8 ms lot (a fill at 8 - 11 ms comes back later at our price). High
equals the (8,8) row by construction.

| (E,X) | version 4 | C |
|---|---|---|
| (4,4), control | 7.17 / 1.99 / 7 151 (2 598 lots) | 7.25 / 1.84 / 11 862 |
| (8,8) | 10.88 / 1.77 / 3 628 | 12.45 / 1.66 / 5 341 |
| **(11,8) low** | 7.43 / 1.68 / 2 042 (1 148 lots) | 7.66 / 1.59 / 3 014 |
| (11,8) high | 10.88 / 1.77 / 3 628 | 12.45 / 1.66 / 5 341 |

The control repeats `queues.md` § 3 to the dollar. Rows: `exchange-queue/rows.tsv`, `tools/p42/tk1129/exchange-queue.rows`.

Months, version 4, fall % / risk-reward / $:

| month | (4,4) | (11,8) low | (11,8) high |
|---|---|---|---|
| 02 | 4.86 / 1.75 / 271 | 3.13 / 1.82 / 160 | 6.32 / 1.71 / 166 |
| 03 | 5.08 / 2.15 / 485 | 6.60 / 1.62 / 53 | 7.19 / 1.94 / 201 |
| 04 | 5.86 / 1.84 / 1 201 | 7.35 / 1.50 / 352 | 10.13 / 1.79 / 640 |
| 05 | 4.54 / 1.85 / 834 | 4.26 / 1.49 / 186 | 8.40 / 1.57 / 510 |
| 06 | 4.64 / 2.07 / 1 061 | 6.08 / 1.61 / 264 | 8.08 / 1.65 / 600 |
| 07 | 7.11 / 2.12 / 523 | 6.55 / 1.76 / 74 | 7.99 / 1.81 / 251 |
| 08 | 5.71 / 1.89 / 732 | 5.98 / 1.62 / 287 | 6.09 / 1.70 / 379 |
| 09 | 6.33 / 1.84 / 518 | 5.72 / 1.66 / 233 | 10.88 / 1.73 / 131 |
| 10 | 5.68 / 2.39 / 790 | 5.02 / 2.05 / 259 | 6.34 / 2.18 / 339 |
| 11 | 3.57 / 2.56 / 417 | 2.50 / 1.60 / 72 | 4.67 / 1.77 / 232 |
| 12 (to 29) | 7.14 / 1.66 / 319 | 6.36 / 1.57 / 103 | 7.23 / 1.41 / 178 |

Long | short, version 4: (4,4) 6.96 / 1.99 / 4 709 | 6.57 / 1.97 / 2 442; (11,8) low 6.65 / 1.73 / 1 369 | 8.01 / 1.58 / 672;
high 9.75 / 1.84 / 2 456 | 8.69 / 1.66 / 1 172.

## State and Next

Done: (4,4), (8,8), (11,8) bounds. Running: the tables for (4,8), (16,16) and an exit at the stop print
(`exchange-queue-dump.sh`, units `tk1129-xqd-*` on srv, `/root/tk1129-xq`). Next: item 1's remaining pairs, item 2, item 3
(a)(b), then (c) with the stop standing from 35 ms after the fill and (d) the crowd thirds.
