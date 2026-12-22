# TK-1125 verifier: `t3/tk1125-risk-reward` (22.12.2026)

Head `c122d85c8f0620914e659bc53909067aed650260`; GC and Quality green on it; merge with master 4a05977c6 without a conflict, card check of the merged tree: 0 errors. **Verdict: RETURN: three short code lines (C1 – C3), then the texts of T1 – T11 in the same round.** The exits themselves are right: no look ahead, touches equal to the tape, `b` equal to the cell without `rx`, the account counted again without a difference.

**Binary:** md5 f66cb3cf4e2e30558b118af1359f90fd is built from this head's code. The build cache key, computed again from the build inputs of the worktree at this head (tag `fa65625eb`), is the entry under which that binary lies (93939df4…). After `fa65625eb` only two documents changed. C1 – C3 make a new binary: new md5 in the card, `run-rr.sh` and the protocol.

## To fix in the code
| | where | what | size, measured on phase 0 |
|---|---|---|---|
| C1 | `engine.rs:1997` | the resting target is not under the volume cap: the guard `x.how == 0` never lets `how` 34 into `cap_exit`, though `cap_exit` has a role for `HOW_RR_TGT` and gets `rr` (dead code). The card names only the halves of `h` / `rp` as not capped | 0 split exits in 150 (blow, 1 %, 2 R) and 358 (site) targets; by the size of the entries' own cap about 2 – 3 % of the lots. It is MAIN 3 |
| C2 | `riskexit.rs:764` | MFE / MAE take in the prints of the fill's millisecond that came BEFORE the fill (`excursion` with delay 0 starts at the first print of that ms). The card says «from each lot's own entry» | 12 of 60 random lots of the main cells differ from the tape by more than 0.005 R; an MFE above a level the lot never touched: 13 of 395 (`s`), 11 of 389 (`b`), 35 of 1 255 (site `b`), worst 4.2 R. No dollar moves; МПП in risks is printed for every cell |
| C3 | `riskexit.rs` `lot_usd` | size = min(D, D × Q / stop); the brief says the stop WITH both fees, and the follow protocol sizes so | the planned loss is 5.245 $ at a 1 % stop, 5.16 at 1.5 %, 5.05 at 5 %, not 5 $; with the fees 476.6 $ instead of 500 $ at 1 % |

Fixes. C1: `matches!(x.how, 0 | HOW_RR_TGT)`, with a tape: the prints beyond the target match half of the lot → half leaves at the target, the rest goes on under the same stop and target. C2: start at `ie`, as `touches` does, with a tape: a print 3 R away before the fill in the same ms gives MFE 0. C3: divide by `r + (MK + TK) / 1e4`; the levels stay on `r`. All callers go through this function, the `_2q` rows too. If the coordinator wants the size without the fees, C3 becomes one sentence in card and protocol: «the size is taken from the stop alone; both fees (0.049 %) come on top: 5.25 $ at 1 %».

After it the gate runs once more (74 s) with the base rows 102, 104, 111, 112, 116 and 0 in the same call (about 5 s more).

## The four points asked for
1. **First touches against the tape: equal.** I read the tick store on my own (reader of TK-816, levels from the entry price and R): 48 one-lot positions, 24 long and 24 short, 19 with −1 R and +2 R both touched, from `b`, `s`, `t` on both entries. All seven times equal to the ms in 48 of 48.
2. **A stop reached while the break's order flies: honest, one rule for all.** It stands before any difference between forms; the side enters only as the sign. The earlier fill wins, a tie goes to the stop: the engine's rule without `rx`. The code was right; the expected value of the hand tape was wrong. What is left to the good side: a stop triggered less than 100 ms before the break's fill loses to it: 1 of 256 lots with −1 R touched in `b` (blow, left at −0.7 R), 0 of 569 on the site, 0 in `t`.
3. **`s − b` on the site:** gate 4 of the card says it plainly («not a paired difference»), but not where the reader looks for the cells; T4.
4. **Base rows that only parsed:** `rx` off leaves master's code in force, and the keys have tapes (`bw=10000`, `bf=100`, `hs=1;zn=3`, 12/104/42). A parse does not show: a refusal at run time that stops the grid, the tables of `--marks` for a row with `hs=1;zn=3`, time and memory of `bw=10000`. Nothing false could come out unseen of 17, 102 and 104, for which the replay is known. So: into the gate of the new binary, lots of 102 and 104 against the critic's replay.

