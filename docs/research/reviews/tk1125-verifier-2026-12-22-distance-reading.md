# TK-1125 verifier: `t3/tk1125-distance-reading` (22.12.2026)

Head `1f53911414fbc92989bb601db0a0ad7e02caed7a`, documents only: 14 files, +974 −1 against master. **Verdict: RETURN, texts only. The numbers and the labels of the reading are right. Three things are to be put right: one false sentence on messages, a block for D11 and D14 that PS-1467 asks for and the reading leaves out without a word, and seven rules of the follow protocol that can be read two ways.** The exact texts are below; with them in it is a LAND, I check only the difference.

## 1. The reading against the tables (`read2/`, written again 06:34 UTC)
Compared: every number of § 2; way back, «МПУ» / «МПП», holds, ten worst, ratios, D13, avalanches, months, neighbours, ladder, led exit, gate (d). About 200 numbers. **All equal after rounding**, but for the points here.

- **Labels by PS-1465 § 3: right.** MAIN 1 and MAIN 2 are above 0; MAIN 3 is above 0 for the sum and the longs, across 0 for the shorts. D7 stands above half of D1 − D0 (+514 against 393). D13 is above 0. The longs of MAIN 2 have a widened edge of +4 $, said.
- **Sides, ratio, way back:** by side everywhere they are asked. Below 1 to 1 in every one-order row, in dollars too (the best is D14 long, 0.98; 0.99 on four grids).
- **Wrong: «Every whole ladder is over».** The ladders of D8, D11 and D14 are under the venue's limits on all four grids: D11 and D14 254 – 271 in 10 s and 835 – 891 a minute, D8 260 – 283 and 860 – 910, against 300 and 1 200. Over are D0 – D7 (D6 on three grids of four) and D12. It matters: the one ladder that can be sent is the one with re-entry on a new impulse only.
- **Missing and not said: PS-1467 item 3.** D11 and D14 get the block «No stop must not become waiting in a loss» «before their difference is quoted». The reading quotes D14 − D11 +250 $ with one number of that block, «54, the same as D11». The tables have it all but for the seconds.
- **Missing: the number against D10 for D1,** promised in PS-1469: +42 $, 3.8 %; 21.5 of the 57.5 paired trades are not stopped there.
- **Not in the text, only in tables:** the lines −3 / −5 / −8 % in full (`beyond.tsv`) and the days to a new high.
- Small: the ten worst of D0 are nine of D1's ten (AKE 28.11 in place of PORTAL). The longest loss is 16.83 s, so «not over 16.8» is short by 0.03 s.

### Texts
T1. **Messages**, last sentence →
> Whole ladders: D0 – D7 and D12 are over, D6 by a hair (299 – 319 in 10 s on four grids). D8, D11 and D14 are under: 254 – 283 in 10 s, 835 – 910 a minute. Own cancels are not counted, so all peaks are lower bounds.

T2. § 4, before «The led exit» →
> **D11 and D14 first (PS-1467 item 3).** Trades beyond −3 / −5 / −8 %: D11 148.5 / 54 / 15.5, D14 150 / 54 / 15.5; beyond −5 % ended in plus 3 and 2.5. Way back at −5 %: D11 +129 $ (35 % of the cell; long +136, 26 %; short −7), D14 +133 $ (22 %; long +139, 21 %; short −7): the led exit adds 3 $ to it. The ten worst are the same in both: AIN 04.10 10:12 −80 and −73 $, PTB 22.10 12:35 −71 and −69, AKE 28.11 09:45 −54, AGT 17.10 04:35 −54, PORTAL 28.11 06:00 −54, 1000000BOB 01.10 18:30 −53, IRYS 24.10 05:25 −50 and −48 (GMT+4). Hold of the losing trades 5.8 and 6.0 s in the median, the longest 22 and 17 s; of the winning ones 4.7 and 6.4 s. Positions of 6 and more lots: 53.5 in both, −2 624 and −2 557 $. Seconds in minus, asked for D11 and D14 too, are not computed: the same deviation. This block was printed after the difference, not before it.

T3. After the way-back table →
> Against D10, the stop from the average, D1's way back is +42 $ (3.8 %): 21.5 of its 57.5 trades are not stopped there, so that number is too small and is not used. The lines −3 / −5 / −8 % in full: `beyond.tsv`. Days to a new high: D0 44, D1 14, D6 16.

T4. «The same in D0» → «Nine of them are in D0 too (AKE 28.11 09:45 −54 in place of PORTAL)».

## 2. The critic's texts
- **Reading, 9 of 9 in.** 61 sentences stand word for word; the five of item 5 are spread over the table of § 2 and one of item 3 is shortened, all their numbers are there.
- **Follow protocol, 9 + 5 of 14 in, the sense kept.** 32 sentences word for word. The changed ones follow from the second round: `x1-a250` is now `a1`; three main cells in place of two; `x` / `a` / `o` in gate (d); the noise line without `x1`. «The head is pushed» became «landed», which is stricter. The sentence on the old cell files on srv is left out; the md5 of gate (e) covers it.
- `distance-amend-2.md` = PS-1469, L-1077 = the reading. My records in the branch are byte-equal to mine.

