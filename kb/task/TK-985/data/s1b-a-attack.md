## (a) false-minus attack — 616 trades, split at the feed regime switch 14.04.2026 00:00 UTC

Directories (readable hour files now): `/data/tk931/liq/all` 2033; `/data/tk985/s1b/liq/all` 632; `/data/liq-vendor/all` 330; union 2995 hours. A missing hour = no data (never 0 prints).

### 1. L (short-liquidation cluster), window −10 s, set 2 (primary) and set 1 — by part

| part | trades | stops (trigger) | set | stops evaluated n | stops with the cluster Σx | matched moments (evaluated · not evaluable) | Σ matched shares E[x] | of 100 stops | of 100 matched | ratio | p (kind) | P(X ≤ Σx) under no association |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025 | 248 | 20 | 2 | 9 (of 20) | 2 | 500 · 11 | 0.051 | 22 | 0.6 | 39.43 | 0.000805 (exact) | 1.000 |
| 2025 | 248 | 20 | 1 | 20 (of 20) | 2 | 883 · 19 | 1.211 | 10 | 6.1 | 1.65 | 0.193 (exact) | 0.983 |
| 2026<=13.04 | 113 | 8 | 2 | 1 (of 8) | 0 | 143 · 5 | 0.025 | 0 | 2.5 | 0.00 | 1 (exact) | 0.975 |
| 2026<=13.04 | 113 | 8 | 1 | 7 (of 8) | 0 | 236 · 5 | 0.095 | 0 | 1.4 | 0.00 | 1 (exact) | 0.908 |
| 2026>=14.04 | 255 | 14 | 2 | 4 (of 14) | 0 | 108 · 1 | 0.357 | 0 | 8.9 | 0.00 | 1 (exact) | 0.676 |
| 2026>=14.04 | 255 | 14 | 1 | 13 (of 14) | 1 | 274 · 1 | 0.611 | 8 | 4.7 | 1.64 | 0.472 (exact) | 0.881 |
| 2026 pooled (first read) | 368 | 22 | 2 | 9 (of 22) | 0 | 599 · 14 | 0.945 | 0 | 10.5 | 0.00 | 1 (exact) | 0.358 |
| 2026 pooled (first read) | 368 | 22 | 1 | 21 (of 22) | 1 | 1110 · 14 | 0.561 | 5 | 2.7 | 1.78 | 0.437 (exact) | 0.894 |

Test: one-sided exact Poisson-binomial P(X ≥ Σx), X = Σ Bernoulli(m_i); m_i = share of the stop's matched moments with the cluster (same part, same trade age, set 2: adverse excursion at the window start within ±25 bps, ≥ 5 matched; the stop's own trade excluded; trade still open). Normal z when Σm ≥ 5. Last column = chance of an outcome as low as observed with no association: ≈ 1 means the cell cannot show a minus.

### 2. L per stop (set 2, −10 s): who is preceded, who is not evaluable (and why)

