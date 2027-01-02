# TK-1129: what each ms is worth, version 4 and C (2.01.2027)

Owner: «над посмотреть сколько реально очередь задержки и все прочее и вытащить попробовать максимальный профил».

**Replaced (2.01): the $ levels here (8334 | 4615 and the 660 rows) are too high - the reader sold the stop on the exchange at the bounce behind the touch; paid at its level the year is version 4 2 904 $, C 5 879, C half 5 610 ([stop-further.md](stop-further.md)).**

**Best working variant: C with the limit stop on the exchange, every order waiting by the crowd - 8334 $ at a 9.69 % largest fall (R:R 1.68) by the engine's exits, against version 4's 4615 $ / 8.27 % / 1.80.**
**The fall is deeper, not the same; C at half size in the crowd is the calmer choice. The order of the sets holds, the levels are a model.** If the queue starts at 660 prints, not 294 (an assumption about the exchange, not our choice), the same C is 10895 $ at 9.69 % (below).
Backtest, 1.02 - 31.12.2026, one 500 $ deposit with its growth, mean of four grids, launch brake, door 4 / 11 ms at 294 prints.
Cells: largest fall % / risk-reward / $ / lots.

## Honest rows: the engine's exits, stop on the exchange (anchored as the critic did)

| set | year | long | short | February - July | 1.10 - 18.12 |
|---|---|---|---|---|---|
| version 4 | 8.27 / 1.80 / 4615 / 2153 | 7.11 / 1.92 / 3366 / 1326 | 11.07 / 1.58 / 1249 / 826 | 7.24 / 1.80 / 3096 / 1274 | 7.92 / 1.71 / 738 / 368 |
| **C** | 9.69 / 1.68 / 8334 / 4277 | 11.39 / 1.77 / 6369 / 2857 | 12.86 / 1.50 / 1966 / 1420 | 7.67 / 1.69 / 6368 / 2750 | 7.74 / 1.75 / 880 / 593 |
| C, half in the crowd | 7.35 / 1.80 / 7390 / 4268 | 8.54 / 1.85 / 5847 / 2847 | 5.30 / 1.61 / 1543 / 1421 | 6.33 / 1.82 / 5703 / 2752 | 4.93 / 1.89 / 767 / 591 |

The anchor: each lot gets the stored engine exit minus this reader's exit of the same send at 4 ms (the stream's mean where there is
none: v4 -23.5, s -17.9, c -21.6 bps); not applied where the stop on the exchange closed the lot over 1 % worse. The three year rows
equal the critic's (`reviews/tk1129-critic-2027-01-02-money-by-ms.md` on `t3/tk1129-money-critic`). With our own sale as the stop the
critic reads: version 4 10.86 / 1.63 / 3484, C 10.59 / 1.60 / 6594, C half 8.35 / 1.71 / 6233.

**Why C pays:** twice the lots (4277 against 2153) on the same deposit. A 3 - 5 % stick's send is crowded in **24 %** of cases against
**38 %** for a 5 % one, but among filled lots it is **54 % against 56 %**, by the door's own lots 42 % against 46 % (a stick's order lives 40 ms, so quiet ones often do not fill).

- **Measured:** nothing on the exchange. Stored engine fills at 3 / 4 / 11 ms, stored tick tapes, stored books at 4 ms.
- **Model:** a crowded stick's fill and crowded version 4 in August, September and after 18.12 = the prints model sent 11 ms.
- **Not counted:** late news at the entry; which of the crowded stick orders stay unfilled live.

## A nearer price for crowded sends: no

Thesis: the order 10 or 20 bps nearer the market than the strategy's price is reached by more prints and fills more good sticks than
it costs. Only crowded sends change; the fill is the nearer price, stop, size (5 $ of risk), take and exits follow from it.
A crowded send's fill is the prints model here, so the like-for-like base is «model, 0 bps». Engine's exits, stop on the exchange.

