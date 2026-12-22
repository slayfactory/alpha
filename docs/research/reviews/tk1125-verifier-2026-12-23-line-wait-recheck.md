# TK-1125 verifier: line-wait re-check @ 42a327b5e (PS-1491 / PS-1492), after the RETURN of 26b4168ac

LAND. All four points of my RETURN and all eight edits of the critic are in; the merge loses nothing of master; one cell of the note is owed (section 4).

Scope vs owner words: «почему 50мс. у нас же задержка 4мс» - the note's main tables stand at 4 ms, with 2 and 8 ms beside; 50 ms is one figure of the page line. «проверь еще с ебаным шагом цены монеты» - the coarse-step rows are in the note; recounted below, the sides apart.
Speed first: the coarse rows from the stored walk in 17 s on 3 cores; tables compared by md5; no engine run, no build, no lock.

## 1. The two lists
| point | state |
|---|---|
| mine 1: merge of master, `priced()` at the old calls, tables of `book border` / `book joint` unchanged | done (section 2) |
| mine 2: unknown exits | done: «charged as the worst quarter of the gaps of its volume band (1.2 - 1.8 % of exits)» |
| mine 3: N = 2 is not the registered pick; `whole` under both ties | done: N = 1 by the letter, named; the second half fell away, since the critic showed the after tie is out of reach for `whole` |
| mine 4: coarse price step | done, table copied, long and short named as together |
| critic 1 reading · 3 row `whole` · 4 row N = 0 and +182 · 5 source 5 % · 6 the 2 ms entry | done, his words |
| critic 2: column heads as arrivals | done in the note; the tsv keep `engine_` / `after_` / `late_`, explained under «What was run» |
| critic 7: the Chronicle | done, L-1091 carries cell 504, chosen after the sums, price 40 $, N = 1 at 527 $ |
| critic 8: the page | done in the landed site-whole |

## 2. The merge
- Master 49f3e9776 is inside the head; no conflict with it. Against master the branch touches 15 files, all its own work.
- Lines of the merge that stand in neither parent: 14, all of them `priced(…, gaps)`, `gaps.at(l)`, `booked: gaps.booked` in `border.rs`, `joint.rs`, `flight.rs`, `flight_lots.rs`. `Charges::at` returns what master's `gaps.get(band).unwrap_or(any)` returned; `Charges::of` takes the same lots. Master's `BlowOrder::drops` is kept.
- `FlightArgs`: `book wait` gives the three new fields `border: false, joint: false, lots: None`. No column changed its meaning; the four `line-wait-*.tsv` are byte-equal to the returned head.
- Ten tables of `book border` and `book joint` (`/data/tk1125/line-wait/merge-check`): old binary, merged binary and the files in git have the same md5, 10 of 10, compared by me. The check is not named in the card or in the note; it is named here.

CI on 42a327b5e: GC and Quality are a success (read by me). No Python computing code in the diff.

## 3. The coarse step from the stored walk (source 5 %, 4 ms, real price, a grid)
Step over 0.05 % of the price; 348.5 of 352.75 trades of N = 2 have a walked exit, the rest carry the charge; my net equals the walk's on every one of them.

| | together | long | short | the rest |
|---|---|---|---|---|
| N = 2, most frequent step | 42 trades, +32 $ (note: 42, +32) | 33, +54 | 9, -22 | 311, +496 |
| N = 2, finest step | 30, +26 (30, +26) | 24, +31 | 6, -5 | 323, +502 |
| cell 403, most frequent step | 38, +6 (38, +6) | 29, +27 | 9, -21 | 281, +444 |
| cell 403, finest step | 26, +14 (26, +14) | 20, +19 | 6, -5 | 294, +436 |

The note's «the record does not split them» is now answered: on coarse coins the shorts lose, on 6 - 9 trades a grid, too few for a word.

## 4. Owed, no word changes
1. Row «5pc, whole, 4 ms»: «348; +182 [−127..474]». 348 is the 2.8 SE of the old difference +282 (arrival 4 ms against the plain order at 4 ms). For +182, both rows between their arrivals, it is **430** (my count +182 [-130..470]). Not proven either way. Correct it with the next commit that touches the note.
2. The card's row 14 still says «running»; `t3/tk1125-records-2` has a newer line, and L-1091 says «not landed: merge conflict». Both go stale with the landing.

Not checked: `book wait` run again with the merged binary (its three new fields only switch the other tables off); the critic's ± 50 $ draws; which commit the merged binary was built from (its name carries a hash of the file).

LAND t3/tk1125-line-wait 42a327b5e7b479fa3f765d9d6e326d39854e8146
