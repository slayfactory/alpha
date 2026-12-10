## (a) stage 1b — critic round 18 part B: 616 trades, 42 stops with a trigger; parts split at 14.04.2026 (matching inside a part)

Trials counted: events L, P, c1-c3, B × windows 5 min and whole life × set 1 / 2 × 3 parts — descriptive, none called an association. Clock: the print's own event time; stops at the trigger second.

### 1. L (cluster as defined) — power per cell and the whole-life window

`smallest X` = the least number of preceded stops that reaches exact one-sided p ≤ 0.025 given the matched shares (the MDE of the cell); `P(X ≤ Σx | none)` = chance of an outcome this low with no association (≈ 1: a minus cannot show).

| window | set | part | stops n | Σx (% of stops) | Σm (mean matched %) | p | P(X ≤ Σx, none true) | smallest X with p ≤ 0.025 |
|---|---|---|---|---|---|---|---|---|
| 5 min | set 2 = the fast stops only | 2025 | 9 (of 20) | 2 (22 %) | 0.05 (0.6 %) | 0.000805 exact | 1.00 | 2 of 9 (22 %) |
| 5 min | set 2 = the fast stops only | 2026<=13.04 | 1 (of 8) | 0 (0 %) | 0.03 (2.5 %) | 1 exact | 0.97 | 1 of 1 (100 %) |
| 5 min | set 2 = the fast stops only | 2026>=14.04 | 4 (of 14) | 0 (0 %) | 0.36 (8.9 %) | 1 exact | 0.68 | 3 of 4 (75 %) |
| 5 min | set 1 (age only) | 2025 | 20 (of 20) | 2 (10 %) | 1.21 (6.1 %) | 0.193 exact | 0.98 | 3 of 20 (15 %) |
| 5 min | set 1 (age only) | 2026<=13.04 | 7 (of 8) | 0 (0 %) | 0.10 (1.4 %) | 1 exact | 0.91 | 2 of 7 (29 %) |
| 5 min | set 1 (age only) | 2026>=14.04 | 13 (of 14) | 1 (8 %) | 0.61 (4.7 %) | 0.472 exact | 0.88 | 3 of 13 (23 %) |
| whole life | set 1 (age only) | 2025 | 20 (of 20) | 1 (5 %) | 2.33 (11.6 %) | 1 exact | 0.16 | 5 of 20 (25 %) |
| whole life | set 1 (age only) | 2026<=13.04 | 6 (of 8) | 0 (0 %) | 0.07 (1.2 %) | 1 exact | 0.93 | 2 of 6 (33 %) |
| whole life | set 1 (age only) | 2026>=14.04 | 13 (of 14) | 2 (15 %) | 3.25 (25.0 %) | 0.927 exact | 0.30 | 7 of 13 (54 %) |

### 2. Recall ladder, print clause only (no 7-day history, no waiting for the download) — short-liquidation prints of the coin

Stops with ≥ 1 / ≥ 2 / ≥ 3 prints in the window against the same-age open trades of the part (set 1). `matched` = mean of the stops' matched shares. Description, 18 cells.