| set, price of a crowded send | February - July (read first) | 1.10 - 18.12 | year | year long | year short |
|---|---|---|---|---|---|
| version 4, today's order (door) | 7.24 / 1.80 / 3096 / 1274 | 7.92 / 1.71 / 738 / 368 | 8.27 / 1.80 / 4615 / 2153 | 7.11 / 1.92 / 3366 / 1326 | 11.07 / 1.58 / 1249 / 826 |
| version 4, model, 0 bps | 7.76 / 1.76 / 2971 / 1167 | 9.10 / 1.50 / 401 / 325 | 9.10 / 1.75 / 4156 / 2003 | 8.14 / 1.85 / 3039 / 1272 | 9.01 / 1.56 / 1117 / 731 |
| version 4, 10 bps nearer | 7.37 / 1.74 / 2948 / 1182 | 9.10 / 1.52 / 371 / 332 | 9.10 / 1.74 / 4117 / 2037 | 7.28 / 1.84 / 3046 / 1297 | 11.29 / 1.55 / 1071 / 740 |
| version 4, 20 bps nearer | 7.47 / 1.67 / 2781 / 1193 | 9.39 / 1.41 / 301 / 337 | 9.39 / 1.67 / 3790 / 2062 | 7.41 / 1.79 / 2854 / 1311 | 11.41 / 1.44 / 937 / 750 |
| C, today's order (door) | 7.67 / 1.69 / 6368 / 2750 | 7.74 / 1.75 / 880 / 593 | 9.69 / 1.68 / 8334 / 4277 | 11.39 / 1.77 / 6369 / 2857 | 12.86 / 1.50 / 1966 / 1420 |
| C, model, 0 bps | 7.67 / 1.67 / 6245 / 2647 | 8.31 / 1.72 / 664 / 556 | 9.69 / 1.67 / 7996 / 4137 | 11.39 / 1.76 / 6151 / 2806 | 7.73 / 1.48 / 1844 / 1332 |
| C, 10 bps nearer | 7.72 / 1.62 / 6052 / 2688 | 8.11 / 1.70 / 646 / 562 | 9.69 / 1.64 / 7731 / 4221 | 10.70 / 1.73 / 6048 / 2861 | 8.87 / 1.44 / 1684 / 1360 |
| C, 20 bps nearer | 7.68 / 1.60 / 5958 / 2714 | 7.85 / 1.61 / 604 / 571 | 9.38 / 1.61 / 7545 / 4278 | 11.11 / 1.72 / 5993 / 2896 | 10.66 / 1.37 / 1553 / 1382 |

**Reading:** on February - July neither distance earns more than today's order, nor than the model at 0 bps: the thesis is false, so
October - December was not used to choose a distance. A nearer price does fill more: +84 | +141 lots a year for C (10 | 20 bps),
+34 | +59 for version 4, but every crowded fill pays the bps: -265 | -451 $ (C), -39 | -366 $ (v4) against the model at 0.
By this reader's kinder exits the sign on February - July is the same (C: 6942 | 6878 against 7250). Rows `rows-near.tsv`, `rows-engine-near.tsv`.

## The door at 660 prints instead of 294

Reason (the critic): 6 of 6 live dummies at 311 - 659 prints did not wait. Engine's exits, stop on the exchange. Nearer prices at 660 do not pay either: February - July 3987 | 3940 $ against 4042 (v4), 7865 | 7821 against 7973 (C).

