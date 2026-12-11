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


## Decision (PS-1353 §3 as amended, PS-1354 §8)

(a) undetermined (no power in either direction) — recall ceilings, power per cell and the whole-life window in `s1b-a-life.md` (s1b_life.py), coverage in the attack file; S is not an event as defined; (b) not run → **no verdict until both parts have run** (one definition, 1-s bars, ≤ 1 print per second, no mark price). The result and the false-minus list (prereg-1b.md §3) go to the coordinator.

