# TK-1125 verifier: `t3/tk1125-new-list-read` @ 06020704549554d264415b14c993457ef778a9f4 (22.12.2026)

**Verdict: RETURN, docs only: seven pieces of text, given below.** The answer, MAIN and the reinvested deposit equal the repaired tables. Wrong: the months of the old list (they are the row without the fill rule), and the look on days 1 – 7 is told without its bands and without the deposit. No verdict on the money, that is the critic's.

Scope vs owner words: «почему метрики не написал основные?» - all of them stand in the reinvest table and are right but two rounded months; «не забывай проверять себя в спеке на хуйню» - this record.
Speed first: stored tables and stored orders on srv, scripts of under a minute; no tape, no engine, no build, nothing downloaded.

## What the branch is
- It stands on d3eb1b5ab, the head before the repair, and adds three documents. The two other critic's records are the same blobs as on their own branches. GC and Quality are green on the head.
- **Landing order: only after `t3/tk1125-new-list` 6ab2ead04.** Alone it would bring the unrepaired code and tables to master. With 6ab2ead04 it merges clean and adds only the three documents.

## Numbers against the tables of 6ab2ead04 (X3 = cell 12, `a` = cell 40)
- **Agree:** the four rows of the answer, every number and band; MAIN with its parts, both cells, both lists; the part fills put back (190 + 18 = 208, 201 + 35 = 236); A and B; the added months; both sides; the eight step rows; the reinvest rows but two months (below); 823 / 895; 29 trades and 36 $; 4 December and the last 72 h.
- **Wrong, nr:19:** the old list's «+187, +56, +65» is the row «all fills». By the fill rule, as the rest of the answer, it is +182.6 / +51.7 / +64.8 = 299.1.
- **Rounded down, nr:35:** 10.397 and 12.797 are 10.4 and 12.8.
- **nr:4 (1):** before the repair five trades a grid were counted as nothing: one not filled, four filled in part. After it 2.75, all in part.
- **nr:20:** `a` long is +197 [+2..+402], above zero by its band. «No side is visible alone» is true of the other three.
- **nr:30:** «Coarse steps give nothing even on paper» stands under a table with +73 → +67 $ on 74 added trades at 0.03 – 0.1 %. It holds for 0.1 % and more.

## The critic's 8 edits
All in. 1 and 2 carry the repaired numbers, 5 and 7 a few added words, C as the control is in «What follows». Which sentences rest on his counts from before the repair:

| line | count | does it say so |
|---|---|---|
| 16 | −0.50 $ [−1.43..0.54] | yes. By the repaired rows −0.55 |
| 18 | 177 trades, 117 moments, 30 % | no. My count, model price, no fill rule: B 182 trades, 118 moments, 56 days. Nothing changes |
| 30 | 2.33 $, 173 of 242 $, 1.58 / 1.06 | by the bracket before it |
| 39, 42 | the days redrawn, C put back, the worst prices | yes |
| 45 | +102 of +167 | «model» only; the general line 3 covers it |
| 53 | 690, 380, +1.56 | 690 yes, the others by line 3 |

**nr:16 and nr:18 do not meet.** One says the band of X3 touches zero (+0.02), the other that this band is 30 % too narrow. Widened by 30 % it starts at about −0.2 $ a trade.

## «About 490 trades, half a year»
The scaling is right: 690 × (0.68 / 0.81)² = 486, at 3 a day 5.4 months; from the repaired band itself 477. It asks for 2.8 errors, and the error is the one of the 3-day blocks. With the page's own «30 % too narrow» it is about 820 trades, nine months. My count on the stored orders, model price: 485 by 3-day blocks, 820 with the wider error, 790 by days. The span 490 – 820 has to be said, the owner decides about new days by it.

## Days 1 – 7 after a wick
The wick's side is the `side` column of `events.tsv`. The sums reproduce **without a deposit**: 1 – 3 days −44.1 on 60.5 and +6.6 on 49; 3 – 7 days +17.6 on 59 and −60.4 on 62.25; 7 – 30 days +48.8 on 77.5. The total is −80, not −79 (rounded parts were added).

The page does not say that there is no deposit in it, and the answer above it has one. $ a grid, 3-day blocks:

