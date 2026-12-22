# TK-1125: dip or avalanche at the -1 % touch - the count (`book touch`, `book touch-read`)

Protocol `macd-exit/touch-prereg.md` (PS-1474, amended: the touch counts from the fill's own print, 0 ms). Branch `t3/tk1125-touch`. Code `src/wickentry/book/touch/`. CI (GC, Quality) green on 85bee7272.

## State (22.12.2026)
The count is run; gates (a) - (e) pass. **Nobody has read D, the fifths or the rule**: the files of `read/` were written, not opened.

On srv `/data/tk1125/touch/`: `touch.tsv` (one row a lot, level and look; md5 d3aac757df1f3685b930c605b4322f53, equal over the reruns), `gates.txt`, `hand.txt`, `read/{read.md,d.tsv,fifths.tsv,rule.tsv,verdicts.tsv,months.tsv,worst.tsv}`.

## Run
- Build: `BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/touch/alpha-wickentry build`; binary md5 **d6f92ddcbac2938c67b8350eb76e35fd** (head 85bee7272).
- Count: `systemd-run --wait --pipe --collect -p MemoryMax=20G -p WorkingDirectory=/data/tk1125 bash touch/run.sh` (the arguments of `book touch` are in `run.sh`; 6 threads). Wall **90.5 s** (10 s stored lots, 78 s count; base 114 s of the 41-cell walk); memory peak 7.3 GB.
- Tables: `./touch/alpha-wickentry book touch-read --touch touch/touch.tsv --out touch/read` (4000 draws, 2000 shuffles, seed 1125); 7 s.

## Gates
- (a) held results equal the stored walk rows lot by lot: A file 15 811 of 15 811, B and the stop cell 3 176 of 3 176.
- (b) B against cell 167, 1 588 lots: 949 touched with the same stop print; 560 neither; 74 stopped in 167 only - **B's lot netted at its fill** (nothing to look at); 4 (one fill over 4 grids, PARTIUSDT 29.10) touch at +4 ms, stop fill at +1 543 ms, not traced further; 1 (BULLAUSDT 27.10) left 167 by how 36, 51 ms after the touch. None unjoined.
- (b) sums, four grids: Y∞ of 930 touched lots 3 503 $, stored difference 299 - 167 at equal size 3 549 $. By class (Y∞ / stored): same print 3 510 / 3 364 (24 lots with no sale price sit in the stored sum only); netted at fill 0 / 390; neither 0 / -230 (holds 34 lots netted in 299 that 167 closed by time); the other 5: -7 / 25.
- (c) unknown book at the touch: F5/F7 unknown A 3 of 2 995 (0.1 %), B 24 of 954 (2.5 %). F13 unknown A 565 (19 %), B 178 (19 %): read on the known part.
- (d) test `no_mark_reads_anything_after_the_touch_print`, in CI.
- (e) `hand.txt`: one lot a set, prints around the touch print and the two books; both sale $ recomputed from price and fees by hand, equal (-2.01 $, -6.90 $).

## Counts of touches at -1 %, a grid
| set | long | short | expected by the critic |
|---|---|---|---|
| A | 354.5 | 394.2 | 345 / 386 |
| B | 119.0 | 119.5 | 116 / 116 |

Book row older than the fill: A 1 035 of 2 995 (35 %), B 217 of 954 (23 %). Levels 0.5 % and 2 %, the look at +1 s and lots out before it: `gates.txt`. No lot without its tape.

## Definitions the code chose where the protocol is silent
- The day's coin list (F11): coins with a context window starting in the 24 h before.
- Set A has no blow order: its blow starts at the fill; F8 = distance of the entry from the centre.
- F5: depth within 1 % beyond the last price, linear between the book's bands.
- F16: the 24 h extreme, whole minutes at the far end.
- A blow (shuffle): one coin and side, fills chained within 60 s.

## Next
The reading of `read/` by the coordinator / critic.