| window | prints | part | stops n (of) | stops with it n (%) | matched % (pooled pairs) | ratio | P(X ≥ Σx) exact |
|---|---|---|---|---|---|---|---|
| 5 min | ≥ 1 | 2025 | 20 (of 20) | 8 (40 %) | 16.9 (13.8) | 2.37 | 0.0053 |
| 5 min | ≥ 1 | 2026<=13.04 | 7 (of 8) | 2 (29 %) | 9.8 (16.2) | 2.91 | 0.137 |
| 5 min | ≥ 1 | 2026>=14.04 | 13 (of 14) | 1 (8 %) | 15.3 (17.5) | 0.50 | 0.89 |
| 5 min | ≥ 2 | 2025 | 20 (of 20) | 5 (25 %) | 9.8 (5.0) | 2.55 | 0.013 |
| 5 min | ≥ 2 | 2026<=13.04 | 7 (of 8) | 0 (0 %) | 3.2 (5.6) | 0.00 | 1 |
| 5 min | ≥ 2 | 2026>=14.04 | 13 (of 14) | 1 (8 %) | 5.0 (7.3) | 1.54 | 0.493 |
| 5 min | ≥ 3 | 2025 | 20 (of 20) | 3 (15 %) | 6.7 (1.7) | 2.23 | 0.0427 |
| 5 min | ≥ 3 | 2026<=13.04 | 7 (of 8) | 0 (0 %) | 0.4 (1.1) | 0.00 | 1 |
| 5 min | ≥ 3 | 2026>=14.04 | 13 (of 14) | 1 (8 %) | 3.3 (4.0) | 2.36 | 0.354 |
| whole life | ≥ 1 | 2025 | 20 (of 20) | 11 (55 %) | 40.8 (21.7) | 1.35 | 0.0662 |
| whole life | ≥ 1 | 2026<=13.04 | 6 (of 8) | 2 (33 %) | 24.3 (23.2) | 1.37 | 0.451 |
| whole life | ≥ 1 | 2026>=14.04 | 13 (of 14) | 4 (31 %) | 49.3 (29.9) | 0.62 | 0.946 |
| whole life | ≥ 2 | 2025 | 20 (of 20) | 7 (35 %) | 21.2 (7.4) | 1.65 | 0.0603 |
| whole life | ≥ 2 | 2026<=13.04 | 6 (of 8) | 1 (17 %) | 7.5 (8.1) | 2.23 | 0.376 |
| whole life | ≥ 2 | 2026>=14.04 | 13 (of 14) | 3 (23 %) | 38.2 (18.6) | 0.60 | 0.969 |
| whole life | ≥ 3 | 2025 | 20 (of 20) | 3 (15 %) | 17.1 (4.8) | 0.88 | 0.763 |
| whole life | ≥ 3 | 2026<=13.04 | 6 (of 8) | 0 (0 %) | 2.3 (3.0) | 0.00 | 1 |
| whole life | ≥ 3 | 2026>=14.04 | 13 (of 14) | 3 (23 %) | 30.9 (13.9) | 0.75 | 0.873 |

### 3. Business read — all cluster firings inside open trades

A firing = the detection second of a cluster of the coin (`s1b.episodes`, new episode ≥ 5 min after the previous end) while a trade of ours is open and the liquidation hours are present. Of N firings K are on trades that end in a stop; b_fire = share of the part's trades open at the same age that end in a stop (mean over the firings). Yardstick (coordinator): 22–29 of 100 needed, base 5–8.

| definition | part | trades | N firings | K on a stop-ending trade | of 100 firings | b_fire | stops with a firing before the stop − 10 s (recall) |
|---|---|---|---|---|---|---|---|
| as defined (notional + print) | 2025 | 248 | 11 | 1 | 9 | 32.3 | 1 of 20 |
| as defined (notional + print) | 2026<=13.04 | 113 | 1 | 0 | 0 | 10.4 | 0 of 8 |
| as defined (notional + print) | 2026>=14.04 | 255 | 6 | 4 | 67 | 31.7 | 3 of 14 |
| as defined (notional + print) | all | 616 | 18 | 5 | 28 | 30.9 | 4 of 42 |
| print clause only | 2025 | 248 | 11 | 1 | 9 | 32.3 | 1 of 20 |
| print clause only | 2026<=13.04 | 113 | 1 | 0 | 0 | 10.4 | 0 of 8 |
| print clause only | 2026>=14.04 | 255 | 5 | 3 | 60 | 30.2 | 3 of 14 |
| print clause only | all | 616 | 17 | 4 | 24 | 30.4 | 4 of 42 |

Recall ceiling: 4 of 42 stops preceded by the cluster as defined (one-sided 95 % upper bound 20 %); 4 of 42 with the print clause only (20 %).

### 4. Trade by trade — the stops with a cluster before them (print clause only is the wider net) and the matched trades with a cluster

| part | stop | day | clause at detection | lead s (before the stop) | excursion at detection, bps | bps from detection to the stop | exit at detection saves ≈ bps of the entry price (before 1 bp slip + fee) |
|---|---|---|---|---|---|---|---|
| 2025 | MYXUSDT-1756086605312 | 2025-08-25 | print | 209 | 132 | 116 | 116 |
| 2026>=14.04 | AKEUSDT-1785493630973 | 2026-07-31 | print | 645 | 72 | 182 | 182 |
| 2026>=14.04 | GWEIUSDT-1777363710555 | 2026-04-28 | print | 4327 | 170 | 78 | 78 |
| 2026>=14.04 | UBUSDT-1783325882151 | 2026-07-06 | print + notional | 167 | 178 | 74 | 74 |

Matched trades with a cluster in the stop's 5-min window (set 1; how they ended):

