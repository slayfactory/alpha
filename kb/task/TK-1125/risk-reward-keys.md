# TK-1125: exits whose profit is tied to the risk (`rt` / `rx`, `rs`, `rq`), Rust

Branch `t3/tk1125-risk-reward` (base `t3/tk1125-blow-entry` @ b2851ab66 + master). Owner: «нет выход может быть любой какой придумаешь но соответствующий риску профит должен быть тогжа. если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · «таймер мне совсем не нравится» · «я писал всё в раст» · «ну и если у нас 5% стоп у нас должна быть сниженная позиция при этом чтобы например мы тратили при этом стопе 1 или 2% а зарабатывали в два раза больше» · «но таких сделок не бывает» · «высокое соотношение риск прибыль удобнее держать при сбалансированном стопе. высокий стоп это попытка взлома системы, не зная что такое баланс и "сообщающиеся сосуды" как риск ревард» · «профессиональные скальперы выдерживают огромный риск ревард при просто убожеском винрейте, торгуя с коротким стопом и ведя позициюю таким образом чтобыы в ЛЮБОМ случае ослабить убыток».

No result here: code, tests, gates, a cell file that is NOT started (master with `kd / kw / kl`, `sr=f` and the blow entry is merged). Code: `src/wickentry/riskexit.rs` (walk, keys), `retune/rr_tables.rs` (tables); no clock anywhere.

## Keys (all off by default; read by `retune run` only)

| key | meaning |
|---|---|
| `rx=t` (default when `rt` comes alone) | stop or target. Target: resting limit at average x (1 ± K R), maker fee, filled only by a print beyond it, in the book 50 ms after the fill / a new average |
| `rx=m` | `t` + a position in minus when its MACD rule breaks leaves (taker); in plus it is held |
| `rx=r` | no resting order; until + K R was touched only the stop and the break in minus; after it the next break leaves and the stop goes to average + fees + `mt` |
| `rx=h` | half at K R by a resting limit, the rest as `r` from there |
| `rx=b` | the base every form is measured against: stop `R` + the MACD break leaves always, in plus and in minus; no target, no steps; `rt` refused |
| `rx=s` | the led position, no profit cap: `rw` steps, `rn3`, break in minus; from + 1 R the break leaves; `rp` share out at + 1 R |
| `rt=K` | the target in R (`t m r h`; refused with `s b`) |
| `ihs=S;sr=a;sg=0` or `rs=F` | R: S percent, or F x the move that made the entry (blow: reference price to extreme; rung: centre to rung), inside `rsl` / `rsh` percent (0.3 / 5) |
| `rq=Q`, `rd=D` | size = min(D, D x Q% / R) (D = 500), split over the ladder's rungs (blow: 2 with `b2`) |
| `rw=a:b,…` | best move since the average reached a R: stop to b R, never back; default `0.5:-0.5,1:0,2:1,3:2`; live 50 ms after that print |
| `rn3=N` | in minus, leave at the N-th weaker bar in a row against the position (0 = off) |
| `rp=P` | share that leaves at + 1 R by a resting limit |

Refused: `rt`/`rs`/`rq` without a form; two stops or none; `m r h s b` without `mx=1`; `mk`/`mi`/`zf`/`hs`/`pn`/`zn`/`mq`/`hh` with any form; `rn3`/`rp` outside `s`. `wickentry run` answers status 6. Cells with `rx` need `--marks --dump-fills`.

## As coded (decisions a reader must know)

