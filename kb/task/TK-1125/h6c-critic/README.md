# TK-1125 h6c — MFE / MAE of every fill, per coin (turbo-critic, 18.12.2026)

Owner words: «Мпп мпу и все все если есть с графиками то отдавай».
Reading and hypotheses: `docs/research/reviews/tk1125-turbo-critic-2026-12-18-h6c.md` §6. Seen data, a description, per coin only, no pooled figure.

- **h6c** = leg-speed rung depth, the coin's own floor, no rung rule: every setting-13 fill of `../data/wick-only/h6-leg-depth/h6-fills.csv.gz` (3 907 fills, 88 coins; reconciled 3 907 / 3 907, max |Δnet| 0.0 bps).
- **MFE («МПП») / MAE («МПУ»)**: the best / worst price for the position among the tape prints from 4 ms after the fill to the exit print, in % of the entry price, before fees; `t_mfe_s`, `t_mae_s` = seconds from the fill to each; `hold_s` = fill to exit. 1 % = 5 $ on a 500 $ position.
- `fills-mfe-mae.csv` — one row per fill: coin, period (`month` 14.10–13.11.2026, `month_before` 14.09–13.10, `older`), episode (entries of a coin more than 30 min apart), side, entry mode, rung multiple, entry / exit time (UTC) and price, `net_pct` / `net_usd` (after fees), `gross_pct`, `mfe_pct`, `mae_pct`, `giveback_pct` = MFE − gross result, the three times.
- `per-coin-summary.csv` — per coin over its chart period: fills, plus fills / losers, net, the sum of the best prices, money given back (plus fills / losers), losers that had been ≥ 0.5 % in profit, MAE of plus fills (p50 / p90 / max) and of losers, times, max drawdown, what-if stops (same fills, a taker at the stop, **no re-fill**: a kind bound).
- `<COIN>.png` — 18 coins with ≥ 15 fills (month 14.10–13.11; the two months 14.09–13.11 for BR, AKE, LYN, ONE, UB, BTR, HEMI): MFE against the final result (below the dashed line = given back), MAE of plus fills against losers (where a stop would sit), equity fill by fill with the episode starts, drawdown.
- Scripts (run on srv `/data/tk1125/critic-h6c/`, `/data/tk592/venv/bin/python`): `probe3.py` (tape pass, 255 s on 5 processes), `charts.py` (tables and charts), `take.py` (the take-at-leg-speed what-if).
