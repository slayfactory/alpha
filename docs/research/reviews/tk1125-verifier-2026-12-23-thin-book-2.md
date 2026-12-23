# TK-1125 verifier: thin-book @ 35fd3a2e1, re-check after the RETURN of 270c90688, 23.12.2026

**RETURN, text only: two lines. Code, tables and every number I recounted are right; no rerun is needed.**

Scope vs owner words: «не забывай проверять себя в спеке на хуйню» - the look ahead of the 3 - 4 % set is found, repaired and told; two sentences around it lost their caveat (§ 4).
Speed first: stored lots and stored book answers only, own scripts under 40 s on the PC; no engine, no lock; on srv only files read.

**My own miss.** In the record on 270c90688 I wrote «No look ahead … `fresh_3_4` moved unchanged». It moved unchanged and it did look ahead: a lot was dropped for a lot of the base or the 4 % cell filled after it. The critic found it, I did not.

## 1. The four repairs and the critic's texts
- Mine: 1 (result 1 and 2), 2 (result 5: 23 % and 37 % are our exit; «a deep book»), 3 (result 4: +0.16 and +0.12 R), 4 (attack b: S with the volume -0.77 / -0.69): all in.
- Critic's text 1: in (result 3). Text 3 old: out, the new one is named under «To try next». **Text 2: not as written, see § 4.**

## 2. The set
- Code: `opened_near(.., past)` takes 0 ≤ ours - other ≤ 60 s; the test has before, after, other side and same ms, and holds the old rule beside it. Real.
- By my own path, lots a grid of 1 092: before 31.5 (-0.76 R), same ms 34.5 (+0.06), only after 227.5 (-0.94), free 798.5 (+0.15).
- **The same ms:** «a 5 % blow is known by then» is true at our fill, not at our send. Of the 34.5 lots 9.25 have a base lot; in 5 of them the base's blow came after our order had gone. The other 25.25 have only a 4 % lot (its blow time not read). So 38 lots leave by something not known at the send, 34.5 of them in the ms of our fill.
- It moves nothing. Set by the send alone: 1 064 lots, -0.10 R; fine 315, +0.22; 3a -0.30 / -0.30; MAIN +0.30 [-0.05..0.54] (96 % of the lots have an asked book).
- **Other sets of the reader that see later data:**
  1. `recheck-kept.tsv`, rows kept / lost / new (`matched`, 60 s to both sides). As a split of a cell the sum is right; «new» alone is not what the rule adds. P01 fine: no base lot on either side 473 lots, +0.41 R; none at or before 576, +0.23.
  2. The fine step by the step of the day (`Lot::fine`) counts prints after the blow: base 408 lots, 1 039 $, drawdown 42; by the day before 413, 1 000 $, 52.
  3. `changed_steps` (55 coins) picks coins by later days; the bins by the wait and by the return before the fill are known at the fill only. Labels without a word.

## 3. Own path on the new set (own loader, fits and draws)
| | mine | note |
|---|---|---|
| every: lots, R | 1 026, -0.0931 | equal |
| fine by the day / the day before | 308, +0.2065 / 313, +0.1984 | equal |
| 3a, day / day before | -0.3108 [-0.51..-0.09] / -0.3024 [-0.50..-0.08] | points equal |
| MAIN 3 - 4 % / base | +0.2935 [-0.05..0.54] / +0.1926 [0.08..0.54] | points equal |
| S alone; $ alone; model price; six bins | all equal, both sets | equal |
| fine and 100 k$: base / 3 - 4 % / both | 199, +0.80, 793 $, 30 / 169.5, +0.46, 392 $, 29 / 368.5, +0.64, 1 189 $, 32 | equal |

All eleven tables in git equal the srv outputs (md5). The word «refuted» follows from the rule (both points above zero).

## 4. To repair (text)
1. **`thin-book.md:53`**, «mean/SD +0.13 [0.01..0.29] over the fine step» is true for both sets together only. The live rule is the base, and there the gain is not told apart: +0.03 [-0.07..0.13]; both sets with a deep book against the base's fine step: +0.07 [-0.05..0.21] (mine; the critic has the same two). In $ the deep book is less: 793 of 1 000, 1 189 of 1 319. Add: «on the base alone +0.80 R on 199 lots against +0.25, mean/SD not told apart (+0.03 [-0.08..0.12]), 793 $ of 1 000; the border was chosen on these days».
2. **`recheck-map.md:10`** dropped a true caveat with the old set: the step of the day also counts prints after the blow, and by the day before the base makes 1 000 $ with drawdown 52, not 1 039 and 42. No other line of the map says it, and 1 039 is its main number. Put it back in one line.

Small, with the same edit: `recheck-map.md:96` -0.32 R is the fine step only, say so; `thin-book.md:12` «before our fill» → «at or before our fill»; the comment of `opened_near` «known at the send» → «known at the fill» (code comment, may wait); one line under the P01 - P06 table that «new» looks both ways.

## 5. Map, merge, CI
- Point 6 and the three «unopened» rows equal `recheck-step.tsv`; no number of the old set is left without its label.
- Master ca734c5d8 is inside the branch, so the merged tree is the head. 16 files, all of this task.
- GC 51232622026 (ubuntu, windows, one worker) and Quality 51232622011: success on exactly this SHA, read by me.

Not checked: the 460 new book answers against raw books (reader unchanged; 623 of 623 equal last time), the shuffles, the critic's -0.32.
RETURN t3/tk1125-thin-book 35fd3a2e14acea9c8b54d73de55fa48211613e47