- **R** is the first lot's; a new lot re-reads the average and re-walks every lot whose exit is not sent (the `sr=a` path); the stop moves at the fill, the resting target 50 ms later (an old target filled inside those 50 ms stays filled). Lots carried over from an earlier window are not re-walked (as `sr=a`).
- **Who wins**: a target print before the break's market order arrives fills the target. A stop (first or moved, any form) reached in that time takes the lot unless the break's order fills strictly earlier: the engine's rule without `rx`. With `ml=100` a stop triggered less than 100 ms before the order's print loses to the break.
- **`b`** ends are 36 (break in minus) and the engine's own 30 (break in plus); in `rr-*.tsv` 30 is printed `macd_after`, which for `b` means «break in plus».
- **«In minus»** = the close of the bar that decides against the average, gross.
- **A MACD rule** is read on every closed bar (rule P may fire again after a break held in plus); each lot keeps its own rule P; the weak-bar counter counts from the lot's fill bar.
- **Moved stops** (`r`/`h` breakeven, `s` steps) are live 50 ms after the print. In `s` a new lot restarts the steps from the new average; a half already sold stays sold.
- **No netting**: an opposite fill never closes a position (`np` is ignored with `rx`).
- **End codes** (`how`): 34 target, 35 target already through at arrival, 36 MACD in minus, 37 MACD after the touch, 38 weak bars, 39 moved stop, 4 stop, 3 end of tape. 34 .. 38 re-arm a rung as a take does; 39 and 4 do not.
- **Size** is written into the lot's `w` (share of 500 $), so marks, margin, positions and `fc` work on it; under `fc` the order asks the matching prints for the sized $.
- **The account of D $** (only `rr-*.tsv`, account `capped`): positions by opening time take their planned size or what is left of D; refused and cut ones are counted; `planned` rows are the same book without it (Drop basis: ours, first come first served; the other engine tables have no cap).
- **`rq` doubled is printed, not run**: accounts `planned_2q` / `capped_2q` of the `rq=1` cell. A lot grows by min(D, 2DQ/R) / min(D, DQ/R): nothing at a stop of 1 % or less, x1.5 at 1.5 %, x2 from 2 %; under `fc` it never passes what the matching $ allow and a lot the cap already cut stays. So «rq=2 is the same trades at twice the size» holds only at stops of 2 % and wider. Not re-divided: lots of one window that share prints.
- `h` / `rp` halves are not capped by `fc` on their exit. A short `rs` / `ihs` in percent is turned into levels around the average.
- **MFE / MAE** of a position = the widest of its lots, from each lot's own entry, in R of the position.

## First touches (`rr-positions.tsv`, columns `t_m1_ms t_m05_ms t_back0_ms t_p05_ms t_p1_ms t_p2_ms t_p3_ms`)

- Time (ms, empty = never) of the first print at -1, -0.5, +0.5, +1, +2, +3 R from the position's average, from the fill to the exit print inclusive; a position takes the earliest over its lots.
- `back0` = the first return to the average after a print had been 0.25 R or more away from it, on either side; wiggle inside 0.25 R is not a return.
- A new lot moves the average: times before it stay as they were measured under the old one, later ones use the new one, and the 0.25 R condition is armed again.
- Computed inside `riskexit::walk` (`touches`): one extra forward read of the lot's own life with whole seconds skipped, no second pass over the data.

## Tables (`rr-cells.tsv`, `rr-positions.tsv`, `rr-lots.tsv`)

Per cell, phase, account (planned / capped), side (all / long / short), month (all / GMT+4 month of the close): trades, wins, share, mean win / loss in % and R, win/loss ratio, $ and % of D, end-of-tape positions apart, counts by end, losers at -1 R or worse / to -0.5 R / above (also accounts `planned_2q` / `capped_2q`, below), winners 0-1 / 1-2 / 2-3 / 3-5 / above 5 R, loss at the stop in % of D (mean, worst) against the planned Q, refused, cut, most positions and $ open at once.

## Cell file (NOT started)

`tools/p42/tk1125/risk_reward_cells.py <dir>` -> `/data/tk1125/risk-reward/cells-rr-p{0,250,500,750}.tsv` + `cells-rr.names` (columns cell, name, entry, form, stop, K, macd, steps). **297 cells + 7 rows of the block «base»** (ids 297 .. 303).

