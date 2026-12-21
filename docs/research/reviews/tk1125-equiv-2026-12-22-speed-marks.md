# TK-1125 Equiv: `t3/tk1125-speed-marks` @ a30ae7828 against master 379a1d898 (speed lever L2, the marks skip flat seconds)

Equiv: a30ae7828 07b955cd4ee5df34ed976a3ecfc7bb6b

Owner words: «прокачать движок так чтобы все считалось супер быстро» · «скорость аксиома». Plan: `tk1125-critic-2026-12-22-engine-speed-plan.md` § 2 L2.

## Change
`marks::PortSeries` keeps only the active stretches (a lot open or a net booked). `span`, `breaches`, `retune::risk::label` and `block_calmar` visit the active seconds, the first second of each flat gap and the first second of each UTC day. `retune/margin.rs` is unchanged: it reads the series through `breaches` and `len` only.

## Proof by test (CI)
Today's dense functions, copied unchanged from 379a1d898, are the test reference: `marks_tests.rs` (every second, spans, breaches; 60 random lot sets, sorted and unsorted) and `risk_tests.rs` (`label`, its rows and day rows; 40 random lot sets). Every output is compared by bits.

## Byte check on srv (measured, 21.12.2026 UTC)
- Old: `alpha-wickentry`, md5 597961d329b942da54aeb2a61e3e0169 (379a1d898). New: md5 06dc98b6d28568394dea2f1bd9bee272 (a30ae7828). Both built by `tools/p42/build-srv.sh`, kept in `/data/tk1125/speed-marks/{base,new}/`.
- Driver: `/data/tk1125/equiv-probe/heads/equiv_heads2.sh sm-base=<old> sm-new=<new>`, probes j / stop / macd / macd2, under the engine lock.
- Result: 32 of 32 files of the driver byte-equal (`guard.py equiv`, scope `wickentry-retune`, private ledger). All `*.tsv` of each run, `risk.tsv` and `risk-days.tsv` included: 10 of 10 in each of the 4 probes. `risk.tsv` has 133 / 249 / 37 / 33 lines.
- The old binary on probe j equals the stored output of master 45c22f351 (8 of 8).
- The dump pass below: 16 of 16 files byte-equal in each round (`risk*.tsv`, `marks.tsv`, `margin*.tsv`, `fills.tsv` among them).

## Speed (measured)
Pass: `retune run --stage dump-site --threads 8 --marks --dump-fills --no-overlays`, coin-out set, 39 cells of `retune-macd/bar100/coinout/H-H-p0`, order old, new, old, new in one engine lock hold.

| | old r1 / r2 | new r1 / r2 |
|---|---|---|
| `marks_of` wall, s | 4.91 / 5.65 | 0.19 / 0.22 |
| `marks_of` CPU, s | 27.48 / 30.89 | 0.66 / 0.65 |
| pass wall, s | 33.8 / 35.3 | 28.2 / 28.7 |
| peak RSS, MiB (0.1-s samples of `VmHWM`) | 5400 / 5771 | 5541 / 5641 |

- The machine was not quiet: load1 at the four starts 5.3 / 7.3 / 8.4 / 9.3 (it includes the preceding pass of this same series).
- Peak memory does not move: the coin loops set it, not the marks.

## Not covered
- Probes and the pass run with the keys they name; a key outside them changes which lots exist, not how the series is read.
- MACD grids with many more lots a cell (M0) were not timed; `add` and `margin` still grow with the lots.
