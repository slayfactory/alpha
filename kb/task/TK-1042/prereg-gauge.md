# TK-1042 — PREREGISTRATION: the follow-through-SIZE gauge on the return exit (rt loosening) plus A8, one read on the first new days

Registered in the Chronicle BEFORE any new day exists and before any computation of the gauge on any data (seen or unseen). Origin: the result critic's record `docs/research/reviews/tk1042-critic-result-2026-12-13.md` (PASS, SHA a75fa6a7d), §4 (a) and Development item 2: the rt-loosening line rests as a search until new days; what does not rest is this registration.

**Owner words (verbatim):** «меня интересуют устойчивость стратегии и помесячные метрики» (В-299). VESSELS row: long profit up, small minuses down; here the question is persistence of the lever, which his stability words ask.

## 1. Thesis and why a gauge

A8 (`rf 0.5 rk 0`, the return exit moved from 0.2 % to 0.5 %, no after-take) paid +2.98 pp a month on the seen 16 windows and −4.79 pp over the 27 used-up days (14.11–10.12.2026). R0b (TK-1042, seen rows): in 2026-09 / 10 / 11 the runner SHARE of A8 did not fall (50 / 28.6 / 50 % against break-even 27 %); the payoff per runner fell (+0.28 / +0.49 / +0.57 against +0.73) and the cost per deeper rt exit rose (−0.43 / −0.28 / −0.45 against −0.27). Thesis H-S: **a gauge of the SIZE of the follow-through (net per touched setup, which reads size and share together), lagged and causal, switches the loosened exit off before a bad stretch costs more than the switching costs.** A share-only gauge would not have switched off in September; this is the reason the gauge is net-based.

## 2. Window of the read («new days»), single use

- New days = entries with signal time at or after 00:00 UTC of D0, the first full UTC day after the collectors restart (the data end at 10.12.2026; the owner decides the restart). The 16 windows of PS-1378 and the 27 used-up days are NOT part of the read; they are only the warm-up history of the gauge (§4).
- **Stop condition of the one read:** ≥ 40 calendar days of new entries AND ≥ 60 touched A8 L1 setups (stage-1 rate 24–32 a month, so ≈ 9–10 weeks expected). The reader prints nothing of the read before the stop condition. An interim look is allowed only as a Chronicle amendment with its date and counts as a look in the reading.
- Cells for the same new days may be added by an amendment BEFORE the first new row exists; each added cell is a trial. After D0 data exist, no cell is added for this read.

## 3. Cells

| cell | definition | line | trial? |
|---|---|---|---|
| A8 L1, A8 L2 | the stage-1 cells `rf 0.5 rk 0` on `x_e25_cn` / `cn_s6p0_m2`, same keys, same engine, read on new days against the control of the line | L1 / L2 | re-read of counted cells on new data; not a new trial |
| G1 L1, G1 L2 | reader-level composite: the A8 trade of a setup if the gauge is ON at its entry time, the control trade if OFF (§4) | L1 / L2 | **2 new trials: counter 56 → 58** |

Controls: the stage-1 controls of the two lines, run on the new days by the same binary. Knock-on (slot and cooldown effects of a changed exit time) is not modelled in the composite; in stage 2 the knock-on of the window cells was small (+0.07 pp a month for D03, `kb/task/TK-1042/data/slot-s2.md`). The composite is a model, labelled «model, reader-level». An engine key (the gauge in the decision path with a shadow price of the base return exit) is a code task, not built here; its cell would be a new trial under its own registration.

## 4. The gauge, fixed now

