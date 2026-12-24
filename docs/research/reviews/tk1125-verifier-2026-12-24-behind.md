# TK-1125 verifier: the money behind the extreme on the 3 - 5 % lots (H-540, PS-1550), 24.12.2026

Object: `t3/tk1125-behind-run` @ 0c5582892c1d5fafab0564dedde0ccbb5333bcfd (19 files, +2 451).
**Verdict: RETURN, for the code gate only.** GC is red on windows (one lint, text 1), and the card conflicts with `t3/tk1125-wall-stand` (text 2). Every number I recounted comes out; texts 3 - 8 are wording and one missing count.
Scope vs owner words: «надо как то придумать чтобы не втыкаться посередине палки если она еще летит» - answered in part: of the 250 lots that went on, 144 had the 5 % print no later than our fill, and what the mark tells of the flight sits in those lots (text 4). «возможно это работает алгос и нужно что то поискать в стакане» - one mark of the book, as the page says.
Speed first: stored tables, books and prints only; own small readers run side by side, no engine, no new books.
CI of the head SHA: Quality success; **GC failure** (run 51489264627: windows red in the lint step, so its tests did not run; ubuntu and the one-worker job green). The commit before it, e04603eff, failed in the same way. Not rerun.

## 1. The object: confirmed
- From the engine's order and lot files by own code: 498 a grid, 250 went on, 248 did not; fine step 236 / 104 / 132. All 1 992 rows match the reader's `lots.tsv` in the outcome. The four grids hold the same 498 lots.
- Clock: the reader's window is send .. send + 1 004 ms, not 1 000. No lot falls in the last 4 ms.
- Raw prints, 225 lots: the extreme agrees in 224 (one is a tick off), the outcome in 221. The four others differ because cell 1700 measures its 5 % from its own reference price, as the page defines it.

## 2. The mark: confirmed, no read ahead
- All 181 lots whose book is in the store (45 coins), decoded by own code: the last message before the send, the levels summed in $. **181 of 181 agree within 1 $**, the book's age in all 181. The youngest message is 1 ms before the send.
- The stop is a quarter of the blow (`r_pct` / blow = 0.25 in every lot), the entry is the extreme: both are known at the send. In TRADOORUSDT the extreme was printed 139 ms before it.
- The border comes from these same lots, as the page set before R: 50 067 $ short, 35 425 $ long, equal.
- What the note does not say: the sum **includes the level at the extreme's own price** (text 5).
- The other 317 lots stand on books fetched into memory; their sums are not recounted.

## 3. Step 1 and step 2: confirmed, own code and own draws
| | note | mine |
|---|---|---|
| step 1, thirds, % | 56.6 / 50.6 / 43.4 | 56.6 / 50.6 / 43.4 |
| held; placebo mean | 27.9; 11.2 | 27.9; 11.5 - 11.7 |
| **step 1 less placebo** | 16.6 [3.1, 29.7] | **16.1 - 16.3** [2.7, 29.5]; thirds cut anew in every draw [1.8, 29.2] |
| fine step | 23.3 [5.1, 41.7] | 23.1 [4.3, 41.4]; thirds cut anew 21.4 [-4.4, 35.3] |
| short side | 7.5 [-12.1, 27.4] | 7.2 [-13.5, 27.3] |
| Oct / Nov / Dec; depth not held | 17.0 / 2.8 / 3.0; 8.6 | 15.5 / 2.4 / 3.0; 8.1, each band holds zero |
| **step 2 less placebo, R** | +0.97 [+0.13, +2.00] | **+0.97** [+0.13, +2.26] |
| step 2, price step held | +0.82 [+0.07, +1.71] | +0.82 [+0.04, +1.92] |
| step 2, short / long before placebo | +1.82 / +0.94 | +1.82 / +0.94 |
| under the border | 166 lots, 56.6 %, -0.235 R | the same |

- The side, the blow class and the depth are held as the page says; the placebo is dealt inside coin / day / side. 69 of the 498 lots are alone on their day and side and keep their own mark in every deal.
- The bar of 16 is passed in every variant, by 0.1 to 0.6 of a point. The order in which a coin's lots take the dealt values alone moves it by that much.

## 4. The set on 500 $: confirmed
Own pricing and own deposit, with the marks of live 1504 taken from the earlier table of PS-1529, not from this branch's fetch.
| live 1504 | all: $ / drawdown / lots | refused: $ / drawdown / lots |
|---|---|---|
| every contract | 1 361.0 / 150.9 / 1 139 | 1 320.9 / 114.2 / 839 |
| fine step | 1 047.8 / 42.1 / 402 | 1 079.3 / 36.6 / 356 |

Months, long side, won and worst lot are equal too. 1 162 of 1 318 lots carry a mark, equal.

## 5. The reading against the page
- Rule 1 met (over 16, band above zero), rule 2 met, rule 3 not (56.6 % against 75 %), so rule 4, «a candidate for the size»: the note says exactly that. Registered 05:14 +04; the first reader binary on srv is 05:28.
- The seven stored tables in git equal the ones on srv.
- The page asked for the set of the H-539 cell too; the note gives the stored lots instead and says so, with a reason that no longer holds (text 7).

