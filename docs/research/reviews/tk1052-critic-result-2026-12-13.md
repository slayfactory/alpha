# TK-1052 result critic, 13.12.2026

Object: the run of PS-1388 (no burst in N s after the break as an EXIT), result L-959, card `kb/task/TK-1052.md` at fb9c6712b. Owner words: В-301 «остальное в целом делай прикольное» (H-394); report form В-299 «меня слабо интересуют метрики авг меня интересуют устойчивость стратегии и помесячные метрики».

**Verdict: PASS.** The labels stand: all 18 cells «not distinguishable (seen only)», H1 (N 60, q30, `xx`) «not distinguishable (sees ≥ 0,61)». Cell: **true− (seen only)** for the tape as an exit selector at a market exit. It is a label, not a closure. Two wording fixes to the card (below). Neither changes a label.

## 1. Run per PS-1388

- The arithmetic reconciles. Excess = −1,05 − (−0,95) = −0,10. Bar = p95 − p50 = −0,34 − (−0,95) = 0,61. Engine = post-hoc + refills: −1,05 + 0,17 = −0,88. Stops 42 − 15 affected = 27. Saves +17,80 on stops, costs −29,21 on wins and −5,40 on small minuses: Σ −16,81 % / 16 months = −1,05 pp. ✓
- The ladder of §12 / §17.8 is applied as written. The falsifier is the one FIX 3 left (year Δ ≤ p95). TW and the inside-price null are read in excess over their own p50, not as raw sums (T16). ✓
- Gates G0–G4 PASS. The rows were committed with sha256 before the join. G3 predicted = changed with 0 unpredicted. G3b shows no exit before D + N + 4 ms. ✓ Look-ahead is closed by the G1 planted-print tests.

## 2. Mechanism: which wins were cut, n · $ at $500

H1's affected set has 111 trades. The exit's net is −16,81 % = **−$84** over 16 months. It has three parts:
- **stops: 15.** −21,97 → −4,17, which **saves +$89**.
- **wins: 47.** +19,27 → −9,94, which **costs −$146**. The average win is +0,41 % in the base and −0,21 % at D + 60. So the wins were under water at D + 60, not in profit. Only 14 of the 47 last ≥ 10 min (Σ +4,64 %). The other **33 resolve between 60 s and 10 min (Σ ≈ +14,6 %, ≈ $73)**. These short dip-then-win trades carry the loss, not the long runners.
- **small minuses: 49.** −4,80 → −10,20, which **costs −$27**. This is the taker exit plus the spread against a base that leaves near the entry.
- **Why the tape cannot separate them.** 95 of the 111 are not in profit at D + 60 (2 × 2 table). Inside «not in profit», the exit loses about the same per trade with a burst and without one (−0,186 vs −0,176 %). The price twin TW is **worse than random** (excess −0,64). A lot under water at 60 s is, on average, still worth holding. The 1,45× stop enrichment inside low-BURST(D) is real, but it is too small to pay for that.

## 3. Deviations: does any change a label? No

- Two batches instead of one. The rows were frozen before the join, and P0 was read first, so «P0 first» is literal.
- Rows for the 626-row pool. G4 found 0 rows outside the base pool.
- The non-PGO binary affects speed only. G0 is byte-equal to the stored TK-1024 cell.
- The TW state price is a precision written at registration (§17.4).
- The 2 reruns of killed scripts were for speed, and the frozen sha files fix the input.
- None of these moves a number or a label. The non-PGO binary stays a §3 breach on record, as in TK-1044 / TK-1051.

## 4. FIX (card wording only; no label change)

1. **`kb/task/TK-1052.md`, «Next → What works»: the «worst 3-month window +0,6 vs −2,4; Q4-25» line.** Change it to say this is **one event stretch, October–November 2025** (H1 vs base +4,06 / +2,02 pp, `robust_monthly.md`). Without those two months H1 runs about −1,44 pp a month vs base. Also say that the worst-3-month line has no same-count random-exit null, while §8.7 requires one for DD / перехай-type lines. H1's DD 8,56 % sits at the null p50 of 8,58 %, and its перехай of 91 days equals the null p50 of 91. So the robustness gain is not shown beyond «exit early».
2. **Same card, «Next (4) regime split».** Rename it to «event split (Oct–Nov 2025)». The 2025 +0,52 pp is those two months. Treat it as a hypothesis found after the look (+1 to the counter if it is run), not as a regime.

Line 1 «partly no» is acceptable: money is no in all 18 cells, and the stop cut is real. A plain «no» on money with the stop line second would be cleaner, but this is optional.

## Development

- **What works and why.** The tape carries stop information: 1,45–1,55× inside low-BURST(D), and the high-BURST(D) fired-open rows hold 20–24 % stops. The exit form throws it away. A market exit at a fixed time also hits the 33 short wins that dip first.
- **(1) Price-distance stop for lots under water at D + N** (card path 1). The prior is negative (TW excess −0,64). Before the prereg, read the MAE of the 33 short wins against the 15 stops after D + N (В-293). If the short wins' MAE after D + 60 is shallower than the distance at which the stops are already lost, one X bps separates them. That is cheap: stored rows plus the probe.
- **(2) Exit only inside an event state.** Two months, Oct–Nov 2025, carry the whole positive part. Use a market-wide condition (BTC tape / move at D) as the gate, with the per-coin tape inside it. This one is found after the look, so it is counted.
- **(3) PE / `xl` limit at the entry.** It would keep the dip-then-win trades that come back to entry, which is exactly the lost $146 bucket. The PB−PM difference of 0,02 pp says the break-even stop never touched them, so the key needs to exist first.
- **(4) The 73 high-BURST(D) fired-open rows as their own exit row** (20,5 % stops), and **add-on-burst `x2`** on the fired-after-D set (Σ +9,66, 9,4 % stops). The second one is the outsider: it uses the tape for entry size, not for exit.
- **Outsiders alive:** pb_q30_n30 (the only excess > 0, +0,17), pm_q40_n120 (few trades), TW as a stop trimmer (42 → 4) under a smaller cost form, H-385 / H-386, and BT2 as an exit.
- **Forward read of H1 from D0 14.12.2026.** It is cheap logging at about 7 affected setups a month. It decides nothing before 30 setups.
