# TK-1125 A9 — order flow of h6c and the re-peg rule (month 14.10–13.11.2026)

Owner words: «а нужно чтобы он не денег добавил а идиотизма сократил» · «причем тут 9 месяцев если я говорил вообще про один?» · «помнишь что главное турбо скорость везде всегда?» · **every number below is the month 14.10–13.11.2026 (entries and messages, UTC) only.**

Thesis (the brief): re-pegging a rung only when its target price moves by at least one tick (or a coin-own minimum step), with the rungs far from the price kept resting, cuts the order messages by an order of magnitude with the same fills per coin. Seen data, one month, nothing registered: every number is a description. Source: A9 of `docs/research/reviews/tk1125-turbo-critic-2026-12-18-h6c.md`.

## Reading (a direction, not a verdict)

**Not an order of magnitude: the re-peg step cuts a coin's messages by 0–19 %.** The step is the smaller part of the flow: place + cancel are 67–89 % of the messages of the big coins, and 97.8–99.7 % of the cancels are the **gate going off** (the 20 rungs are cancelled when the gate «1-s range ≥ 1.5 σ» turns off and placed when it turns on; a rung rests 2.0 s on average: AIN 139 387 rung-seconds / 69 716 places). Amends are 5–21 %, the exit's own re-peg 4–12 %.
What the rule does buy is the venue limit: **all coins together** the 1-min peak of h6c as it is is 1 373 messages (1 155 without cancels) against the default 1 200 a minute; the step brings it to 809 (d0.2) / 1 023 (d0.05).
The critic's count is a blanket upper bound: h6c as it is needs 24–56 % of it on the named coins (AIN 186 021 of 479 920), because a rung under the floor or in a reaction window rests nothing.
A second mechanic found on the way, **grace** (an order the gate no longer wants keeps resting 5 s before the cancel), cuts further (× 0.49–1.00 with the step) but **changes the fills** (more fills on 18 of 26 coins) — it is a different strategy, not the same fills.

## What was run

