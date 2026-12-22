# TK-1125: the MACD exit on event bars — build and dry run (no money read)

Protocol (draft, not registered): `kb/task/TK-1125/macd-exit/event-bars-prereg.md` on `origin/t3/tk1125-runs`. Branch `t3/tk1125-event-bars` from `t3/tk1125-stop-level`. Owner: «а ты пробовал ивент дривен приколы?» · «что то около лопеса де прадо» · «сначала мвп собирай на неделю или 2 или 3 или месяц. не на год и не на 2 месяца» · «все долэно быть на раст за исключением мелких скриптов».

## 1. What a bar is
- Keys: `ck` = `t` trades, `d` dollars, `f` signed flow (absolute sum of taker buys minus sells in $ since the bar opened), `p` price `x` % away from the bar's first print; `cs` = `k` (for `t` / `d` / `f`) or `x` (for `p`). Without them: the time bars, as before.
- A bar closes at the print that reaches the size; the next opens with the next print. A silence closes nothing. Prints of one millisecond are read in tape order, each may close a bar.
- Size = `k` × the coin's mean per 250 ms over `[anchor − 61 min, anchor − 1 min)`. Signed flow: the mean of |net $| per 250-ms bucket, empty buckets count 0.
- Decision at the closing print; the signal's order fills at the first print from then + `ml` (100 ms) + `md`.
- Warm-up: the present rule's, 40 × max(104, 42) = 4 160 bars closed before the fill's bar. A lot with fewer gets no signal and keeps its stop (`mx_kind` = 10 in `macd-shape.tsv`).
- Choices made here (the protocol does not fix them): anchor = the blow of the position's first order (X3), the position's first fill (ladder); the bars are built from at most 72 h before the anchor (`HIST_MS`); the life of the blow entry's order (`bl=w`) stays on time bars, so the entries are unchanged.
- Refused: `ck` without `cs` (or the reverse), `mx` other than 1, `mr` other than `P`, `mo`, `mw`, `mi`, `mk`, `zf`, `hs`, `pn`, `zn`, `mq`, `zq`, `hh`, `hx`, `hl`, `pa`, risk forms other than `rx=b`; `retune run` only.

Code: `src/wickentry/macd_events.rs` (keys, history, size, bars), `macd.rs` (series over event bars), tests `macd_event_tests.rs` (7: bars written out per clock, one millisecond, silence, no print after the closing one, calibration hour, refusals, exit end to end, cold lot). Default output unchanged: the old fingerprint tests pass, and the base rows equal the stored fills.

## 2. Commands (srv, `/data/tk1125/event-bars/`)
- Build: `BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/event-bars/bin/alpha-wickentry` (from 4c5b99240).
- Cells: `python3 event_bars_cells.py /data/tk1125 /data/tk1125/event-bars` (`tools/p42/tk1125/`): base rows = cell 12 `q-be4-w1000` of `/data/tk1125/blow-map/cells-p*.tsv`, cell 4350 of `/data/tk1125/ladder/cells-p*.tsv` (it is not in `retune-macd/`); event ids 101–116 (X3), 201–216 (ladder), in the protocol's order.
- Dry run: `systemd-run --unit=tk1125-eventbars-dry --collect -p MemoryMax=40G -p WorkingDirectory=/data/tk1125/event-bars flock /data/p42-engine.lock bash run-events.sh dry`
- **Full run, only after the registration:** `systemd-run --unit=tk1125-eventbars --collect -p MemoryMax=40G -p WorkingDirectory=/data/tk1125/event-bars -p StandardOutput=append:/data/tk1125/event-bars/full.log flock /data/p42-engine.lock bash /data/tk1125/event-bars/run-events.sh full`

md5: binary `425629fce0d0fbb15c18f6635640abef`; `cells-dry.tsv` `0bea45f0aa552dc7add0f6ca02f73520`; `cells-p0/250/500/750.tsv` `94a1a9d7b5484c2b7cfc7c109b530656` `d7c6fea98b7d393b5ce1731e5a455dd5` `03576a1b9688dcce3b340c68b30d382f` `293ca8836b9ee116ee3be03370161137`; `run-events.sh` `e02928d4a21e71d66963757d55e6015d`; `dry/p0/fills.tsv` `e8f0770233ed2c7c5659db66b27b5d53`; `dry/p0/macd-shape.tsv` `910f6cb0bb8d20fb70ee672c2a09df2a`.

## 3. Dry run: grid 0, 1–18 December, 4 rows, wall 27 s (measured)
Base rows against the stored fills of the same days: cell 12 112 of 112, cell 4350 832 of 832, 0 differ (`ep`, a running number that counts from October in the stored runs, left out).

| row | lots | lots with a signal | fill → signal, median s |
|---|---|---|---|
| X3 base | 112 | 54 | 10.80 |
| X3 dollars k = 25 | 112 | 30 | 13.28 |
| ladder base | 832 | 798 | 9.13 |
| ladder dollars k = 25 | 791 | 500 | 9.62 |

Bars per second, dollars k = 25 (time bars are 4 a second); the calm minute = the last minute of the calibration hour:

| entry | first 5 s after the fill, median / mean | calm minute, median / mean | lots without a warm series |
|---|---|---|---|
| X3 | 2.0 / 4.68 | 0.23 / 0.40 | 36 of 112 |
| ladder | 2.8 / 4.83 | 0.18 / 0.30 | 124 of 773 (18 more lots carry no event columns) |

The other clocks and `k` are **not measured**: they are not in the dry run. The full run writes them per lot (`mx_ev_warm`, `mx_ev_bars5`, `mx_ev_calm`).

## 4. To settle before the registration
1. **A third of the X3 lots are cold in the MAIN cell** (36 of 112; ladder 124 of 773): 72 h of history held 620 – 4 144 bars (median ≈ 3 000), under the 4 160 the rule asks. A cold lot has no signal, so «cell minus base» would mix the new bar with «no MACD exit at all». `k` = 125 needs five times as much flow per bar; the share there is not measured. With a warm-up of 1 040 bars (10 × 104) only 4 of 36 and 12 of 124 would stay cold — a change of the rule, not made here.
2. **The pairs are not all «the same entries»:** the exit changes which later entries happen (re-arm `rn=1`, netting `np=1`). X3: 109 of 112 lots shared; ladder: 791 of the cell's 791 are in the base's 832, 41 base lots have no pair.