- **Touched setup** (same definition as TK-1042): the control trade exits by `rt` and the A8 trade of the same setup differs (exit type or pnl). Per touched setup i: `net_i = pnl_A8,i − pnl_control,i` (% of the deposit, `pnl/25` as in `tools/p42/tk1024/lib.py`), known at the A8 exit time. The control pnl is the base return exit at the moment the base rule fires, so it is live-computable as a shadow price.
- **Gauge at the entry time t of a setup j:** `g(t)` = mean of `net_i` over the last **N = 30** touched setups of the same line whose A8 exit time is strictly before t. ON (use the A8 exit) iff `g(t) > 0`; OFF (use the control exit) iff `g(t) ≤ 0`. Equivalent form: ON iff share × payoff per runner > (1 − share) × |cost per deeper rt exit| over those 30 setups, so it is above break-even in size and share together.
- **Warm-up:** the last 30 touched setups before D0 from the stored stage-1 rows (the 16 windows and the 27 used-up days). If fewer than 30 exist at some t, the gauge is ON.
- N = 30 is fixed a priori as about one month of touched setups (24–32 a month in stage 1); it was NOT tuned on any run, and the gauge was not computed on any data before this registration. N = 15 and N = 60 are printed as a description with no label and no trial status.
- Hard assertions of the reader: every history trade has exit time < t; the history has 30 setups or the ON default is printed; min entry day of the read ≥ D0; no row of the 16 windows or the 27 used-up days is in the read.

## 5. Measures (В-299 form, deposit $500, no leverage, position = deposit, fee Bybit VIP 3 maker 1.4 / taker 3.5 bps, delay 4 ms)

Headline: the table by 28-day block and by calendar month (partial months marked) of P&L % and Δ vs the control, then the robustness block (months ≥ 0, worst block, перехай days, max DD, Sharpe, without the top 5 trades and coins); averages secondary. Per cell: pp a month and $ a month on $500 with the 90 % interval by 7-day blocks (≈ 9 blocks: the interval will be wide), WR, stops n / pp, small minuses n / pp, long wins n / pp (the vessel lines), Sharpe. Descriptions without a label: per block A8's runner share, payoff per runner, cost per deeper rt exit, break-even share; the share of setups with the gauge ON; **gauge placement 2×2** for the critic: predicted ON / OFF by `g(t)` against realised «the mean `net` of touched setups entered in the next 10 days > 0», counts TP / FP / TN / FN.

## 6. Readings, written before the data

- **A8 on new days:** A8 − control pooled interval above 0 → «A8 holds on new days»; below 0 → «A8 does not hold on new days» (a second look after the 27 days); contains 0 → «unclear». Fewer than 20 touched setups → «few trades».
- **Gauge (pair G1 − A8 and G1 − control, same blocks):** «gauge helped» = G1 − A8 > 0 with the pair interval above 0 AND G1 − control ≥ 0 point; «gauge cost» = G1 − A8 < 0 with the pair interval below 0 (the gauge switched off a lever that paid); otherwise «unclear». A result is a direction, not a closure: the cells and the outsiders stay.
- **H-S falsifier (size, not share):** if A8's net per touched setup is below 0 on the new days, decompose with the window's own share, payoff and cost: **falsified** if the observed share is below the observed break-even share (share explains the loss), **supported** if the share is at or above break-even and the payoff per runner is below the break-even payoff (size explains it). Both numbers are printed whatever the label.

## 7. Gates

G-off on controls: the binary rebuilt from the tree at the registration's SHA, the controls and A8 L1 / L2 byte-equal to the stored stage-1 rows on at least two stage-1 windows (the slice `m02` and the last window) before the new days are run; G-reader: the composite's A8-trade and control-trade parts equal the raw csv rows of the cells (as `affected.check_identity` in stage 2); the assertions of §4.

## 8. Counter, weak points, what is not decided

- **Counter:** cumulative 56 → 58 with G1 L1 and G1 L2; Holm / DSR as info columns over the cumulative count.
- **Weak points:** the new window is short (the interval is wide, «unclear» is the likely word); one N; the composite ignores knock-on; the gauge lag is about a month, so a fade shorter than that is invisible to it; whether an N = 30 gauge would have switched off in 2026-09 / 10 on the seen rows is deliberately not computed before this registration (a later seen-data description is «found after the look» and decides nothing); the coin set and the regime after the restart may differ; the live version needs a shadow base exit (code, not built).
- **Not decided here:** the entry-noise geometry (a no-scratch zone around the ENTRY price; a new object, its own registration), re-sell after a 0.3 % turn (own registration, seen-only model reading), the event-driven family (TK-1037). Outsiders stay alive: A8 L2 (read here), A1 L2 with a tightening stop, B5, the long side on failed retests, D05 / `rwd 2`, «выключить» inside a reachable window, smaller adds.
