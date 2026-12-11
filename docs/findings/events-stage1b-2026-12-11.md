# TK-985 stage 1b — market-wide liquidation clusters on 544 coins, November 2025 (pilot): не ясно

11.12.2026. Protocol PS-1353 + amendment 1 PS-1354 (+ critic notes of rounds 15–22), written before the run; code `tools/p42/tk985/s1b.py` (`b`, `read`), descriptive scripts after the read: `s1b_per100.py`, `s1b_raw.py`. Tables: [data/s1b.md](../../kb/task/TK-985/data/s1b.md) (prereg tables), [data/s1b-raw.md](../../kb/task/TK-985/data/s1b-raw.md) (raw return of all readable episodes, no control), [data/s1b-per100.md](../../kb/task/TK-985/data/s1b-per100.md) («of 100 events», slices; all share one control).

## 1. Result

**(b) = не ясно — the quiet control was selected with look-ahead; the raw price after a cluster ≈ 0; no priority is claimed from (b).**

- The pre-registered rule fired: 5 min after the start / the end of a long-liquidation cluster the price is lower than at the coin's matched quiet moments — 78 % of 358 / 79 % of 368 coins, per-coin median +13,8 / +12,9 bps, Holm p ≤ 6e-28, 30 of 30 days; 60 s fails the 5-bps floor. This is a difference against a control, not a reaction of the price.
- The control is biased. `control_grid` drops a quiet moment when a liquidation print comes in the NEXT 5 min or an episode starts in the next 30 min (PS-1354 text, critic round-16 note «no print within ± 5 min»): every fall that continues far enough to liquidate is censored out, so the control's 5-min return is biased up (+15…+18 bps; it grows with liquidation frequency: the 10 % of coins with the most episodes 98 % positive, the rest 75–76 %). A second mechanism: prior and forward returns share the price at the anchor, and quiet-moment quasi-mid noise reverts. A causal control (exclusion backward only, forward return from anchor + 5 s) is a run that only the coordinator orders.
- **The raw return of the event, no control** (all 91 129 readable episodes, description): at 5 min mean +2,7 (start) / +0,8 (end) bps, median −2,9 / −1,6; of 100 events 43–44 fall more than 6,3 bps and 47–48 rise more than 6,3 bps. The matched mild 41 % gives the same (mean +0,4…+0,9 bps).

## 2. Raw price path after a cluster by flush size (stored rows, no control, no re-match; + = price down)

Size of a flush = the prior 5-min move (known at the anchor). Mean / median bps at 5 min (episodes):

| prior 5-min move | after the START anchor | after the END anchor |
|---|---|---|
| ≤ −300 bps (3 069 / 3 507 episodes at 5 min) | −3,2 / −27,1 | −6,7 / −21,2 |
| −300 … −150 | −0,7 / −10,9 (9 673) | +2,0 / −7,2 (9 002) |
| −150 … −75 | +0,2 / −6,5 (16 976) | +0,4 / −3,9 (15 116) |
| −75 … 0 | +0,1 / −1,9 (25 461) | +1,1 / −0,0 (25 566) |
| price rose into the cluster | +2,7 / +5,1 (8 209) | −2,2 / +4,1 (8 740) |

The bigger the flush, the more the price BOUNCES afterwards (median −21…−27 bps at 5 min, i.e. up), not continues: a long-liquidation cluster does not push a short's price further down on any size class at 5 min. The duration of the episode (31–600 s: +62…+294 bps at 5 min after a start anchor) is look-ahead for a start rule — a long episode is a price that keeps falling while the prints come; only the end-anchored half is usable. Resumption (a new long-liquidation print of the coin after the end anchor): 6 / 15 / 25 / 38 / 53 / 72 of 100 within 5 / 15 / 30 / 60 / 120 / 300 s — the «end» is false in 38 of 100 within a minute. Flush size by print count is not available: the start anchor holds exactly 3 prints by construction, the total is not stored.

## 3. Of 100 events beside the matched base (descriptive, one control)

