# TK-1125: exits whose profit is tied to the risk (`rt` / `rx`, `rs`, `rq`), Rust

Branch `t3/tk1125-risk-reward` (base `t3/tk1125-blow-entry` @ b2851ab66 + master). Owner: «нет выход может быть любой какой придумаешь но соответствующий риску профит должен быть тогжа. если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · «таймер мне совсем не нравится» · «я писал всё в раст» · «ну и если у нас 5% стоп у нас должна быть сниженная позиция при этом чтобы например мы тратили при этом стопе 1 или 2% а зарабатывали в два раза больше» · «но таких сделок не бывает» · «высокое соотношение риск прибыль удобнее держать при сбалансированном стопе. высокий стоп это попытка взлома системы, не зная что такое баланс и "сообщающиеся сосуды" как риск ревард» · «профессиональные скальперы выдерживают огромный риск ревард при просто убожеском винрейте, торгуя с коротким стопом и ведя позициюю таким образом чтобыы в ЛЮБОМ случае ослабить убыток».

No result here: code, tests, gates, a cell file that is NOT started. Code: `src/wickentry/riskexit.rs` (walk, keys), `retune/rr_tables.rs` (tables); no clock anywhere.

## Keys (all off by default; read by `retune run` only)

| key | meaning |
|---|---|
| `rx=t` (default when `rt` comes alone) | stop or target. Target: resting limit at average x (1 ± K R), maker fee, filled only by a print beyond it, in the book 50 ms after the fill / a new average |
| `rx=m` | `t` + a position in minus when its MACD rule breaks leaves (taker); in plus it is held |
| `rx=r` | no resting order; until + K R was touched only the stop and the break in minus; after it the next break leaves and the stop goes to average + fees + `mt` |
| `rx=h` | half at K R by a resting limit, the rest as `r` from there |
| `rx=s` | the led position, no profit cap: `rw` steps, `rn3`, break in minus; from + 1 R the break leaves; `rp` share out at + 1 R |
| `rt=K` | the target in R (`t m r h`; refused with `s`) |
| `ihs=S;sr=a;sg=0` or `rs=F` | R: S percent, or F x the move that made the entry (blow: reference price to extreme; rung: centre to rung), inside `rsl` / `rsh` percent (0.3 / 5) |
| `rq=Q`, `rd=D` | size = min(D, D x Q% / R) (D = 500), split over the ladder's rungs (blow: 2 with `b2`) |
| `rw=a:b,…` | best move since the average reached a R: stop to b R, never back; default `0.5:-0.5,1:0,2:1,3:2`; live 50 ms after that print |
| `rn3=N` | in minus, leave at the N-th weaker bar in a row against the position (0 = off) |
| `rp=P` | share that leaves at + 1 R by a resting limit |

Refused: `rt`/`rs`/`rq` without a form; two stops or none; `m r h s` without `mx=1`; `mk`/`mi`/`zf`/`hs`/`pn`/`zn`/`mq`/`hh` with any form; `rn3`/`rp` outside `s`. `wickentry run` answers status 6. Cells with `rx` need `--marks --dump-fills`.

## As coded (decisions a reader must know)

- **R** is the first lot's; a new lot re-reads the average and re-walks every lot whose exit is not sent (the `sr=a` path); the stop moves at the fill, the resting target 50 ms later (an old target filled inside those 50 ms stays filled). Lots carried over from an earlier window are not re-walked (as `sr=a`).
- **Who wins**: the order sent first. A target print before the break's market order arrives fills the target.
- **«In minus»** = the close of the bar that decides against the average, gross.
- **A MACD rule** is read on every closed bar (rule P may fire again after a break held in plus); each lot keeps its own rule P; the weak-bar counter counts from the lot's fill bar.
- **Moved stops** (`r`/`h` breakeven, `s` steps) are live 50 ms after the print. In `s` a new lot restarts the steps from the new average; a half already sold stays sold.
- **No netting**: an opposite fill never closes a position (`np` is ignored with `rx`).
- **End codes** (`how`): 34 target, 35 target already through at arrival, 36 MACD in minus, 37 MACD after the touch, 38 weak bars, 39 moved stop, 4 stop, 3 end of tape. 34 .. 38 re-arm a rung as a take does; 39 and 4 do not.
- **Size** is written into the lot's `w` (share of 500 $), so marks, margin, positions and `fc` work on it; under `fc` the order asks the matching prints for the sized $.
- **The account of D $** (only `rr-*.tsv`, account `capped`): positions by opening time take their planned size or what is left of D; refused and cut ones are counted; `planned` rows are the same book without it (Drop basis: ours, first come first served; the other engine tables have no cap).
- `h` / `rp` halves are not capped by `fc` on their exit. A short `rs` / `ihs` in percent is turned into levels around the average.
- **MFE / MAE** of a position = the widest of its lots, from each lot's own entry, in R of the position.

## Tables (`rr-cells.tsv`, `rr-positions.tsv`, `rr-lots.tsv`)

Per cell, phase, account (planned / capped), side (all / long / short), month (all / GMT+4 month of the close): trades, wins, share, mean win / loss in % and R, win/loss ratio, $ and % of D, end-of-tape positions apart, counts by end, losers at -1 R or worse / to -0.5 R / above, winners 0-1 / 1-2 / 2-3 / 3-5 / above 5 R, loss at the stop in % of D (mean, worst) against the planned Q, refused, cut, most positions and $ open at once.

## Cell file (NOT started)

`tools/p42/tk1125/risk_reward_cells.py <dir>` → `/data/tk1125/risk-reward/cells-rr-p{0,250,500,750}.tsv` + `cells-rr.names`: **600 cells** (blow 319, site 281). Entries: E1 of the blow entry; the site ladder 4034 with `ln=1`.

- Stops: 0.3 / 0.5 / 0.7 / 1 / 1.5 / 2 % and `rs` 0.1 / 0.15 / 0.25 / 0.35; K = 1 / 1.5 / 2 / 3; target never above 4 % (blow) / 2 % (site); for `rs` cells that is `rsh` = cap / K.
- Forms: `t`, `m` (6/52/21); `r`, `h` with 6/52/21 (all K) and with 12/104/42 (K 1.5 and 2 only: the file is above 250 cells).
- `rq=1`; `rq=2` beside it for K = 2, `t` and `r`. One witness per entry: stop 5 %, K 2, `t`.
- `s`: stops 0.5 / 0.7 / 1 / 1.5 %, both MACDs, three `rw`, `rn3` 0 / 3, `rp` 0 / 0.5 (96 cells per entry).
- **Estimated time** (model, from the measured 36 s + 0.75 s a cell): about 8 min a phase, about 32 min for four phases.

## Gates

(to fill)

## Next

State (executor's context limit reached, work goes on from this card): code `b5d1b036d`, CI GC + Quality green; binary `/data/tk1125/risk-reward/bin/new` (md5 2a1188f4f24bbab6698bbe3064345698). Now: the gates (`/data/tk1125/risk-reward/gate.sh`, out `out-gate/`), then the parse check of `cells-rr-p*.tsv`, the numbers into «Gates», commit of the card and `tools/p42/tk1125/risk_reward_cells.py`.
