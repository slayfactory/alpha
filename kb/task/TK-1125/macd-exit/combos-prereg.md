# TK-1125 MACD exit combos: pre-registration (registered 21.12.2026 BEFORE the grid runs; the critic's FIX applied)

Amends the draft in `kb/task/TK-1125/macd-exit.md` § «Combos» (§ 3 tails and trial count, § 4 metrics, § 5 reading rule are replaced by this text; § 1, § 2 stand with the label fix of § 1 below). Critic record: `docs/research/reviews/tk1125-critic-2026-12-21-macd-combos-prereg.md` (verdict FIX: Q1 text, Q2 grid, Q3 metrics and rule, Q4 trials / band / concentration). Tune months only (Oct 1 - Dec 18); no check months; no verdict; labels per (host, cell).

Owner words: «при добавлении макди можно комбинировать выходы: только макди + стоп; макди + стоп + трейл макди; макди + стоп + калман; макд + стоп + трейл макди + калман» · «то что у макди страты меньше денег ни о чем не говорит. в процентах, просадке и перехаях речь тут» · «после каждой лимитки перехай или перелой в минус и нужен короткий промежуток, очень короткий, без стопа, чтобы дышал импульс». His registered measures (В-120, 27.09): «просадка или отсутствие прибыли аж 15 дней это плохая стратегия» (the 15-day gap line), «будем входить в позиции на плечи 2-5 … смотреть не на то что прибыль маленькая, а на то что она наращивается» (positive months and weeks, new highs, a straight curve; money secondary).