- **Base = h6c** (setting 13 of `wick_h6.py`: leg-speed depth V_10, W 10 s, 10 rungs a side, the coin's OWN floor p15, no rung rule, exit at the live centre, 500 $, 4 ms) on the **frozen windows of the month** (706 windows, 38 coins, same windows / frozen variant / selector / tape as `h6-fills.csv.gz`).
- `wick_a9_kernel.machines_a9` = `machines4` + a state for the resting maker rungs (mode 0 = resting limit): the order is **placed** when the rung becomes wanted, **amended** when its target moved by at least a step, **cancelled** when it is no longer wanted (gate off, no unit, under the floor, level not under the last price). Reaction rows (mode 1) are virtual rungs: no resting order, a taker entry is 1 message. The exit (limit at the live centre) is counted for both: 1 place, an amend at every second its tick-rounded target moves, a forced close = cancel + taker. Every message is booked to its grid second (`msg` array, 12 columns); peaks are over absolute time.
- **Step** = max(1 tick, k_sig × σ_s, k_dist × distance of the level from the last price). The cells (settings 160–164): **1tick** = h6c as it is (an order is amended iff its tick-rounded level changed; a no-op re-peg is not sent), **d0.05** and **d0.2** = the two coarser steps (a rung re-pegs only when the target moved by ≥ 5 % / ≥ 20 % of its own distance from the price: far rungs rest, near rungs follow), **g5** = grace 5 s at 1 tick, **d0.2-g5** = both. The hard limits (floor, level under the price) are kept on the resting level too: a resting order that breaks them is amended whatever the step.
- How the steps were chosen (messages only, no $ in the choice): `diag-step/` ran σ-steps (0.05 / 0.1 / 0.25 / 0.5 σ) and distance steps (0.02 / 0.05 / 0.1 / 0.2) on AIN, UAI, AGT, Q, BULLA, PTB: σ-steps cut the amends of AIN by 1–20 % (0.5 σ: 28 561 → 22 770), distance steps by 33–74 % (0.2: → 7 446), so the distance family with two values was kept for the 35 coins. `diag-grace/` ran grace 2 / 5 / 15 s with and without a step on the same six coins; g5 and d0.2-g5 were kept as the one extra mechanic. 9 + 9 + 5 cells in all, no registered trial.
- **Reconcile (before anything was read):** cell 1tick vs `h6-fills.csv.gz` (month entries): 697 / 697 fills, 26 coins, only-in-run 0, only-in-stored 0, max |Δnet| 0.0 bps, max |Δt_out| 0 ms (`reconcile.csv`; the two diag runs: 414 / 414 on their six coins). `test_wick_a9.py` (3 passed): at 1 tick and grace 0 the new kernel equals `machines4` row by row on 4 random windows × 4 variants × floor 0 / 2; a coarser step adds no amend; grace keeps orders longer; every cancel has a reason.

## 1. The count, h6c as it is (month, per coin; the eight coins with the most messages or named by the critic; all 35 coins: `tables-month.md`, `messages-fills-by-coin-step-month.csv`)

The critic's blanket figure is exactly 20 × the gate-active seconds (AIN 23 996 s → 479 920; UAI 396 280; AGT 415 280 — reproduced). What h6c needs when only a changed order is sent is the "all messages" column.

| coin | critic's blanket (20 × gate-active s) | rung-seconds with a resting order | place / amend / cancel · taker entries · exit place / amend | all messages | cancels caused by the gate going off | peak 1 s | peak 10 s | peak 60 s |
|---|---|---|---|---|---|---|---|---|
| AIN | 479920 | 139387 | 69716 / 28561 / 69614 · 63 · 165 / 17902 | 186021 | 98.6 % | 31 | 181 | 756 |
| AGT | 415280 | 107829 | 65490 / 17172 / 65443 · 0 · 47 / 9732 | 157884 | 98.8 % | 30 | 152 | 619 |
| UAI | 396280 | 83627 | 58115 / 6902 / 58084 · 7 · 38 / 6894 | 130040 | 99.2 % | 20 | 146 | 604 |
| Q | 218760 | 102378 | 40712 / 26261 / 40614 · 0 · 98 / 14576 | 122261 | 97.8 % | 28 | 170 | 771 |
| BULLA | 170580 | 30365 | 17953 / 5107 / 17928 · 18 · 43 / 4743 | 45792 | 98.7 % | 21 | 156 | 694 |
| PTB | 125920 | 17628 | 12360 / 2683 / 12348 · 11 · 23 / 3161 | 30586 | 99.6 % | 20 | 158 | 555 |
| ARIA | 120860 | 89563 | 66149 / 11076 / 66006 · 0 · 143 / 6243 | 149617 | 99.7 % | 28 | 179 | 770 |
| IRYS | 152860 | 52086 | 20342 / 14701 / 20319 · 0 · 23 / 3215 | 58600 | 97.2 % | 20 | 154 | 645 |
Peak = the largest number of messages of that coin (all windows, absolute time) in one second / in any 10 s / in any 60 s.

## 2–3. The re-peg step, per coin: messages, peaks, fills, net $, net %

| coin | step | fills | net $ | net % (own capital) | all messages | × h6c as it is | peak 10 s / 60 s (all messages · without cancels) |
|---|---|---|---|---|---|---|---|
| AIN | 1tick | 165 | +980 | 19.6 | 186021 | 1.00 | 181 / 756 · 141 / 711 |
| AIN | d0.05 | 165 | +980 | 19.6 | 171512 | 0.92 | 179 / 641 · 121 / 609 |
| AIN | d0.2 | 166 | +999 | 20.0 | 165117 | 0.89 | 165 / 616 · 109 / 609 |
| AIN | g5 | 212 | +1051 | 21.0 | 139242 | 0.75 | 142 / 717 · 141 / 715 |
| AIN | d0.2-g5 | 215 | +1042 | 20.8 | 104694 | 0.56 | 109 / 609 · 109 / 609 |
| AGT | 1tick | 47 | +119 | 4.0 | 157884 | 1.00 | 152 / 619 · 126 / 604 |
| AGT | d0.05 | 46 | +97 | 3.2 | 148227 | 0.94 | 152 / 544 · 88 / 461 |
| AGT | d0.2 | 47 | +196 | 6.5 | 144748 | 0.92 | 152 / 539 · 88 / 457 |
| AGT | g5 | 60 | -67 | -1.7 | 123514 | 0.78 | 127 / 605 · 126 / 601 |
| AGT | d0.2-g5 | 61 | -8 | -0.2 | 99180 | 0.63 | 95 / 515 · 90 / 508 |
| UAI | 1tick | 38 | -1469 | -29.4 | 130040 | 1.00 | 146 / 604 · 107 / 602 |
| UAI | d0.05 | 38 | -1469 | -29.4 | 126826 | 0.98 | 146 / 604 · 102 / 602 |
| UAI | d0.2 | 36 | -1511 | -30.2 | 125336 | 0.96 | 146 / 604 · 102 / 602 |
| UAI | g5 | 46 | -1482 | -29.6 | 96403 | 0.74 | 107 / 603 · 107 / 602 |
| UAI | d0.2-g5 | 44 | -1516 | -30.3 | 85409 | 0.66 | 101 / 602 · 101 / 601 |
| Q | 1tick | 98 | +110 | 2.8 | 122261 | 1.00 | 170 / 771 · 169 / 760 |
| Q | d0.05 | 98 | +108 | 2.7 | 108523 | 0.89 | 141 / 619 · 134 / 607 |
| Q | d0.2 | 100 | +88 | 2.2 | 102793 | 0.84 | 141 / 573 · 102 / 564 |
| Q | g5 | 115 | +81 | 1.8 | 94399 | 0.77 | 169 / 767 · 169 / 760 |
| Q | d0.2-g5 | 120 | +55 | 1.2 | 66537 | 0.54 | 110 / 616 · 109 / 611 |
| BULLA | 1tick | 43 | +201 | 8.0 | 45792 | 1.00 | 156 / 694 · 126 / 603 |
| BULLA | d0.05 | 43 | +201 | 8.0 | 43251 | 0.94 | 146 / 621 · 102 / 467 |
| BULLA | d0.2 | 46 | +213 | 8.5 | 42440 | 0.93 | 148 / 609 · 106 / 462 |
| BULLA | g5 | 58 | +295 | 9.8 | 34565 | 0.75 | 126 / 654 · 125 / 647 |
| BULLA | d0.2-g5 | 61 | +319 | 10.6 | 27716 | 0.61 | 85 / 448 · 85 / 441 |
| PTB | 1tick | 23 | -265 | -10.6 | 30586 | 1.00 | 158 / 555 · 152 / 486 |
| PTB | d0.05 | 23 | -265 | -10.6 | 29436 | 0.96 | 124 / 492 · 88 / 395 |
| PTB | d0.2 | 23 | -265 | -10.6 | 28606 | 0.94 | 118 / 451 · 80 / 362 |
| PTB | g5 | 33 | -204 | -8.2 | 25123 | 0.82 | 152 / 489 · 152 / 473 |
| PTB | d0.2-g5 | 33 | -206 | -8.3 | 20924 | 0.68 | 79 / 362 · 75 / 332 |
| ARIA | 1tick | 143 | +141 | 4.7 | 149617 | 1.00 | 179 / 770 · 147 / 559 |
| ARIA | d0.05 | 143 | +141 | 4.7 | 144750 | 0.97 | 175 / 721 · 114 / 478 |
| ARIA | d0.2 | 145 | +121 | 4.0 | 141945 | 0.95 | 174 / 688 · 105 / 464 |
| ARIA | g5 | 322 | -25 | -0.6 | 126652 | 0.85 | 154 / 685 · 149 / 678 |
| ARIA | d0.2-g5 | 326 | -50 | -1.2 | 109738 | 0.73 | 102 / 545 · 101 / 538 |
| IRYS | 1tick | 23 | +45 | 2.2 | 58600 | 1.00 | 154 / 645 · 146 / 587 |
| IRYS | d0.05 | 23 | +45 | 2.2 | 50835 | 0.87 | 142 / 481 · 95 / 410 |
| IRYS | d0.2 | 23 | +31 | 1.6 | 47327 | 0.81 | 138 / 413 · 74 / 350 |
| IRYS | g5 | 25 | +66 | 3.3 | 45653 | 0.78 | 148 / 588 · 146 / 577 |
| IRYS | d0.2-g5 | 25 | +45 | 2.3 | 30353 | 0.52 | 69 / 322 · 69 / 316 |
Net % is over the capital of the cell itself (the most positions open at once × 500 $), as in the K2/K3 tables. Fills vs h6c fill by fill (`fills-vs-1tick-by-coin.csv`), coins with a fill: **d0.05** identical fill set on 20 of 26 coins (more fills on 2, fewer on 1); **d0.2** identical on 13 of 26 (more on 7, fewer on 1); **g5** and **d0.2-g5** identical on 7 (more fills on 18, none fewer). Messages per coin vs h6c as it is, over the 35 coins with a message: d0.05 × 0.87–1.00 (IRYS … LIGHT), d0.2 × 0.81–1.00, g5 × 0.68–1.00, d0.2-g5 × 0.49–1.00. The $ move both ways with the fills (AGT +119 → +196 at d0.2, −8 at d0.2-g5; BULLA +201 → +213 / +319; UAI −1 469 → −1 511 / −1 516): this is the same mechanic with another fill set, not a result.

### Venue limit next to the peak

Binance USDⓈ-M futures: the default order limit is **300 per 10 s and 1 200 per minute per account**, shared by all sub-accounts (Binance FAQ «Rate Limits on Binance Futures»; the 10-s limit is ⅓ of the minute limit when the account is raised); **Modify Order costs 1 on the 10-s and 1 on the 1-min order counter** (developer docs, Modify Order; one order can be modified fewer than 10 000 times — a rung rests ~2 s, never near it). Whether a cancel counts towards the order counters was **not confirmed** — both counts are given. The limit is per account, so the account-level line (all coins of the same simulated tape at once) is the one to compare; a coin alone is shown for scale:

| cell | all coins at once: peak 1 s / 10 s / 60 s (all messages) | same without cancels | rolling 60-s sums over 1 200 (seconds) | rolling 10-s sums over 300 |
|---|---|---|---|---|
| 1tick | 52 / 292 / 1373 | 52 / 258 / 1155 | 71 all · 0 without cancels | 0 all · 0 without cancels |
| d0.05 | 52 / 236 / 1023 | 52 / 172 / 811 | 0 all · 0 without cancels | 0 all · 0 without cancels |
| d0.2 | 52 / 211 / 809 | 52 / 147 / 623 | 0 all · 0 without cancels | 0 all · 0 without cancels |
| g5 | 52 / 260 / 1195 | 48 / 258 / 1137 | 0 all · 0 without cancels | 0 all · 0 without cancels |
| d0.2-g5 | 44 / 151 / 626 | 43 / 120 / 615 | 0 all · 0 without cancels | 0 all · 0 without cancels |

One coin alone, h6c as it is: AIN peaks 181 / 756 in 10 s / 60 s (60 % / 63 % of the account limit), ARIA 179 / 770, Q 170 / 771, AGT 152 / 619.

## Fills by rung (h6c as it is, month, `fills-by-rung-month.csv`) — a pointer, not a measure of messages

AIN: rungs 0–3 (mult ≤ 2 leg speeds) hold 137 of 165 fills, rungs 6–9 hold 10; BULLA 37 of 43 in rungs 0–3; Q 78 of 98 in rungs 0–3. Messages per rung were not counted: whether the deep rungs carry the flow without the fills is the next count (the causal rung rule of H6 beat h6all on 2 coins and lost on 9, so it is not a free lever).

## What is not checked

- Venue semantics of an amend (queue priority is lost on a price change; the engine fills a resting order only on a trade through its level, so priority does not enter); the book 4 ms after a message; whether a cancel is counted by the venue; the limits of the venue of the live bot (the fees in the engine are Bybit's VIP 3, the data and the limits asked here are Binance's).
- Account-level peaks come from the same simulated tape and the same coins at once (35 coins with messages); real quotes would change the gate seconds.
- One month; the diag cells were chosen on six coins by messages; no null, no registered trial.

## Files

`reconcile.csv` · `messages-fills-by-coin-step-month.csv` (35 coins × 5 cells: fills, net $, capital, every message class, reasons of the cancels, peaks, blanket) · `tables-month.md` / `key-coins-month.md` · `fills-vs-1tick-by-coin.csv` · `account-peaks-month.csv` · `fills-by-rung-month.csv` · `fills.csv.gz` (every fill of every cell, month) · `diag-step/`, `diag-grace/` (six coins, 9 cells each) · `run.log`. Code: `tools/p42/tk1125/wick_a9.py`, `wick_a9_kernel.py`, `wick_a9_agg.py`, `run_wick_a9.sh`, `test_wick_a9.py`.

## Wall

Run 138 s on 4 shards of a shared srv (706 windows × 5 cells, 38 coins; the two diag runs of 2 shards each ran beside, 107 s and 102 s); aggregation 8–12 s; tests 6 s. Base: the h6 run, 232 s on 6 shards over all months for 9 settings — this run covers the month only (about 1/9 of the windows) with 5 cells, no slowdown.
