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