| part | stop id | day | x | matched share m | matched n · nd | set 2 kept (≥ 5 matched) | adverse excursion at window start, bps | lead s | 7-day history flag | history hours readable of 168 | missing liquidation hours (now) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025 | CFXUSDT-1754039707964 | 2025-08-01 | 0 | 0.000 | 6 · 0 | yes | 122 |  | notional + print | 24 | — |
| 2025 | BBUSDT-1754642120068 | 2025-08-08 | 0 | 0.000 | 3 · 0 | no | 191 |  | notional + print | 36 | — |
| 2025 | PLAYUSDT-1754799786257 | 2025-08-10 | 0 | 0.000 | 5 · 0 | yes | 165 |  | notional + print | 32 | — |
| 2025 | XNYUSDT-1755854327028 | 2025-08-22 | 0 | 0.000 | 1 · 0 | no | 188 |  | notional + print | 22 | — |
| 2025 | MYXUSDT-1756086605312 | 2025-08-25 | 1 | 0.014 | 69 · 1 | yes | 0 | 209 | notional + print | 28 | — |
| 2025 | QUSDT-1757606469055 | 2025-09-11 | 0 | 0.024 | 82 · 1 | yes | 0 |  | notional + print | 17 | — |
| 2025 | HOLOUSDT-1757771475348 | 2025-09-13 | 0 | 0.000 | 1 · 0 | no | 169 |  | notional + print | 21 | — |
| 2025 | XPINUSDT-1757941605032 | 2025-09-15 | 0 | 0.000 | 12 · 1 | yes | 68 |  | notional + print | 38 | — |
| 2025 | SUNUSDT-1759062348582 | 2025-09-28 | 0 | 0.000 | 110 · 1 | yes | 0 |  | notional + print | 32 | — |
| 2025 | ZECUSDT-1759457363984 | 2025-10-03 | 0 | 0.000 | 21 · 1 | yes | -6 |  | notional + print | 32 | — |
| 2025 | STBLUSDT-1759825309307 | 2025-10-07 | 0 | 0.000 | 6 · 1 | yes | 137 |  | notional + print | 32 | — |
| 2025 | USELESSUSDT-1760065557612 | 2025-10-10 | 0 | 0.000 | 4 · 1 | no | 136 |  | notional + print | 35 | — |
| 2025 | TURBOUSDT-1760315936046 | 2025-10-13 | 0 | — | 0 · 0 | no | 200 |  | print clause only | 46 | — |
| 2025 | BLESSUSDT-1760630607105 | 2025-10-16 | 1 | 0.012 | 169 · 3 | yes | 0 | 240 | notional + print | 53 | — |
| 2025 | AVNTUSDT-1761111087164 | 2025-10-22 | 0 | 0.000 | 2 · 0 | no | 69 |  | notional + print | 42 | — |
| 2025 | YBUSDT-1761634555308 | 2025-10-28 | 0 | 0.000 | 1 · 0 | no | 183 |  | notional + print | 106 | — |
| 2025 | EVAAUSDT-1762106948039 | 2025-11-02 | 0 | 0.333 | 3 · 1 | no | 123 |  | notional + print | 168 | — |
| 2025 | SQDUSDT-1764440256569 | 2025-11-29 | 0 | 0.000 | 1 · 0 | no | 87 |  | notional + print | 168 | — |
| 2025 | PTBUSDT-1766475727557 | 2025-12-23 | 0 | 0.000 | 4 · 0 | no | 184 |  | notional + print | 33 | — |
| 2025 | NILUSDT-1766826962418 | 2025-12-27 | 0 | — | 0 · 0 | no | 171 |  | notional + print | 46 | — |
| 2026<=13.04 | CYBERUSDT-1767226909884 | 2026-01-01 | 0 | 0.000 | 2 · 0 | no | 142 |  | print clause only | 28 | — |
| 2026<=13.04 | CYSUSDT-1767322258376 | 2026-01-02 | — | 0.035 | 57 · 1 | no | 0 |  | notional + print | 24 | no hour file: 02.01.26 02h |
| 2026<=13.04 | HUSDT-1768459209442 | 2026-01-15 | 0 | 0.500 | 2 · 0 | no | 90 |  | notional + print | 25 | — |
| 2026<=13.04 | PIPPINUSDT-1769731573977 | 2026-01-30 | 0 | — | 0 · 0 | no | 179 |  | notional + print | 35 | — |
| 2026<=13.04 | SIRENUSDT-1772151213606 | 2026-02-27 | 0 | 0.000 | 1 · 0 | no | 172 |  | notional + print | 24 | — |
| 2026<=13.04 | SPACEUSDT-1772901039175 | 2026-03-07 | 0 | 0.025 | 80 · 4 | yes | 0 |  | notional + print | 32 | — |
| 2026<=13.04 | BEATUSDT-1773997382388 | 2026-03-20 | 0 | — | 0 · 0 | no | 161 |  | notional + print | 26 | — |
| 2026<=13.04 | REDUSDT-1775635490569 | 2026-04-08 | 0 | 0.000 | 1 · 0 | no | 131 |  | notional + print | 23 | — |
| 2026>=14.04 | NEIROUSDT-1776180453353 | 2026-04-14 | 0 | 0.000 | 1 · 0 | no | 180 |  | print clause only | 15 | — |
| 2026>=14.04 | GWEIUSDT-1777363710555 | 2026-04-28 | 0 | — | 0 · 0 | no | 156 |  | notional + print | 18 | — |
| 2026>=14.04 | AIOTUSDT-1777608716219 | 2026-05-01 | 0 | 0.333 | 3 · 0 | no | 112 |  | notional + print | 27 | — |
| 2026>=14.04 | BSBUSDT-1779276720663 | 2026-05-20 | 0 | 0.014 | 72 · 1 | yes | 0 |  | notional + print | 21 | — |
| 2026>=14.04 | EDGEUSDT-1781366626505 | 2026-06-13 | 0 | 0.000 | 2 · 0 | no | 141 |  | notional + print | 20 | — |
| 2026>=14.04 | VELVETUSDT-1781929641203 | 2026-06-20 | 0 | 0.000 | 1 · 0 | no | 133 |  | notional + print | 34 | — |
| 2026>=14.04 | GUAUSDT-1781981072462 | 2026-06-20 | 0 | 0.000 | 2 · 0 | no | 173 |  | notional + print | 32 | — |
| 2026>=14.04 | ARXUSDT-1782606898142 | 2026-06-28 | 0 | 0.000 | 1 · 0 | no | 160 |  | notional + print | 23 | — |
| 2026>=14.04 | UBUSDT-1783325882151 | 2026-07-06 | 1 | 0.000 | 2 · 0 | no | 107 | 193 | notional + print | 31 | — |
| 2026>=14.04 | AKEUSDT-1785493630973 | 2026-07-31 | 0 | 0.333 | 3 · 0 | no | 116 |  | notional + print | 24 | — |
| 2026>=14.04 | TUTUSDT-1786900500470 | 2026-08-16 | 0 | 0.200 | 5 · 0 | yes | 142 |  | notional + print | 22 | — |
| 2026>=14.04 | ETHFIUSDT-1787579391856 | 2026-08-24 | 0 | 0.000 | 2 · 0 | no | 176 |  | notional + print | 17 | — |
| 2026>=14.04 | MAGMAUSDT-1788685319431 | 2026-09-06 | 0 | 0.143 | 7 · 0 | yes | 108 |  | notional + print | 21 | — |
| 2026>=14.04 | BMTUSDT-1793233270138 | 2026-10-29 | 0 | 0.000 | 7 · 0 | yes | 106 |  | notional + print | 17 | — |