| set, door | February - July | 1.10 - 18.12 | year | year long | year short |
|---|---|---|---|---|---|
| version 4, 294 | 7.24 / 1.80 / 3096 / 1274 | 7.92 / 1.71 / 738 / 368 | 8.27 / 1.80 / 4615 / 2153 | 7.11 / 1.92 / 3366 / 1326 | 11.07 / 1.58 / 1249 / 826 |
| version 4, 660 | 7.61 / 1.86 / 4042 / 1450 | 6.91 / 1.87 / 981 / 410 | 7.61 / 1.84 / 6219 / 2456 | 6.86 / 1.89 / 4293 / 1484 | 8.58 / 1.73 / 1925 / 971 |
| C, 294 | 7.67 / 1.69 / 6368 / 2750 | 7.74 / 1.75 / 880 / 593 | 9.69 / 1.68 / 8334 / 4277 | 11.39 / 1.77 / 6369 / 2857 | 12.86 / 1.50 / 1966 / 1420 |
| C, 660 | 7.24 / 1.73 / 7973 / 3289 | 7.30 / 1.76 / 1189 / 762 | 9.69 / 1.70 / 10895 / 5223 | 7.11 / 1.78 / 7900 / 3373 | 7.02 / 1.55 / 2995 / 1850 |
| C, half in the crowd, 294 | 6.33 / 1.82 / 5703 / 2752 | 4.93 / 1.89 / 767 / 591 | 7.35 / 1.80 / 7390 / 4268 | 8.54 / 1.85 / 5847 / 2847 | 5.30 / 1.61 / 1543 / 1421 |
| C, half in the crowd, 660 | 7.71 / 1.76 / 7787 / 3289 | 5.79 / 1.83 / 1137 / 762 | 7.91 / 1.74 / 10562 / 5221 | 6.79 / 1.80 / 7716 / 3370 | 7.09 / 1.60 / 2846 / 1851 |
| version 4, 660, model, 0 bps | 7.41 / 1.84 / 3983 / 1410 | 9.94 / 1.77 / 688 / 389 | 9.94 / 1.82 / 5867 / 2396 | 8.14 / 1.85 / 4048 / 1466 | 8.52 / 1.75 / 1819 / 930 |
| version 4, 660, 10 bps nearer | 7.41 / 1.84 / 3987 / 1412 | 9.42 / 1.77 / 677 / 390 | 9.42 / 1.83 / 5874 / 2404 | 8.26 / 1.87 / 4058 / 1473 | 9.34 / 1.75 / 1816 / 931 |
| version 4, 660, 20 bps nearer | 7.41 / 1.81 / 3940 / 1414 | 10.07 / 1.73 / 608 / 392 | 10.07 / 1.82 / 5712 / 2414 | 8.39 / 1.86 / 3953 / 1476 | 9.82 / 1.73 / 1759 / 937 |
| C, 660, model, 0 bps | 7.24 / 1.73 / 7918 / 3247 | 9.19 / 1.76 / 1026 / 744 | 9.69 / 1.71 / 10676 / 5164 | 7.84 / 1.78 / 7783 / 3358 | 7.93 / 1.55 / 2893 / 1806 |
| C, 660, 10 bps nearer | 7.24 / 1.73 / 7865 / 3249 | 8.36 / 1.73 / 1062 / 746 | 9.45 / 1.70 / 10683 / 5179 | 7.67 / 1.77 / 7808 / 3371 | 8.03 / 1.55 / 2875 / 1808 |
| C, 660, 20 bps nearer | 7.37 / 1.70 / 7821 / 3261 | 8.55 / 1.69 / 1012 / 746 | 10.52 / 1.68 / 10438 / 5198 | 7.73 / 1.76 / 7642 / 3380 | 8.16 / 1.52 / 2796 / 1818 |

The map's row (a), no queue at the entry, by this reader's exits, year (% / R:R / $, difference):
door 294: version 4 8174 $ (**+2657**), C 14557 $ (**+4602**);
door 660: version 4 8229 $ (**+1141**), C 14455 $ (**+1738**);
the door itself: version 4 7.39 / 1.97 / 5517 / 2130 -> 6.75 / 2.00 / 7088 / 2452, C 8.19 / 1.82 / 9955 / 4254 -> 7.82 / 1.86 / 12717 / 5215.

## Below: this reader's own exits (kinder: a lot exits about 20 bps better than in the engine) - compare rows, not levels

