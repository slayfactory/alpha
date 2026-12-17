# TK-1125 A9 — order flow of h6c and the re-peg rule (month 14.10–13.11.2026)

Owner words: «а нужно чтобы он не денег добавил а идиотизма сократил» · «причем тут 9 месяцев если я говорил вообще про один?» · «помнишь что главное турбо скорость везде всегда?» · **every number below is the month 14.10–13.11.2026 (entries and messages, UTC) only.**

Thesis (the brief): re-pegging a rung only when its target price moves by at least one tick (or a coin-own minimum step), with the rungs far from the price kept resting, cuts the order messages by an order of magnitude with the same fills per coin. Seen data, one month, nothing registered: every number is a description. Source: A9 of `docs/research/reviews/tk1125-turbo-critic-2026-12-18-h6c.md`.

## Reading (a direction, not a verdict)

**Not an order of magnitude: the re-peg step cuts a coin's messages by 0–19 %.** The step is the smaller part of the flow: place + cancel are 67–89 % of the messages of the big coins, and 97.8–99.7 % of the cancels are the **gate going off** (1-s range ≥ 1.5 σ is on for a second or two, 20 rungs a side come and go with it; a rung rests 2.0 s on average: AIN 139 387 rung-seconds / 69 716 places). Amends are 5–21 %, the exit's own re-peg 4–12 %.
What the rule does buy is the venue limit: **all coins together** the 1-min peak of h6c as it is is 1 373 messages (1 155 without cancels) against the default 1 200 a minute; the step brings it to 809 (d0.2) / 1 023 (d0.05).
The critic's count is a blanket upper bound: h6c as it is needs 24–56 % of it on the named coins (AIN 186 021 of 479 920), because a rung under the floor or in a reaction window rests nothing.
**Doubled and tripled fills** (owner: «почему некоторые сделки задвоены некоторые затроены?»): the month has **35 groups of 2–5 fills at one coin, side, price and second (89 fills)**, all in 8 coins (AIN 14 groups / 36 fills, EPIC 7 / 19, BULLA 5 / 12, PTB 3 / 6, UAI 2 / 6, AKE 2 / 4, ICNT 1 / 2, LIGHT 1 / 4) and **all of them are reaction rows** (taker entries): the rungs have different virtual levels, but they all fire on the same print, at one market price, so one turn becomes 2–5 positions. With one order per price those 89 fills are 35 (643 instead of 697 fills in the month, no group left); the order flow hardly moves (AIN 186 021 → 183 643 messages) because the doubles are taker entries, not resting orders.
A second mechanic found on the way, **grace** (an order the gate no longer wants keeps resting 5 s before the cancel), cuts further (× 0.49–1.00 with the step) but **changes the fills** (more fills on 18 of 26 coins) — it is a different strategy, not the same fills.

## What was run

