## (a) Inside our trades — forced-flow events in [anchor − 5 min, anchor − 10 s) before every stop vs trades still open at the same age

Trades (union of both lines) {'2025': 248, '2026': 368}; stops {'2025': 20, '2026': 22} (with a hard-stop trigger {'2025': 20, '2026': 22}); trades with a valid 7-day liquidation history (else print clause alone) {'2025': [242, 248], '2026': [321, 368]}.

Primary = set 2 (age + adverse excursion at the window start within ± 25 bps; stops with < 5 matched dropped); set 1 (age only) beside. One-sided p exact when Σm < 5. A positive is an association (priority), not «predicts the stop»; set 2 fixes the window start, not the path inside it.

| event | period | set | window | stops n (of) | of 100 stops N preceded | of 100 matched N | ratio | p (kind) | z | distinct days · groups | collapsed x / m | lead quartiles s · ≥ 60 s | pairs · not evaluable |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| L short-liquidation cluster of the coin | Aug–Dec 2025 | 2 | −10 s | 9 (20) | 22 | 1 | 39.43 | 0.000805 (exact) | +8.74 | 9 · 9 | 22 / 1 | 217/224/232 · 100 % (n 2) | 480 · 9 |
| L short-liquidation cluster of the coin | Aug–Dec 2025 | 2 | −60 s | 9 (20) | 22 | 1 | 39.43 | 0.000805 (exact) | +8.74 | 9 · 9 | 22 / 1 | 217/224/232 · 100 % (n 2) | 480 · 9 |
| L short-liquidation cluster of the coin | Aug–Dec 2025 | 1 | −10 s | 20 (20) | 10 | 6 | 1.65 | 0.193 (exact) | +1.75 | 20 · 20 | 10 / 6 | 217/224/232 · 100 % (n 2) | 883 · 19 |
| L short-liquidation cluster of the coin | Aug–Dec 2025 | 1 | −60 s | 20 (20) | 10 | 6 | 1.65 | 0.193 (exact) | +1.75 | 20 · 20 | 10 / 6 | 217/224/232 · 100 % (n 2) | 883 · 19 |
| L short-liquidation cluster of the coin | Jan–13 Nov 2026 | 2 | −10 s | 9 (22) | 0 | 11 | 0.00 | 1 (exact) | -1.06 | 9 · 9 | 0 / 11 | — | 420 · 11 |
| L short-liquidation cluster of the coin | Jan–13 Nov 2026 | 2 | −60 s | 9 (22) | 0 | 10 | 0.00 | 1 (exact) | -1.05 | 9 · 9 | 0 / 10 | — | 420 · 11 |
| L short-liquidation cluster of the coin | Jan–13 Nov 2026 | 1 | −10 s | 21 (22) | 5 | 3 | 1.78 | 0.437 (exact) | +0.60 | 20 · 20 | 5 / 3 | 193/193/193 · 100 % (n 1) | 959 · 11 |
| L short-liquidation cluster of the coin | Jan–13 Nov 2026 | 1 | −60 s | 21 (22) | 5 | 2 | 1.97 | 0.405 (exact) | +0.71 | 20 · 20 | 5 / 2 | 193/193/193 · 100 % (n 1) | 959 · 11 |
| S stop-hunt burst (5-s taker buy >= 3x) | Aug–Dec 2025 | 2 | −10 s | 10 (20) | 100 | 99 | 1.01 | 0.386 (normal) | +0.29 | 10 · 10 | 100 / 99 | 256/272/290 · 100 % (n 10) | 494 · 0 |
| S stop-hunt burst (5-s taker buy >= 3x) | Aug–Dec 2025 | 2 | −60 s | 10 (20) | 100 | 98 | 1.02 | 0.329 (normal) | +0.44 | 10 · 10 | 100 / 98 | 256/272/290 · 100 % (n 10) | 494 · 0 |
| S stop-hunt burst (5-s taker buy >= 3x) | Aug–Dec 2025 | 1 | −10 s | 20 (20) | 100 | 98 | 1.02 | 0.282 (normal) | +0.58 | 20 · 20 | 100 / 98 | 264/289/298 · 100 % (n 20) | 902 · 0 |
| S stop-hunt burst (5-s taker buy >= 3x) | Aug–Dec 2025 | 1 | −60 s | 20 (20) | 100 | 97 | 1.03 | 0.195 (normal) | +0.86 | 20 · 20 | 100 / 97 | 264/289/298 · 100 % (n 20) | 902 · 0 |
| S stop-hunt burst (5-s taker buy >= 3x) | Jan–13 Nov 2026 | 2 | −10 s | 10 (22) | 100 | 100 | 1.00 | nan (normal) | +nan | 10 · 10 | 100 / 100 | 278/296/299 · 100 % (n 10) | 585 · 0 |
| S stop-hunt burst (5-s taker buy >= 3x) | Jan–13 Nov 2026 | 2 | −60 s | 10 (22) | 100 | 100 | 1.00 | 0.468 (normal) | +0.08 | 10 · 10 | 100 / 100 | 278/296/299 · 100 % (n 10) | 585 · 0 |
| S stop-hunt burst (5-s taker buy >= 3x) | Jan–13 Nov 2026 | 1 | −10 s | 22 (22) | 100 | 100 | 1.00 | 0.394 (normal) | +0.27 | 21 · 21 | 100 / 100 | 278/294/299 · 100 % (n 22) | 1124 · 0 |
| S stop-hunt burst (5-s taker buy >= 3x) | Jan–13 Nov 2026 | 1 | −60 s | 22 (22) | 100 | 99 | 1.01 | 0.343 (normal) | +0.40 | 21 · 21 | 100 / 99 | 278/294/299 · 100 % (n 22) | 1124 · 0 |
| B BTC minute >= 3 sd up | Aug–Dec 2025 | 2 | −10 s | 10 (20) | 0 | 4 | 0.00 | 1 (exact) | -0.69 | 10 · 10 | 0 / 4 | — | 494 · 0 |
| B BTC minute >= 3 sd up | Aug–Dec 2025 | 2 | −60 s | 10 (20) | 0 | 4 | 0.00 | 1 (exact) | -0.67 | 10 · 10 | 0 / 4 | — | 494 · 0 |
| B BTC minute >= 3 sd up | Aug–Dec 2025 | 1 | −10 s | 20 (20) | 0 | 2 | 0.00 | 1 (exact) | -0.71 | 20 · 20 | 0 / 2 | — | 902 · 0 |
| B BTC minute >= 3 sd up | Aug–Dec 2025 | 1 | −60 s | 20 (20) | 0 | 2 | 0.00 | 1 (exact) | -0.69 | 20 · 20 | 0 / 2 | — | 902 · 0 |
| B BTC minute >= 3 sd up | Jan–13 Nov 2026 | 2 | −10 s | 10 (22) | 0 | 2 | 0.00 | 1 (exact) | -0.51 | 10 · 10 | 0 / 2 | — | 585 · 0 |
| B BTC minute >= 3 sd up | Jan–13 Nov 2026 | 2 | −60 s | 10 (22) | 0 | 2 | 0.00 | 1 (exact) | -0.50 | 10 · 10 | 0 / 2 | — | 585 · 0 |
| B BTC minute >= 3 sd up | Jan–13 Nov 2026 | 1 | −10 s | 22 (22) | 0 | 3 | 0.00 | 1 (exact) | -0.80 | 21 · 22 | 0 / 3 | — | 1124 · 0 |
| B BTC minute >= 3 sd up | Jan–13 Nov 2026 | 1 | −60 s | 22 (22) | 0 | 2 | 0.00 | 1 (exact) | -0.76 | 21 · 22 | 0 / 2 | — | 1124 · 0 |

