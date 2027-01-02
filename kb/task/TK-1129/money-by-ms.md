# TK-1129: what each ms is worth, version 4 and C (2.01.2027)

Owner: «над посмотреть сколько реально очередь задержки и все прочее и вытащить попробовать максимальный профил».

**Best working variant: C with the limit stop on the exchange, every order waiting by the crowd - 9 955 $ at an 8.19 % largest fall
(risk / reward 1.82), x 1.80 of version 4 on the same days (5 517 $ / 7.39 % / 1.97). It is not "at the same fall": 0.8 point deeper on
the year, shallower on February - July (6.95 against 7.25 %), deeper on 1.10 - 18.12 (6.62 against 5.70 %).** Backtest, 1.02 - 31.12.2026,
one 500 $ deposit with its growth, mean of four grids, launch brake, door 4 / 11 ms at 294 prints, filled orders only.

**Why it pays:** twice the lots (4 254 against 2 130) on the same deposit. The thesis holds for sends and not for fills: a 3 - 5 % stick's
send is crowded in **24 %** of cases against **38 %** for a 5 % one, but among filled lots it is **54 % against 56 %** (a stick's order
lives 40 ms, so the quiet ones often do not fill).

- **Measured:** nothing on the exchange. Stored engine fills at 3 / 4 / 11 ms, stored tick tapes, stored books at 4 ms.
- **Model:** a crowded stick's fill (no exact 11 ms pass for sticks) and crowded version 4 in August, September and after 18.12 = the
  prints model sent 11 ms; on version 4's sends inside C, model for exact moves C by **-2.3 %** (limit stop) / **-0.4 %** (own sale).
- **This reader's exits are kinder than the engine's:** the stored 4 ms lots re-sold by it give +22 % $ for C and +23 % for version 4
  (12 011 -> 14 707, 7 202 -> 8 837; falls 7.25 -> 6.74, 7.17 -> 6.72). The ratio C / version 4 stays (1.67 -> 1.66). Read levels with that.

## C beside version 4 (fall % / R:R / $ / lots)

| set, exit of the stop | all | long | short |
|---|---|---|---|
| version 4, own sale (today) | 8.93 / 1.82 / 5065 / 2136 | 7.29 / 1.91 / 3669 / 1310 | 7.40 / 1.64 / 1396 / 826 |
| C, own sale | 9.16 / 1.66 / 9169 / 4186 | 7.64 / 1.70 / 6898 / 2787 | 6.74 / 1.56 / 2271 / 1399 |
| version 4, limit stop | 7.39 / 1.97 / 5517 / 2130 | 6.49 / 2.09 / 3984 / 1305 | 6.76 / 1.74 / 1534 / 825 |
| **C, limit stop** | **8.19 / 1.82 / 9955 / 4254** | 7.36 / 1.89 / 7481 / 2837 | 7.16 / 1.66 / 2474 / 1417 |
| 3 - 5 % sticks alone, own sale | 5.78 / 1.69 / 5274 / 2384 | 5.75 / 1.70 / 4148 / 1710 | 5.03 / 1.63 / 1126 / 673 |
| 3 - 5 % sticks alone, limit stop | 4.67 / 1.81 / 5413 / 2384 | 5.39 / 1.86 / 4261 / 1710 | 5.10 / 1.67 / 1151 / 673 |

| month of exit | v4, limit stop | C, limit stop | v4, own sale | C, own sale | sticks alone, limit |
|---|---|---|---|---|---|
| 02 | 5.25 / 1.88 / 270 / 87 | 4.20 / 1.89 / 541 / 209 | 5.91 / 1.93 / 224 / 87 | 5.75 / 1.81 / 460 / 209 | 2.40 / 2.01 / 328 / 133 |
| 03 | 4.69 / 2.10 / 300 / 125 | 4.77 / 1.78 / 507 / 252 | 6.55 / 2.10 / 276 / 125 | 5.36 / 1.90 / 489 / 248 | 3.09 / 1.62 / 269 / 144 |
| 04 | 7.25 / 1.83 / 924 / 382 | 5.15 / 1.74 / 1899 / 773 | 8.77 / 1.83 / 892 / 384 | 6.73 / 1.69 / 1658 / 760 | 2.64 / 1.76 / 1051 / 453 |
| 05 | 3.11 / 2.11 / 723 / 160 | 3.87 / 1.92 / 1525 / 415 | 4.55 / 1.60 / 686 / 160 | 5.45 / 1.69 / 1421 / 404 | 1.75 / 1.89 / 866 / 270 |
| 06 | 5.52 / 1.78 / 775 / 320 | 5.27 / 1.77 / 1850 / 680 | 6.62 / 1.67 / 802 / 320 | 6.33 / 1.64 / 1780 / 668 | 2.55 / 2.04 / 1164 / 387 |
| 07 | 6.59 / 2.20 / 470 / 198 | 6.95 / 1.89 / 1087 / 466 | 7.10 / 1.86 / 392 / 198 | 6.88 / 1.56 / 987 / 453 | 2.62 / 1.82 / 687 / 288 |
| 08 | 5.88 / 1.74 / 634 / 256 | 7.30 / 1.60 / 1050 / 508 | 5.94 / 1.75 / 626 / 256 | 8.17 / 1.52 / 1017 / 504 | 4.67 / 1.65 / 558 / 280 |
| 09 | 7.08 / 1.95 / 229 / 191 | 8.19 / 1.64 / 186 / 320 | 8.16 / 1.57 / 242 / 194 | 9.16 / 1.44 / 228 / 311 | 3.11 / 1.49 / 112 / 148 |
| 10 | 5.70 / 2.52 / 519 / 182 | 4.88 / 2.33 / 658 / 277 | 8.87 / 2.41 / 431 / 182 | 8.29 / 1.97 / 548 / 280 | 2.25 / 2.45 / 266 / 129 |
| 11 | 3.18 / 1.91 / 194 / 68 | 6.62 / 1.81 / 241 / 132 | 3.62 / 1.76 / 142 / 68 | 4.13 / 1.65 / 265 / 131 | 3.93 / 1.91 / 128 / 75 |
| 12 | 3.83 / 1.82 / 480 / 161 | 4.24 / 1.85 / 570 / 267 | 5.87 / 1.64 / 352 / 162 | 6.49 / 1.54 / 468 / 263 | 4.45 / 1.84 / 139 / 123 |

