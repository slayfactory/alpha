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
| `rq=Q`, `rd=D` | size = min(D, D x Q% / (R + both fees)); levels and the R of the tables are the stop distance alone (D = 500), split over the ladder's rungs (blow: 2 with `b2`) |
| `rw=a:b,…` | best move since the average reached a R: stop to b R, never back; default `0.5:-0.5,1:0,2:1,3:2`; live 50 ms after that print |
| `rn3=N` | in minus, leave at the N-th weaker bar in a row against the position (0 = off) |
| `rp=P` | share that leaves at + 1 R by a resting limit |

Refused: `rt`/`rs`/`rq` without a form; two stops or none; `m r h s b` without `mx=1`; `mk`/`mi`/`zf`/`hs`/`pn`/`zn`/`mq`/`hh` with any form; `rn3`/`rp` outside `s`. `wickentry run` answers status 6. Cells with `rx` need `--marks --dump-fills`.

## As coded (decisions a reader must know)

- **R** is the first lot's; a new lot re-reads the average and re-walks every lot whose exit is not sent (the `sr=a` path); the stop moves at the fill, the resting target 50 ms later (an old target filled inside those 50 ms stays filled). Lots carried over from an earlier window are not re-walked (as `sr=a`).
- **Who wins**: a target print before the break's market order arrives fills the target. A stop (first or moved, any form) reached in that time takes the lot unless the break's order fills strictly earlier: the engine's rule without `rx`. With `ml=100` a stop triggered less than 100 ms before the order's print loses to the break. The rule is the same for every form and side. Measured: 1 of 256 lots of `b` (blow) and 0 of 569 (site) left by the break after a print at -1 R.
- **`b`** ends are 36 (break in minus) and the engine's own 30 (break in plus); in `rr-*.tsv` 30 is printed `macd_after`, which for `b` means «break in plus».
- **«In minus»** = the close of the bar that decides against the average, gross.
- **A MACD rule** is read on every closed bar (rule P may fire again after a break held in plus); each lot keeps its own rule P; the weak-bar counter counts from the lot's fill bar.
- **Moved stops** (`r`/`h` breakeven, `s` steps) are live 50 ms after the print. In `s` a new lot restarts the steps from the new average; a half already sold stays sold. Two steps within 50 ms: the later one's time counts for both. A step reached while the break's order flies is not read.
- **No netting**: an opposite fill never closes a position (`np` is ignored with `rx`).
- **End codes** (`how`): 34 target, 35 target already through at arrival, 36 MACD in minus, 37 MACD after the touch, 38 weak bars, 39 moved stop, 4 stop, 3 end of tape. 34 .. 38 re-arm a rung as a take does; 39 and 4 do not.
- **Size** is written into the lot's `w` (share of 500 $), so marks, margin, positions and `fc` work on it; under `fc` the order asks the matching prints for the sized $.
- **The account of D $** (only `rr-*.tsv`, account `capped`): positions by opening time take their planned size or what is left of D; refused and cut ones are counted; `planned` rows are the same book without it (Drop basis: ours, first come first served; the other engine tables have no cap). A position may open in the ms another one closes; `book read` keeps 100 ms between them.
- **`rq` doubled is printed, not run**: accounts `planned_2q` / `capped_2q` of the `rq=1` cell. A lot grows by min(D, 2DQ / (R + both fees)) / min(D, DQ / (R + both fees)): x1.05 at 1 %, x1.55 at 1.5 %, x2 from 2 %; under `fc` it never passes what the matching $ allow and a lot the cap already cut stays. So «rq=2 is the same trades at twice the size» holds only at stops of 2 % and wider. Not re-divided: lots of one window that share prints.
- The resting target is capped by `fc` like the ladder's take; `h` / `rp` halves are not. A short `rs` / `ihs` in percent is turned into levels around the average.
- **MFE / MAE** of a position = the widest of its lots, from the first print after each lot's own fill, in R of the position.

## First touches (`rr-positions.tsv`, columns `t_m1_ms t_m05_ms t_back0_ms t_p05_ms t_p1_ms t_p2_ms t_p3_ms`)

- Time (ms, empty = never) of the first print at -1, -0.5, +0.5, +1, +2, +3 R from the position's average, from the fill to the exit print inclusive; a position takes the earliest over its lots.
- `back0` = the first return to the average after a print had been 0.25 R or more away from it, on either side; wiggle inside 0.25 R is not a return.
- A new lot moves the average: times before it stay as they were measured under the old one, later ones use the new one, and the 0.25 R condition is armed again.
- Computed inside `riskexit::walk` (`touches`): one extra forward read of the lot's own life with whole seconds skipped, no second pass over the data. Checked by the verifier against an independent read of the tape: 48 one-lot positions (24 long, 24 short, 19 with -1 R and +2 R both touched), all seven times equal to the ms.

## Tables (`rr-cells.tsv`, `rr-positions.tsv`, `rr-lots.tsv`)