| set, exit of the stop | all | long | short |
|---|---|---|---|
| version 4, own sale (today) | 8.93 / 1.82 / 5065 / 2136 | 7.29 / 1.91 / 3669 / 1310 | 7.40 / 1.64 / 1396 / 826 |
| C, own sale | 9.16 / 1.66 / 9169 / 4186 | 7.64 / 1.70 / 6898 / 2787 | 6.74 / 1.56 / 2271 / 1399 |
| version 4, limit stop | 7.39 / 1.97 / 5517 / 2130 | 6.49 / 2.09 / 3984 / 1305 | 6.76 / 1.74 / 1534 / 825 |
| C, limit stop | 8.19 / 1.82 / 9955 / 4254 | 7.36 / 1.89 / 7481 / 2837 | 7.16 / 1.66 / 2474 / 1417 |
| 3 - 5 % sticks alone, own sale | 5.78 / 1.69 / 5274 / 2384 | 5.75 / 1.70 / 4148 / 1710 | 5.03 / 1.63 / 1126 / 673 |
| 3 - 5 % sticks alone, limit stop | 4.67 / 1.81 / 5413 / 2384 | 5.39 / 1.86 / 4261 / 1710 | 5.10 / 1.67 / 1151 / 673 |

| month of exit | v4, limit stop | C, limit stop | v4, own sale | C, own sale | sticks alone, limit |
|---|---|---|---|---|---|
| 02 | 5.25 / 1.88 / 270 / 87 | 5.96 / 1.83 / 381 / 165 | 5.91 / 1.93 / 224 / 87 | 6.61 / 1.88 / 307 / 163 | 3.32 / 1.79 / 172 / 87 |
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
**Where to dig:** the entry's queue; the exits' news is worth about nothing with the stop on the exchange (`late-exits.md`). (a) also takes the
engine's 4 ms fill model for the crowded sends, so part of its sum is that model. (c) = never rejected before the fill, rest gone 4 ms after 100 ms.

## Levers on crowded sends (named before the count; limit stop, reader's exits)

| set, lever | February - July (read first) | 1.10 - 18.12 (read once) | year |
|---|---|---|---|
| version 4, as is | 7.25 / 1.95 / 3462 / 1272 | 5.70 / 2.08 / 982 / 359 | 7.39 / 1.97 / 5517 / 2130 |
| version 4, not sent | 6.00 / 2.10 / 2371 / 695 | 3.70 / 2.35 / 521 / 137 | 6.00 / 2.04 / 3397 / 1079 |
| version 4, half size | 6.86 / 2.07 / 2978 / 1274 | 4.56 / 2.23 / 766 / 362 | 6.86 / 2.05 / 4560 / 2136 |
| C, as is | 6.95 / 1.81 / 7250 / 2750 | 6.62 / 1.99 / 1225 / 582 | 8.19 / 1.82 / 9955 / 4254 |
| C, not sent | 5.65 / 1.86 / 5428 / 1790 | 3.13 / 2.15 / 746 / 234 | 5.65 / 1.82 / 7101 / 2475 |
| C, half size | 5.74 / 1.94 / 6362 / 2752 | 3.61 / 2.24 / 1026 / 590 | 5.74 / 1.94 / 8670 / 4257 |

**No direction by the rule set:** both levers lose $ on both spans. Both cut the fall and raise R:R; by the engine's exits C at half size
keeps 7390 $ at 7.35 % against version 4's 4615 $ at 8.27 % (the critic: about three quarters of the fall's cut is size alone).
With our own sale as the stop (reader's exits): not sent 3480 | 6846 $, half 4363 | 8124 $ (v4 | C).

## Again with a re-fitted door, or a nearer price

On srv, one command (DOOR = calm ms, crowd ms, prints in 10 ms; `:near10,near20` counts the nearer prices only):
`cd /root/tk1129-xq2 && ./money.sh run 5,13,250 && ./money.sh rows 5,13,250` -> `money/5,13,250/rows.tsv`, `count.tsv`
(about 20 + 8 minutes); engine's exits: `money.sh engine <door> <ctl door> <arms>`. Inputs in `/dev/shm` do not survive a reboot.

How: `looks/src/bin/xdoor/money.rs`, `anchor.rs` (tape tests), glue `tools/p42/tk1129/money-by-ms.sh`; rows `money-by-ms/rows*.tsv`
(arm `<scenario>-<own|lim>-<v4|c|sticks>`), crowd counts `count.tsv`; this page: `python tools/p42/tk1129/money-page.py [--check]`.