(a) positive (set 2, p ≤ 0,025 and ratio ≥ 1,5 in both periods): none.


## (b) Market-wide pilot — long-liquidation clusters, one month (labelled pilot; raw, before costs; + = price down after the anchor)

Coins with tape 544; with ≥ 1 readable episode 544; episodes (all / readable) 91130 / 91129; max day share 6.5 % (2025-11-04); coins with a 7-day history for ≥ 1 day 543.

Market episodes (UTC minutes with ≥ 5 coins starting): 3433, holding 50944 of 91129 episodes (56 %).

- quasi-mid dropped the anchor (start): 3.6 % of 91129
- quasi-mid dropped the anchor (end): 13.5 % of 91129

Primary match: 37657 of 91129 start anchors matched (41 %) — **< 50 %: the read covers the mild 41 % only; nothing is claimed for the rest**
  - lowest third |prior 1-min move|: 17020 of 23926 matched
  - middle third: 14841 of 23926 matched
  - highest third: 5796 of 23925 matched

### all days — primary (prior return + volatility)

| t | h | coins (≥ 3 ep.) | share > 0 | sign p | Holm p (4) | median bps | per-coin 10 / 25 / 50 / 75 / 90 % | days (≥ 5 ep.) · same dir · day p | market minutes (≥ 5 coins) share > 0 | episodes | pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| start | 60 s | 369 | 68 % | 1.73e-12 | 1.73e-12 | +4.6 | -12.8 / -2.4 / +4.6 / +13.4 / +25.6 | 30 · 97 % · 5.77e-08 | 1374 · 59 % | 35247 | no |
| start | 300 s | 358 | 78 % | 2.11e-28 | 6.32e-28 | +13.8 | -14.7 / +1.9 / +13.8 / +31.7 / +54.0 | 30 · 100 % · 1.86e-09 | 1323 · 64 % | 34303 | yes |
| end | 60 s | 376 | 73 % | 3.58e-20 | 7.16e-20 | +4.4 | -8.7 / -0.6 / +4.4 / +12.9 / +25.7 | 30 · 100 % · 1.86e-09 | 1402 · 58 % | 36448 | no |
| end | 300 s | 368 | 79 % | 5.76e-31 | 2.3e-30 | +12.9 | -14.8 / +3.0 / +12.9 / +28.9 / +58.8 | 30 · 100 % · 1.86e-09 | 1368 · 62 % | 35619 | yes |

