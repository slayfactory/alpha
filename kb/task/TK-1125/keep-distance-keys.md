# TK-1125: a ladder limit that keeps its distance (Rust keys `kd`, `kw`, `kl`)

Branch `t3/tk1125-keep-distance` (on `t3/tk1125-blow-entry` b2851ab66). Owner: «возможно кстати причина в наивности выставления лимиток, в наивной сетке и в целом в том как она сделана, как наивный DCA» · «нет тут надо конкретно разобраться как убрать лавины» · «я писал всё в раст» · «500 одна лимитка» · «телега про длинный стоп откуда?» (the 5 % stop is the coordinator's: it is in control rows only).
Critic of the rule: `docs/research/reviews/tk1125-critic-2026-12-22-distance-ladder.md` on `t3/tk1125-distance-critic` (FIX 10, 11 are applied here). No registered run was started and no dollar was read as a result.

## Keys (off by default; with `kd=0` the engine and its files are the ones without the key)

| key | meaning |
|---|---|
| `kd=X` | percent. A rung at price L is in the book at t iff the last print at or before t − W was ≥ X % away (buy: price ≥ L·(1 + X/100); sell mirrored). 0 = off |
| `kw=W` | ms, default 200: how late the pull and the put-back arrive |
| `kw=e` | the distance is read once, at the second's edge (last print before the edge against that second's level), and holds the whole second; no pull inside a second |
| `kl=1` | the new level of a second stands only W ms after the edge; before that the level of the second before (needs `kd` > 0 and a W in ms) |

## As coded (`src/wickentry/keep.rs`)

- The gate sits on the scan's entry (`engine.rs`, `keep_entry`): a refused print leaves the rung armed and the scan goes on. The scan memo holds the plain scans, so cells without the key share them; `kl=1` scans its own shifted grid and skips the memo.
- **Post-only, a deviation from the brief's «assert it»**: the condition at t does not imply the market is on the right side. Near at the crossing print, far 1 ms later (by t − W) while the price is still through L: a put-back would cross. So a run of prints through L is judged by its first print too; out at the crossing = out until a print comes back. Hand tape `a_limit_crossed_while_pulled_is_not_put_back_into_the_crossed_market`.
- The print of t − W: a galloping search back from the current print (no allocation per event).
- Everything else is unchanged: selector, range and share gates, `fc`, `np=1`, `rn`, stop, MACD exits, state exit. The blow entry is not touched.

## Files of a run that holds a `kd` cell (none of them otherwise)

| file | what |
|---|---|
| `keep.tsv` | per cell, phase, UTC day of the window, coin: `refused` (rung-seconds in which a print through the level found the rung out), `pulls`, `puts` |
| `msg-peaks.tsv` | per cell: the account's most messages in any 10 s / 60 s (whole seconds), all coins and both sides; `ladder` = one order a rung, `one` = one limit a coin and side (the shallowest rung in the book: our reading). Counted: placements, moves of the level, pulls, put-backs; the strategy's own cancels are not. Venue: 300 / 10 s, 1 200 / minute |
| `first-lots.tsv` | beside each fill of a position's first lot: how many OTHER coins had no open lot and a limit resting in that second |

Limits of the message model (printed with the numbers): overlapping windows of one coin are counted twice; rungs at one price count separately; a rung re-armed by an `sr=a` re-walk has no scan record until its next fill, so its messages in between are missing; fills and exit orders are not counted.

## Cells prepared, NOT started (srv `/data/tk1125/keep-distance/`, `mk.py`)

- `cells-d-p{0,500}.tsv` (second set: `p{250,750}`): base 4034, no percent stop, no sleeping stop, exit only by the MACD rule 6/52/21. 6100 D0 `kd=0` · 6101 D1 `kd=1;kw=200` (main) · 6102 / 6103 `kd=0.75` / `1.5` · 6104 / 6105 `kw=50` / `500` · 6106 D6 `kw=e` · 6107 D7 `kl=1` · 6108 D8 `kd=0`, floor 4 % from the centre · 6109 / 6110 D9 / D10 = D0 / D1 with the 5 % stop from the average (**control only**) · 6111 / 6112 D11 / D12 = D0 / D1 with `rn=1`.
- D13 (one resting limit on the whole account) has no engine key: it is read off the D1 / D6 outputs.
- Every line of all seven files parses (`dry.sh`: the engine reads the cells, then stops at a context directory that does not exist).

## Gates

Measured on srv, binary `kd-wick` e686f0a6 (built from 91076b661; the only later code change is a clippy rewrite of one boolean), `gate.sh`, log `gate.log`. Engine wall: gate a 26 s, gate b 29 s (phase 0) + 38 s (phase 500).

