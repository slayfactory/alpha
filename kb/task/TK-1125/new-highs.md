# TK-1125 new highs: the event table and the entries (PS-1493, PS-1494, PS-1495)

Code: `src/wickentry/newhighs/` (`alpha-wickentry new-highs events|entries|tables`). Seen days only, 1 Oct - 18 Dec 2026. No verdict here.

## Gates before any outcome

Event pass on srv, 8 threads under the engine lock: wall 268 s (base 147 s). Object: 3 620 events = the engine's 3 620 blows of 5 %; list of 2.5 %: 20 417 events, 504 coins.

- **a. Reproduction** of the filled E0 events (grid 0, 5 %) against cell 401 of `/data/tk1125/line-flight/run/p0/`: the engine filled 424, all 424 reproduced (coin, side, ms of the order). Mine filled 1 530; the 1 106 extra (`macd-exit/new-highs-repro.tsv`): 403 on a coin with no armed window, 647 outside the coin's armed windows (`ctx/one/<month>/windows.tsv`), 56 inside a window (no engine blow within 60 s: 42, no engine order: 14; cause not traced).
- The first comparison matched 137 of 424: cell 401 runs `bx=2` (an order cannot be taken back in flight; rejected and sent again), then not on this branch. E0 and E2 now use it.
- **b. Counts** by class, side, month: `macd-exit/new-highs-counts.tsv`.
- Gate of PS-1494: 329 of 329 site entries are in the object; same class 313 (95.1 %, `macd-exit/new-highs-site-class-differs.tsv`).
- `wave` 0 / 1 / 2 / 3+: 2646 / 413 / 161 / 400 (the critic's count: 2641 / 413 / 161 / 405; 5 events differ, not traced).
- First step of E2 (1 403 orders): srv `/data/tk1125/new-highs/e2-first-step.tsv`, before any money.

## Outcomes (one run, after the gates; wall 108 s on 4 threads)

R per lot, order 4 ms late unless said, costs in; `[lo95, hi95]` = bootstrap by coin-day. Tables: `macd-exit/new-highs-*.tsv`.

| row | lots | mean R | 4 ms interval | 2 ms | 0.33 % a trade | Oct / Nov-Dec | word by the rule |
|---|---|---|---|---|---|---|---|
| MAIN 2: E3, rises after +15 % in an hour or at a 24 h high | 321 | -0.55 | [-0.76, -0.34] | -0.69 | -0.62 | -0.55 / -0.54 | not seen (Holm over two: p 0.0008 or 0.0004) |
| E0, rises | 741 (+8 open) | +0.22 | [+0.05, +0.38] | +0.50 | +0.07 | +0.14 / +0.26 | row |
| E0, falls | 697 (+7 open) | +0.22 | [+0.06, +0.38] | +0.46 | +0.08 | +0.31 / +0.16 | row |
| E3, all rises | 748 (+1 open) | -0.53 | [-0.67, -0.40] | -0.61 | -0.61 | -0.57 / -0.51 | row |
| MAIN 3 (row): ordinary - wild, E0, rises, borders 3 / 15 | 513 / 75 | +0.12 | [-0.38, +0.61] | - | - | -0.25 / +0.30 | row; 2.8 SE = 0.71 R, above 0.4 R: not decidable |

- E0 on / off the engine's list: rises +0.18 (554 lots) / +0.34 (195), falls +0.09 (518) / +0.58 (186). By month, Oct / Nov / Dec: rises +0.14 / +0.05 / +0.39, falls +0.31 / -0.18 / +0.37.
- E0 here is at every blow of the object; the engine armed 424 of these fills, so it is not the engine's money.
- **Why 5** (`step.tsv`): E0 R, both sides: jump at 5 % +0.15 R, 0.90 of its error, rank 6 of 25, shuffle p95 1.80. No step of 0.5 R or more seen at 5; smaller ones are not excluded (chance to see 0.3 R 59 %, 0.5 R 87 %: the critic's). Give-back 30: no step seen at 5. a `curve.tsv`, c `noise.tsv` and `bunching.tsv`, d `round.tsv`, e `liq.tsv`.
- **Not computed:** E2 money (MAIN 1): PS-1495 8, the other reader's gate comes first.

## Choices the protocol did not fix

- `t0` = the first moving print of the blow; "the hour's extreme" for bunching = the same side (`near`), the far one as information.
- A take needs a print strictly beyond it; a stop fills on a touch.
- `liq1m` = records received in [end - 60 s, end); an event with a missing hour file is "not covered".
- Build on srv in the warm `rbuild` target, not in `/dev/shm`; the paths (1.1 GB) are in `/dev/shm/tk1125-newhighs`.

## Commands (srv)

```
BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/new-highs/bin/alpha-wickentry
python3 tools/p42/tk1125/new_highs_site.py <hilook.pkl> site.tsv
systemd-run --wait -p MemoryMax=40G flock /data/p42-engine.lock sh /data/tk1125/new-highs/run.sh events   # tools/p42/tk1125/new_highs_run.sh
systemd-run --wait -p MemoryMax=40G sh /data/tk1125/new-highs/run.sh money
```
