## TK-1036 Amendment 2 (written BEFORE the unseen days are read): the one reading of the unseen days 14.11–10.12.2026

Amends PS-1378 (protocol) and PS-1380 (Amendment 1). Written 13.12.2026 after the result critic's re-check (record `docs/research/reviews/tk1036-critic-result-2026-12-13.md`, section "Re-check of the fixes") and before any unseen row of the cells below is read.

### 1. The cells read, exactly (and no others)

| line | cell | what it is | role in the reading |
|---|---|---|---|
| A8 L1 | `a8_l1` | `x_e25_cn` + `rf=0.5 rk=0` (return block, stop 2.5 %) | the candidate; the cell the amendment is about |
| A11 L1 | `a11_l1` | `x_e25_cn` + `rf=0.4 rk=0` | the ramp neighbour of A8 L1 (rf 0.4 vs 0.5) |
| A3 L1 | `a3_l1` | `x_e25_cn` + `rs=30` (hold-s 30 s, stop 2.5 %) | the critic's list item "A3"; read on L1, the line where A3 was run in the seen data |
| A8 L2 | `a8_l2` | `cn_s6p0_m2` + `rf=0.5 rk=0` (stop 6 %, take 2 / 10) | the second line of the same lever |
| base L1 | `x_e25_cn` | control | comparison line only (Δ vs base) |
| control L2 | `cn_s6p0_m2` | control | comparison line only (Δ of A8 L2) |

Nothing else is read on the unseen days: not A1, A2, A4, A7, A9, A10, not the model arm (B1–B4, Bx, MD), not the C1/C2a producer cells. The set is fixed by the critic's list and is not widened after the first look.

### 2. The data

- "Unseen" = not used in the choice of any rule of TK-1036 (protocol PS-1378, amendments PS-1380 and this one). New days = entry days 14.11.2026 – 10.12.2026 (27 days).
- Entry days 14.11–24.11: window `n1` (T0 25.10.2026) rows of the stored batch outputs of this task (`/data/tk1036/batch1/run/n1`, `/data/tk1036/batch3/run/n1`). They exist on disk since the stage-1 run; the stage-1 reader cut every row after 13.11 (LAST_DAY) and none of them was read.
- Entry days 25.11–10.12: the archive-based extended forward window `fwd` of TK-1000 (T0 05.11.2026, data to 10.12.2026 24:00 UTC, window roots `/data/tk1000/code/windows1000.sh`, run recipe of `tools/p42/tk1000/run.sh`, `forced` rows dropped as in TK-1000 `newdays.py`), run with the frozen binary `/data/tk999/bin/alpha-tk999.65dcbf12`, one engine process under the lock.
- Gate before the read: the new `x_e25_cn` on `fwd` byte-equal to the stored `/data/tk1000/p/run/fwd/x_e25_cn` (`short-trades.csv`). If it fails, nothing is read and the failure is reported.
- Reader: `ev_tape.load_cell` rows, first-come flag, position = deposit, money = pnl / 25 % of the $500 deposit, fee VIP 3 maker 1.4 / taker 3.5 bps, the conventions of `tools/p42/tk1024/lib.py`.

### 3. Written before the read (fade caveat and the known state of the base)

- In the seen data the Δ of A8 L1 vs the base fades at the end: 2026-09 −1.72, 2026-10 −1.57, 2026-11 (1–13) +0.48 pp; the last quarter (Oct – 13.11) −1.1 pp. A negative Δ on the unseen days is therefore possible before any reading and is NOT a surprise to be explained away afterwards; a positive Δ is not a confirmation either.
- The base (L1) lost −5.36 % of the deposit in total over the 27 unseen days (TK-1000, same window) — a hard period for the whole family. A lever is judged by Δ vs the base on the same days and by the split of the Δ, not by its own sign.
- The unseen days were not used to choose A8 L1, rf 0.5, or the cell list (the list is the critic's).

### 4. The reading rule (fixed now; 27 days, about 24–32 trades per cell)

- ONCE. One run, one read, one table per cell; no second pass, no re-cut by coin or month after seeing the numbers, no added cells.
- A sign check only, not a significance test: 27 days cannot carry an interval around an effect of +2.98 pp a month (≈ +2.7 pp over 27 days if it were stable). No label "works / does not work", no verdict; the reading is a direction.
- Labels per amended §11 (Amendment 1 B1, null degenerate for the global lever): the cells of the return block are read against the base on the same days and are NOT given a null-based label; the print is Δ of A8 L1, A11 L1, A3 L1, A8 L2 vs their controls, in % of the deposit, with n, wins / small minuses / stops split (n and Σ %), win rate, max drawdown on the days, max days to a new high on the days.
- What the sign is compared to: (a) the vessel split of the seen data — long wins up, small minuses worse, stops unchanged — is checked on the unseen days as three signs (same direction yes / no / not enough trades), (b) the ramp (A8 ≥ A11 ≥ base on Δ) as a sign, (c) A8 L2 vs the L2 control, (d) A3 L1 vs base. Agreement = direction kept; disagreement = a direction with a warning; neither moves a seen number and neither changes a label of stage 1.
- The В-299 monthly form on 27 days: one row per calendar piece (2026-11 days 14–30; 2026-12 days 01–10) with P&L %, Δ vs base, win rate, n, stops n, small minuses n, max DD in the piece; robustness items that are measurable on 27 days (worst day, worst 3-day window, max days to a new high, recovery after max DD, without the 5 best trades, without the best coin) are printed; months ≥ 0 / beating the base, quarters, monthly Sharpe, rf neighbourhood beyond A11 are "not measurable on 27 days".
- Money in % of the deposit, no leverage, deposit $500 named; the first number = max days to a new equity high; all numbers labelled measured (измерено); Δ is not a Σ $ comparison.

### 5. Not claimed

No trading conclusion; no change of any stage-1 number or label; no change of the card's headline (A8 L1 on seen data, Δ +2.98 pp [+1.46, +4.87], equal-risk +1.73 / +0.72); the unseen result goes beside them as a separate line "unseen, once". The maker return exit `rm`, A5 / A6 `rw` and rf 0.75 stay open as the critic's next steps and are not run here.