| after a wick | no deposit | one deposit for C, first order |
|---|---|---|
| 1 – 7 days, all | −80 [−291..106] on 231 | −142 [−350..54] on 208 |
| with the wick's sign | −27 on 120 | −18 on 105 |
| against it | −54 on 111 | −124 [−295..34] on 103 |
| with less against | +27 [−210..241] | +107 [−97..301] |
| 7 – 30 days | +49 [−35..139] on 78 | +4 [−67..80] on 54 |

- **«no» is stronger than the count.** On one deposit nearly the whole loss is on blows against the wick, the difference is not visible. The answer to the question is «not visible», not «no».
- **«So C loses on days 1 – 7 only» is not shown.** Every band crosses zero, and without its ten worst blows the −80 is +69.
- «No loss at all» on 7 – 30 days is +4 $ on one deposit. That 30 days are wider than the hole is a second cut seen on the same days, not a finding.

## The order in flight (nr:4, 2)
50 / 100 ms, 4 ms and the order taken back are told right, and PS-1485 is what it says. But **PS-1485 runs the cells M and L of the working line, the old list; no registered cell has the added one.** «PS-1485 counts that» promises a number for this page that will not come. `В-372` lies on `t3/tk1125-delay` ebeba1c42 and is not on master yet.

## Replacement text
1. **nr:4** → «**Two things over every number here.** (1) The first print of this table counted the order's flight twice and took 5 trades a grid as nothing (one not filled, four in part); after the repair it is 2.75, all in part. The numbers are those of the repair, the critic saw the older ones. (2) All of it is at 50 / 100 ms and under the engine's rule that takes an order back when a new extreme prints in flight. The owner's delay is 4 ms (В-372), and at an exchange the order in flight stays: PS-1485 counts that for the old list only (cells M and L). For the added list nothing is registered; its sums are the old base, not a forecast.»
2. **nr:16**, first sentence → «**Both sums are above zero; the band of `a` crosses it, that of X3 begins at it (+0.02), and with the crowds of point 3 at about −0.2.**»
3. **nr:19** → «The old list: +183, +52, +65.»
4. **nr:20**, last sentence → «Only `a` long is above zero by its band, by 2 $; the other three are not visible alone.»
5. **nr:30**, up to the semicolon → «Steps of 0.1 % and more give nothing even on paper (28 trades, −19 → −21 $); 0.03 – 0.1 % gives +5 $ on the old list and +67 [−55..199] on the added one;» and **nr:35** → «55.5 / 10.4 / 12.8 %».
6. **nr:53** → «At 0.81 $ a trade it takes about 490 added trades, half a year, by the 3-day blocks (the critic's 690 at 0.68, scaled), and about 820, nine months, with the band 30 % wider;»
7. **nr:54**, from «**Looked» → «**Looked (X3, model price, every fill, no deposit): not visible.** Outside the list, 1 – 3 days after a wick: with its sign −44 $ on 60, against +7 on 49; 3 – 7 days: +18 on 59, against −60 on 62; together −80 [−291..106] on 231; 7 – 30 days: +49 [−35..139] on 78. On one deposit: −142 [−350..54] on 208, of it −124 against the wick's sign and −18 with it, difference +107 [−97..301]; 7 – 30 days +4 on 54. So neither the loss of days 1 – 7 nor its direction is shown; the hole has no reason yet, and a border at 7 days would be one more cut on the same days.»

The bands of 5 (old and added step rows) are in `new-list-res-splits.tsv`; those of 7 are mine, from the stored orders of PS-1477 (`ago` at the blow, group I = the old list).

RETURN t3/tk1125-new-list-read 06020704549554d264415b14c993457ef778a9f4

**Re-check @ 5c5d582b68c8656147b32cce6c1a12f40a8ac2f0: LAND.** The seven replacements are in word for word (lines 4, 16, 19, 20, 30, 35, 53, 54) and no other line of the reading changed. The merge c544415f7 is 6ab2ead04 as it is, with no edit of its own.
Against master 71a823985, where new-list is landed, the branch adds three documents and nothing else, it merges clean, GC and Quality are green. Scope vs owner words: «не забывай проверять себя в спеке на хуйню» - the seven corrections stand. Speed first: text and CI only, no run.

LAND t3/tk1125-new-list-read 5c5d582b68c8656147b32cce6c1a12f40a8ac2f0
