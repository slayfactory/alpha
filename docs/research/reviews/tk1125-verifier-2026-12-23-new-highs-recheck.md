# TK-1125 verifier: new-highs re-check @ 47e08aa7b, after the RETURN of 189919a04

RETURN of 47e08aa7b for one clause (repaired, LAND in section 4): the last sentence says what the critic found, but names a test that does not exist (section 2). The five repairs are made and the bunching table is right in every row; the next look reads that clause and the CI only.

(The first push of this record, eea60223f, said LAND. I had not yet read PS-1508 against the clause.)

Scope vs owner words: «в общем разберись с импульснымит перехаями» - the note now says for which new highs the loss is shown (inside the same burst) and for which not. «проверь еще с ебаным шагом цены монеты» - the split by price step is what took H-500 off the candidates.
Speed first: the 90 rows from the stored list in seconds; no run, no build, no lock.

## 1. The repairs
| repair | state |
|---|---|
| 1. empty rows «day_open» | made. `DIST_COLS` holds the real names; `join` calls `require` on all 40 columns it reads, a missing one stops the run; a test feeds the old wrong name and expects the stop |
| 2. the word of MAIN 2 | made. «True for a high retaken inside the same burst and not shown for one retaken after a pause; in 192 of the 321 lots the print is no new high», the 10 ms table beside it, named a cut chosen after the sums |
| 3. the crowd at the coin's market limit | made, 31 / 75 and 31 / 32, a candidate, the second look named as outside the protocol |
| 4. arrivals without a print in their millisecond | made, 41 %, 3 051 of 7 493 |
| 5. the head of `path.rs` | made: says what a run of one price loses, 1 of 749 lots |

**Bunching, recomputed by me from `run/wide.tsv`: 90 of 90 rows equal** in both counts, ratio, p and Holm. The day's open: at 5 % 167 / 653, ratio 1.02, p 0.41; at 10 % 127 / 467, 1.09, p 0.21. Holm of the other seven tests did not move. The committed file is the one of `/data/tk1125/new-highs/tables2` (md5), and the seven other tables made again there are byte-equal to the first ones: the change of the code moved nothing else.

## 2. The sentence on H-500
«No longer a candidate: split by price step and size of the blow its sign changes, one band of eight is off zero.» The critic's § 4: eight cells +0.34, +0.12, +0.51, -0.04, -0.13, +0.71, -0.01, -0.18 R, one band off zero ([0.13..1.34]), «does not become a rule». This half is equal in sense and in number. The hypothesis bank has the same (status «не ясно»). Not in the note, only in the bank: what stays of it, blows of 5 % with a fine step after a bounce, +0.56 R [0.31..0.79] against +0.15, with October 525 of 591 $. No repair asked for that.

**The other half is false: «MAIN 2 of the pool re-check (PS-1508) still reads it».** PS-1508 as registered has MAIN 1 and MAIN 3, no MAIN 2. It carries H-500 as a label «without words» and says of it: «its lots are the seen ones, the test is new days». The clause promises a word that will not come, and from lots on which the mark was found. Write instead: «PS-1508 carries it as a label without a word; its test is new days». The same stale pointer stands in the hypothesis bank (H-500, «next step») and in `pool-2026-12-23.md:14` on `t3/tk1125-records-2`; both are outside this branch.

## 3. Merge and CI
Master 1cf78b57c: no conflict. Line-wait, landed since, added two fields to `BlowCfg`, covered here by `..BlowCfg::OFF`. GC and Quality are a success on 47e08aa7b (read by me).

Not checked: a build of the merged tree; whether the critic has read the 10 ms table that narrows his sentence.

RETURN t3/tk1125-new-highs 47e08aa7b8dd51cb7e9dfd1db94d8b2e6af03fa2

## 4. The clause, @ 5a58564a6
LAND. One line of the note on top of 47e08aa7b: «PS-1508 carries it as a label without a word; its test is new days». True to PS-1508; the bank's «next step» of H-500 says the same now. No conflict with master 1cf78b57c. GC and Quality are a success on the full SHA (read by me).

Scope vs owner words: «в общем разберись с импульснымит перехаями» - the note no longer promises a test that will not come.
Speed first: one line read, no run.

LAND t3/tk1125-new-highs 5a58564a64a577044952df5e2fccd4b4f5b28c62
