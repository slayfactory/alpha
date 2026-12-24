# TK-1125 verifier: the mark study's protocol, the calibrated spec, the pages of the next runs (`t3/tk1125-mark-protocol`)

Object: 2e7a75b4c17ce56813a460bdc3641bd8ba7fd31d against master 15a81024b, 45 files, 25.12.2026.
**Verdict: RETURN.** The critics' texts are carried over truly: no number changed, no rule of the spec moved. What does not hold is the pages for the next runs: both registered ones leave their word open to a choice after the read, and one split and one placebo carry hindsight or a bias. The texts are in § 6; an amendment before the read mends each.
Scope vs owner words: «проверь протокол исследования и наполнение / также проверь спеку и откалиббруй» - the branch does that and starts nothing on the closed half; «таймер мне совсем не нравится» - the clock of H-553 is called a placebo twice on its page and in the bank, and no way out of the trade page is a clock.
Speed first: texts only, no run, no srv.

## 1. The 9 texts of the protocol critic
1, 2, 3, 6, 7, 8, 9 are in, 4 and 5 left out on purpose. Word for word: 2, 3, 6 (with his word on `В-358` added), 9. Changed: 1 (the reason added in brackets), 7 (rule 2 by the verifier's later number, right), 8 (the crowd before fees in place of after, said so). One line of its own, «None of the four controls holds a minute when the whole market falls», is his table row 6. True.

## 2. The 12 texts of the spec critic
All 12 in, every number as in the record; cell 3404's key string and defaults are untouched. The freeze page has one new row in § 4; its rules and marks (§ 2, § 3) are untouched, and it is registered before any new day (PS-1561). Two are placed so that they mislead: texts 6 and 7 of § 6.

## 3. The three pages
- **Closed half:** nothing is chosen by it. The fine step is the live list, a ban on market falls is refused for the right reason, both wave pages read the open half only.
- **A stranger cannot run them yet.** Points 1 - 4 of § 6. The owner's quotes on the three pages are his, word for word (transcript, 21 - 24.12).
- **«A live lot within 10 s»** stands in both wave pages. The fade verifier (cf57e05b2 § 4) showed that this split counts lots that came after our way in: -4.359 against -0.061.
- **The dealt clock** gives a lot the holding time of any other lot. Lost lots last 0.7 s at the middle, won ones 10 (critic). Stop times in the deal make the placebo leave too early, so «above 95 of 100 dealt clocks» comes too easily. Reasoning, size not counted.

## 4. `mark-study.md` after the RETURN
Rule 2's row is right: open +0.120 [+0.089; +0.156], closed +0.033 [-0.030; +0.106], sees 0.10 %. A1 / A2 say «being recounted», and the raw step is the critic's. Not carried: ledger rows 1 and 2 give the same two numbers without a word; § 3 does not say how a quiet second is taken, which is the lesson of that RETURN; the 894 $ sentence (text 5).

## 5. The Chronicle and the card
- PS-1559 and PS-1560 equal their pages; PS-1561 equals the new row; L-1131 is corrected by L-1132; L-1133 equals the record; items 40 and 41 are true.
- PS-1557 and PS-1558 are drafts, not locked: the closing of the half can still be edited.
- **H-548 still says «закрытая половина один раз, потом торговая форма»** and holds the open half's number only. That is the opposite of PS-1557.
- H-544 «+ 0.25 % in 200 ms, gone in 5 s», raw: the + 0.25 is inside blows, the raw way back was shown outside them only.
- `kb.py check` 0 errors; `chron.py check` the same 6 old broken links as on 23.12, none of this branch.

## 6. Texts
**Stop the landing**
1. PS-1559, amendment, and `mark-fade-book-draft.md`: «The word is read on one table: stored and drawn hours weighted to the whole, fine step and rest apart. If the vendor holds under 100 of the 300 drawn hours: no word, «not decidable». The other two tables are rows.» (100 is my number, take another, but before the read.)
2. The same page § 3 and the trade page's row: «a live lot of the same side already open at our way in, or not; one that comes later is hindsight and a row apart».
3. PS-1560, amendment, and `exit-clock-draft.md`: «The dealt time is the time of the colour's turn after the fill, worked out for every lot as if there were no stop; stop times are not dealt. The word is read on the book price of the headline (954 $; 948 is the critic's rebuild), the tape price is a row.»
4. `mark-fade-trade-draft.md`, O1: «a limit at the last print before the stamp, standing until O2's break; at the break it is taken back and the lot leaves by market. Which lots «never get there» is not known beforehand.» And under «Chosen»: «the band at 95 %; p by Holm over the six».
5. `mark-study.md` § 4a row 3, «as it stands 500 $ are lost once (894 $)»: «as it stands the furthest fall is 894 $, more than the deposit: begun on 4 December it loses the 500 $, begun earlier it gives back what it had made (+4 569 $ over the closed half, others' prints)».
6. `spec-v8-draft.md`, rows 2, 3, 9, 10, 11: the head says «where not marked, were read on the old clock»; the new sentences are of the one clock. Put «One clock:» before each, and a full stop before it (now «one coin The timer», «-86 R In practice»).
7. H-548: next step «own 500 $ on the book, open half (H-549); new days on his word»; notes add «closed half + 0.156 [- 0.107; + 0.387], not decidable, sees 0.35 %».

**Do not stop it**
8. `spec-v8-draft.md`, weak place 3: put «Most of all the exit's periods: …» right after the first sentence; now «Not to be added to the fall after October» points at it and not at the 17 - 29 %.
9. `spec-v8-draft.md`, «its own push is 36 $ of that»: add «(by a push of 0.27 %, being recounted)».
10. `mark-study.md` § 3, controls: «A quiet second is any second of the half with a row under 0.05 %; none is picked by a row or a blow that came after it.» Ledger rows 1 and 2: «quiet twins with hindsight, being recounted».
11. `mark-fade-book-draft.md`: the path of the lots, srv `/data/tk1125/mark-fade/out/lots.tsv`, rows of rule 1, open half.
12. H-544: «raw, inside blows + 0.25 % in 200 ms; outside + 0.120, - 0.015 at 5 s». Lock PS-1557 and PS-1558. `mark-study.md` names the branch of the notes not yet on master (`mark-anatomy`, `mark-fade`, `mark-mechanics`, `mark-spot`, the fade verifier's record).

## Not checked
The critics' counts themselves; 694 of 2 366 stored hours; the scripts of the two critic folders (glue by their first line, equal to the critics' commits); whether a run has begun reading on either registered page. CI of the head: see the report.

RETURN t3/tk1125-mark-protocol 2e7a75b4c17ce56813a460bdc3641bd8ba7fd31d

# Delta check: 689c502a7655398d8bb412dc9bf08e749a1dfe6f

**Verdict: LAND.** Six files against 2e7a75b4c: this record and five pages. Texts read, nothing run.
Scope vs owner words: «проверь протокол исследования и наполнение / также проверь спеку и откалиббруй» - only the texts of § 6 and the F3 row; no rule, no cell, no number of the spec moved.
Speed first: texts only, no run.

- **The 12 texts:** all in place. 1 - 5, 8 - 11 as written; 6 as «One clock:» with the full stops, in five rows; 7 and 12 in the bank. Nothing else moved but F3.
- **F3** (`mark-study.md` § 5): 114 of 183 (chance 66), 162 of 185, 124 of 183, 157 of 185 are the spot verifier's sentence (747f6aae0, its line 120). § 4a row 8 still asks for F3's bands, and that record has some: a slip, no more.
- **Amendments:** PS-1562 (of PS-1559) and PS-1563 (of PS-1560) say what the pages say, both locked. H-548 and H-544 are right. That neither executor had read a table before is the coordinator's word; not checked.
- **Locking PS-1557 and PS-1558 is more than a flag.** `chron.py psec lock` also marks the section as registered before the count, at the moment of the lock (`lock_psec`, `tools/chron.py`). True for what is still unread (the book, the new days), not for the closed half, which was read on 24.12. PS-1558 says «after the closed read» itself, PS-1557 gives the hour: enough. After the lock the text cannot be changed, so first add to PS-1557, by `psec edit`: «7. A quiet second is any second of the half with a row under 0.05 %; none is picked by a row or a blow that came after it.» Then lock both.
- **Beside: `t3/tk1057-look-srv` @ ca78e1ae1: good, by reading.** One line acts, only for `BIN_NAME=alpha-look` with `BUILD_ON` unset; every other binary still tries Sofia first (its test stays), one test holds the new way, one the old way under `BUILD_ON=auto`. GC and Quality success on that SHA, but the workflows run no Python test, and I did not run the file: it has to be run once before its LAND.

LAND t3/tk1125-mark-protocol 689c502a7655398d8bb412dc9bf08e749a1dfe6f
