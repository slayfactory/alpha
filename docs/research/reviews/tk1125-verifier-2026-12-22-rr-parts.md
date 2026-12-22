# TK-1125 verifier: `t3/tk1125-rr-parts` (22.12.2026)

Head given: `d7841e35f79c070f2dd29619faecd5b4a45732f4` (GC and Quality green; merge with master db444a317 without a conflict, card check of the merged tree: 0 errors). While I read, the branch moved to `700c9d0874f813ed2a9ab6b8601adb0b4d02c010`: scripts and card only, no Rust; read as well, its CI was still running. **Verdict: no fault in the code. LAND after the gate; the gate log did not exist at 08:18 UTC (the registered run was on its third grid).**

**Binary:** md5 ab7af90e4a829ddb7e852dd9c1bf0e73 is built from the code of `61575887b`: the build cache key computed again from that commit's files is the entry under which it lies (f19af167…). After it only two lines of `riskexit_tests.rs` changed.

## Read in the code
| question | answer |
|---|---|
| the pieces make up the lot | `cap_exit` books each piece with the same share it adds to the row's `net` and `p_out`; the half and its rest come out of the very expression that makes the blend (`w`, `1 - w`). Size = 500 × `w` × share, $ = net × size, fees inside each piece's own net (2.8 resting, 4.9 taker) |
| half + a rest under the cap | cannot happen: the cap takes only exits 0 and 34, the rest of a half never leaves by either. On grid 0 no `h` / `rp` lot has a cap piece together with a half |
| the first piece | its print is the index `k` of the print strictly beyond the level, in all four places that fill the half (walk, bar end, already through, carried over a new average); its price is the level, or the taker's price for 35 |
| no other table can move | the row's `net`, `p_out`, `how`, time are computed as before; the new fields are read by the new file only |
| hot path | without pieces: one `clear` a window, no allocation, nothing an event. The lot's record grows by the two halves; the registered run peaks at 7.3 GB of 40 |
| a lot walked again under a new average | its pieces are replaced (three places); no test for it. In the cells of the second pass only `blow-witness-s5-k2-t` ever holds two lots at once |
| netted lots | get no pieces; grid 0 has none in the 165 cells |

## Measured without the engine
- **Joint test** with the writer's own header (cell 109, 141 lots in two pieces, cell 19 beside it): `book walk` of fa23ef790 reads the file by itself, 141 mixed become 141 maker + 141 walked, cell 19 the same. `rr_parts_check.py` stops with rc 1 on a missing piece, on a lot with both pieces missing and on MAIN 3's three blended lots without rows.
- **Cells:** at d7841e35f 55 rows, ids, names and rows equal to the registered files. That list left 401 mixed lots of grid 0 and 409 of grid 500 without pieces, and four `t` / `m` cells over the 5 % limit (record docs/research/reviews/tk1125-verifier-2026-12-22-rr-walk.md, R1). **700c9d087 takes all 165 cells (`t` 57, `m` 54, `h` 30, `s` with `rp=0.5` 24): rows, ids and names equal to the registered ones on all four grids, no mixed lot of grids 0 and 500 outside the list.**
- `run-parts.sh` stops on a wrong md5, on an engine error, on one differing byte of `fills.tsv` against the registered run, and on `bad` above 0. The new check also reads `size_usd` and the blended price.

## What only the gate can show
`parts-gate.log` must hold:
1. `gate rc=0`;
2. ten lines `equal …` and no `DIFFERS` (the script only prints it, its own rc says nothing);
3. `parts check … lots=43227 … blended_fee=30 … bad=0`, `with_parts` between 30 and 238 (238 lots have cap pieces in the old output; fewer if a piece was empty or the lot was walked again);
4. `parts rows` between twice `with_parts` and 625;
5. md5 ab7af90e4a829ddb7e852dd9c1bf0e73.

When it is there I compare the other tables of the two gate directories too (the script takes 10 of the 25) and the pieces of cell 9012 with the tape.

## Not shown by the gate
The gate has no `h` / `rp` cell. The test of the halves checks both prices, the order in time and the sums, but not the millisecond of the first piece: one line more (`parts[0].t_out` = the print at 99). It does not stop the landing: the first grid of the second pass shows it, there I hold the first pieces of one `h` and one `rp` cell against the tape. Expected on grid 0: `lots=105509`, `blended_fee=7914`, `bad=0`; on grid 500 `blended_fee=8018`.

Scope vs owner words: «соответствующий риску профит должен быть тогжа» - the halves and the capped targets get a real price of their own; «все долэно быть на раст» - the pieces are written by the engine, the Python is a 45-line check and a row filter.
Speed first: no engine run and no lock by me; the second pass is one tape pass a grid for 165 cells, 15 min a grid at most (the 304 cells take that).

LAND after the gate: `gate rc=0`, ten `equal`, no `DIFFERS`, `blended_fee=30`, `bad=0`, md5 ab7af90e.

## The gate (22.12.2026, 08:39 UTC) - LAND `700c9d0874f813ed2a9ab6b8601adb0b4d02c010`
- The log meets every condition: `gate rc=0`, ten `equal`, no `DIFFERS`, `lots=43227 with_parts=238 blended_fee=30 unsized_rows=0 bad=0`, 548 rows, md5 ab7af90e4a829ddb7e852dd9c1bf0e73. GC and Quality are green on the head; the scripts on srv are the branch's.
- The other tables, compared by me: all 24 of the engine's `.tsv` files are byte-equal. `run.json`, `stdout.json` and `stderr.log` differ, the first two only in times; `gate-netted.tsv` is an output of the earlier gate script, not of the engine.
- **Pieces against the raw tape** (cells 9012, 9014, 9028, 9030, 106 lots): the first piece stands at the first print strictly beyond the level after the order is in the book in 106 of 106; all 230 resting pieces have such a print in their millisecond; 124 of 124 later resting pieces come later. All 548 rows: fees 2.8 for 34 and 4.9 for the stop, the last piece has the time and code of the lot's row in 238 of 238.
- Joint test on the engine's own file (cells 9012, 9013, binary cc6b5d74): 0 lots left mixed, unknown 2.80 %.
- Wall 216 s against 109 s: the machine was loaded (14.5 on 8 cores, two builds). Reading the tape, which the branch does not touch, took 1.8 times as long, the cells 2.1 times: no slowdown shown, a small one not excluded.
- Open as before: the first pieces of one `h` and one `rp` cell against the tape, on the first grid of the second pass.

LAND t3/tk1125-rr-parts 700c9d0874f813ed2a9ab6b8601adb0b4d02c010