- Main cells of the protocol, names unchanged: MAIN 1 / 2 `blow-s2-s1-w0-n0-p0`, base `blow-b2-s1`, MAIN 3 `blow-t-s1-k2-q1`.
- Entries: E1 of the blow entry (207 cells) and the site ladder 4034 with `ln=1` (90).
- `t`, `m` (6/52/21): stops 0.3 / 0.5 / 0.7 / 1 / 1.5 / 2 % and `rs` 0.15 / 0.25; K = 1 / 1.5 / 2 / 3; target never above 4 % (blow) / 2 % (site). `r`, `h`: blow only, 6/52/21 only.
- `b`: stops 0.3 / 0.5 / 0.7 / 1 / 1.5 / 2 / 5 %, both MACDs, both entries (**5 % is a control row only**). One witness an entry: stop 5 %, K 2, `t`.
- `s`: stops 0.5 / 0.7 / 1 / 1.5 %, both MACDs, three `rw`; blow with (`rn3`, `rp`) = (0, 0), (0, 0.5), (3, 0); site with (0, 0) only.
- `-kd` rows: `kd=1;kw=e` twins of `site-s2-s1-w0-n0-p0`, `site-b2-s1`, `site-t-s1-k2-q1`.
- `rq=1` everywhere.
- **What was cut and why.** The ordered cuts (`rs` 0.1 and 0.35, `rq=2`, `rp=0.5` with `rn3=3`) leave 446 with `b`, not 300. The further cut is the executor's choice, outside the three main questions: `r` / `h` on 12/104/42 (both entries), `r` / `h` on the site entry altogether, the site's `s` with `rn3=3` or `rp=0.5`.
- Block «base»: rows 17 (E14, the protocol's «117»), 102, 104, 111, 112, 116, 0 of `/data/tk1125/blow-entry/cells-prereg-p*.tsv` as they are, names `base-E14`, `base-E2-ns`, `base-E3-ns`, `base-E8-ns`, `base-E9-ns`, `base-E13-ns`, `base-E1`; the gate row 17 without `fc` is `base-E14-nofc` in `cells-gate.tsv`.
- **Estimated time** (model, from 36 s + 0.75 s a cell a grid): about 4.5 min a grid, 18 min for four.

| file | md5 |
|---|---|
| `bin/new` (`alpha-wickentry`, built from `fa65625eb`) | f66cb3cf4e2e30558b118af1359f90fd |
| `cells-rr-p0.tsv` | a9680ea9d1ed93def2a6311193e1eba3 |
| `cells-rr-p250.tsv` | 2cecc32e376c24c26d62da0918ffdd6c |
| `cells-rr-p500.tsv` | 973893f7536f5759a46209c4a2234ce6 |
| `cells-rr-p750.tsv` | a65ff7c22de58959eca22cac238b3223 |
| `cells-rr.names` | 65382422d1a4be03318c39c2b9cefb3a |

## Gates (srv, phase 0, all coins but LYNUSDT, the binary above, 74 s; `/data/tk1125/risk-reward/{gate.sh,gate.log,out-gate/}`, comparisons `tools/p42/tk1125/risk_reward_gate.py`)

1. **Keys off = the stored two-set fills: passed.** 4000 / 4030 / 4034: 3427 / 3908 / 4767 lots, 0 differing lines (measured).
2. **`rx=b` with `rq` off = the same cell without `rx` (`ihs=S;sr=a;sg=0`): passed**, lot for lot but netting. Stops 5 % (6/52/21), 1 % (12/104/42), 0.5 % (6/52/21): blow 397 lots each, 10 / 8 / 2 netted in the own cell and 0 other differences (`risk-reward-netted.tsv`, all 20); site 1665 / 1255 / 1188 lots, 0 netted, 0 differing.
3. **`rx=t;rt=20` against `mk=p;mp=100`** (5 % stop): equal outside netting. Blow 395 lots, 110 netted, 1 more differs through netting; site 1039, 176 netted, 0 differ.
   - The one lot (IRYSUSDT long, t_in 1792783275129), cause: it is not netted itself, but stop and target come from the quantity-weighted average of all open same-side lots of the coin, and netting in the own cell had closed three of them (0.17703 and 0.1916 from earlier windows, 0.2464). `rx` averages 6 lots (0.2432, target 0.4864), the own cell 3 (0.3079, stop 0.2925).
4. **`s` against `b` (1 % stop, 12/104/42, `rq=1`), lots by coin, side, fill time, phase, `planned`:** blow 397 = 397, all pair. Site: 1181 pair; 74 only in `b` (71: `s`'s last lot of that coin and side left by a moved stop, which does not re-arm the rung, the break of `b` does; 3: `s` still holds there); 1 only in `s` (`b` still holds there). So on the site entry `s - b` is not a paired difference.
5. **`rq=2` run = `_2q` rows of the `rq=1` cell:** 8 cells (4 an entry), 24 rows each, 0 differ.
6. **First touches, sanity:** 21 019 positions, no one-lot stopped position without -1 R, no -1 R before -0.5 R.
7. Hand tapes (CI): `b` out by the break in minus, in plus and by the stop; the stop against the break's order in flight; the touches and `back0`; `kd` with the led exit fills the same lot as without `rx`.
8. All four cell files parse line by line (the run reaches the missing ctx root; a bad key stops at the cell).

## Next

The registered cells are NOT started: the coordinator's. Not proven: gates 2 .. 6 on phase 0 only; base rows 102, 104, 111, 112, 116, 0 parse but were not run here; the `-kd` rows ran once in the gate and were compared with nothing but the tape; first touches not checked against an independent read of the tape.

Protocol and critic record: `kb/task/TK-1125/macd-exit/risk-reward-prereg.md`.
