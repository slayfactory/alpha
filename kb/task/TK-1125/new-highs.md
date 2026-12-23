# TK-1125 new highs: the event table and the entries (PS-1493, PS-1494, PS-1495)

Code: `src/wickentry/newhighs/` (`alpha-wickentry new-highs events|entries|tables`). Seen days only, 1 Oct - 18 Dec 2026. No verdict here.

## Gates before any outcome

Event pass on srv, 8 threads under the engine lock: wall 268 s (base 147 s). Object: 3 620 events = the engine's 3 620 blows of 5 %; list of 2.5 %: 20 417 events, 504 coins.

- **a. Reproduction** of the filled E0 events (grid 0, 5 %) against cell 401 of `/data/tk1125/line-flight/run/p0/`: the engine filled 424, all 424 reproduced (coin, side, ms of the order). Mine filled 1 530; the 1 106 extra (`macd-exit/new-highs-repro.tsv`): 403 on a coin with no armed window, 647 outside the coin's armed windows (`ctx/one/<month>/windows.tsv`), 56 inside a window (no engine blow within 60 s: 42, no engine order: 14; cause not traced).
- The first comparison matched 137 of 424: cell 401 runs `bx=2` (an order cannot be taken back in flight; rejected and sent again), then not on this branch. E0 and E2 now use it.
- **b. Counts** by class, side, month: `macd-exit/new-highs-counts.tsv`.
- Gate of PS-1494: 329 of 329 site entries are in the object; same class 313 (95.1 %, `macd-exit/new-highs-site-class-differs.tsv`).
- `wave` 0 / 1 / 2 / 3+: 2646 / 413 / 161 / 400 (the critic's count: 2641 / 413 / 161 / 405; 5 events differ, not traced). Without the 56 extra fills E0 stays +0.22 R on both sides; the 5 events touch no word.
- First step of E2 (1 403 orders): srv `/data/tk1125/new-highs/e2-first-step.tsv`, before any money.

## Outcomes (one run, after the gates; wall 108 s on 4 threads)

R per lot, order 4 ms late unless said, costs in; `[lo95, hi95]` = bootstrap by coin-day. Tables: `macd-exit/new-highs-*.tsv`. 41 % of the arrivals of the market sides have no print in their own millisecond (3 051 of 7 493, the object's trades).

| row | lots | mean R | 4 ms interval | 2 ms | 0.33 % a trade | Oct / Nov-Dec | word by the rule |
|---|---|---|---|---|---|---|---|
| MAIN 2: E3, rises after +15 % in an hour or at a 24 h high | 321 | -0.55 | [-0.76, -0.34] | -0.69 | -0.62 | -0.55 / -0.54 | Below zero, not merely «not seen»: entering with the new high loses 0.55 R. At the extreme's own price without any cost it still loses 0.27 R [-0.43..-0.11]; about half of the loss is our price. Of the loss of all rises 80 % falls in the first 100 ms. The word is true for a high retaken inside the same burst and not shown for one retaken after a pause; in 192 of the 321 lots the print is no new high (table below). |
| E0, rises | 741 (+8 open) | +0.22 | [+0.05, +0.38] | +0.50 | +0.07 | +0.14 / +0.26 | row |
| E0, falls | 697 (+7 open) | +0.22 | [+0.06, +0.38] | +0.46 | +0.08 | +0.31 / +0.16 | row |
| E3, all rises | 748 (+1 open) | -0.53 | [-0.67, -0.40] | -0.61 | -0.61 | -0.57 / -0.51 | row |
| MAIN 3 (row): ordinary - wild, E0, rises, borders 3 / 15 | 513 / 75 | +0.12 | [-0.38, +0.61] | - | - | -0.25 / +0.30 | row; 2.8 SE = 0.71 R, above 0.4 R: not decidable. The four classes are not told apart, on rises or on falls: a shuffle gives the same spread in 22 % and 35 % of the draws. At the engine's real price all eight lie between +0.04 and +0.19 R. The borders were chosen on the site's trades of the same days. |

**MAIN 2 by the delay of the new extreme after the bounce print** (the verifier's cut at 10 ms, chosen after the sums, seen days):

| lots | n | sum R | mean R | 2.8 SE |
|---|---|---|---|---|
| MAIN 2, within 10 ms | 136 | -166 | -1.22 [-1.51, -0.96] | 0.39 |
| MAIN 2, later than 10 ms | 185 | -9 | -0.05 [-0.29, +0.21] | 0.36 |
| all rises, within 10 ms | 286 | -274 | -0.96 [-1.16, -0.75] | 0.29 |
| all rises, later than 10 ms | 462 | -126 | -0.27 [-0.43, -0.12] | 0.23 |

In 192 of the 321 lots (412 of 748 rises) the price had already been beyond that extreme before, median 52 bps: the order rests at an older extreme and the print that fills it is no new high.

- The price goes back after the new extreme: -0.53 R after 10 s on rises, -0.46 on falls. A stop twice as wide or under the bounce does not turn it into a gain.
- E0 on / off the engine's list: rises +0.18 (554 lots) / +0.34 (195), falls +0.09 (518) / +0.58 (186). By month, Oct / Nov / Dec: rises +0.14 / +0.05 / +0.39, falls +0.31 / -0.18 / +0.37. On rises 147 of 160 R come from 494 lots outside the engine's armed windows; the engine's own 217 make +0.04 R [-0.27..+0.38].
- E0 here is at every blow of the object; the engine armed 424 of these fills, so it is not the engine's money.
- **Why 5** (`step.tsv`): The curve is of first blows: it holds the same extreme for 916 of 1 718 rises and 952 of 1 902 falls of 5 %, so it does not describe today's order. E0 R, both sides: jump at 5 % +0.15 R, 0.90 of its error, rank 6 of 25, shuffle p95 1.80. No step of 0.5 R or more seen at 5; smaller ones are not excluded (chance to see 0.3 R 59 %, 0.5 R 87 %: the critic's). Give-back 30: no step seen at 5. a `curve.tsv`, c `noise.tsv` and `bunching.tsv`, d `round.tsv`, e `liq.tsv`. No step (+0.01 R [-0.27..+0.29] beside the line of size), no slope (+0.04 R a doubling [-0.09..+0.17]), no crowd at 5 %, no effect of a round price. The cost of a lot falls from 0.15 - 0.17 R at 2.5 - 3 % to 0.07 - 0.09 R at 5 - 6 %.
- **Bunching, the day's open** (`bunching.tsv`, made again: its rows were empty by a wrong column name): at 5 % 167 / 653 (at the centre / beside), ratio 1.02, p 0.41; at 10 % 127 / 467, 1.09, p 0.21; Holm over the nine tests redone. No crowd at 5 % stands.
- **The one crowd: the coin's own limit of a market order** (`marketTakeBound`), 31 / 75, ratio 1.65, p 0.015 against the price 60 s before (outside the nine tests). Against the price one second before it is 31 / 32, ratio 3.9 (the verifier's look, not in the protocol): 28 coins, 31 coin-days, 27 on coins with a limit of 15 %, 4 with 10 %. Blows stop at a border of the exchange, at 15 and 10 %, not at 5 %. A candidate: seen days, 31 of 20 417 blows.
- **Not computed:** E2 in the bracket is not run: the first step has 364 and 320 fills, 2.8 SE about 0.34 R; the engine's `wx=2` answers it with the real exit.

## A rise pays after a bounce

critic's count, seen days, H-500, no longer a candidate: split by price step and size of the blow its sign changes, one band of eight is off zero (critic, `tk1125-critic-2026-12-23-meta-reading.md` § 4); PS-1508 carries it as a label without a word; its test is new days

Split by what a smaller blow (2.5 % in 1 s, same side, the minute before) had done before our blow: the same run without a 2 % bounce, or a bounce first and then the new high. All of it is known at the time of the blow.

| R a lot | in one run | after a bounce of 2 % | difference |
|---|---|---|---|
| rises, bracket | -0.07 (326) | **+0.50** [0.26..0.77] (316) | |
| rises, engine, real price | +0.02 | **+0.24** [0.03..0.50] | +0.22 [-0.07..+0.52] |
| **rises of 4 - 5 %, engine: other blows, not used to find it** | **-0.20** | **+0.18** [-0.08..0.49] | **+0.39 [-0.02..+0.83]** |
| falls, bracket | +0.19 (265) | +0.37 (332) | |
| falls, engine, real price | +0.13 | +0.23 | +0.10 [-0.18..+0.36] |
| falls of 4 - 5 %, engine | +0.12 | -0.01 | -0.13 [-0.43..+0.16] |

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
