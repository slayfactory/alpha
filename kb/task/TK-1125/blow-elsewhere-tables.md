# TK-1125: the blow entry outside the list — the reading (PS-1477, amendment 1 = PS-1478)

Branch `t3/tk1125-elsewhere-read`. Protocol `macd-exit/blow-elsewhere-prereg.md` and `blow-elsewhere-amend-1.md` on `t3/tk1125-regs`. Numbers only: no verdict, no label.

## Command

```
systemd-run --unit=tk1125-elsewhere-read --collect -p MemoryMax=16G bash /data/tk1125/elsewhere-read/read-elsewhere.sh /data/tk1125/blow-elsewhere/run /data/tk1125/blow-elsewhere/read
```

Script `tools/p42/tk1125/read-elsewhere.sh`. Binary `/data/tk1125/elsewhere-read/alpha-wickentry`, md5 `ae87364bcbbd2430727ff2e188696146` (built from `50d641d48`; `913115bee` after it is a type alias only). `rerun.sh` beside it redid step 0 and the stop tables from the stored walk (no fetch) and the test on the map run.

Order: `--model-only` (step 0, no book) → walk → tables. Step 0 not above 0: only the stopped lots are walked (`--only-how 4`) and read (`--stops-only`). A book hour the store lacks is fetched, answered from memory, never written.

## Run checks

- Four grids, `rc=0`; 0 LYNUSDT in `fills.tsv` and `blow-orders.tsv`; `fills.tsv` has 22 columns, the map run's header.
- Grid 0, cell 12 (`read/gate-counts.txt`): old fills 397, matched in entry and exit 397, another price 0, only old 0, only new while armed 0.

## Step 0 (`read/out/step0.tsv`, a grid)

| cell | group | fills | trades on one deposit | model $ | model less 0.17 $ a trade | model $ a trade |
|---|---|---|---|---|---|---|
| X3 `q-be4-w1000` | O | 615.5 | 477.5 | +45.0 | **−36.19** | 0.094 |
| X3 | I | 228.75 | 222.25 | +342.5 | +304.75 | 1.541 |
| twin `q-be5-w1000-bb2` | O | 744.5 | 526.5 | +46.1 | **−43.45** | 0.088 |
| twin | I | 271.25 | 260.5 | +348.6 | +304.29 | 1.338 |
| only the twin has | O | 123.25 | 50.75 | +9.9 | +1.30 | 0.196 |
| only the twin has | I | 52.0 | 47.75 | +53.3 | +45.16 | 1.116 |

Both O sums are not above 0: by § 3.0 no book was fetched for MAIN 1 or its twin. So there is no real price, entry table, cut or first table of MAIN 1 and the twin, and no real $ for the fills only the twin has.

## MAIN 2 (`read/out/main2.tsv`): every stop exit of X3, no deposit; the book at exit + 150 ms less the book at the exit

| group, side | lots a grid | $ a grid [band] | mean a lot, at exit → after | worst twentieth | worst |
|---|---|---|---|---|---|
| O, both | 590.5 | −36.3 [−285.2 .. +179.1] | −5.29 → −5.35 | −13.05 → −14.10 | −36.98 → −42.28 |
| O, long | 319.25 | −98.4 [−322.2 .. +59.4] | −5.21 → −5.52 | −14.37 → −14.68 | −36.98 → −42.28 |
| O, short | 271.25 | +62.1 [−33.0 .. +194.1] | −5.39 → −5.16 | −13.05 → −13.51 | −32.90 → −23.14 |
| N, both | 191.25 | +2.0 [−174.6 .. +151.6] | −5.09 → −5.08 | −12.65 → −13.07 | −32.90 → −23.14 |
| H, both | 399.25 | −38.3 [−156.6 .. +76.3] | −5.39 → −5.48 | −14.56 → −14.84 | −36.98 → −42.28 |
| I, both (seen) | 202.0 | +82.3 [+44.1 .. +123.9] | −5.44 → −5.01 | −11.19 → −10.44 | −22.99 → −24.92 |

Known share 96.5 – 99.0 %; pairs on one book row: 2 lots a grid in O (the band without them is the same). The I row equals the figure the protocol expected (+82 [44 .. 123]).

## § 4b (`read/out/later.tsv`): trigger + N ms, one deposit, both sides