## The map: one change against «as the door says», limit stop, year (fall % / R:R / $; difference in $ a year)

| change | version 4 | difference | C | difference |
|---|---|---|---|---|
| as the door says | 7.39 / 1.97 / 5517 | - | 8.19 / 1.82 / 9955 | - |
| **(a) no queue at the entry: 4 ms for every send** | 5.87 / 1.99 / 8174 | **+2657** | 6.49 / 1.87 / 14557 | **+4602** |
| (e) the crowd's wait halved (7 ms), against the model's 11 ms * | 7.50 / 2.00 / 6542 | +1273 | 6.35 / 1.85 / 12204 | +2479 |
| (b) news and road 1 ms faster (3 / 10 ms), 1.02 - 29.12 ** | 6.94 / 1.90 / 5619 | +424 | 7.38 / 1.77 / 10670 | +1058 |
| (c) the stop never late | 7.29 / 1.97 / 5537 | +20 | 7.55 / 1.84 / 10188 | +233 |
| (d) exits' news 65 ms late in busy minutes (on time is the base) | 7.30 / 1.97 / 5540 | +23 | 7.96 / 1.82 / 9946 | -9 |
| (d) the same, late all year | 6.97 / 1.96 / 5533 | +16 | 7.44 / 1.80 / 10044 | +89 |

\* base = crowded sends by the prints model at 11 ms: version 4 7.90 / 1.95 / 5269, C 8.19 / 1.81 / 9725.
\*\* the 3 ms tables end on 29 December; base on the same days, crowded by the model: 5195 (v4), 9612 (C).

**Where to dig:** the entry's queue. 1 ms on every order is worth 424 $ (v4) | 1 058 $ (C) a year; the crowd's 11 ms at the entry are
the largest sum; the exits' news is worth about nothing with the stop on the exchange (`late-exits.md`). (a) also takes the engine's
4 ms fill model for the crowded sends, so part of its sum is that model.
(c) = the stop is never rejected before the fill and its rest goes 4 ms after the 100 ms.

## Levers on crowded sends (named before the count; limit stop)

| set, lever | February - July (read first) | 1.10 - 18.12 (read once) | year |
|---|---|---|---|
| version 4, as is | 7.25 / 1.95 / 3462 / 1272 | 5.70 / 2.08 / 982 / 359 | 7.39 / 1.97 / 5517 / 2130 |
| version 4, not sent | 6.00 / 2.10 / 2371 / 695 | 3.70 / 2.35 / 521 / 137 | 6.00 / 2.04 / 3397 / 1079 |
| version 4, half size | 6.86 / 2.07 / 2978 / 1274 | 4.56 / 2.23 / 766 / 362 | 6.86 / 2.05 / 4560 / 2136 |
| C, as is | 6.95 / 1.81 / 7250 / 2750 | 6.62 / 1.99 / 1225 / 582 | 8.19 / 1.82 / 9955 / 4254 |
| C, not sent | 5.65 / 1.86 / 5428 / 1790 | 3.13 / 2.15 / 746 / 234 | 5.65 / 1.82 / 7101 / 2475 |
| C, half size | 5.74 / 1.94 / 6362 / 2752 | 3.61 / 2.24 / 1026 / 590 | 5.74 / 1.94 / 8670 / 4257 |

**No direction by the rule set:** both levers lose $ on both spans, so neither is better in $ and in fall. Both cut the fall and raise
risk / reward; for C a half size cuts the fall (8.19 -> 5.74) by more than the $ (9955 -> 8670), for version 4 it does not
(7.39 -> 6.86 against 5517 -> 4560). With our own sale as the stop the same: not sent 3480 | 6846 $, half 4363 | 8124 $ (v4 | C).

## Again with a re-fitted door

On srv, one command (DOOR = calm ms, crowd ms, prints in 10 ms):
`cd /root/tk1129-xq2 && ./money.sh run 5,13,250 && ./money.sh rows 5,13,250` -> `money/5,13,250/rows.tsv`, `count.tsv`
(about 20 + 8 minutes; one month's piece was run with 5,13,250 as a check). A crowd's wait other than 11 ms has no exact pass: the
model stands in for version 4 too. Inputs in `/dev/shm` (stored tables, binaries' `alpha-rows`) do not survive a reboot.

How: `looks/src/bin/xdoor/money.rs` (5 tape tests) on round 3's reader, glue `tools/p42/tk1129/money-by-ms.sh`; all rows
`money-by-ms/rows.tsv` (arm `<scenario>-<own|lim>-<v4|c|sticks>`), sends and fills by crowd `money-by-ms/count.tsv`.