Of 100 events 47–49 fall after 5 min; the matched means fall in 27–30 of 100 — the 17–22 points are the control's bias above, not a separate finding. Mean effect +16…+19 bps against the control, median +10,5; of 100 events 53 beat their matched mean by more than 6,3 bps. All slices (market minutes 59–64 %, coin class, week of the month, prior move) share the same control; they do not check it.

## 4. What one month and one definition can and cannot say

- Can: for 544 coins in 11.2025 and this definition, the price 5 min after a long-liquidation cluster is, on average, where it was at the anchor (|mean| < 3 bps, no continuation, a bounce of the big flushes); resumption of the prints after a quiet 30 s is common (38 of 100 within 1 min).
- Cannot: say that a cluster pushes the price (not in these data), that a short held through a cluster gains, that the control difference measures a reaction; anything about any other month (11.2025 was a falling month; the 10.10.2025 cascade is outside); the detection delay below 1–2 s; size, queue or order-book effects (no book).
- The unmatched 59 % of the start anchors (the larger flushes: highest third of prior moves 5 796 of 23 925 matched) are covered by the raw table of § 2, not by the control.

## 5. Reading by the four cells (В-264)

Claim = «the reaction to a long-liquidation cluster differs from quiet moments». The rule fired but the control is look-ahead-selected: the cell is not decided («не ясно»), not a true+. What survives without the control: raw ≈ 0 after any cluster, a bounce after the big ones. What is untested: the causal control (backward exclusion, forward return from anchor + 5 s), other months, the book. Stage 1b (a): STOPPED «не ясно» (L-900).

## 6. Vessels row (В-276) — long-liquidation clusters inside the life of our 616 short trades, exit at the cluster end

Table: [data/s1b-vessels.md](../../kb/task/TK-985/data/s1b-vessels.md) (`s1b_vessels.py`, 3 tests; stored trades rebuilt with the long-side series, engine counterfactual `ev_cf` E8 at the end of the cluster).

| field | content |
|---|---|
| vessel | wins (keep the open profit at the cluster end); the 4 stops and 11 small minuses are touched too |
| reason | liquidated longs must sell at any price → the fuel in a short's direction; when the forced flow ends the move may end |
| touched | 78 of 616 trades have a cluster STARTING in their life (61 wins · 13 small · 4 stops; 13 % of trades, 78 % of them wins against 54 % of all trades — long trades see more clusters); 75 have its END inside the life (60 · 11 · 4); 2025 38, 2026 to 13.04 16, from 14.04 21 |
| false end | after 43 of 100 cluster ends inside a trade a new long-liquidation print follows within 60 s, after 50 of 100 within 120 s |
| exit at the cluster end, always fires (engine result, no slip) | stops +4,00 % of the deposit over 4 trades (+0,26 pp a month); small −0,44 % (11); wins −14,54 % (60: 26 gain +8,23, 34 lose); net −10,99 % over 15,4 months = **−0,71 pp a month** (K0N + e), −0,42 (K5N + e); with a 1-bp slip floor −0,76 / −0,46 |
| ceiling (a rule that never errs: fires only where Δ > 0) | 36 of 75 trades, +12,79 % = **+0,83 pp a month** (K0N + e), +0,73 (K5N + e); 2025 +1,54 / +1,50, 2026 to 13.04 +0,44 / +0,35, from 14.04 +0,51 / +0,37 |
| rung (В-271) | 0,7–1,8 pp a month: the perfect-foresight ceiling sits at the bottom edge; the rule as defined is negative in every part except K5N 2025 (+0,16) |
| data | the liquidation stream (sees the object); price path from the tick store; fills from the engine order log |

Reading: the cluster end touches 13 % of trades and mostly wins; cutting a win at the end gives up more than the 4 stops save (+4,00 % against −14,54 %). The ceiling needs knowing which of the 75 trades to cut — the same knowledge the stop / win split needs. Not a verdict on the event idea: a description of the row for the coordinator's decision on a causal-control run.
