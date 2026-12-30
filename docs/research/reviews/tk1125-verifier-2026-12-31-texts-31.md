# TK-1125 verifier: the sentences of 31 December on the pages

Branch `t3/tk1125-texts-31` @ `cf0b63fee295bf72f2ffb9b471c43f4003f7eb91` against master `41972b5ec`; merges clean; `docs/` and `kb/` only, no line of code. 31.12.2026.

**Verdict: LAND.** Six small texts below, no return for them.

Scope vs owner words: «нужна максимальная правдоподобность движка» - the pages now say what a robot must hold and what it costs; nothing beyond it.
Speed first: reading and comparison by program; no run, no build.

## 1. The sentences

- **Mine:** S1 - S6, L1, the three on the old bound and the two for the page of the room stand word for word, each once, in the place named (compared by program). The records on the branch are the pushed ones, file for file.
- **T1 - T3** stand word for word. The new sentence on the as-in-life roads in `prereg.md` is the optional one of the same record.
- **Older sentences beside them:** on `spec-v10.md`, `launch.md`, `print-by-print.md`, `robot-room.md` and `lost-sticks.md` no old bound is left (-51 \| -25, 3 \| 22, 19 \| 42, 52 \| 100), nor «the choice is not made» or «at once» for the re-send at step 4. Spec 6.5 keeps «at once» and says on its next line how the robot equals it. One older page still has an old bound: text 1.
- `prereg.md`: 27 \| 58 and 27 \| 54 $ are the page's figures and the refusal is rule (a). The body is not in the Chronicle yet, so nothing registered was changed.

## 2. H-645's page

- The critic's five quoted texts and the four changes inside sentences stand word for word; the old readings («smaller wins», «The ceiling», «the most either could give») are gone.
- **All 876 cells of its tables equal `lost.tsv`** at the digits shown. The table is the one of the tag `archive/tk1125-h645-lost-sticks` (e861d4fca, pushed), which also holds the program, the rows and `run.sh`.
- The sums agree: the sticks' -259 \| -158 and 4 936 \| 939 $ add up to the table's 4 677 \| 781; 1 482 \| 474 lots alone, less 293 \| 112 and 32 \| 27 refused, plus those the room refuses in version 4 alone too, give 1 187 \| 357. The critic's own replay figures (R at risk, + 394 \| + 89 $, 981 \| 489 $) were not made again.
- **No pin or test holds a changed file.** `pins.md5` names three programs, `srv.sh` and `rows.txt`; the last two carry their pinned md5. No program reads one of these pages; `kb.py check`: 0 errors.

## 3. Small texts

1. `double-set.md:6`: «the unfilled orders' hold on the room would take about 2 | 22 $ more from C (the verifier's estimate).» becomes: "with every sent order in the room C makes 27 | 58 $ less (`robot-room.md`)."
2. `lost-sticks.md:37`, the bold opening says against the new headline («No kind of exit carries it»): «The gap that matters is in stops sold at the market after 100 ms» becomes: "The largest difference by kind is in the stops sold at the market after 100 ms".
3. `lost-sticks.md:3`: 0.04 | 0.08 is all of C against version 4; the sticks alone are 1.91 | 2.06 against 1.97 | 2.09. «The risk-reward gap to version 4 in R, 0.04 | 0.08, is inside its noise.» becomes: "C's risk-reward gap to version 4 in R, 0.04 | 0.08, is inside its noise."
4. `spec-v10.md:162`: «Code: master `af3c070d5`;» becomes: "Code: master `af3c070d5` (the line numbers below are of it), `resting=on`: master `41972b5ec`;".
5. `launch.md:154`, row 12: «resting orders hold nothing in the model | §3, margin |» becomes: "resting orders hold nothing in the rows of this page | -27 \| -54 $ for version 4 (§3, margin) |".
6. Card, the H-645 line: «lose clearly more per lot» becomes: "lose more per lot (its share of a gap inside the noise)".

## Not checked

The three sentences of `prereg.md` as a registration (the critic's); the critic's replay of H-645.

## The head moved while this was written

`ed0783ffa1e3e180d51110839ab14aa101e8a538` stands on top of the head named in the brief: the critic's record and his three texts in `prereg.md`, two files. The texts stand word for word, his older record is kept whole, no pin holds either file and items 1 and 2 above are untouched. He is right on one word this record passed over: the order's time in the as-in-life rows is drawn, not fixed.

CI: the runs on `cf0b63fee` were cancelled by that push and those on `ed0783ffa` were queued; neither has a result. The branch changes no code.

LAND t3/tk1125-texts-31 cf0b63fee295bf72f2ffb9b471c43f4003f7eb91