## 6. What step 1 is made of (a count the note does not print)
| the 5 % print | lots a grid | R a lot | under the border |
|---|---|---|---|
| within 4 ms after the send, our order still in flight | 110 | -0.30 | 50 |
| later, by the moment of our fill | 34 | +0.06 | 14 |
| after our fill, within 1 s | 106 | -0.75 | 30 |
| none within 1 s | 248 | +0.91 | 72 |

Without the 144 lots of the first two rows step 1 is 2.5 - 3.5 points [-16, +23], and step 2 is +0.64 R [+0.05, +1.24]. The rows are chosen by the future, so only the sign is read. The lots that lose most, those that fly on after our fill, are the ones the mark does not point at: 30 of 106 are under the border, against 72 of 248 of those that stopped.

## 7. Texts
1. **Blocks the landing.** `looks/src/main.rs`, above `#[derive(Subcommand)]` of `enum Cmd` (clippy `large_enum_variant`, seen on windows only), as `src/main.rs` does:
   `// parsed once at start: the reader with many paths is the large variant`
   `#[allow(clippy::large_enum_variant)]`
   Then GC and Quality green on the new head, windows tests included.
2. **Blocks the landing after `t3/tk1125-wall-stand`.** `git merge-tree` of the two heads: a conflict in `kb/task/TK-1125.md` only, both add a section at its end. Merge master after wall-stand has landed, keep both sections, and add to the numbered list, after its item 30: «31. **24.12.** **The money behind the extreme on the 3 - 5 % lots** (H-540 = PS-1550; `kb/task/TK-1125/behind.md`; seen days, two tries): step 1 16.6 points [3.1, 29.7] at a bar of 16, step 2 +0.97 R [+0.13, +2.00]; a candidate for the size, no refusal.»
3. `behind.md`, the fourth bullet of «Result», and the same words in the card. Now: «The lower third's loss is two lots». Put: «Most of the lower third's loss is two lots: LIGHTUSDT -23.6 R and HANAUSDT -10.4 R make 34 of its 39 R, and both were sent within 21 ms of each other. Without them it is -0.03 R a lot, without the three worst coin-days (four lots) +0.03 R.»
4. `behind.md`, «What contradicts it», add: «In 144 of the 250 lots that went on, the 5 % print came no later than our fill, in 110 of them within the 4 ms of the flight. Without these lots step 1 is about 3 points with a band that holds zero, step 2 +0.64 R [+0.05, +1.24]: the mark knows the wave that fills us, not a flight after the fill.»
5. `behind.md`, «Object and blind», add: «The $ include the level at the extreme's own price (median 4 % of the mark, over half of it in 5 of 181 lots); without it 12 of 181 lots change their third.»
6. `behind.md`, the first bullet, after the band: «The margin over the bar is within the choice of the deal: 16.1 - 16.6 by the order in which the marks are dealt.» And to the row «fine / rough»: «with the thirds cut anew in every draw the fine band holds zero».
7. `behind.md`, under the set. Now: «The H-539 engine cell is not verified yet and was not used». Put: «The H-539 engine cell (verified and landed 24.12, 05:58) was not used; the page asked for it, the row is owed».
8. `behind.md`, «Not checked», the line on the two book sums. Put: «The book sums of 181 lots were redone from the raw stored books by the verifier, all equal; those of the 317 lots with fetched books were not.»

## 8. Not checked
The books of 303 coin-hours fetched into memory; the rows «without lots beside a 5 % lot», «coin means off» and the caps; the set of the 3 - 5 % lots; the engine's fills; what the result means for a trade (the critic's).

## 9. Delta: `t3/tk1125-behind-run` @ b0b67c8bbc32d4b9f5a34e032f58d9559640efc7
**Verdict: LAND on the diff.** CI of this head was still running on both workflows when this was written, so no green is claimed; `tools/land.sh` refuses the head until both are.
Scope vs owner words: unchanged; the note now says itself that the mark is not shown to know that the stick goes on.
Speed first: the diff, the texts and the knowledge-base check only, seconds; nothing recounted, no number moved.
- Code: the only change in `looks/` is `main.rs`: the arguments of `behind` stand in a boxed struct, the same ten flags with the same defaults, passed on one to one. `behind.rs` and `behind/money.rs` are byte-equal, `cargo fmt --check` passes. That windows accepts it is CI's to say.
- Tables, the registered page and both launchers: byte-equal to the returned head.
- The critic's seven texts stand word for word; my texts 2 - 8 are in, with my numbers beside the critic's words.
- Merge of 743db2a84: outside this task's own files it differs from that head by one line, `wall-stand.md` «the first three». Card items 28 - 31 and both sections are kept, no conflict marks, `kb.py check` 0 errors, the merge into master is clean.
- Wishes, not blocking: «The executor's reading as first written» now holds two sentences of mine, so «with the verifier's corrections» fits better; the note cites the critic's record, which is on `t3/tk1125-behind-critic` only and should land too.
- The critic's own numbers (stop hit within 1 s, ranks inside each month, the size rule) are quoted, not recounted by me.
