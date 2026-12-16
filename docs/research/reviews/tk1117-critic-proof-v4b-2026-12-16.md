# TK-1117 — critic on proof v4b (day-wide lean, intra-day ICC of ref_net), 16.12.2026

Read: card `kb/task/TK-1117.md` § «Proof v4b», `kb/task/TK-1117/proof-v4b/v4b-stats.txt`, `plant-log/ref_dump.jsonl`, `tools/p42/tk1115/family_calib.sh` (branch `t3/tk1117-day-wide-null-proof-v4b` @ cb60362e9); my previous record `tk1117-critic-proof-v4-2026-12-16.md`; the verifier's notes from the brief. Owner words of the brief: «у меня зачем спрашивать. у критика спроси. даже обычный ответит.»

Verdict: PASS with two text FIXes (not blocking the landing). The v4 day-wide lean is closed at its v4 size, not merely «not repeated»; a lean up to about +9 % of T stays inside the CI. The «no same-day link» sentence holds only for different coins: the clustering of the net is a coin-day episode cluster, and the card names it wrong.

## (1) Closed or only not repeated?

- Power of 60 features (расчёт from the stats file): the SE of the new-60 real-T mean is 0.07. Had the v4 lean (+0.18) been a property of day-wide noise, the new 60 would sit at +2.6 SE in expectation; they sit at −0.4 SE. The gap to the v4 size is (0.18 + 0.03) / 0.07 = 3.0 SE (one-sided p ≈ 0.001). So the +0.18 lean is rejected, not just missing.
- What stays open: a lean ≤ +0.11 (new 60, upper CI) or ≤ +0.15 (all 90, upper CI) on T 1.72, i.e. up to 6–9 %; mean p 0.470 over 90 (+1.0 SE under 0.5). The measured level ratio x 1.02 (CI 0.96–1.09) is the number to carry, not «closed».
- Seed independence: the 90 features have distinct seeds and code hashes (null T pairwise corr −0.0000); the first 30 at +1.7 SE was the largest of four noise types looked at in v4 — the expected size of the max of four.
- Two axes: the v4 lean reading was a false+ of the calibration check (the first 30 carry the whole 90-feature excess: 30 × 0.18 = +5.4 against 60 × −0.03 = −1.8, i.e. 150 % of the net excess +3.6); the null for day-wide noise sits in true− with a residual band up to +9 %.

## (2) Does ICC by day +0.203 contradict «no same-day link»?

Recomputed from `ref_dump.jsonl` (my script, scratchpad; 1080 unique (coin, signal ms) rows after dropping repeats of the same signal across overlapping windows; the net of a repeated signal never differs) — измерено:

| clusters | ICC (unique rows) |
|---|---|
| UTC day | +0.203 (verifier's number reproduced) |
| coin | +0.173 (reproduced) |
| (coin, UTC day) | **+0.712** |
| UTC day over the 601 (coin, day) means | −0.030 |

Pair split (mean product of standardised nets): same day + same coin 1131 pairs +0.60 (SE 0.06); same day, different coins 1735 pairs −0.08 (SE 0.02); same coin, different days 2300 pairs −0.03 (SE 0.02).

Reading: all of the clustering is inside one coin on one day (one breakout episode giving several signals with almost the same outcome). Different coins on one day: no positive link (slightly negative). One coin on different days: none. So:
- The executor's «cross-coin same-day link not visible» is right (−0.006 one-signal-per-coin-day; −0.030 on coin-day means).
- The literal «no same-day link» is wrong: a day-wide feature masks whole days and carries the coin-day clusters with it, so the clustering it faces is ICC +0.20 by day (design effect ≈ 2.5). The card's «coin (contrast) +0.252» is not a coin effect: it is the same coin-day episode cluster (different-day pairs of a coin are −0.03).
- The executor's point (3) stands and is the strong part: the model says a day mask widens the mean-net z x 1.8, the lane measured x 1.02 / x 0.99 over 90 features; the lane's T does not pass the net's clustering the way a mean of the net would (why: not read in the engine code, догадка). Coin-day noise was already calibrated in v3 (57 features), which is the cluster that actually carries ICC 0.71.

## (3) What this changes for the screening rule (families ≤ 5 + held-back)

- The per-feature null needs no day-cluster variant: the measured level and spread for day-wide noise are x 1.02 / x 0.99; the cluster-null variant I suggested in v4 is not needed now (kept as an outsider, see Development).
- Family false rate at K = 5, pooled over all noise types (расчёт: v4 pooled 6 of 402 above c_5 plus 1 of the new 60): 7 of 462 against 4.7 expected (Poisson P(≥ 7) ≈ 0.20); per feature 1.52 % (CI 0.61–3.1 %) → family rate 7.4 % (CI 3.0–14.6 %) against nominal 5 %. The ≤ 5 rule stays; the upper end 15 % is why the held-back stage stays mandatory.
- New: the held-back split must be by whole UTC days (at least whole coin-days), and the held-back windows must share no signal with the shown windows. The 12 shown windows overlap (185 repeated signals, 1265 → 1080), and inside a coin-day the outcomes correlate at 0.71; a split by signal or by overlapping window leaks the episode into both stages.
- Power wording in my v4 record («4× rows for 2× z») should read «4× coin-day episodes»: 1080 unique signals sit in 601 coin-day clusters; signals added inside an episode add almost nothing.

## (4) Next cheapest check

1. Free, text only (no run): the FIXes below.
2. Minutes, tool: the seed overlap of `family_calib.sh` — with SEED_SHIFT coin family f + 2 gets day family f's seeds (6000 + (f+2)·1000 = 8000 + f·1000). Not harmful to v4b (no coin call; values are mix(seed) + mix(key), and a coin key crc32(sym) equals a day number with probability ≈ 2e-5; draw streams are keyed by code hash), but the guard comment claims the ranges are apart. Give coin and day separate shifts (e.g. day + 500) or refuse coin with a shift already used by day.
3. Before a real screen only (from v4, item 3, now sharper): the two-stage planted run with the held-back split by whole UTC days, corr 0.10 / 0.20, 10 seeds — it sets K and the held-back share. No further null run is needed.

## FIX

- `kb/task/TK-1117.md:234–236` and `kb/task/TK-1117/proof-v4b/v4b-stats.txt:2,4` → add the unique-row ICCs (day +0.203, coin +0.173, coin-day +0.712) and relabel «coin (contrast)» as the coin-day episode cluster (same coin, different days −0.03).
- `kb/task/TK-1117.md:240` reading (2) → «no cross-coin same-day link; the day ICC is the coin-day episode cluster»; reading (1) → «the v4 size +0.18 is rejected at 3.0 SE; up to +9 % not excluded».
- `tools/p42/tk1115/family_calib.sh:34,38` → separate coin / day seed ranges under SEED_SHIFT (or correct the comment).

## Lines

Scope vs owner words: the brief asks the critic for the reading instead of the owner; the run is the one my v4 record named (ICC first, then 60 day-wide features), nothing extra beyond the `ref_dump` job, which the ICC needs.
Speed first: 61 runs in 1290 s wall, 6.6 s per run of own work against the 9.5 s base (модель); the wall at 2.07 x base is the TK-1115 timing units holding the engine lock, named by the executor; my own recomputation ran locally in seconds on the committed dump.
False positive: the v4 lean was carried 150 % by the first 30 seeds (+5.4 of a net +3.6 excess over 90); of the 2 day-wide features above c_5, 1 in the first 30 and 1 in the new 60 (expected 0.31 and 0.61).
False negative: the dropped mechanism (market-wide day link) is correctly dropped (−0.03 on coin-day means); the reading missed the coin-day episode cluster (ICC 0.71), which is the stronger structure and matters for the held-back split, not for the null.

## Development

What works and why: the lane's per-feature null holds under every clustered noise form tried (iid, coin-day, coin-wide, day-wide; level x 1.00–1.02 on 90 day-wide), because the lane's T apparently does not inherit the net's clustering; the max-T family step over shared draws keeps null pairwise corr ≈ 0. What to try next: (a) the two-stage planted run with a day-wise held-back split — the only measurement left before a real screen; (b) as an outsider, keep the day-cluster null idea for a feature that is itself built from episodes (e.g. per-coin-day aggregates), where the clustering would be in the feature and the net together; (c) a feature screen counted in coin-day episodes rather than signals, to read power honestly; (d) read the engine's statistic once to turn the «does not pass clustering» догадка into a stated mechanism.