### all days — second line (volatility only)

| t | h | coins (≥ 3 ep.) | share > 0 | sign p | Holm p (4) | median bps | per-coin 10 / 25 / 50 / 75 / 90 % | days (≥ 5 ep.) · same dir · day p | market minutes (≥ 5 coins) share > 0 | episodes | pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| start | 60 s | 528 | 78 % | 5.58e-41 | 1.67e-40 | +8.4 | -3.2 / +0.9 / +8.4 / +24.7 / +58.9 | 30 · 77 % · 0.00522 | 2162 · 52 % | 58515 | yes |
| start | 300 s | 509 | 89 % | 4.62e-80 | 1.85e-79 | +19.5 | -0.8 / +6.7 / +19.5 / +37.4 / +72.1 | 30 · 90 % · 8.43e-06 | 2072 · 56 % | 55357 | yes |
| end | 60 s | 495 | 73 % | 3.08e-24 | 3.08e-24 | +3.4 | -5.6 / -0.2 / +3.4 / +12.8 / +27.6 | 30 · 87 % · 5.95e-05 | 1960 · 54 % | 52669 | no |
| end | 300 s | 488 | 79 % | 6.71e-40 | 1.34e-39 | +11.9 | -10.5 / +3.5 / +11.9 / +34.2 / +64.4 | 30 · 97 % · 5.77e-08 | 1915 · 57 % | 50872 | yes |

### all days — sensitivity: last trade price