**a) `kd=0` = the stored two-set fills (phase 0): passed.** `fills`, `fills-cap`, `positions`, `positions-all` of cells 4000 / 4030 / 4034 (3 427 / 3 908 / 4 767 lots): 0 rows differ; no `keep.tsv` is written.

**b) cell 4034 with `ihs=5;sr=a;sg=0` against the scan `react10.pkl`** (ex p6, W 200, N 99; LYN out; both phases; the scan's lots rebuilt from the stored ones: 0 positions short). A comparison with the scan, not a result.

| | `kd=0` vs X 0 | `kd=1` vs X 1 % |
|---|---|---|
| scan lots / found in the engine | 9 776 / 9 526 = **97.4 %** | 5 199 / 5 031 = **96.8 %** (phase 0: 2 474 of 2 530 = 97.8 %; phase 500: 2 557 of 2 669 = **95.8 %, under the 97 % bar**) |
| only scan (stored $ of those lots) | 250 (+217 $) | 168 (+248 $) |
| only engine (engine $) | 54 (+59 $) | 332 (+280 $) |
| all lots, scan $ / engine $, phase 0 | +2 222 / +2 165 | +3 125 / +3 026 |
| all lots, scan $ / engine $, phase 500 | +1 514 / +1 418 | +2 393 / +2 385 |

Only scan, all named:

| reason | `kd=0` | `kd=1` |
|---|---|---|
| the engine's rung is spent: its earlier lot on the rung left by the 5 % stop (the engine does not re-arm after a stop, `gen_core`: only after a take or a signal); in the stored run that lot left by the signal and the rung re-armed (`diag.py`) | 216 | 144 |
| the engine filled this rung earlier (within 60 s) | 32 | 22 |
| the level was crossed while the limit was pulled (post-only) | 2 | 2 |

Only engine, all named: the scan's replay left the stored lot out, its position had left already (52 / 37); no stored lot near (2 / 1); with `kd=1` 294 lots (+210 $): the stored rung was busy with a lot the key refuses, the engine's rung stayed armed.
Five examples of each side (largest $):
- only scan: IRYS sell 23.10 19:13:27 rung 0 +94 $ and 19:19:39 rung 1 +42 $ (rung spent after the stop); AGT sell 16.10 23:16:40.561 / .562 / .563 rungs 0–2, −55 / −53 / −47 $ (filled earlier).
- only engine (`kd=1`): AGT buy 11.11 08:45:31 rung 6 +40 $ (replay left it out); IRYS sell 24.10 01:25:47 rung 2 −31 $, AGT sell 17.10 00:38:23 rung 0 −29 $, IRYS sell 23.10 19:10:20 rung 0 −28 $ (key-refused stored lot held the rung); IRYS sell 24.10 01:25:47 rung 3 −28 $ (replay left it out).

So the 5 % control differs from the scan mostly by re-arming after the stop (144 of 168 misses at `kd=1`); without those the share is 99.5 %. The rows with no percent stop have no such lot.

**Messages (FIX 11), cell 4034 with the 5 % stop, whole account, phase 0 / 500.** Venue: 300 in 10 s, 1 200 a minute.

| | ladder, 10 s | ladder, 60 s | one limit, 10 s | one limit, 60 s |
|---|---|---|---|---|
| `kd=0` | 287 / 300 | 958 / 964 | 42 / 46 | 148 / 149 |
| `kd=1;kw=200` | **502 / 453** | **1 374 / 1 374** | 279 / **304** | 586 / 595 |

`kd=1`, one order a rung: 127 391 / 130 569 pulls and 117 027 / 119 915 put-backs over 596 / 605 coin-days with any (mean 214 / 216 pulls, max 2 033 / 2 203 a coin-day). Fills refused by the key: 2 460 / 2 615 rung-seconds. First lots of a position with another coin's limit resting: 8.1 % of 1 251 / 12.0 % of 1 253 (`kd=1`); 7.5 % / 7.9 % (`kd=0`).

## Next

1. The D cells (`cells-d-p*.tsv`) wait for the coordinator: protocol, critic PASS, then one pass (13 cells x 2 grids).
2. What works: the key runs in the engine, `kd=0` is exact, the scan's lots are found at 97.4 / 96.8 %.
3. To try: `kw=e` (D6), which sends no pulls, since `kd=1` puts the whole ladder over both venue limits; one limit a coin and side stays under or at the 10-s limit.
4. Not checked: `kw=e`, `kl=1` and `kw` neighbours on real data (hand tapes only); messages of rungs re-armed by an `sr=a` re-walk.
