# TK-1125 one position per coin: design (executor, 19.12.2026; DRAFT for the critic, nothing run)

Owner words: «и если у нас открывается новая сделка на открытую - то это не отдельная сделка а одна, с ведением позиции» · «я же сказал вложенные сделки идут одной» · «это не вложенные сделки, это одтелльные сделки которые просто ты сложил в одну сущность. по факту все отдельные».
Thesis (brief): one net position per coin (fills average in, one exit for the whole size) changes per-coin money and drawdown in % of the coin's capital against `ctrl-live`, where every fill has its own exit. Direction unknown until run. Vessel: none by itself, the unit changes (fill → position); size is touched only where an opposite fill nets.

## 1. Mode `onepos` (a cell column of `alpha-wick walk`, `src/wickwalk/position.rs`; the old walker untouched)
- Input: the SAME fills file as `ctrl-live` (entries, В-335 one order per price, 500 $ per fill: untouched). Allowed only on the `ctrl-live` parameter row (no stop, take, cut, gate, far leg, size lever, time-out: В-333); any other row is refused.
- Per coin: signed coins `Q`, coin-weighted average entry `A`, the part of `Q` whose exit order has arrived. Same-side fill = ADD (`Q += 500/ep`, `A` recomputed). Opposite fill = REDUCE by its coins at its price (maker fee on that order only); a larger one flips the rest into a new position. Flat ends the episode.
- Exit: ONE maker order for the whole `Q` at the live centre (as `ctrl-live`: `tick_round` of the grid centre at `t − 4 ms`), re-placed on every change; the added size is covered 4 ms after its fill, the old size keeps resting (no gap). Crossing by more than half a tick closes the covered size at the centre; an order that arrives beyond the centre is taker (3.5 bps), as now. An episode's money does not depend on the cost matching (proceeds − cost − fees).
- Cross-window: a same-side fill of a later window that arrives while the coin's position of an earlier window is open inside that window's tape is an ADD to it, walked on that tape and centre grid and dropped from its own window; outside the tape it stays separate, counted.
- Output: one row per position (coin, side, first entry, fills, max units, average entry, exit, gross, fees, net $, MFE, MAE) and the 1-s MTM series of the net position (`m.f64`, the same drawdown code). Capital = the one `ctrl-live` capital per coin (R7 rule, `alpha-wick capital`, both modes); the mode's own max open size (units × 500 $) is printed beside. The tab layer «Фитили · одна позиция» is one row per position (average entry, size, ONE exit), not grouped fills.

## 2. Measured before the design (stored fills, `t_out0` = the `ctrl-live` exit; read only; 8 of 16 parts; glue count)
| parts: r3 ph0 / r2 ph0 / r3 ph500 / r2 ph750 | fills | same-side episodes | fills touching an opposite-side open fill | fills touching a same-side fill of another window |
|---|---|---|---|---|
| month A 14.10–13.11 | 1359 / 1526 / 1450 / 1576 | 758 / 830 / 765 / 838 | 0 / 0 / 0 / 0 | 2 / 14 / 6 / 20 |
| month B 14.09–13.10 | 1108 / 1242 / 1133 / 1307 | 633 / 700 / 651 / 719 | 0 / 0 / 0 / 0 | 0 / 8 / 7 / 10 |

Windows of one coin do not overlap in these files. **So `onepos` is predicted to equal `ctrl-live` money and drawdown to the cent on every coin except the ≤ 20 cross-window fills of a part; what changes is the count (positions 53–57 % of fills) and the unit. «Equal» is a labelled outcome below, not a failure.**

## 3. Pre-registered reading (per coin, % of the coin's one capital; 2 months × 8 parts = 2 bases `r3:0.33:0:1:0`, `W10s10` × 4 phases; no averages)
Per coin and part, `ctrl-live` against `onepos`: net %, largest MTM drawdown %, largest realised drawdown %, fills, episodes of the `ctrl-live` rows, positions, units at the largest.
- Identity check (engine, not a result): positions = episodes at every coin-part, else stop, fix, no reading.
- **E0 equal:** every coin-part |Δnet| ≤ 0.005 $ and |ΔMTM dd| ≤ 0.001 pp. **E1:** every difference lies on a coin-part with a merged cross-window fill; listed one by one with sign and pp. **E2:** a difference elsewhere = a defect.
- The thesis is shown wrong at this definition by E0, or by E1 with every merged coin-part |Δnet| and |Δdd| < 0.05 pp; met only by E1 with a larger one. A label, no closure (В-282). Seen data (month B was read by R7), 1 cell, 32 cell-parts, trial count 1. Noise = 0 (deterministic, same fills): the smallest difference read is the cent.

## 4. Run
One `alpha-wick walk` per part with both cells over the stored cache, 16 parts, 8 threads on srv under the engine lock, one `systemd-run` unit, `MemoryMax 40G`; base 1.23 cell-walks/s, so ≈ 30 s (модель). Tests: two overlapping fills → one position, average price, one exit; an opposite fill reduces and flips; buffers sized once, no allocation per event; equality with `ctrl-live` on the golden fills.
