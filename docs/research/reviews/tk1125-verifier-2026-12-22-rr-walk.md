# TK-1125 verifier: `t3/tk1125-rr-walk` (22.12.2026)

Head `fa23ef790a002c904365014c8306644e1a2ad9c2`; GC and Quality green on it; merge with master db444a317 without a conflict, card check of the merged tree: 0 errors. **Verdict: LAND. No fault found in the walk; what is open concerns the second pass, the download and three texts (R1 – R6).** All on the first stored grid (`run/p0`, 193 218 lots, 304 cells); no sum of dollars of the run is given or was looked at.

**Binary:** md5 987a1a13b2791984609257d59246e415. In `src/wickentry/book` the code of 584fd83a4 and of the head differ only in `walk_rr_tests.rs`. The build cache entry could not be computed again (line ends of the worktree at build time are gone), so the origin is NOT proven by the key; every check below ran on this very file.

## The six points
| | question | measured |
|---|---|---|
| 1 | each `how` at its end, fee and price | own recount of cells 167, 189, 19, 109: **1 588 lots, 0 differences** in status, size, real price, net bps, net $. All 297 risk cells: `how` 34 with 2.8 bps of fees (26 011 lots), 3 / 4 / 30 / 35 / 36 / 37 / 38 / 39 with 4.9, save the split lots of point 2 |
| 2 | `mixed` | **7 914 of 193 218 lots in 146 cells**: 7 510 in the 54 half cells, 404 in 92 `t` / `m` cells (cap pieces, at most 16 a cell, MAIN 3: 3). No false one: no fee other than 2.8, 4.9 or between; none outside a half cell without cap pieces. No mixed lot read at one price; 1 458 split lots with both pieces resting are exact as they are |
| 3 | hand-made `fills-parts.tsv` (cell 109, 141 lots) | the parts replace the lots: 141 mixed become 141 maker + 141 walked, cell 19 byte for byte the same. Size short by 1 $, $ off by 0.05, a wrong lot key, a missing piece: each stops with rc 1 |
| 4 | no new codes | distance walk, 14 cells, four grids: md5 c8da088de35e09a97b872cd88aa00cf8, equal to the stored one |
| 5 | targets | below |
| 6 | unknown books | **no cell above 5 %: largest 3.72 % (`blow-t-f0.25-k1-q1`), median 1.76 %**, all frozen feeds, none without an answer. MAIN: 2.83 / 2.02 / 1.76 %. 260 cells whole, 44 on the moments the store holds (54.7 % of the lots at least, median 99.7 %) |

## Point 5: the fill of a resting target is honest
- Every one of the 147 targets of cell 19 and of the 357 of `site-t-s1-k2-q1` has a print strictly beyond the level in the exit's millisecond. An order resting at the level is filled before a trade goes past it.
- One tick only (cell 19 / site cell): the first filling print is one tick beyond in 84 of 147 / 284 of 357; the whole millisecond never goes further in 19 (13 %) / 103 (29 %); **the whole next second never goes further in 1 (0.7 %) / 19 (5 %)**.
- Prints strictly beyond the level within 1 s are worth less than the order in 3 / 25 lots: there the fill rests on prints AT the level, where the queue is unknown.
- The card's sentence is right. My recount through `book quotes`: the resting side is short in 132 at the fill, 70 at +20 ms, 65 at +50, 64 at +100, 59 at +1 s; quantiles -112 / -22 / -0.2. The book is 14 ms old at the median: the sweep is not in it yet. In 123 of 147 the book itself reaches the level at one of eight moments within 1 s; six of the other 24 looked at on the tape: 9 to 765 prints beyond the level.