Selection by set 2 (stops kept vs dropped; adverse excursion at the window start, bps, + = price above the short entry):

| part | kept n · median · max | dropped n · median · max |
|---|---|---|
| 2025 | 9 · 0 · 165 | 11 · 171 · 200 |
| 2026<=13.04 | 1 · 0 · 0 | 7 · 142 · 179 |
| 2026>=14.04 | 4 · 107 · 142 | 10 · 148 · 180 |

### 3. Coverage of the liquidation data (L) per part

| part | trades | with ≥ 1 readable liquidation second | 7-day history ok (notional clause) | stops with trigger | stops evaluable, set 1 | stops evaluable, set 2 (≥ 5 matched) | stops without hour file (now) | matched moments set 1: evaluated · not evaluable | stops within 7 days after 14.04 (threshold history spans the switch) |
|---|---|---|---|---|---|---|---|---|---|
| 2025 | 248 | 241 | 242 | 20 | 20 | 9 | 0 | 883 · 19 | — |
| 2026<=13.04 | 113 | 107 | 101 | 8 | 7 | 1 | 1 | 236 · 5 | — |
| 2026>=14.04 | 255 | 238 | 220 | 14 | 13 | 4 | 0 | 274 · 1 | 1 |

### 3b. 7-day history of the notional clause: how many of the 168 hours are readable now