- **Base = h6c** (setting 13 of `wick_h6.py`: leg-speed depth V_10, W 10 s, 10 rungs a side, the coin's OWN floor p15, no rung rule, exit at the live centre, 500 $, 4 ms) on the **frozen windows of the month** (706 windows, 38 coins, same windows / frozen variant / selector / tape as `h6-fills.csv.gz`).
- `wick_a9_kernel.machines_a9` = `machines4` + a state for the resting maker rungs (mode 0 = resting limit): the order is **placed** when the rung becomes wanted, **amended** when its target moved by at least a step, **cancelled** when it is no longer wanted (gate off, no unit, under the floor, level not under the last price). Reaction rows (mode 1) are virtual rungs: no resting order, a taker entry is 1 message. The exit (limit at the live centre) is counted for both: 1 place, an amend at every second its tick-rounded target moves, a forced close = cancel + taker. Every message is booked to its grid second (`msg` array, 12 columns); peaks are over absolute time.
- **One order per price** (cells with `-m`, owner's «задвоены»): in the maker rows (mode 0) rungs of one side whose resting levels are the same price are ONE order (the lowest rung index holds it, a higher rung places / amends / cancels nothing and cannot fill, the price stays occupied until the position's exit); in the reaction rows (mode 1) rungs that fire on the same print of the same side are ONE taker order (the others are part of it until its exit). Fills are simulated again with this rule, not removed afterwards.
- **Step** = max(1 tick, k_sig × σ_s, k_dist × distance of the level from the last price). The cells (settings 160–164): **1tick** = h6c as it is (an order is amended iff its tick-rounded level changed; a no-op re-peg is not sent), **d0.05** and **d0.2** = the two coarser steps (a rung re-pegs only when the target moved by ≥ 5 % / ≥ 20 % of its own distance from the price: far rungs rest, near rungs follow), **g5** = grace 5 s at 1 tick, **d0.2-g5** = both. The hard limits (floor, level under the price) are kept on the resting level too: a resting order that breaks them is amended whatever the step.
- How the steps were chosen (messages only, no $ in the choice): `diag-step/` ran σ-steps (0.05 / 0.1 / 0.25 / 0.5 σ) and distance steps (0.02 / 0.05 / 0.1 / 0.2) on AIN, UAI, AGT, Q, BULLA, PTB: σ-steps cut the amends of AIN by 1–20 % (0.5 σ: 28 561 → 22 770), distance steps by 33–74 % (0.2: → 7 446), so the distance family with two values was kept for the 35 coins. `diag-grace/` ran grace 2 / 5 / 15 s with and without a step on the same six coins; g5 and d0.2-g5 were kept as the one extra mechanic. 9 + 9 + 10 cells in all (the final 5 cells and their `-m` twins), no registered trial.
- **Reconcile (before anything was read):** cell 1tick vs `h6-fills.csv.gz` (month entries): 697 / 697 fills, 26 coins, only-in-run 0, only-in-stored 0, max |Δnet| 0.0 bps, max |Δt_out| 0 ms (`reconcile.csv`; the two diag runs: 414 / 414 on their six coins). `test_wick_a9.py` (5 passed): at 1 tick, grace 0, merge 0 the new kernel equals `machines4` row by row on 4 random windows × 4 variants × floor 0 / 2; a coarser step adds no amend; grace keeps orders longer; every cancel has a reason; merge on a collapsed ladder is one order and one fill per side and ms, never more fills.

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
| 1tick-m | 52 / 292 / 1373 | 52 / 258 / 1155 | 71 all · 0 without cancels | 0 all · 0 without cancels |
| d0.2-m | 52 / 211 / 809 | 52 / 147 / 623 | 0 all · 0 without cancels | 0 all · 0 without cancels |
One coin alone, h6c as it is: AIN peaks 181 / 756 in 10 s / 60 s (60 % / 63 % of the account limit), ARIA 179 / 770, Q 170 / 771, AGT 152 / 619.

## 4. Doubled and tripled fills: collapsed rungs merged into one order per price (month, per coin)

Coins with a group at one price in one second, h6c as it is (1tick) and merged (1tick-m), and the same for the re-peg step d0.2 (d0.2-m). All 35 groups are **same-millisecond** (none is a re-fill later in the second) and all are reaction rows. Net % is over the capital of the cell itself; the fills inside the groups carried $ (AIN: 274 $ of its 980 $ sit in its 14 groups), so the merged $ are lower — the same mechanic with one position per turn, not a result. Every other coin has no group and equal numbers in both cells (`messages-fills-by-coin-step-month.csv`, `fills-duplicate-groups-month.csv`).

| coin | cell | fills | net $ | net % (own capital) | taker entries | entry place / amend / cancel | all messages | groups of 2+ fills at one price in one second (fills in them) |
|---|---|---|---|---|---|---|---|---|
| AIN | 1tick | 165 | +980 | 19.6 | 63 | 69716 / 28561 / 69614 | 186021 | 14 (36) |
| AIN | 1tick-m | 143 | +809 | 20.2 | 41 | 69717 / 28555 / 69615 | 183643 | 0 (0) |
| AIN | d0.2 | 166 | +999 | 20.0 | 63 | 69695 / 7446 / 69592 | 165117 | 14 (36) |
| AIN | d0.2-m | 144 | +828 | 20.7 | 41 | 69698 / 7441 / 69595 | 162744 | 0 (0) |
| EPIC | 1tick | 28 | +68 | 3.4 | 28 | 0 / 0 / 0 | 755 | 7 (19) |
| EPIC | 1tick-m | 16 | +47 | 4.7 | 16 | 0 / 0 / 0 | 422 | 0 (0) |
| EPIC | d0.2 | 28 | +68 | 3.4 | 28 | 0 / 0 / 0 | 755 | 7 (19) |
| EPIC | d0.2-m | 16 | +47 | 4.7 | 16 | 0 / 0 / 0 | 422 | 0 (0) |
| BULLA | 1tick | 43 | +201 | 8.0 | 18 | 17953 / 5107 / 17928 | 45792 | 5 (12) |
| BULLA | 1tick-m | 36 | +173 | 6.9 | 11 | 17953 / 5107 / 17928 | 44983 | 0 (0) |
| BULLA | d0.2 | 46 | +213 | 8.5 | 18 | 17920 / 1509 / 17892 | 42440 | 5 (12) |
| BULLA | d0.2-m | 39 | +186 | 7.4 | 11 | 17920 / 1509 / 17892 | 41631 | 0 (0) |
| UAI | 1tick | 38 | -1469 | -29.4 | 7 | 58115 / 6902 / 58084 | 130040 | 2 (6) |
| UAI | 1tick-m | 34 | -1491 | -29.8 | 3 | 58113 / 6899 / 58082 | 129805 | 0 (0) |
| UAI | d0.2 | 36 | -1511 | -30.2 | 7 | 58114 / 2302 / 58085 | 125336 | 2 (6) |
| UAI | d0.2-m | 32 | -1533 | -30.7 | 3 | 58112 / 2299 / 58083 | 125101 | 0 (0) |
| PTB | 1tick | 23 | -265 | -10.6 | 11 | 12360 / 2683 / 12348 | 30586 | 3 (6) |
| PTB | 1tick-m | 20 | -276 | -11.0 | 8 | 12360 / 2683 / 12348 | 30294 | 0 (0) |
| PTB | d0.2 | 23 | -265 | -10.6 | 11 | 12360 / 703 / 12348 | 28606 | 3 (6) |
| PTB | d0.2-m | 20 | -276 | -11.0 | 8 | 12360 / 703 / 12348 | 28314 | 0 (0) |
| AKE | 1tick | 5 | +30 | 1.5 | 5 | 0 / 0 / 0 | 235 | 2 (4) |
| AKE | 1tick-m | 3 | +19 | 1.9 | 3 | 0 / 0 / 0 | 157 | 0 (0) |
| AKE | d0.2 | 5 | +30 | 1.5 | 5 | 0 / 0 / 0 | 235 | 2 (4) |
| AKE | d0.2-m | 3 | +19 | 1.9 | 3 | 0 / 0 / 0 | 157 | 0 (0) |
| ICNT | 1tick | 15 | -35 | -1.2 | 3 | 17650 / 3116 / 17638 | 39974 | 1 (2) |
| ICNT | 1tick-m | 14 | -43 | -1.4 | 2 | 17649 / 3116 / 17637 | 39907 | 0 (0) |
| ICNT | d0.2 | 17 | -42 | -1.2 | 3 | 17634 / 928 / 17620 | 37991 | 1 (2) |
| ICNT | d0.2-m | 16 | -50 | -1.4 | 2 | 17633 / 928 / 17619 | 37924 | 0 (0) |
| LIGHT | 1tick | 4 | -61 | -3.0 | 4 | 0 / 0 / 0 | 1304 | 1 (4) |
| LIGHT | 1tick-m | 1 | -15 | -3.0 | 1 | 0 / 0 / 0 | 326 | 0 (0) |
| LIGHT | d0.2 | 4 | -61 | -3.0 | 4 | 0 / 0 / 0 | 1304 | 1 (4) |
| LIGHT | d0.2-m | 1 | -15 | -3.0 | 1 | 0 / 0 / 0 | 326 | 0 (0) |

## Fills by rung (h6c as it is, month, `fills-by-rung-month.csv`) — a pointer, not a measure of messages

AIN: rungs 0–3 (mult ≤ 2 leg speeds) hold 137 of 165 fills, rungs 6–9 hold 10; BULLA 37 of 43 in rungs 0–3; Q 78 of 98 in rungs 0–3. Messages per rung were not counted: whether the deep rungs carry the flow without the fills is the next count (the causal rung rule of H6 beat h6all on 2 coins and lost on 9, so it is not a free lever).

## Trades-tab layer `wk-a9` (cell d0.2-m: the re-peg step d0.2 with one order per price)

Switched on the owner's «ну да добавляй эту проблему»: **655 fills** (entries 14.10–13.11.2026 only, 26 coins; h6c 697, d0.2 709) — no group of 2+ fills at one price in one second. Exported by `wick_trades_export.py --layers a9` from the run dir `a9-order-flow` (`wick_a9_agg.py layer ... d0.2-m`; the exporter reads the file name `per-coin-last-2-months.csv`, its content is the month, column `a9_usd`): per-coin `a9_usd` reconciled to the cent before any write (max |page − csv| = 0.000000000 $), $ to the cent 655 / 655, page sum = stored $ 655 / 655, a tape print at the exact entry and exit ms 655 / 655, the per-second centre series 655 / 655 (`centre_at_fill_equals_stored` 631 of 655, 655 / 655 inside 60 s before the fill); export 59 s. Per coin d0.2 vs d0.2-m (fills, net $, net %): `d02-vs-d02m-by-coin-month.md`.
**Published twice.** First d0.2 (709 fills, SHA 1f4c2dac7, 22:35 UTC), then d0.2-m (SHA a60e34ced, 22:40 UTC). Before each upload the live `TR_RUNS` was read from the served `trades.js` (the second time 23 entries: base … k8, wk-a9; VERSION 1f4c2dac7; `live-tr-runs-before-publish.txt`, `live-tr-runs-before-publish-2.txt`) and the app was published with every entry kept (`publish.sh --no-restart`, md5 of all 20 files = the SHA) from the deployment branch `t3/tk1125-a9-publish`: the live tree f76906a0f (the Kalman centre line of the Trades tab and wk-k8, both unlanded) + the wk-a9 registry commits; a master-based tree would have rolled the live centre line back. Afterwards the served `TR_RUNS` has 23 entries, the 22 earlier ones in the same order, and `data/runs/wk-a9`, `wk-k8` answer 200 (`#trades/wk-a9/0`). The re-export replaced `data/runs/wk-a9` (657 files = 655 trades + index + one), the tick files in `data/book` were kept (the merged fills sit on the same windows). A first export with the short coin names (`UAI` instead of `UAIUSDT`) found no tape, wrote 606 empty tick files and an empty `wk-a9`; those 606 files (the only ones without `USDT` in `data/book`) and `runs/wk-a9` were deleted and the export re-run with the full symbols. Landing: this branch carries the registry lines on master (wk-a9 after wk-k23, no wk-k8); the K8 branch adds wk-k8 on the same four lines — the conflict is the order of the two entries; `t3/tk1125-a9-publish` is a deployment branch, not for landing.

## What is not checked

- Venue semantics of an amend (queue priority is lost on a price change; the engine fills a resting order only on a trade through its level, so priority does not enter); the book 4 ms after a message; whether a cancel is counted by the venue; the limits of the venue of the live bot (the fees in the engine are Bybit's VIP 3, the data and the limits asked here are Binance's).
- Account-level peaks come from the same simulated tape and the same coins at once (35 coins with messages); real quotes would change the gate seconds.
- One month; the diag cells were chosen on six coins by messages; no null, no registered trial.

## Files

`reconcile.csv` · `messages-fills-by-coin-step-month.csv` (35 coins × 10 cells: fills, net $, capital, every message class, reasons of the cancels incl. merged-away, peaks, blanket) · `tables-month.md` / `key-coins-month.md` · `fills-vs-1tick-by-coin.csv` · `account-peaks-month.csv` · `fills-by-rung-month.csv` · `fills-duplicate-groups-month.csv` · `fills.csv.gz` (every fill of every cell, month) · `diag-step/`, `diag-grace/` (six coins, 9 cells each) · `d02-vs-d02m-by-coin-month.md` · `live-tr-runs-before-publish.txt` · `live-tr-runs-before-publish-2.txt` · `run.log`. Code: `tools/p42/tk1125/wick_a9.py`, `wick_a9_kernel.py`, `wick_a9_agg.py`, `run_wick_a9.sh`, `test_wick_a9.py`.

## Wall

Final run 148 s on 6 shards of a shared srv (706 windows × 10 cells, 38 coins; the first 5-cell run 138 s on 4 shards with the two diag runs of 2 shards each beside, 107 s and 102 s); aggregation 28 s; tests 11 s. Base: the h6 run, 232 s on 6 shards over all months for 9 settings — this run covers the month only (about 1/9 of the windows) with 10 cells, no slowdown.