Per cell, phase, account (planned / capped), side (all / long / short), month (all / GMT+4 month of the close): trades, wins, share, mean win / loss in % and R, win/loss ratio, $ and % of D, end-of-tape positions apart, counts by end, losers at -1 R or worse / to -0.5 R / above (also accounts `planned_2q` / `capped_2q`, below), winners 0-1 / 1-2 / 2-3 / 3-5 / above 5 R, loss at the stop in % of D (mean, worst) against the planned Q, refused, cut, most positions and $ open at once.

## Cell file (NOT started)

`tools/p42/tk1125/risk_reward_cells.py <dir>` -> `/data/tk1125/risk-reward/cells-rr-p{0,250,500,750}.tsv` + `cells-rr.names` (columns cell, name, entry, form, stop, K, macd, steps). **297 cells + 7 rows of the block «base»** (ids 297 .. 303).

- Main cells of the protocol, names unchanged: MAIN 1 / 2 `blow-s2-s1-w0-n0-p0`, base `blow-b2-s1`, MAIN 3 `blow-t-s1-k2-q1`.
- `s - b` is read as a difference only on the blow entry (397 = 397 lots). On the site entry the two cells hold different lots (74 only in `b`, 1 only in `s`): each is read by its own level, the `-kd` pair too.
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
| `bin/new` (`alpha-wickentry`, built from `303d804fb`, verifier fixes C1 - C3) | 596e1be75693becd06de82b7184f72bb |
| `bin/new-f66cb3cf` (before the fixes, kept) | f66cb3cf4e2e30558b118af1359f90fd |
| `cells-rr-p0.tsv` | a9680ea9d1ed93def2a6311193e1eba3 |
| `cells-rr-p250.tsv` | 2cecc32e376c24c26d62da0918ffdd6c |
| `cells-rr-p500.tsv` | 973893f7536f5759a46209c4a2234ce6 |
| `cells-rr-p750.tsv` | a65ff7c22de58959eca22cac238b3223 |
| `cells-rr.names` | 65382422d1a4be03318c39c2b9cefb3a |

The cell files are the same as before the fixes: all five md5 unchanged. `cells-gate.tsv` has the base rows 102, 104, 111, 112, 116, 0 added (91b1cb986e0ee05766689fd8c4e940c4).

## Gates (srv, phase 0, all coins but LYNUSDT, `bin/new` 596e1be7, under the engine lock, 109 s, peak memory of the run 6 026 MiB; `/data/tk1125/risk-reward/{gate.sh,gate.log,out-gate/}`, comparisons `tools/p42/tk1125/risk_reward_gate.py`)

1. **Keys off = the stored two-set fills: passed.** 4000 / 4030 / 4034: 3427 / 3908 / 4767 lots, 0 differing lines (measured).
2. **`rx=b` with `rq` off = the same cell without `rx` (`ihs=S;sr=a;sg=0`): passed**, lot for lot but netting. Stops 5 % (6/52/21), 1 % (12/104/42), 0.5 % (6/52/21): blow 397 lots each, 10 / 8 / 2 netted in the own cell and 0 other differences (`risk-reward-netted.tsv`, all 20); site 1665 / 1255 / 1188 lots, 0 netted, 0 differing.
3. **`rx=t;rt=20` against `mk=p;mp=100`** (5 % stop): equal outside netting. Blow 395 lots, 110 netted, 1 more differs through netting; site 1039, 176 netted, 0 differ.
   - The one lot (IRYSUSDT long, t_in 1792783275129), cause: it is not netted itself, but stop and target come from the quantity-weighted average of all open same-side lots of the coin, and netting in the own cell had closed three of them (0.17703 and 0.1916 from earlier windows, 0.2464). `rx` averages 6 lots (0.2432, target 0.4864), the own cell 3 (0.3079, stop 0.2925).