| part | for stop | matched trade | its class | seconds from the matched moment to its end |
|---|---|---|---|---|
| 2025 | BBUSDT-1754642120068 | ZECUSDT-1765553775570 | win | 1102 |
| 2025 | BLESSUSDT-1760630607105 | FARTCOINUSDT-1765287379861 | small | 10 |
| 2025 | BLESSUSDT-1760630607105 | MMTUSDT-1762423548009 | win | 53 |
| 2025 | EVAAUSDT-1762106948039 | ZECUSDT-1765553775570 | win | 474 |
| 2025 | MYXUSDT-1756086605312 | ZECUSDT-1765553775570 | win | 1458 |
| 2025 | PLAYUSDT-1754799786257 | ZECUSDT-1765553775570 | win | 487 |
| 2025 | QUSDT-1757606469055 | MYXUSDT-1756086605312 | stop | 69 |
| 2025 | QUSDT-1757606469055 | ZECUSDT-1765553775570 | win | 1527 |
| 2025 | TURBOUSDT-1760315936046 | ENAUSDT-1754319312082 | win | 1654 |
| 2025 | YBUSDT-1761634555308 | ZECUSDT-1765553775570 | win | 177 |
| 2025 | ZECUSDT-1759457363984 | ZECUSDT-1765553775570 | win | 1391 |
| 2026<=13.04 | CYSUSDT-1767322258376 | REDUSDT-1775635490569 | stop | 306 |
| 2026<=13.04 | CYSUSDT-1767322258376 | RIVERUSDT-1767422045755 | win | 424 |
| 2026<=13.04 | HUSDT-1768459209442 | RIVERUSDT-1767422045755 | win | 116 |
| 2026<=13.04 | REDUSDT-1775635490569 | RIVERUSDT-1767422045755 | win | 119 |
| 2026<=13.04 | SPACEUSDT-1772901039175 | BIOUSDT-1771639815618 | win | 23 |
| 2026<=13.04 | SPACEUSDT-1772901039175 | REDUSDT-1775635490569 | stop | 352 |
| 2026>=14.04 | AIOTUSDT-1777608716219 | AKEUSDT-1786977775738 | small | 2331 |
| 2026>=14.04 | AIOTUSDT-1777608716219 | UBUSDT-1783325882151 | stop | 1375 |
| 2026>=14.04 | AKEUSDT-1785493630973 | AKEUSDT-1786977775738 | small | 2127 |
| 2026>=14.04 | AKEUSDT-1785493630973 | UBUSDT-1783325882151 | stop | 1170 |
| 2026>=14.04 | ARXUSDT-1782606898142 | AKEUSDT-1785493630973 | stop | 238 |
| 2026>=14.04 | ARXUSDT-1782606898142 | UBUSDT-1783325882151 | stop | 1407 |
| 2026>=14.04 | BMTUSDT-1793233270138 | AKEUSDT-1785493630973 | stop | 498 |
| 2026>=14.04 | BMTUSDT-1793233270138 | GWEIUSDT-1777363710555 | stop | 4141 |
| 2026>=14.04 | BSBUSDT-1779276720663 | BATUSDT-1791944770670 | small | 192 |
| 2026>=14.04 | GUAUSDT-1781981072462 | AKEUSDT-1786977775738 | small | 2121 |
| 2026>=14.04 | GUAUSDT-1781981072462 | UBUSDT-1783325882151 | stop | 1165 |
| 2026>=14.04 | MAGMAUSDT-1788685319431 | AKEUSDT-1785493630973 | stop | 344 |
| 2026>=14.04 | MAGMAUSDT-1788685319431 | GWEIUSDT-1777363710555 | stop | 3987 |
| 2026>=14.04 | TUTUSDT-1786900500470 | AKEUSDT-1785493630973 | stop | 289 |
| 2026>=14.04 | TUTUSDT-1786900500470 | UBUSDT-1783325882151 | stop | 1459 |

### 5. B and S

B (BTC minute ≥ 3 sd up in the 5-min window): 0 of 42 evaluable stops; whole-life window 4; one-sided 95 % upper bound of the recall 7 %. Closed as defined; untested variants (listed, not run): BTC short-liquidation burst, whole-life BTC move, BTC move in bps rather than sd. S (stop-hunt burst, 5-s taker buy ≥ 3 × median): **not an event as defined** — it holds on 21–24 % of seconds (`s1b-a-attack.md` §4), so 100 of 100 means nothing; the level-tied version (a burst THROUGH the stop level) is arm 3 E3 against its comparator, nothing more here.

### 6. Price-alone control — runs inside `s1b.py b` (same tape pass); result file `b-ctrl-0.json` not there yet.

