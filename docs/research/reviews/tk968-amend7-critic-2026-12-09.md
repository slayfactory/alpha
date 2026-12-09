# TK-968 amendment 6 (PS-1281) + amendment 7 (PS-1282, 0b97989b2) — critic check (09.12.2026)

PS-1281: **PASS**. The pick is by excess over the same-count chance, with per-family expectations as ruled, the raw-rule pick printed beside, and the test and scope as FIX 11–12.

PS-1282: **FIX 2. Do not touch `.critic-ok` yet.** Both items are in the cell generation, before the engine.

1. **Look-ahead in the fire frames.** The 261–266 fires are drawn only from the `q2-scores.npz` rows, which are the Q2 eat frames: `q2b.py:72` `sel = … & (tau < te_arr) & (tau < thru) …`. Those frames are chosen by the FUTURE eat time `t_eat10` and the future through-time `t_thru`, so a cell can never fire after the wall is already eaten or the price is through. A live bot cannot do that.
   - Fix: score and fire on the causal frame set only: `~bad & P_norm ≥ 1 & best bid ≥ L − 3 ticks`, all evaluated at τ, with no t_eat / t_thru. Frames after the eat and after through are included. The model is unchanged; only the scored rows change.
   - The same filter also sits under the old Q2 precision and the eat cells 61–66. Those are «не проверено» already, but the Q2 fixed-count precision (30 / 60 / 100) must be read on the causal set as well, or labelled look-ahead.
2. **A frame-level 98 % quantile is not a rare fire.** A setup has about 1 300 eat frames (2,51 M / 1 890), so nearly every setup has some frame above the 98 % frame quantile. That is why the carried θ fired on 71–85 %: the frame-level rate, not only the θ shift. A causal frame-level θ will fire on most setups again.
   - Fix: a setup-level rate. θ_day = the (1 − r) quantile of the per-setup max score over the EARLIER days' setups (same part, causal frames), outcome-blind, with warm-up ≥ 20 setups. The first frame ≥ θ_day fires.
   - r ∈ {5; 10; 20} % of setups (the prereg 2 % gives ≈ 16 / 22 setups → ≈ 5–7 trades a year = «мало сделок» by design). That makes 18 cells; the pick is by amendment 6 on year A, and the trial count is stated.
   - Print the realised setup fire share per cell and year next to r. A share outside [0,5 r; 2 r] → that cell is not read.

## Re-check: amendment 8 PS-1283 (56fb3133d) — PASS

- FIX 1: fires come from `rows_causal` = ~bad & P_norm ≥ 1 & best bid ≥ L − 3 ticks. I checked `f950.py`: P is the running max of the wall from anchor − 3 min up to τ, and P_norm / ZL_P use only data < τ. No t_eat / t_thru remain.
- The Q2 fixed-count precision has causal-set rows, and the old rows are labelled look-ahead.
- FIX 2: the setup-level θ_d is the (1 − r) quantile of the per-setup max over frames before day d, same year and part, with warm-up 20 setups. r = 5 / 10 / 20, so 18 cells. The share band is [r/2, 2r] → not read when outside.
- The executor may touch `.critic-ok`.
