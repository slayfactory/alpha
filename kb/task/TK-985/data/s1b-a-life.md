## (a) stage 1b — critic round 18 part B: 616 trades, 42 stops with a trigger; parts split at 14.04.2026 03:32 UTC (matching inside a part)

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

Reading: the smallest p of the 18 cells is 0.0053 (5 min, ≥ 1 print(s), 2025: 8 of 20 stops against 17 of 100 matched); with 18 cells counted ≈ 0.10. The same cell from 14.04.2026: 1 of 13 stops against 15 of 100 — the sign turns. A cell picked as the smallest of the table is not an association.
Pooled ≥ 1 print, 5 min: 11 of 40 stops against 10–17 of 100 same-age open trades (the parts' mean matched).
Pooled ≥ 1 print, whole life: 17 of 39 stops against 24–49 of 100 same-age open trades (the parts' mean matched).

### 3. Business read — the first cluster firing of each trade

A firing = the detection second of a cluster of the coin (`s1b.episodes`, new episode ≥ 5 min after the previous end) while a trade of ours is open and the liquidation hours are present. **Unit = the trade, first firing only** (an exit acts once): N trades with a firing inside the open trade, K of them end in a stop (exact 95 % interval); `firings` = all firings of those trades. b_fire = share of the part's trades open at the first firing's age that end in a stop (mean over the N trades) = the base AT that age; the comparison is hit − b_fire, never the overall base.

| definition | part | trades | N trades with a firing (firings) | K end in a stop | of 100 [95 % interval] | b_fire | hit − b_fire, pp | stops with a firing before the stop − 10 s (recall) |
|---|---|---|---|---|---|---|---|---|
| as defined (notional + print) | 2025 | 248 | 5 (11) | 1 | 20 [1–72] | 29.4 | -9.4 | 1 of 20 |
| as defined (notional + print) | 2026<=13.04 | 113 | 1 (1) | 0 | 0 [0–98] | 10.4 | -10.4 | 0 of 8 |
| as defined (notional + print) | 2026>=14.04 | 255 | 5 (6) | 3 | 60 [15–95] | 26.9 | +33.1 | 3 of 14 |
| as defined (notional + print) | all | 616 | 11 (18) | 4 | 36 [11–69] | 26.5 | +9.8 | 4 of 42 |
| print clause only | 2025 | 248 | 5 (11) | 1 | 20 [1–72] | 29.4 | -9.4 | 1 of 20 |
| print clause only | 2026<=13.04 | 113 | 1 (1) | 0 | 0 [0–98] | 10.4 | -10.4 | 0 of 8 |
| print clause only | 2026>=14.04 | 255 | 5 (5) | 3 | 60 [15–95] | 30.2 | +29.8 | 3 of 14 |
| print clause only | all | 616 | 11 (17) | 4 | 36 [11–69] | 28.0 | +8.3 | 4 of 42 |

Recall ceiling: 4 of 42 stops preceded by a firing inside the trade, cluster as defined (one-sided 95 % upper bound 20 %); 4 of 42 with the print clause only (20 %).

Reading: 4 of 11 trades with a firing end in a stop = 36 of 100 (95 % interval 11–69) against b_fire 26.5 — inside the interval: **on these firings the cluster adds nothing to the age of the trade** (hit − b_fire +9.8 pp, n = 11, no power either way). The coordinator's yardstick 22–29 of 100 stands on the OVERALL base 5–8 and is not compared with this share: firings come late in a trade, where b_fire of the open trades end in a stop anyway.

### 4. Exit at the first cluster — every trade with a firing, trade by trade (cluster as defined, first firing)

The counterfactual of the rule «exit the whole position at the first cluster». Short, position = deposit (L1), so bps of the entry price ÷ 100 = % of the deposit. Prices = last trade price of the second; one entry price, the final exit at the exit second (lots and partial exits are not separated). exc = adverse excursion at detection (+ = price above the short entry); final = the trade's own result in bps of the entry price; Δ = what an exit at detection gains over the final exit (+ = better); net = Δ − 1 bp (base exit a stop = taker too: the exit at detection adds the 1 bp slip) or − 4.15 bp (other classes: 1 bp slip + 3.15 bp taker, conservative for a maker take exit).

| part | trade | day | class | detection, s after entry | clause | exc at detection, bps | final, bps | Δ gross, bps | Δ gross, % of deposit | Δ net, bps | Δ net, % of deposit |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025 | EIGENUSDT-1762281220700 | 2025-11-04 | win | 36 | print | -37 | +23 | +14 | +0.14 | +10 | +0.10 |
| 2025 | ENAUSDT-1754319312082 | 2025-08-04 | win | 3386 | print | 55 | +25 | -80 | -0.80 | -84 | -0.84 |
| 2025 | MYXUSDT-1756086605312 | 2025-08-25 | stop | 86 | print | 132 | -249 | +116 | +1.16 | +115 | +1.15 |
| 2025 | PUMPUSDT-1754482632734 | 2025-08-06 | win | 6645 | print | 144 | +41 | -185 | -1.85 | -189 | -1.89 |
| 2025 | ZECUSDT-1765553775570 | 2025-12-12 | win | 117 | print | 109 | +118 | -227 | -2.27 | -232 | -2.32 |
| 2026<=13.04 | RIVERUSDT-1767422045755 | 2026-01-03 | win | 32 | print | 107 | +96 | -203 | -2.03 | -207 | -2.07 |
| 2026>=14.04 | AKEUSDT-1785493630973 | 2026-07-31 | stop | 194 | print | 72 | -254 | +182 | +1.82 | +181 | +1.81 |
| 2026>=14.04 | AKEUSDT-1786977775738 | 2026-08-17 | small | 609 | print | 58 | +2 | -60 | -0.60 | -64 | -0.64 |
| 2026>=14.04 | BATUSDT-1791944770670 | 2026-10-14 | small | 54 | print | 82 | +38 | -120 | -1.20 | -124 | -1.24 |
| 2026>=14.04 | GWEIUSDT-1777363710555 | 2026-04-28 | stop | 154 | print | 170 | -248 | +78 | +0.78 | +77 | +0.77 |
| 2026>=14.04 | UBUSDT-1783325882151 | 2026-07-06 | stop | 519 | notional | 128 | -252 | +124 | +1.24 | +123 | +1.23 |

Net sum per part (the rule's counterfactual; stops and the other trades as separate lines, % of the deposit):

| part | trades with a firing | ending in a stop: n · Σ net % | other trades (win / small): n · Σ net % | all: Σ gross % · Σ net % | trades without a price at detection / exit |
|---|---|---|---|---|---|
| 2025 | 5 | 1 · +1.15 | 4 · -4.95 | -3.62 · -3.80 | 0 |
| 2026<=13.04 | 1 | 0 · +0.00 | 1 · -2.07 | -2.03 · -2.07 | 0 |
| 2026>=14.04 | 5 | 3 · +3.82 | 2 · -1.88 | +2.05 · +1.94 | 0 |
| all | 11 | 4 · +4.97 | 7 · -8.89 | -3.59 · -3.92 | 0 |

### 4b. Cluster STATE in the 5-min window against DETECTION inside the open trade (why §1 and §3 differ)

§1 / §2 read the cluster STATE: the 60-s condition holds on a second of the window, and for a fast stop the window [stop − 300 s, stop − 10 s) starts BEFORE the entry, so prints before the entry count. §3 counts a DETECTION second inside the open trade (entry ≤ s < exit). A stop with state but no detection is an entry-time fact (a cluster was running or had just run when the trade was entered) — a different lever from «a cluster appears during the trade».

| part | stop | day | age at the stop, s | 5-min state | whole-life state | window seconds with the cluster: before the entry · inside the trade | on at the entry second | first detection inside the trade, s after entry | reading |
|---|---|---|---|---|---|---|---|---|---|
| 2025 | BLESSUSDT-1760630607105 | 2025-10-16 | 14 | 1 | 0 | 77 · 0 | False | — | state from before the entry only (entry-time fact) |
| 2025 | MYXUSDT-1756086605312 | 2025-08-25 | 295 | 1 | 1 | 0 · 41 | False | 86 | detected inside the trade |
| 2026>=14.04 | AKEUSDT-1785493630973 | 2026-07-31 | 838 | 0 | 1 | 0 · 0 | False | 194 | detected inside the trade |
| 2026>=14.04 | GWEIUSDT-1777363710555 | 2026-04-28 | 4481 | 0 | 1 | 0 · 0 | False | 154 | detected inside the trade |
| 2026>=14.04 | UBUSDT-1783325882151 | 2026-07-06 | 2008 | 1 | 1 | 0 · 60 | False | 519 | detected inside the trade |

2025: 2 stop(s) with the cluster STATE in the 5-min window — 1 with a detection inside the trade, 1 with state from before the entry only.

2026>=14.04: 1 stop(s) with the cluster STATE in the 5-min window — 1 with a detection inside the trade, 0 with state from before the entry only.

### 5. B and S

B (BTC minute ≥ 3 sd up): 5-min window 0 of 42 evaluable stops, 1.30 expected from the same-age matched trades (3.2 % mean matched); whole-life window 4 of 41 evaluable stops, 5.39 expected (13.5 %). One-sided 95 % upper bound of the 5-min recall 7 %. Closed as defined; untested variants (listed, not run): BTC short-liquidation burst, whole-life BTC move, BTC move in bps rather than sd. S (stop-hunt burst, 5-s taker buy ≥ 3 × median): **not an event as defined** — it holds on 21–24 % of seconds (`s1b-a-attack.md` §4), so 100 of 100 means nothing; the level-tied version (a burst THROUGH the stop level) is arm 3 E3 against its comparator, nothing more here.

### 6. Price-alone control — runs inside `s1b.py b` (same tape pass); result file `b-ctrl-0.json` not there yet.