The 95th percentile of non-zero minute notional is taken from the readable hours only (a day counts as readable with one hour file): a history of a few hours around old trades is a biased sample of the coin's flow.

| part | all trades: median share of 168 h · share of trades with ≥ 95 % | stops: median share · with ≥ 95 % | stops with the −10 s window hours present and the history ≥ 95 % (fully evaluable now) |
|---|---|---|---|
| 2025 | 26 % · 62 of 248 | 20 % · 2 of 20 | 2 of 20 |
| 2026<=13.04 | 16 % · 0 of 113 | 15 % · 0 of 8 | 0 of 8 |
| 2026>=14.04 | 14 % · 0 of 255 | 13 % · 0 of 14 | 0 of 14 |

Stops that wait for the vendor download (window hour missing or history < 95 %): 40 of 42; 4294 distinct hours missing; vendor plan 10047 hours chronological from 28.06.2025, fetched 330; the last hour they need is plan row 9112 → 8782 hours still to fetch. A stop or matched trade with `no hour file` is not a negative. Matched trades have the same history gap (share above).

Last vendor plan row needed per part: 2025 2856; 2026<=13.04 4904; 2026>=14.04 9112 (rows fetched so far 330; ≈ 660 hours per hour).
### 4. S (stop-hunt burst) — unconditional rate of the definition

Definition (PS-1353): 5-s taker-buy volume ≥ 3 × the median of rolling 5-s sums over the 30 min before the SIGNAL; fixed reference per trade. Rates over every readable second / every 290-s window (stride 10 s) of the trades' own tapes, no stop involved.

| part | trades with a reference | readable seconds | share of seconds with a firing | 290-s windows | share of windows with ≥ 1 firing | mean firings per window | trades where every window fires |
|---|---|---|---|---|---|---|---|
| 2025 | 248 | 569465 | 21.3 % | 49734 | 99.4 % | 58.8 | 234 of 248 |
| 2026<=13.04 | 113 | 241599 | 22.1 % | 20874 | 99.6 % | 61.4 | 106 of 113 |
| 2026>=14.04 | 255 | 517721 | 24.3 % | 44354 | 99.9 % | 67.7 | 246 of 255 |

### 5. S and B by part (window −10 s)

| event | part | set | stops n | of 100 stops | of 100 matched | ratio | p (kind) |
|---|---|---|---|---|---|---|---|
| S | 2025 | 2 | 10 (of 20) | 100 | 99.2 | 1.01 | 0.386 (normal) |
| S | 2025 | 1 | 20 (of 20) | 100 | 98.4 | 1.02 | 0.282 (normal) |
| S | 2026<=13.04 | 2 | 2 (of 8) | 100 | 100.0 | 1.00 | 1 (exact) |
| S | 2026<=13.04 | 1 | 8 (of 8) | 100 | 97.8 | 1.02 | 0.331 (normal) |
| S | 2026>=14.04 | 2 | 4 (of 14) | 100 | 100.0 | 1.00 | 1 (exact) |
| S | 2026>=14.04 | 1 | 13 (of 14) | 100 | 100.0 | 1.00 | nan (normal) |
| B | 2025 | 2 | 10 (of 20) | 0 | 4.4 | 0.00 | 1 (exact) |
| B | 2025 | 1 | 20 (of 20) | 0 | 2.4 | 0.00 | 1 (exact) |
| B | 2026<=13.04 | 2 | 2 (of 8) | 0 | 1.5 | 0.00 | 1 (exact) |
| B | 2026<=13.04 | 1 | 8 (of 8) | 0 | 3.4 | 0.00 | 1 (exact) |
| B | 2026>=14.04 | 2 | 4 (of 14) | 0 | 0.3 | 0.00 | 1 (exact) |
| B | 2026>=14.04 | 1 | 13 (of 14) | 0 | 4.2 | 0.00 | 1 (exact) |