## Checked, right
- **No look ahead:** stop, target, moved stop and break act only on prints after they are live (target and moved stop 50 ms after the fill / print; the break at the bar's end + 100 ms). The first stop needs no order in the book: it is triggered by a print and fills 100 ms later (median 105 – 112 ms, longest 2.7 s: no print of its side).
- **`s`:** the stop never moves away from the price; `b` = own cell on 6 pairs, 5 299 lots, 20 netted, 0 other differences; a half counted once. The 4 (blow) and 11 (site) lots that ended at the first stop after a step: the step went live 15 – 56 ms after the print at −1 R, once 544; the first stop was right.
- **Size and account:** a lot filled in part is not sized up (9 of 397 blow, 31 of 1 121 site). `capped` counted again on 6 cells: positions, $, refused, cut equal; never more than 500 $ open.
- **Cells:** 304 rows on four grids, names = keys, only the grid's offset differs; the three main names in all four; the base row is 17; 117 is nowhere. The keys of keep-distance are all there after the merge.
- Loss at the stop, mean in % of 500 $: 1.11 – 1.16 blow, 0.99 – 1.04 site; worst 5.8 and 9.6.

## Texts, word for word
Card `risk-reward-keys.md`:
- **T1** (MFE / MAE): «**MFE / MAE** of a position = the widest of its lots, from the first print after each lot's own fill, in R of the position.»
- **T2** (first touches): «Checked by the verifier against an independent read of the tape: 48 one-lot positions (24 long, 24 short, 19 with -1 R and +2 R both touched), all seven times equal to the ms.» The words «first touches not checked against an independent read of the tape» go.
- **T3** (who wins): «The rule is the same for every form and side. Measured: 1 of 256 lots of `b` (blow) and 0 of 569 (site) left by the break after a print at -1 R.»
- **T4** (cell file, under the main cells): «`s - b` is read as a difference only on the blow entry (397 = 397 lots). On the site entry the two cells hold different lots (74 only in `b`, 1 only in `s`): each is read by its own level, the `-kd` pair too.»
- **T5** (halves): «The resting target is capped by `fc` like the ladder's take; `h` / `rp` halves are not.»
- **T6** (moved stops): «Two steps within 50 ms: the later one's time counts for both. A step reached while the break's order flies is not read.»
- **T7** (account): «A position may open in the ms another one closes; `book read` keeps 100 ms between them.»
- **T8** (size): «size = min(D, D x Q% / (R + both fees)); levels and the R of the tables are the stop distance alone.» And in the `rq` line: «x1.05 at 1 %, x1.55 at 1.5 %, x2 from 2 %».

Protocol `risk-reward-prereg.md` (draft of 8ba73285d):
- **T9** § 3: «Size = 500 $ × 1 % / (stop + both fees), 500 $ at most: 477 $ at a 1 % stop.» And «(the base; form `rx=b`, still to be written, …)» becomes «(the base; form `rx=b`, …)».
- **T10** § 2, a new (e): «The three main cells and their site twins ran once on grid 0 as gate cells before the registration (22.12, `out-gate`); their model dollars are in the gate's tables. Rules and cells were fixed before; grid 0 is not a fresh look.» The middle sentence holds by the commits: questions, main cells and reading stand since 23986d79c (05:33 UTC), the stored gate ran at 06:49 UTC, and 8ba73285d after it touched § 3 only (md5, names, the three `-kd` rows).
- **T11** § 4 (e): «The real book reads `how` 34 as a resting exit and each half as an exit of its own; until `book walk` does, MAIN 3 and the cells `h` / `rp` have no real-book number.» On `t3/tk1125-book-rust` @ ddc7c6333 only `how` 0 and 21 are resting exits: a target would pay the taker's fee and walk the book.

Not checked: grids 250, 500, 750 (nothing ran on them); the 1 – 6 touches a cell without an excursion of the same size (rounding).

Scope vs owner words: «соответствующий риску профит должен быть тогжа» - every form names its stop and its target or steps, met; «у нас должна быть сниженная позиция» - the size falls with the stop, the fees are missing in it (C3); «в ЛЮБОМ случае ослабить убыток» - `s` moves the stop only toward the price, met. Beyond his words: the volume cap and the one deposit, both named in the protocol.
Speed first: one pass over the tape for all cells (gate 74 s), the run is about 18 min for four grids; the fixes cost one build and one gate, no new pass.

RETURN t3/tk1125-risk-reward c122d85c8f0620914e659bc53909067aed650260: C1 target outside the volume cap, C2 MFE before the fill, C3 size without the fees; texts T1 - T11

## Re-check: head `b56c9ba01abba73089f540bb0728e0114c77bf1f` (22.12.2026)

**Verdict: LAND.** C1 – C3 are right, T1 – T8 stand word for word. GC and Quality green on this head; no conflict with master 7cf37ff3c, card check of the merged tree 0 errors. Before the registration three sentences of the protocol have to change (P1 – P3 below); none of them needs new code.

**Binary:** md5 596e1be75693becd06de82b7184f72bb is this head's code: the cache key computed again from the head's files with the tag `303d804fb` is the entry that holds it; after `303d804fb` only the card and two glue scripts changed. md5 of the four cell files and of the names unchanged, equal to card, protocol and `run-rr.sh`.

| point | result |
|---|---|
| C1 cap on the target | on the tape, main `t` cells of both entries: all 457 whole targets had enough matching prints in their second; the blow's 7 split ones had too few (7 of 7). Split by the gate: 7 of 397 lots (blow), 44 of 1 121 (site) |
| C2 excursions | 60 random lots: 57 equal to the tape; the other 3 differ only by prints of the exit's ms after the exit, which are not the lot's. No MFE above a level that was not touched (before: 11 – 35 a cell); one control lot is left whose average holds lots of an earlier window |
| C3 size | 5.000 $ planned at 1 % and 1.5 % in all eleven `rq=1` gate cells; no lot above the plan; 390 of 397 at it, 7 cut by the volume cap. At `rq=2`: 5.245 $ at 1 % (500 $ limit), 7.745 at 1.5 %. `_2q` goes through the same function |
| keys off | 4000 / 4030 / 4034: byte-equal to the stored fills |
| base rows | 17, 102, 104, 111, 112, 116, 0 ran; my own pairing with the critic's replay: 364 of 364 for 17, 102 and 104 |
| T3's counts on the new gate | 1 of 256 and 0 of 569, as written |

**The start script `run-rr.sh`**
- Coins (132, LYN out), blocks, threads and output tables are those of the gate. md5 lines right.
- **`--timeout-s 1500` is not a time limit.** It is the tape kept after a window's end before an open lot is closed (`how` 3). The gate and all stored runs use 600. I ran the gate cells once with 1500: of 46 cells 39 are equal lot for lot; the four control cells without a real target move, and in `site-t-s1-k2-q1` (and its `-kd` twin) 2 (1) lots that end with the tape end 15 minutes later. No lot appears or disappears, the three main cells are equal. So 1500 may stay, but it has to be said (P2). The run itself has no time limit.
- **Memory fits:** 5.7 – 6.0 GB with 5, 14, 46 and 48 cells (170 000 lots in the last), so it does not grow with the cells; 5.8 GB with 1500 s. Limit 40 GB.
- **Disk fits:** about 0.25 GB a grid (model from 42 MB for the gate), 1 GB for four, 29 GB free.
- **Time:** 14 – 17 thread-seconds a cell under today's load give 9 – 11 minutes a grid, 35 – 45 for four (model); the card's 18 minutes hold for an idle machine.
- **The start line in its head is fragile.** `flock … systemd-run --wait --pipe` hangs on the ssh session: if that drops, the lock is free while the engine goes on, and the first `echo` into the dead pipe stops the script (`set -e`) after the current grid. Better: `systemd-run --unit=tk1125-rr-run --collect -p MemoryMax=40G flock /data/p42-engine.lock bash /data/tk1125/risk-reward/run-rr.sh`, output in the journal.

**Decide before the start: the engine writes no parts.** `book walk` (`t3/tk1125-rr-walk`) reads `fills-parts.tsv` for lots that leave in more than one piece; this binary does not write it. Without it the 54 cells with a half (30 `h`, 24 with `rp=0.5`) get no real-book number, and 3 of 397 lots of MAIN 3 (capped target, then the stop) no real price. The three main questions can be read. If the 54 cells matter, the file comes first (new binary, one gate); otherwise they stay at the model price for good or need a second run.

**Protocol, word for word** (T9 stands; draft cb1496bdf)
- **P1** § 2 (e): «Rules and cells were fixed before» is not exact any more: the size, the cap and MFE changed after the first gate. Text: «(e) The three main cells and their site twins ran twice on grid 0 as gate cells before the registration (22.12, `out-gate`); their model dollars are in the gate's tables, and the gate log prints sums of two of them at twice the size. Questions, cells and reading were fixed before. Three things of the engine changed between the two gates, from the verifier's reading of the code and not from a sum: the size with both fees, the volume cap on the target, MFE / MAE from the fill on. Grid 0 is not a fresh look.»
- **P2** § 3, after the sizes: «The tape is kept 1 500 s after a window's end (gate and stored runs: 600 s); a position still open there is closed at the last print and counted apart. On the gate cells this moves no lot of the main cells.»
- **P3** § 4 (e): «`book walk` reads `how` 34 as a resting exit. A lot that left in several pieces has a real price only with the engine's `fills-parts.tsv`; without it the cells `h` / `rp` have no real-book number, and the few capped targets that then stopped (3 of 397 on grid 0 of MAIN 3) count as unknown.»

**Card, with the next commit, not before the start:** the formula of the `rq` line still divides by the stop alone: «A lot grows by min(D, 2DQ / (R + both fees)) / min(D, DQ / (R + both fees))» (the numbers beside it are right); the tail of 1 500 s; the time.

Not checked: grids 250, 500, 750; forms `m`, `r`, `h`, `rn3`, `rp`, `rs` have hand tapes and parse, but none has run on real data. A crash there would stop the run loudly; the first grid shows it.

Scope vs owner words: «если у нас 5% стоп у нас должна быть сниженная позиция при этом чтобы например мы тратили при этом стопе 1 или 2%» - met: 5.00 $ of 500 $ at every stop the 500 $ do not cut; «соответствующий риску профит должен быть тогжа» - the target now leaves only by what the prints could fill.
Speed first: one engine call of 169 s (the gate cells with the run's tail, my files removed), the rest from stored tables; for the run the lever is an idle machine.

LAND t3/tk1125-risk-reward b56c9ba01abba73089f540bb0728e0114c77bf1f
