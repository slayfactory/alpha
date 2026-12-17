# TK-1125 wick-only v3 — the entry trigger (arm the rungs when the coin's move starts, pull when it fades)

Executor, 17.12.2026. Seen data 12.12.2025 – 13.11.2026, a description, NOT a registered trial. Code: `tools/p42/tk1125/wick_trigger.py` (+ `wick_trigger_agg.py`, `test_wick_trigger.py`, `run_wick_trigger.sh`); started from `t3/tk1125-wick-only-live-target` @ 39b28f80a, critic record `docs/research/reviews/tk1125-critic-2026-12-17-wick-v2.md`.

Owner words: «… строить там калман и что то типа границ/крокодила/стандартных отклонений … будут разбросаны лимитки лимитки следуют за ценой. задержка 4 мс … важно адаптироваться к ним в моменте на монете свои рисунки».

## Thesis and reading

Thesis (before the run): arming the ladder only at the moment a burst starts (the coin's own jump against its prior 30 min), instead of the always-on v2 gate, gives more coins above the shuffle p95 per coin than v2.

**Reading (measured): the thesis is NOT met, and the trigger adds nothing over the always-armed ladder.** Direction, not a closure: the idea is kept alive only as a cheaper way to be present, not as an edge.

| bar (per coin, 69 coins with a v3 fill; v2 gate 66; control 71) | v3 headline | v2 gate headline |
|---|---|---|
| coins up / down | 52 / 17 | 51 / 15 (control A always armed: 53 / 18) |
| above the **timing** shuffle p95 (own filled draws) | **29 of 69** (below p5: 1) | **32 of 66** (below p5: 3) |
| above the **family** shuffle p95 (v2's null) | **5 of 69** | **9 of 66** |
| last two months, above timing p95 | 7 of 26 | 7 of 25 |
| last two months, above family p95 | 0 of 26 | 2 of 25 |
| last two months, up / down | 18 / 8 | 18 / 7 (control 19 / 7) |

On the same episodes, per coin (above / below / equal; exact two-sided sign test over the coins that differ):

| comparison | 12.12.2025–13.11.2026 | last two months |
|---|---|---|
| v3 vs v2 gate head, union of episodes | 24 / 26 / 19, p 0.89 | 11 / 7 / 8, p 0.48 |
| v3 vs always-armed control A | 13 / 22 / 34, p 0.18 | 6 / 3 / 17, p 0.51 |
| v3 vs the base's deep fills (≥ 38 σ) | 28 / 41 / 0, p 0.15 | 11 / 15 / 0, p 0.56 |
| (v2 gate head vs the base's deep fills, v2's episodes) | 25 / 41 / 0, p 0.064 | 11 / 14 / 0, p 0.69 |

Count-of-coins nulls (1 000 draws; a coin joins a draw only when that draw filled): coins up, v3 52 against family null 46 / 48 / 52 (p5 / p50 / p95; 53 draws of 1 000 reach 52) and timing null 26 / 32 / 37 (0 of 1 000); v2 51 against family 40 / 44 / 47 (0) and timing 18 / 23 / 29 (0). Coins above their own base: v3 13, v2 13, control 12; family null 10 / 12 / 13 (240 draws reach 13) and 9 / 11 / 13 (55), timing null 4 / 6 / 9 and 3 / 5 / 7 (0 of 1 000 each).

### Why (my mechanism, two theses)

1. **The deep rungs already select the burst by price.** A buy limit 40–80 σ below the live centre fills only when the price falls that far, which happens inside a burst. Always armed keeps 100 % of the selector seconds and 1 071 fills; the v3 trigger is armed 13 % of the selector seconds (median over windows; v2 gate 2.6 %; q95 range 32 %, speed 16 % / 33 %) and keeps 946 fills (88 %). The fills it removes are not junk: 214 control fills missing from v3 earn 2.80 $ a fill and +599 $ in total (positive on 30 of 41 coins), against 5.29 $ a fill for the 857 fills both rows take; v3 adds 89 fills of its own (−1.19 $ a fill, −106 $) through rung occupancy. The same pattern as the v2 gate (381 control fills removed, +626 $).
2. **The shuffle shows a burst link, not an added edge.** Rolling the armed state to random seconds (same armed share, same stretch lengths) drops the up count from 52 to a median 32 (v3) and from 51 to 23 (v2): arming at bursts beats arming at random times for both. But the always-armed ladder is up on 53 of 71 coins with no trigger at all, so this test cannot separate a trigger from the depth. The bar that can — per coin against the control on the same episodes — shows v3 below it on 22 of 35 differing coins (p 0.18) and equal on 34.

### What part works

- Fewer resting orders with nearly the same fills: 13 % armed time, 88 % of the control's fills (measured). Operational value (fewer live orders) is a guess, not measured here.
- The family property stays: 52 of 69 coins up, 18 of 26 in the last two months (the control is 53 of 71 and 19 of 26, so this is the ladder's, not the trigger's).
- Burst-linked arming beats random arming on the up count (52 vs null p95 37) — the link exists, the trigger just does not improve on being always armed.

### The caveat that changes the decision

Both the timing null and the family null measure the headline against *its own family or against random timing*, not against the always-armed row; the control cannot be shuffled (nothing to roll). Do not read «29 of 69 above the timing p95» as evidence for the trigger: v2's gate gives 32 of 66 on the same null and the control beats both on fills and, on the coins where they differ, on money (13 above / 22 below).

## The 8 trigger rows (counts only; the headline was fixed before the run: ladder A, 1-s range, q99)

Statistic ∈ {1-s range of the prints, tape speed = prints in the last 1 s} × q ∈ {0.99, 0.95} × ladder {A 40 / 55 / 80 σ, B 55 / 80 σ}. Arm: the statistic of the last 1 s is above the q-quantile of the same statistic over the coin's own prior 1 800 s and above a floor (2 ticks, 3 prints); pull: the 10-s statistic is at or below its own median of the prior 1 800 s and the second is no jump. Everything is read before the second starts; the kernel adds the 4 ms (an order decided in second s rests from u_s + 4 ms; test `test_kernel_trades_only_in_armed_seconds_with_the_4_ms`). The exit is v2's rule a (the live centre, no time-out). No threshold was fitted on money. Eight trials, the headline picked in advance; `settings-all.csv` lists all 19 rows.

| ladder A row | coins with fills | up / down | fills | vs always-armed A, on its episodes: above / below | vs the base's ≥ 38 σ fills: above / below |
|---|---|---|---|---|---|
| range q99 (headline) | 69 | 52 / 17 | 946 | 13 / 22 | 28 / 41 |
| range q95 | 69 | 52 / 17 | 978 | 9 / 18 | 29 / 40 |
| speed q99 | 70 | 53 / 17 | 950 | 8 / 24 | 29 / 41 |
| speed q95 | 70 | 53 / 17 | 986 | 9 / 19 | 29 / 41 |

Ladder B rows (55 / 80 σ): 58–59 coins, 44–45 up; against the always-armed B: 12 / 9, 7 / 8, 9 / 10, 10 / 6 above / below (no sign either way). The v2 gate rows rerun inside the same code: 44–51 of 59–66 coins up.

## Checks

- Base setting reproduces the stored 8 533 fills: matched 8 533, max |Δ net| 0 bps, max |Δ exit time| 0 ms (`reconcile.csv`). The ten v2 rows (2 controls, 8 gates) reproduce the stored v2 fills: same fills, max |Δ net| 2e-13 bps, 0 ms (`reconcile-v2-rows.csv`). So the v2 numbers above are the same machinery, not a re-implementation.
- 12 tests pass on srv (`test_wick_trigger.py`): the v2 rows are v2's unchanged; the 1-s / 10-s statistics see only prints before the second; the coin's quantile uses `x[s-1800 .. s-1]` and nothing of second s or later; arm / pull on a hand-made range burst and a speed burst (armed seconds 3001–3010, pulled 3011); NO look-ahead of the whole trigger (the future of a random tape is replaced, every state up to that second is unchanged, for all four statistics); the timing shuffle keeps the armed count and stretches; a draw counts only when it fills.
- The base's deep rungs and the live rows use the same σ: both rows place the rung at `centre − side × d × gs[s]` (`wick_kernel.py`, `machines3`), so «base fills ≥ 38 σ against a 40 σ rung» is one unit (open item of the v2 critic, checked here by code).
- Null rule (verifier of v2: an empty draw counted as a beat, about 1.55 coins a draw): here a draw counts only when it fills. Per-coin quantiles are over the filled draws (timing draws that filled: 65 % for v3, 52 % for v2; family draws 93 % and 87 %); the coin-count nulls add a coin to a draw only if that coin's draw filled. Quantiles over filled draws are conditional on a fill — this is the stricter bar for «above p95». `wick_only_agg.py` was not touched.

## Not checked / limits

- Only exit rule a (no time-out) was crossed with the trigger; the b / c exits are not.
- The windows are v2's (windows the base traded, the frozen variant per window); coins that the base stood aside on are not in. Episodes are v2's chains of catalogue wicks (24 h).
- One fade rule (10-s statistic back to its own median) and one history length (1 800 s); no sensitivity run on either. The q95 rows are armed 32 % of the time, so the grid does span a looser gate.
- The timing shuffle rolls the armed state only over the selector seconds of a window (armed share kept, link to the burst cut); a stretch crossing a gap of the selector is cut at the roll's seam. It was run for the two head rows only (v3 headline, v2 headline), not for the other trigger rows.
- The ladder's exits wait at the live centre without a clock; the loss tail (rungs of one episode filled together) is in `per-coin.csv` as `*_worst_episode`; it was not changed by the trigger (worst fill −171 / −170 / −170 $ in the control, the v2 head and v3).
- Pooled dollars (context only, not a result): control A 5 131 $, v3 headline 4 425 $, v2 head 4 331 $, v3 range q95 4 513 $, speed q95 4 524 $, base 16 766 $ (≈ 10× the fills).

## What to try next

1. (guess) Test the trigger where it can matter: at the position, not at the order — the rungs stay always armed, the trigger decides whether a fill is kept (a taker exit at once when the burst has not started within the coin's own first seconds). Count it against the always-armed row on the same episodes (the bar that can answer).
2. The two sibling levers (trigger at the touch, rungs from the current burst) compare against the same always-armed control; this table of 19 rows is their reference (`settings-all.csv`).
3. Run the fade-rule and history-length sensitivity (e.g. 600 s / 3 600 s, fade at p25 / p75) on the q99 row only if a later row beats the control on the same episodes; with the control ahead on 22 of 35 differing coins this run does not justify a sweep.

## Files

`per-coin.csv`, `per-coin-last-2-months.csv` (one row per coin: v3 / v2 / control fills and $, the same-episode comparisons, both nulls with the share of draws that filled); `counts-head-rows-*.csv`, `counts-vs-others-*.csv`, `settings-*.csv` (counts per row), `armed-share.csv`, `reconcile*.csv`, `fills.csv.gz` (19 813 fills, 19 settings), `windows.csv.gz`, `wick-trigger-report.md` (the same tables rendered, per-coin table), `run.log`. Wall: run 2 919 s on srv (niced, shared with sibling jobs; the 2 × 1 000 shuffle draws over 5 713 windows are 20 755 core-seconds), agg 6 s.

Reproduce: `STAGE=all CODE=/data/tk1125/code-wo3 OUT=/data/tk1125/wick-only-v3 bash tools/p42/tk1125/run_wick_trigger.sh` (needs `frozen.npz` of the v2 run).
