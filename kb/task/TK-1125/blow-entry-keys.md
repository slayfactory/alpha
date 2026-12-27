# TK-1125: stop from the average entry (`sr=a`) and the entry on a blow (`be` keys), Rust

Branch `t3/tk1125-blow-entry` (base `t3/tk1125-state-exit`, merged up to c0f2ed76e). Owner: «агрегируй банк гипотез. я пошел. не скупись на гипотезы и тесты» · «запрещено пользоваться пересидкой как взломом системы» · «500 одна лимитка» · «таймер мне совсем не нравится» · on the 5 % stop of the protocol's cells: «телега про длинный стоп откуда?». No registered comparison was run here: code, tests, gates.

## Keys (all off by default)

| key | meaning |
|---|---|
| `sr=a` (with `ihs`, `sg`, `sp`) | stop level = size-weighted average entry of the open lots of the coin and side (weights = filled shares, `fc`) x (1 -/+ `ihs` %), read again at every fill; every lot whose exit order is not sent yet is walked again with it; refused with `hl=1` |
| `sb=1` (with `ihs`; not with `rx`) | a stop armed (the exit order's arrival, or the end of the grace window) while the last print at or before that time already stands at or through it is sent then, not at the next print beyond it; it arrives `ml` + `sl` later and takes the price of the last own-side print by then, the first later one if there is none. The lot's exit time is the arrival (that later print's when there is none). 0 = every stored book. No stored or planned cell uses it: the live and risk-row cells are `rx=b`, where it is refused (`stood-stop.md`) |
| `be=X` | entry on a blow: a move of X % or more within `bw` ms; 0 = off. Needs no % stop |
| `bw` `bd` `bl` `bo` | window (1000), delay (300), life (5000) ms; offset % beyond the extreme (0) |
| `bl=w` | the order lives by the MACD wave, not a clock: taken away at the close of the bar where a position opened at the LAST extreme would leave by rule P on the cell's own bars |
| `wf` `ws` `wg` | the wave's periods (6 / 52 / 21), separate from the exit's `mf` `ms` `mg`; only with `bl=w` |
| `bf` | flight of the order, ms (50): in the book that long after the print that sends it, fillable that long after the decision that takes it away (clock, wave, the first lot's exit) |
| `b2` | second order this % beyond the first, live 100 ms after the first fill, until the first lot's exit order is sent (+ `bf`) |
| `bq` | quiet ms after a blow of the coin and side (60000) |
| `bb=Z` | bounce form instead of the delay (refused with a non-default `bd`): sent at the first print Z % back from the running extreme; a deeper print before it is in the book moves the extreme and asks for a new bounce; `bl` counts from the blow |
| `ba=1` | the blow entry alone; `ba=0` = beside the ladder |
| `fc` / `fs` | apply to the blow order as to a rung: a print that does not match leaves it resting; the same cap on the lot |

Code: `src/wickentry/blow.rs`. Read by `retune run` only (`wickentry run` answers status 6). Refused: `be` with `cb` / `nlo` / `nhi`; `b*` / `w*` keys without `be`. A retune cell needs `np=1` (the driver's own rule, SPEC § 4.4), so blow cells carry it.

## Output

- `fills.tsv`: blow lots have `rung` = **100** (first order) / **101** (second); a ladder rung is below 100. Columns unchanged.
- `blow-orders.tsv` (only in a pass with a blow cell): every order sent for an armed blow, filled or not. `cell phase job coin sd rung t_blow_ms t_bounce_ms t_order_ms t_gone_ms gone price ref_price extreme blow_pct max1s_pct lad_armed lad_centre lad_price lad_out`. `gone` = `filled` / `wave` / `clock` / `not sent` / `refused` (cap granted nothing, one price) / `position left` (second order). A filled row joins `fills.tsv` on cell, phase, coin, sd, rung, `t_in_ms` = `t_gone_ms`. `max1s_pct` = largest move against the side within 1 s from the reference print until the order was in the book.
- `lad_*`: the ladder of the same cell base at the second of the blow, whatever `ba` is: armed, centre, nearest rung's price on that side, the first filter that takes it out (`selector` / `range gate` / `share mask` / `share gate` / `floor` / `re-entry` / `none`). Computed in the driver, outside the hot path. `re-entry` is read only with `ba=0` (with `ba=1` no ladder runs, its past does not exist).

## As coded (decisions a reader must know)

- **Separate positions**: the blow lots have their own ledger (average stop, state handover, cap book, one-price rule) and their own `np=1` netting. With `ba=0` the ladder and the blow do not share the cap or each other's netting.
- **Netting**: `np=1` closes a blow position when an opposite-side blow lot fills (`how` = 21). The scans have no netting. It runs after the whole pass, so in the gate tables of this branch a second order (`b2`) still filled after its first lot was netted (10 .. 36 lots a cell, verifier 22.12): a naked position whose stop counted the closed lot. No registered cell uses `b2`; on `t3/tk1125-blow-follow` `b2` with `np=1` is refused.
- **Coin choice**: the selector (wicks of the arm window + hour rank `topn`) at the second of the blow print. `rg` and the share gate filter rungs, not coins.
- **Each lot keeps its own rule P**: with `b2` the second lot's exit is its own (the scan restarts the position's exit at the second fill).
- **`sr=a` at the fill**: the fill print itself can trigger (order sent at once, `ml` / `mt` as for any stop).
- **The wave is the engine's rule P (В-354)**: a position entered while the histogram is already in favour waits for a NEW cross. The scans arm on any bar in favour.

## Gates (srv, binary md5 6281fb4e, code b2851ab66; all coins, Oct 1 - Dec 18 2026)

**a. Keys off = the base branch's binary** (`state-exit/bin/new`): 48 of 48 files byte-equal over probes `j stop macd macd2 macd3 macd4`; rc 0 (`blow-entry/equiv.log`).

**b. Wave (`bl=w`), phase 500, E3 cell without the cap, vs `react9ra.pkl` (12/104/42, life e6, bounce 2 %), LYNUSDT out:**

| | trades | $ |
|---|---|---|
| scan | 364 | +1 110 |
| engine | 397 | +1 040 |
| paired (coin, side, fill within 100 ms) | 364 = 100 % of scan, 91.7 % of engine | scan +1 110, engine +1 087 (-2.1 %) |
| only engine | 33 | -47 |

- **The literal bar (≥ 97 % of BOTH lists, $ within 2 %) is not met on the engine's side: 91.7 %, pairs -2.1 %.** All 33 extra fills come after the scan's wave had closed (7 .. 15 330 ms later, median 2.3 s), not ~4 from the flight.
- Cause: the scan's wave arms on any green bar, the engine's rule P waits for a new cross. The scan's own replay with the engine's arming (`why8.py`) gives **397 of 397 engine fills at the same print**.
- Pair classes: rule P exit 283 (median $ diff 0.00), netted 26, stop 55 (-48 $: the engine's taker fills at the first same-side print after the send, the scan at the last print before it).
- With the cap on (`fc=100`): +985 against +1 040 without (-5 %; scan said -8 %).

**c. Earlier gates, phase 0 (`cmp.py`, `cls.py`):** every scan trade is paired in all 12 cells but one of bounce 2 % (another print within 60 s).

| cells | scan / paired | engine only | of them LYNUSDT (scans drop it) |
|---|---|---|---|
| sleep stop, D = 0 and 0.005 (9 cells, delay 300) | 624 / 624 each | 48 each | 48 |
| bounce 1 / 2 / 3 %, `bl=5300`, `sr=a` | 597 / 597, 373 / 371, 214 / 214 | 38 / 27 / 20 | 37 / 25 / 19; the rest fill in the 50 ms of the cancel's flight or later than the scan's age cut |

Dollar differences of the pairs, by cause:
- **engine later bar (new cross)**, the delay scans only: 29 - 143 pairs a cell, -253 .. +251 $; the scan's rule P has no new-cross rule.
- **netted** (`np=1`): 10 - 84 pairs, -518 .. -47 $.
- **stop**: fill at the first same-side print after the send against the scan's last print before: -469 .. +660 $.
- **same bar**: median 0.0 $. In the D = 0.005 cells its sum is -1 214 .. -432 $: the second lot (its own rule P, its own stop walk; the scan restarts one exit for both).
- Engine earlier bar: 1 - 10 pairs, |sum| ≤ 7 $.

**d. Self-checks, phase 500:** `E1;hs=1;hh=0` equals `E1` lot for lot; cell 4030 equals the stored `two-set/p500` run, 4 043 lots.

## Cells of the protocol (PS-1464), NOT started

`/data/tk1125/blow-entry/`: `mk2.py` writes `cells-prereg-p{0,250,500,750}.tsv` (46 cells: the protocol's 25 plus, for each with the 5 % stop, a twin without any % stop at number + 100; E14 is E1's twin; E11 and E12 keep their 3 / 8 %), `cells-prereg.names` (number, name), `run-prereg.sh`. The twins are the reading, the 5 % rows the control. Every line parses and runs on one coin-day (`smoke.sh`, output discarded). LYNUSDT is dropped at reading. Grid = (`--phases` h, `mo`): 0/125, 250/187, 500/0, 750/62.

## Tests

`src/wickentry/blow_tests.rs` (hand tapes), one tape of three fills in `macd_state_tests.rs`. Item 15 (ladder state) and the writing of `blow-orders.tsv` have no hand tape: read on gate data only.

## Mutation checks: NOT finished (2 of 20)

Stopped on the coordinator's order (they held srv while others waited). Method: one edit of `blow.rs` / `engine.rs` / `run.rs` at a time, `CHECK_HOST=srv tools/vps-check.sh <tree> test "wickentry::"`, the source restored after each. The two that ended were run on the earlier code 0c5c147b5, **not on the head**:

| mutant | result |
|---|---|
| the reference is the previous print | 2 tapes fail (`the_blow_is_measured_from_...`, `with_no_window_the_stop_is_awake_from_the_fill_itself`) |
| an order is sent though the price is already beyond it | 1 tape fails (`an_order_is_not_sent_when_the_price_is_already_beyond_it`) |

Not run, so no tape is shown to catch them: a touch fills; life 10 ms longer; quiet off by one; second order sent though beyond; no new bounce after a deeper extreme; average not read again; no stop from the fill print; second order outlives the first; blow shares the ladder's ledger; `sr=a` keeps the old trigger time; `bb` not printed; no flight on the cancel; no flight when sent; wave not started again; cap's matching print ignored; the engine's wave never ends; 1-s move from the reference print; gone reason not written.

## State / Next

Items 1-3 and 7-15 coded, gates above, GC and Quality on the pushed head. Open: the verifier; the 18 mutants; the wave gate's literal bar (engine side 91.7 %, cause shown). The registered run is not started. Next in the same thread: item 16 (`bs=f`, `blow-follow-keys.md`, branch `t3/tk1125-blow-follow`).
