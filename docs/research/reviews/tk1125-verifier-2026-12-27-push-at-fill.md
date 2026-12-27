# TK-1125 verifier, H-605: does the push still run when a late fill comes

`t3/tk1125-push-at-fill` @ d22b0f0853ddfc8058e7206f511e698551241cc9, page `kb/task/TK-1125/push-at-fill.md`, reader `looks/src/fastturn/push.rs`.

**Verdict: LAND.** My rebuild from raw prints gives the page's split on both ranges and both sets, lot by lot. No mark reads a print at or after fill less 4 ms. The page did not say what to try next; the sentence is written, on this branch.

Scope vs owner words: «надо как то придумать чтобы не втыкаться посередине палки если она еще летит» · «как взять палку ближе к ее концу, иссяканию ее инерции» get an answer for the late fills on the fine step (these six marks do not tell); the two quotes were missing on the page, added on this branch.
Speed first: stored lots and the tick store, two threads, 71 s for the seen days and 160 s for February - July; no engine, no lock.

## The main mark, late lots, fill less 4 ms

Own reader of the tick store, own charge, own thirds, 10 000 draws by 3-day blocks.

| | mine | page |
|---|---|---|
| fine, seen | +0.06 [-0.42 .. +0.58] | +0.06 [-0.42; +0.59] |
| fine, February - July | -0.27 [-0.71 .. +0.14] | -0.27 [-0.71; +0.13] |
| every contract, seen | -0.35 [-0.66 .. +0.12] | -0.35 [-0.65; +0.12] |
| every contract, February - July | -0.26 [-0.45 .. -0.07] | -0.26 [-0.45; -0.07] |

- Borders 0.551 / 0.786 and 0.572 / 0.832; lots, R and minuses of every group equal to the last digit printed.
- **Lot by lot:** all 5 283 + 12 445 lots matched. A100, A20 and A300 at fill less 4, A100 at fill less 10 and at the fill differ by 0.00005 at most (their rounding), the $ by 0.0005.
- A20 and A300 as well: seen -0.01 and -0.08, new -0.08 and -0.12, as on the page. Q, V, M not rebuilt; their code read.

**Look-ahead.** Mine reads prints stamped strictly before fill less 4 ms, and theirs is equal on every lot. The check can see a leak: with the prints of that one ms let in, the seen split goes from +0.06 to -0.23. A test puts prints at and after the moment and asks all six marks to stay.

**The plan came first.** Marks, borders and reading rule pushed 05:22, numbers made 05:39 - 05:42; the text above the results is unchanged. By that rule the fine step does not split, so no cancel rule was run: right.

**Trials.** 40 rules before, none added; 18 readings, one named, on two sets and on late and sooner lots: said. The every-contract row is named as read after the numbers: said.

## What pays, and what to try next

$ before the deposit, mean of four grids:

| lots | seen: lots, R, $ | February - July: lots, R, $ |
|---|---|---|
| fine, filled inside 50 ms | 215, 0.74, 793 | 629, 0.62, 1 947 |
| fine, late | 198, 0.22, 222 | 499, 0.08, 198 |
| coarse, inside 50 ms | 276, 0.09, 117 | 1 020, 0.58, 2 950 |
| coarse, late | 632, 0.08, 252 | 962, -0.01, -44 |

- The part that pays is the fast fill into a full push (203 of 215 and 599 of 629 in the high third, +0.68 and +0.63 R): 78 and 91 % of the fine step's $. The page says the first half; the second, the next step, is the sentence added: more fills of the fast kind (H-607 / H-608 read by new lots inside 50 ms), not another filter on late ones.
- The coarse contracts alone (new here): high less low -0.35 [-0.68 .. +0.23] and -0.31 [-0.53 .. -0.09]; the low third +0.28 and +0.12 R, the high third -0.08 and -0.20 R. A direction read after the numbers, for a rule of its own on fresh days.
- One caveat to the fast part: on coarse contracts it paid 0.09 R in October - December against 0.58 in February - July.

## Merge and gates

Clean with master 1f63577f7; **clean too after `t3/tk1125-december-regime` is in** (`git merge-tree`). Only the card is shared: this branch does not touch `looks/src/main.rs` (the brief says both do), its code stays inside `looks/src/fastturn/`. The two were not compiled together. GC and Quality green on the head. No Python in the diff; the `# Glue:` line of `run.sh` is true. `kb.py check`: 0 errors.
Own code and outputs: `kb/task/TK-1125/december-push-verify/`.

LAND t3/tk1125-push-at-fill d22b0f0853ddfc8058e7206f511e698551241cc9
