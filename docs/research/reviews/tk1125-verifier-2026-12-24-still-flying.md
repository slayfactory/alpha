# TK-1125 verifier: a stick that still flies (H-529, PS-1535), 24.12.2026

Object: `t3/tk1125-still-flying` @ c8645e46098ed783e4bbce234f96f7583166b55a (18 files, +5 060).
**Verdict: RETURN.** One line of the reader cuts the start of the stick off, and the numbers of the test move: slope **-0.535 -> -0.80**, p 0.98 -> 0.999. The sign stays: an older peak does not pay more.
Scope vs owner words: «надо как то придумать чтобы не втыкаться посередине палки если она еще летит» - the note answers it with a mark known at the send; no rule and no border is claimed. In scope.
Speed first: no engine run; own reading of 4 589 lots from raw prints on srv, 3 threads, under a minute.
CI of the head SHA: GC success, Quality success (read, not rerun).

## 1. The fault (the claim of `t3/tk1125-volume-burst` 20e4f7af8 is true)
- `t_blow_ms` is the first print past 5 % from the reference print, and the reference is the last print at or before `t_blow - 1000` (`BlowCfg::win_ms`). `marks_of` passes `t_blow` to `stick()` as the start.
- The page asks for «the new extremes of the stick from its first print beyond half of the move to the peak». For a stick under 10 % half of the move is under 5 %, so its first part is cut: 357.5 of the 394.5 marked fine lots are under 10 %, in 324.5 the stick starts before the 5 % print. **The page does not ask for this start; the code departs from it.**
- The 11.75 fine lots (34.75 of every contract) «without marks» are the same fault: their extreme was printed between the reference and the 5 % print. They lose, -0.41 R a lot. With the right start no lot is left without a mark.

| fine step | as committed | stick from the reference, the same 394.5 lots | stick from the reference, all 406.25 |
|---|---|---|---|
| lots whose `pace` changes | | 49.25 | + 11.75 new |
| lots at `pace` 0 | 205 | 203 | 203 |
| slope of `pace`, stored exits | -0.535 [-1.07, -0.04], p 0.98 | -0.647 [-1.20, -0.15], p 0.995 | **-0.795 [-1.33, -0.31], p 0.999** |
| the same, mended exits | -0.564 | -0.673 | -0.818 [-1.32, -0.32] |
| long / short (mended) | -0.20 / -0.79 | -0.48 / -0.80 | -0.82 / -0.84 |
| every contract | -0.10 | -0.11 | -0.16 [-0.51, +0.19], p 0.80 |
| slope of `last` | -0.25 | **+0.18** | +0.16 [-0.36, +0.70] |

- **Half of the lots at `pace` 0 is not made by the fault:** 0 means that the peak is printed in the ms of the send, whatever the gap is. 205 becomes 203.
- `last` changes in 303.5 of 394.5 lots and turns its sign (the band holds zero both ways).
- Thirds with the right start (mended exits): 203 lots at 0 +0.69 [+0.48, +0.93] · 85 lots up to 2 +0.40 [+0.06, +0.83] · 118.25 lots over 2 +0.23 [-0.08, +0.42]. Stopped within 100 ms 19 / 20 / 18 %, within 1 s 25 / 26 / 32 %.

**The fix**, `src/wickentry/book/stillflying.rs`, `marks_of` (the slice already goes back far enough, `back` is at least 1 000 ms):
```rust
/// The reference of a blow is the last print at or before its first 5 % print less this (`BlowCfg::win_ms`).
const WIN_MS: i64 = 1_000;
    stick(&p, o.t_blow - WIN_MS + 1, o.ref_price, o.extreme, dir, send)
```
The comment of `stick` («`t0` its first moving print») -> «`t0` the first ms after the reference print». One test: a print between half of the way and 5 %, ahead of `t_blow`, enters the gap. Then the 113 s run, the tables, the note.

## 2. The second thing for the same rerun: the walk
`flying.sh` reads `recheck/walk.tsv`, the stored walk **without** the mended exits; branch `call-off` reads the mended one. Two trades are apart (FIGHTUSDT 11 December +1.0 R, POWERUSDT 11 December): the book is 200.1 R here, 201.8 R there, on the same lots. Put `--walk $D/passport/walk-beyond.tsv`; it moves the slope by about 0.03.

## 3. What is right
- **Lots.** 1 625 rows of the fine step = the site's 1x book key by key, 406.25 a grid; every contract 1 139. The counts of the page come back: 77 lots -58.2 R, 109.75 lots -92.8 R, 356.25 / 50 lots by refusals (+0.45 / +0.78).
- **Known at the send.** The marks end at the ms of the bounce, 4 ms before the arrival; the peak is the order's own extreme. In 1 lot a grid a print of the send ms goes beyond it; `pace` does not see that. `turn` and `share` do read the whole ms of the send, also what comes after the print that sent the order: a row, no word.
- **The table.** With the committed start my own reader gives the same `pace` and `last` on all 4 589 rows, 0 apart. Slope and bands agree (mine -0.535 [-1.07, -0.04]).
- By blocks of 3 days the committed slope has [-1.11, -0.10], by coins [-1.23, +0.08].

## 4. What the bar could see
- SE of the slope is 0.26 over the whole rank, so 2.8 SE is 0.73, about 0.5 R between the thirds. The band's upper edge is -0.3 with the right start: on the fine step a gain from an older peak is excluded, not just unseen. On every contract only a gain over +0.19 is.
- **What was tested is mostly a clock in ms.** With the right start 335 of 406.25 lots have a gap of 1 ms (`pace` = the age in ms) and 350 have either that or age 0. The age alone gives the same slope, -0.79. «The stick's own time» is asked by 56 lots only.
- The quick stops: slope of «stopped within 1 s» on `pace` +0.14 [-0.02, +0.30], within 100 ms +0.03 [-0.11, +0.17].

## 5. Texts for the note (numbers to be taken from the rerun)
1. After the table of the thirds: «For 350 of the 406 lots `pace` is 0 or the plain age in ms (the stick makes its extremes ms by ms, gap 1 ms): the test is a clock in ms for them, not the stick's own time.»
2. «36.25 of 1 139 lots a grid … have no marks» -> gone for the lots with the fix; count the unfilled orders again.
3. New: «Bar: 2.8 SE is about 0.7 R over the whole rank. An older peak that pays more is excluded on the fine step, not only unseen.»
4. A line in `kb/task/TK-1125.md`: the branch does not touch the card, so H-529 has no line there.

## 6. Development
The direction is the reverse of the thesis: a send in the ms of the peak pays +0.69 R (203 lots), a peak older than two gaps +0.23 (118 lots), and an order after a refusal pays more (+0.78 [+0.12, +1.49] over the rank). That is a question of size for days not opened, not of leaving orders out: the old third still earns.

## 7. Merge
No conflict with `t3/tk1125-call-off`. Since the site landed (78364fbc3) one with master: `src/wickentry/book/tests.rs`, both sides append a test module at the end of the file; keep both. Own files only, no page or site file.

Not checked: the 1 987 unfilled orders a grid were not reread (the fault touches them too); no build of the fix.
Drop basis: LYNUSDT, the owner's word.
False positive: n/a - no yes is claimed. False negative: section 4.