**Thesis (the owner's, to be tested, not assumed):** MACD exits with a grace-window stop beat OFF on return / max drawdown, positive months and weeks, and new highs, not on $. OFF holds the whole volume with no stop; stage B compared $ and S only.

## 1. The four combos (label text, critic Q1)

C1 «только макди + стоп» = rule R, mode Only, + stop · C3 «макди + стоп + калман» = rule R, mode OrTake, + stop (both are his words one to one). **Reading of «+ трейл макди» (ours, one of two):** C2 / C4 run rule T in place of R (the trail extends the signal; a union R | T is R again). The other reading, a split (half of each lot on R and half on T), is NOT built; a label of C2 / C4 says «T in place of R» and is not a label of the split reading.
C2 = rule T, mode Only, + stop · C4 = rule T, mode OrTake, + stop.

## 2. The stop (engine, as in the card § 2)

`ihs` = X in % of the reference, `sg` = G in s, `sr=w` (the adverse extreme reached inside the position's window, X beyond it), `sp=1` (the window belongs to the position: every fill of the side restarts G for the open lots). The stop fills at the trigger print's price (no latency, no slip).

## 3. Cells

Per host (H-J = run J cell 0, H-H = run J cell 32), per phase 0 / 250 / 500 / 750 ms (`mo` 0 / 62 / 125 / 187), blocks 2026-10, 2026-11, 2026-12 (Dec 1 - 18), `D0` 10 000 $, lot 500 $, latency as run J. Settings of «макди» per host: best stage-B cell of the rule and mode (table in the card § 3; chosen by stage-B net $ on the SAME months, so every «best» row is in-sample: «best of the stage-B lattice, same months») and the owner's default 2 / 39 / 15 (the less-selected control, read first).
**The stop tails: G ∈ {10, 30, 60} s × X ∈ {2, 5, 7.5, 10} %, 12 tails** (X 2 % added by the critic: the record dropped it on a $ count, the owner's axes are not $). Not in the grid: G 0 s, G 300 s, a per-coin or per-side G, a book-level stop, a stop at the next print after the latency, a slippage row (`mt` / `ml` act on the signal exits only; a row with costs on the stop needs the engine change of the card § 7 / Next (4): not cheap, not done here).
Rows a pass: `1 + 12 + 8 × 13` = **117** (OFF; OFF + each tail; per {best, default} × {C1..C4}: the combo without the stop and with each tail). Cells: 117 × 4 phases × 2 hosts = **936**; the phases are near copies of one book, so the independent count is far lower. Printed beside: rows run, distinct books (a hash of the lots of the 4 phases), the count per label among DISTINCT books, and the rows that are byte-equal to the no-stop twin («stop not binding»: counted once, as the twin).
**Copies check:** per cell the stop exits (`how` 4) and the fills hash; a combo + stop row whose lots equal its no-stop twin in all 4 phases is printed as «stop not binding (0 stop exits)». Per combo the hold shares of its lots (> 10 / 30 / 60 s).
**Bias printed with the result:** the stop fills at the trigger print, which flatters OFF + stop and therefore works AGAINST the combos in the second reading (combo vs OFF + stop).

## 4. Metrics (Rust: `src/wickentry/retune/risk.rs` → `risk.tsv`, `risk-days.tsv`; tables: `combos_tables.rs`)

At a fixed 500 $ lot a return in % of `D0` is $ / 100: the axes are scale-free, the $ lines are printed beside.
- `ret_pct` = 100 (Ec(last) − D0) / D0, MARKED (the open lots at the window's end at their last mark); `ret_real_pct` the realised one.
- `dd_usd` = max (peak − Ew) in $ (the worst-print equity under the running peak of the close equity); `dd_pct` the same as a share of the peak (printed, diluted by the cell's own peak); `calmar` = (Ec(last) − D0) / `dd_usd`. **Ranking: by return / max drawdown** (`calmar`).
- `ret_at_off_dd_pct` = `ret_pct` × `dd_usd`(OFF) / `dd_usd`(cell), with the peak open at that scale (a label: the scale is linear for the $ lines only).
- new highs: `hi_days`, `gap_max_h` (longest time between account highs, the window start counts as the first, its end closes the last), `gap_over_15d` = gap > 360 h.
- `pos_months` (blocks of 3 with a marked result > 0), `pos_weeks_pct` (UTC weeks, Monday start, partial first and last weeks counted, with a marked result > 0), `month_pct_30d` (each block × 30 / its days), `calmar_month` (the block's own `calmar`). The draft's `worst_month_pct` is WITHDRAWN (a $ line; it picked the partial December for OFF's worst month).
- liquidations: isolated positions under 2× / 3× / 5× (axes) and 10× (printed; outside his 2 - 5× band); account level: per block `eq_low_usd` = lowest `R + W` from the block start in $, `wipe_2500` = blocks in which a 2 500 $ deposit (В-89) is gone, `wipe_2x` / `wipe_5x` = the same at the deposit where the cell's own peak open is 2× / 5× of it; `liq_eq0` and `liq_cross1` printed (they cannot fire at the card's sizing). Which deposit and leverage he trades is his (money / risk): the rule prints the three.
- volume: `peak_notional_usd`, `in_market_pct`; $: net $ per phase, lots (beside, not an axis).
- concentration: `top5_share_pct` (the five best coins' share of the marked result), `top5_dd_share_pct` (the five worst coins' share of the `dd_usd` episode's loss), `ret_ex_top1_pct` (the result without the best coin); B1 per month.
- per stop cell: stop exits and $; lots below −10 % (count, $) and the worst lot; the hold shares. NOT measured (said plainly): how often fills kept restarting the window so that a position's stop never armed before its exit (the cascade of the card § 2), and the stop exits' gap against the tape within latency + 1 s (a bound on the trigger-print optimism): each needs an engine counter or a tape pass; named in Next.
- Band: a paired block bootstrap of the per-day equity tuples (`risk-days.tsv`; the days of a resampled path are chained exactly: result and `dd_usd` of any day order are rebuilt from 4 numbers a day), circular blocks of 5 days, 1 000 draws, seed fixed, the SAME days for the cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band. It resamples days, not coin-days: the coin concentration is printed beside (top-5 shares), not inside the band.

## 5. The reading rule (written before the run; a label per cell and host, never a verdict)

Reference of a cell: OFF (first reading); second reading: OFF + the same stop tail (does the MACD add anything to the stop alone) and the combo without the stop (what the stop changes on the same exit).
Axes (each scale-free), cell vs reference, at the median of the 4 phases: **B1** `calmar` · **B2** `hi_days` ≥ · **B3** `gap_max_h` ≤ and `gap_over_15d` not worse · **B4** `pos_months` ≥ and `pos_weeks_pct` ≥ · **B5** `liq_iso2, 3, 5` each ≤ and `wipe_2500` ≤. Printed, not axes: `ret_pct`, `ret_at_off_dd_pct`, `dd_pct`, `dd_usd`, the 10× line, `liq_eq0`, `liq_cross1`, the volume, net $.
B1 is **better** when the cell's median `calmar` is above the reference's AND the 5 % end of the band of the difference is above 0; **tie** when the band holds 0 (a cell inside OFF's noise is «tie on B1», not better); **worse** when the 95 % end is below 0.
- **«supports the owner's reading»**: median marked `ret_pct` > 0, B1 better at the median phase AND on the other host (the same row) AND the cell's `calmar_month` ≥ the reference's in at least 2 of the 3 months, and at least 3 of B2 - B5 at least as good at the median phase.
- **«partly»**: B1 as above with 1 - 2 of B2 - B5, or 3 - 4 of B2 - B5 without B1.
- **«not on these axes»**: the rest (literal gap: B1 with 3 - 4 axes but a median marked return not above 0 is «not»).
The count of cells per label (among distinct books), the trials and the cells the pairs table cannot compare are printed beside. A change to this rule after the run is an amendment, not an edit.

## 6. What the bar could see

One engine ledger (the freed slots add entries: the cells' difference to OFF is not on frozen entries, stage A is not built); 79 days of one market phase, tune months only, no month before October; no funding; costs (`mt` / `ml`) on signal exits only; the stop at the trigger print; the isolated liquidation counts are labels (the engine does not remove a liquidated position's later lots); the 4 phases are near copies of one book (the turbo-critic), so «at least 3 of 4 phases» is about one draw: the band, not the phase count, is the noise yardstick; the best settings carry the stage-B selection (324 lattice cells a host, same months).

## 7. The run

`combos_run.sh grid grid12` (generator `combos_cells.py`, launcher on srv: one systemd unit, each pass under `/data/p42-engine.lock`, 8 threads, `--marks --dump-fills`), 8 passes (2 hosts × 4 phases) × 117 rows; the model: 8 × (36 s + 117 × 0.75 s) ≈ 17 min. Gate before reading: the OFF row equals run J's book of the host (cell 0 / 32) block by block. Tables: `alpha-wickentry retune combos-tables --dir <passes> --out <dir>` (Rust; this file's § 5 is its module doc).