## 3. Rules of `blow-follow-prereg.md` that can be read two ways
| | where | the two readings |
|---|---|---|
| a | § 4 step 1, label 0, thesis | A band of [−0.1..+0.15] R is «not visible at the model price» by step 1 and «refuted» by label 0. A band of [+0.03..+0.19] R, possible for MAIN 2 (2.8 SE 0.17), goes to the book by step 1 and is «refuted» by label 0 |
| b | § 4 step 2, labels 1 and 2 | For a map cell «band above 0» in the book: the plain band or the widened one. With 432 tries it decides |
| c | label 1 | Mean win / mean loss in dollars or in %. In the distance run one row had 1.17 and 0.71 by just this |
| d | label 4 | 90 % of wins at the model price or in the book. A cell that fell out in step 1 has no book |
| e | «not seen with these entries» | After step 1 or after step 2. A main cell above 0 at the model price and across 0 in the book has no sentence. MAIN 1 or 3 with the sum above 0 and no side above 0 is «not seen» and walked at once |
| f | delay | At which price, by side or by sum; nothing uses `bf=300` |
| g | § 3 | No word on what follows if (a), (b) or (e) fails, and no bar for unknown books, though this run needs the book at the entries too. «150 a grid»: each grid or the mean |

Also: § «Thesis» says 71 % of the gate cell leave by the stop, the line above it 70 %: with and without LYN.

### Texts
T5. § 4 step 1, after «its book is not walked» →
> Order of the words for a side of a main cell at the model price: band above 0 → its book is walked, whatever its upper end; else upper end below +0.2 R → «refuted for this cell»; else «not visible at the model price». R a trade = the $ of the band / the number of trades / the planned loss of the row.

and label 0 → «(step 1) as ordered in step 1»; in the thesis, after «below +0.2 R» add «and its lower end is not above 0».

T6. Before the labels →
> «Band» in the labels 1 – 3 is the plain band for a main cell and the widened one (sup-t over 216 cells and 2 sides, on book prices for the walked cells, the same factor) for a map cell. Mean win / mean loss is in dollars of the sized trades. Label 4 is read at the model price in step 1; such a cell is walked and named with both shares.

T7. «No main cell above 0 …» →
> «Not seen with these entries» is said at the end: when no side of a main cell has label 1 or 2 and no map cell passes step 2. A main cell that stood at the model price and is across 0 in the book → «есть только по ценам модели». A main cell walked for its sum alone gets the label of each side and, for the sum, only the band.

T8. Delay →
> read on the same price as the label, by side: above 0 at 50 ms and across 0 at 150 ms → «держится только на 50 мс»; above 0 at 150 ms and across 0 at 300 ms → «держится до 150 мс».

T9. § 3, at the end →
> (a), (b) or (e) failed = no reading. (f) Unknown books, at the entry or at the exit, ≤ 5 % of the lots of a walked cell; they keep the model price and are counted; more → that cell has no step 2. «150 a grid» is the mean of the two grids.

T10. Thesis: «71 % … of the gate cell» → «70 %».

## 4. The seconds in minus
Said openly for D0, D1 and D6: «not computed», «PS-1465 asked for them before any dollar, so this is a deviation», with the hold as the upper bound (right by `hold.tsv`). Not said for D11 and D14: T2.

## Checks
Merge into `origin/master`: no conflict; `kb.py check` on the merged tree 0 errors, 5 warnings. No code, no secrets. GC and Quality on the head: still running when this was written.
Not checked by me: the critic's own counts that no table holds (−3 % by the model, dropped and new fills, engine against look, the squeezed ladder, D7 − D1's band, 87 %); the reader's code (next in the queue).

Scope vs owner words: «соответствующий риску профит должен быть» - the first sentence says it is not; «запрещено пользоваться пересидкой» - said for three rows, missing for two; «лонги надо отделить от шортов» - by side; «500 одна лимитка» - the unit
Speed first: stored tables, seconds a count; no engine run.

RETURN t3/tk1125-distance-reading 1f53911414fbc92989bb601db0a0ad7e02caed7a: texts T1 – T10

## Re-check: `a8cb77f96398c82f120dab83c3dfd2e3f10bc77b` (22.12.2026)
**Verdict: LAND.** Delta to 1f5391141: the reading, the follow protocol and this record, nothing else.
- T1 – T10 are in: all 31 sentences stand word for word, each at its place. «Every whole ladder is over» and the 71 % of the gate cell are gone (the 71 % left is another number: `o1`, the move beyond the extreme).
- Step 1 of the follow protocol: the old sentence now says only that the book is not walked; the words come from «Order of the words» alone, label 0 points there. One order stands. The old «not seen with these entries» after step 1 is replaced by the one said at the end.
- GC and Quality success on the head. Merge into master without conflict, `kb.py check` on the merged tree 0 errors.
- Not part of this check: the md5 and the count of the cell files in gate (e) are still «TO FILL», as the text itself asks before the start.

Scope vs owner words: as above, the block for D11 and D14 is now there
Speed first: texts only, seconds.

LAND t3/tk1125-distance-reading a8cb77f96398c82f120dab83c3dfd2e3f10bc77b