4. **`s` against `b` (1 % stop, 12/104/42, `rq=1`), lots by coin, side, fill time, phase, `planned`:** blow 397 = 397, all pair. Site: 1181 pair; 74 only in `b` (71: `s`'s last lot of that coin and side left by a moved stop, which does not re-arm the rung, the break of `b` does; 3: `s` still holds there); 1 only in `s` (`b` still holds there). So on the site entry `s - b` is not a paired difference.
5. **`rq=2` run against the `_2q` rows of the `rq=1` cell: equal only where twice the size changes no exit** (8 cells, 24 rows each). Equal: `b` (both entries), site `s`. Not equal: the four `t` cells (the volume cap splits a bigger target order differently: 4 of 397 lots on blow `t-s1-k2`) and blow `s` (1 lot: the one two-lot position, whose weights and so whose stop move). Total $ of a cell differ by at most 2.3 $ (measured). So `_2q` is `rq=1`'s exits at twice the size, not an `rq=2` run.
6. **First touches, sanity:** 21 009 positions, no one-lot stopped position without -1 R, no -1 R before -0.5 R.
7. Hand tapes (CI): `b` out by the break in minus, in plus and by the stop; the stop against the break's order in flight; the touches and `back0`; `kd` with the led exit fills the same lot as without `rx`.
8. All four cell files parse line by line (the run reaches the missing ctx root; a bad key stops at the cell).
9. **Base rows run in the same call:** 17, 102, 104, 111, 112, 116, 0 and 17 without `fc` (397 / 397 / 397 / 394 / 379 / 437 / 397 / 397 lots).
10. **Lots of 102 and 104 against the critic's replay** (`/data/tk1125/critic-blow/`, `b4`, bounce 2 %, 50 ms, bar offset 125 ms, LYN out; by coin, side, fill within 100 ms, same price): 364 of 364 replay trades are in the engine (100 %); of the engine's 397, 364 match (91.7 %). The same for 17; the cause of the rest is in `blow-entry-amend-1.md` (the replay's wave takes any green bar).
11. **Main cells, 1 % stop (phase 0):** size 476.64 $ (390 of 397 lots; 7 smaller by the volume cap at the entry), planned loss with both fees 5.00 $.

| cell | lots | target exits | exits split by the cap (then: target / stop) |
|---|---|---|---|
| `blow-s2-s1-w0-n0-p0` | 397 | no resting target | 0 |
| `blow-b2-s1` | 397 | no resting target | 0 |
| `blow-t-s1-k2-q1` | 397 | 152 | 7 (4 / 3) |
| `site-t-s1-k2-q1` | 1 121 | 362 | 44 (43 / 1) |

## Parts of a lot (`fills-parts.tsv`) and the second pass

The engine writes `fills-parts.tsv` beside `fills.tsv` in every `--dump-fills` run: one row a part, only for lots that left in more than one piece (the half of `h` / `rp`; a target split by the volume cap). Columns `cell phase job coin pos lot sd rung t_in_ms p_in t_out_ms p_out how net_bps net_usd size_usd`; the key and `p_in` are the lot's row, each part has its own time, price, `how` and `net_bps` with both fees; sizes and $ make up the lot's (`book walk` reads it by itself). A half is `how` 34, or 35 when the target was already through. A netted lot has no parts (it left whole at the opposite fill). `fills.tsv` and every other file are unchanged.

Second pass: every cell whose lot can leave in pieces, since `t` / `m` cells with capped targets also exceed the 5 % limit (verifier's count, grid 0): all `t` (57), `m` (54), `h` (30) and `s` with `rp=0.5` (24), 165 rows copied from `cells-rr-p*.tsv` with **ids and names unchanged**, so a part joins the registered run's row by the same key. In `/data/tk1125/risk-reward/`: `cells-parts-p*.tsv`, `cells-parts.names`, `run-parts.sh`, output `run-parts/p*` (`tools/p42/tk1125/rr_parts_{cells.py,run.sh,gate.sh,check.py}`). `run-parts.sh` stops unless, per grid, `fills.tsv` equals the registered run's rows of these cells byte for byte and `rr_parts_check.py` finds no part row without `size_usd`, no lot whose parts miss its size, $ or `p_out` (relative 1e-9) and no blended row without parts. **Not started** (the engine lock is the registered run's):

```
systemd-run --unit=tk1125-rr-parts --collect -p MemoryMax=40G flock /data/p42-engine.lock bash /data/tk1125/risk-reward/run-parts.sh
```

| form (ids = registered) | cells | names |
|---|---|---|
| `t` | 57 | MAIN 3 = id 19 `blow-t-s1-k2-q1` |
| `m` | 54 | |
| `h` | 30 | `blow-h1-*`, ids 90 .. 119 |
| `s` with `rp=0.5` | 24 | `blow-s1-*` (6/52/21) and `blow-s2-*` (12/104/42) |

The 165 ids and names: `cells-parts.names`.

| file | md5 |
|---|---|
| `bin/parts` (built from `61575887b`; later commits change a test and this card) | ab7af90e4a829ddb7e852dd9c1bf0e73 |
| `cells-parts-p0.tsv` | e88487920f0f687cb0dc577e3e10619d |
| `cells-parts-p250.tsv` | f2b6fd63acebe0de303041bc04bdd2a4 |
| `cells-parts-p500.tsv` | 9cdffcab2865df27ebc34fd4e7c606d7 |
| `cells-parts-p750.tsv` | ae4d973259adeeb76422e77895ddc6d5 |
| `cells-parts.names` | 8db2433e7f2e1eb65362da0d7c1886d0 |
| `parts.md5` | 5d12b7902fe8d2b5e4f4f1fea30c530d |
| `run-parts.sh` | 5498aad71d4dd14402c9c945d810b432 |
| `rr_parts_check.py` | f3f65dbfe6a4c0448d03529c8e9a46f5 |

Gate of the new binary (`parts-gate.sh`: the gate call against `out-gate/` of `bin/new`; the gate cells hold no `h` / `rp` cell, so their halves are proven by the hand tapes and by `run-parts.sh`): queued behind the registered run as unit `tk1125-rr-parts-gate`, **not run yet**; the result is `parts-gate.log` (expected: ten `equal` lines, `bad=0`).

## Next

The registered cells are NOT started: the coordinator's. Not proven: gates 2 .. 11 on phase 0 only; a lot walked again because a later lot moved the average (`sr=a`) loses the cap split of its target, as the ladder's take does; the `-kd` rows ran once in the gate and were compared with nothing but the tape.

Protocol and critic record: `kb/task/TK-1125/macd-exit/risk-reward-prereg.md`.