| cell | group | 150 ms (= exit + 50) | 250 ms (= exit + 150) |
|---|---|---|---|
| X3 | O | +41.0 [+3.5 .. +80.1], 404 lots | +133.4 [−5.1 .. +293.8] |
| X3 | N | +7.9 [−10.6 .. +27.4] | +52.6 [+0.9 .. +112.2] |
| X3 | H | +40.8 [+10.9 .. +75.1] | +86.3 [−39.8 .. +236.8] |
| X3 | I | +55.8 [+16.5 .. +108.2] | +85.9 [+44.8 .. +132.2] |
| `a-be4-w1000` | O | +81.2 [+8.0 .. +164.9] | +261.9 [+103.2 .. +439.6] |

Other moments, sides, parts: the file.

**The two «0.15 s later» readings differ on O** (MAIN 2 −36, § 4b +133). They are not the same object: MAIN 2 is every stopped lot and the book 150 ms after the exit print (the protocol's words); § 4b is the lots of one deposit and the book at the first print of our exit side from trigger + 250 ms (the engine's delay). On the same 3 116 walked stopped lots of cell 12 (all grids): book at exit + 150 ms −0.55 bps a lot, § 4b's 250 less 100 ms +11.16 bps (model +6.43); the walk's 100 ms row equals the stored exit on every lot.

## Deviations

- `read/out/step0.tsv` with X3's O sum existed (13:07 srv time) and the sum stood in my thread's text before amendment 1 reached me. The twin's step 0 was computed after it (first by the previous binary with the two names swapped, then by the reader itself: the same −43.45).
- «4 December» was cut by the GMT+4 day until `50d641d48`; now by the GMT date of the fill, with a second row without 22:46 – 23:10 GMT. No outside table had used it (step 0 stopped before the first table).
- Tables are not under a minute: on the map run step 0 92 s, tables 93 s; on the outside run step 0 186 s, stop tables 163 s (8 cores, load average 9 from other runs).
- A fault found on the map run and fixed before the reading: a missing next day dropped the day's tape marks (350 lots); now 0.

## What the tables are made of

- Groups: I = inside an old window, armed and ranked at the blow (the engine's selector, `blowgate::OldWins`, top 25, arm 2880:0); H = a coin of some old window, this blow not I; N = a coin of no old window; O = N and H with one deposit.
- The rule: `max_1s` of the engine up to the bounce print. Account: the first order sent holds the 500 $ until cancelled or its lot closed (`fill` rows: the first fill).
- Price: the book; without one, the model less the mean of the worst quarter of the gaps of the volume band; above 15 % unknown the row is `not counted`.
- Price step: `step_e8` of the day (`days.tsv`) over our entry price, bands under 0.01 / 0.01 – 0.03 / 0.03 – 0.1 / 0.1 % and more, model and real side by side (`steps.tsv`).
- § 4b: trigger = `t_out_ms` − `mx_stop_gap_ms`; a lot whose signal would fill before the sale keeps the stop's price (`signal_first`).

## Test on the map run (group I; `/data/tk1125/elsewhere-read/map3/`)

Stored books only. Signals rebuilt 1 482 of 1 482; 100 ms rows equal to the walk 1 640 of 1 640; without a tape mark 0; order mark differs 0. Rule by first fill, model 225.75 trades / 390.9 $ (`five.tsv` 226 / 395.0: the bounce print drops 5 lots); by first order 222.25 / 345.0, real 308.7.

## Tests

- `--discard`: 60 lots of the map run, empty store directory: rows identical to the stored walk, 0 files written.
- Mutation checks (never land): items 1 – 8, 9 broken rules, 9 tests fail (`t3/tk1125-elsewhere-read-mutant`, run 51048669806); items 9 – 10, 6 broken rules (`…-mutant2`: 5 tests fail at once; the same-row rule alone, run 51063584589, fails at `same_row`).

## md5 (`read/`)

`walk.tsv` 1ed58d720a77055dc0234c7a3542ad85 · `out/main2.tsv` b02dd6389cd8712be5ed0bde2b897285 · `out/later.tsv` f839def509303681d5d6462dc576fa72 · `out/step0.tsv` d94e0365b4c5cfe7f07a8ba4a61ccd1d