## Open, none stops the landing
- **R1, before the second pass: the 54 `h` / `rp` cells + MAIN 3 are not enough.** The protocol counts a `mixed` lot as unknown. Then four more cells pass the 5 % limit on grid 0: `blow-t-s1-k1.5-q1` 5.24 %, `blow-t-s1-k1-q1` 5.21 %, `blow-m-s1-k1-q1` 5.14 %, `blow-m-s1-k1.5-q1` 5.08 %. In all, 91 `t` / `m` cells beside MAIN 3 have such lots. Pass all `t`, `m`, `h`, `rp` cells again, or all 304: the same pass over the tape.
- R2: the line «no known book N (x %)» of the summary leaves the `mixed` lots out (`blow-t-s1-k1-q1`: 3.38 % printed, 5.21 % by the protocol). The reader (`book risk`) must add them.
- R3: «NO real-book result for this cell» is printed for MAIN 3 because of 3 lots of 397; by the protocol they are unknown lots, not a cell without a result.
- **R4, before the full walk: the download is larger than the card says.** Grids 0 and 500 need 1 787 coin-hours; 402 are not in the store and 368 are there with a window that does not cover the moment. 402 × 5.8 MB = 2.3 GB on top of 13.7 GB, over the card's limit of 15 with two grids still missing; 28 GB of disk are free. Raise the limit on purpose, or drop the hours no list needs.
- R5: `target_summary` counts `rest_bps < 0.0`: 4 of the 136 are -1e-12 (the book stands exactly at the level). True: 132. Compare with -1e-6.
- R6: a parts file without `size_usd` passes (size from net $ / net bps), and nobody compares the blended price of the parts with the lot's `p_out`. For the engine's file: always write `size_usd`; one comparison in the gate of `rr-parts`.

## `rr_gate_c.py` (t3/tk1125-runs): the result holds
Run again: 364 of 364, 33 alone (8.3 %), 64.0 / 61.5 %. My own pairing gives the same 364; engine and replay agree on the stop in 355, the other 9 are stops of the engine only.
- Condition 2 is looser than its sentence: it takes any blow the replay gave up on the same coin and side within 300 s, not the blow of that very fill. Checked the strict way (the engine's own order in `blow-orders.tsv`, its `t_blow_ms` against the replay's `t0`): **33 of 33 stand on their own blow, given up before the fill**; for the 364 pairs the two blow times are equal to the millisecond. Put this into the script for the other three grids.
- The offset of the grid is chosen by the best fit; a fit of 0 or a tie would pass silently. On grid 0 it is clear (1 176 against 0, 0, 0). Stop when the best is not above the second.

Scope vs owner words: «соответствующий риску профит должен быть тогжа» - the target is read as a resting exit at its price, every loss exit walks the real book; met for whole lots, for halves only after the second pass. «все долэно быть на раст» - met, no Python in the branch.
Speed first: no engine run, no engine lock, no download; one or two threads on srv, 304 single-cell walks in about 6 min; for the full walk the lever is the download (770 coin-hours for two grids).

LAND t3/tk1125-rr-walk fa23ef790a002c904365014c8306644e1a2ad9c2

## Re-check: `t3/tk1125-rr-walk-2` @ `a464b79f31d134dadb54ae95dee3bde9c2ae42e0` (R2, R3, R5, R6 and the text of R4) - LAND
- GC and Quality green, merge with master clean, card check 0 errors; binary md5 cc6b5d7455d38a584bfab3564f370dfc = this head's code (cache key 60ca13d1… computed again). Unknown share with the mixed lots: `blow-t-s1-k1-q1` 11 of 211 = 5.21 % and «NO real-book result»; MAIN 3 10 of 250 = 4.00 % without that sentence; cell 109 37.28 % with it. Short targets of MAIN 3: 132 of 147.
- A parts file without `size_usd`, with an empty size, or with one price moved by 3e-8: rc 1, no table written. The table of cells 3, 19, 109 is byte-equal to the old binary's, with and without parts; the distance walk keeps md5 c8da088de35e09a97b872cd88aa00cf8.
- Text only: with the same tolerance the card's 65 at +100 ms and 60 at +1 s are 64 and 59.

Scope vs owner words: no change to the first record.
Speed first: stored hours only, one thread, no lock.

LAND t3/tk1125-rr-walk-2 a464b79f31d134dadb54ae95dee3bde9c2ae42e0