| t | h | coins (≥ 3 ep.) | share > 0 | sign p | Holm p (4) | median bps | per-coin 10 / 25 / 50 / 75 / 90 % | days (≥ 5 ep.) · same dir · day p | market minutes (≥ 5 coins) share > 0 | episodes | pass |
|---|---|---|---|---|---|---|---|---|---|---|---|
| start | 60 s | 400 | 65 % | 2.05e-09 | 2.05e-09 | +3.3 | -12.4 / -4.5 / +3.3 / +10.8 / +22.7 | 30 · 97 % · 5.77e-08 | 1453 · 57 % | 37414 | no |
| start | 300 s | 401 | 70 % | 1.28e-15 | 2.56e-15 | +10.7 | -27.2 / -4.1 / +10.7 / +25.4 / +46.9 | 30 · 100 % · 1.86e-09 | 1450 · 62 % | 37235 | yes |
| end | 60 s | 409 | 74 % | 1.56e-23 | 6.23e-23 | +4.0 | -10.9 / -0.4 / +4.0 / +10.9 / +20.0 | 30 · 100 % · 1.86e-09 | 1486 · 59 % | 38793 | no |
| end | 300 s | 403 | 74 % | 4.74e-22 | 1.42e-21 | +10.0 | -21.2 / -0.9 / +10.0 / +24.0 / +42.2 | 30 · 100 % · 1.86e-09 | 1471 · 61 % | 38622 | yes |

### Forward clock — the anchor moved 1 s later (old regime: E ≈ T; forward data publish a print at E = T + 1.0 s median; horizons ≤ 15 s carry it) — descriptive, primary line, all days

| t | h | anchor | coins (≥ 3 ep.) | share > 0 | sign p (raw) | median bps |
|---|---|---|---|---|---|---|
| start | 5 s | detection | 389 | 59 % | 0.000797 | +0.6 |
| start | 5 s | detection + 1 s | 385 | 58 % | 0.00307 | +0.5 |
| end | 5 s | detection | 379 | 54 % | 0.15 | +0.3 |
| end | 5 s | detection + 1 s | 374 | 55 % | 0.0556 | +0.2 |
| start | 15 s | detection | 370 | 64 % | 3.9e-08 | +2.0 |
| start | 15 s | detection + 1 s | 367 | 64 % | 8.4e-08 | +1.7 |
| end | 15 s | detection | 371 | 63 % | 5.4e-07 | +1.1 |
| end | 15 s | detection + 1 s | 364 | 63 % | 1.63e-06 | +1.0 |
| start | 60 s | detection | 369 | 68 % | 1.73e-12 | +4.6 |
| start | 60 s | detection + 1 s | 364 | 69 % | 3.64e-13 | +4.6 |
| end | 60 s | detection | 376 | 73 % | 3.58e-20 | +4.4 |
| end | 60 s | detection + 1 s | 382 | 74 % | 3.46e-21 | +4.5 |
| start | 300 s | detection | 358 | 78 % | 2.11e-28 | +13.8 |
| start | 300 s | detection + 1 s | 362 | 75 % | 7.39e-23 | +14.5 |
| end | 300 s | detection | 368 | 79 % | 5.76e-31 | +12.9 |
| end | 300 s | detection + 1 s | 370 | 79 % | 1.23e-29 | +14.0 |

(b) primary: the pre-registered rule fired — start 300 s, end 300 s (a difference against the matched quiet moments, not a reaction of the price: see the decision line).


## Decision (PS-1353 §3 as amended, PS-1354 §8)

(a) не ясно — the test could not decide: the event touches 11 of 616 trades and 4 of 42 stops; ceiling ≤ 0,3 pp a month (bound 0,6) against 0,7–1,8 pp of the next rung; STOPPED (Chronicle L-900), no re-read, no price-alone control; the tables above are the record of what was run (power per cell and whole-life window in `s1b-a-life.md`); (b) не ясно — the rule fired, the difference sits in a control selected with look-ahead (`control_grid` drops a quiet moment when a liquidation print follows within 5 min, so its forward return is biased up); the raw event return is ≈ 0 on the matched mild share; no priority from (b) → **not shown at this resolution — not a closure** (one definition, 1-s bars, ≤ 1 print per second, no mark price). The result and the false-minus list (prereg-1b.md §3) go to the coordinator.

