# TK-1129 verifier: the comparison tool, fourth reading, the delta a5f7d95e8..7ed9dc205 of `t3/tk1129-tape`

**LAND.** H1 and H2 are closed: on three days every send over the 500 $ and every wrong price is unexplained, and a right bot gives no false line. Nothing of G1 - G5 opened again. What is left costs a look. GC and Quality are green on this SHA. Tried with my own build on srv (`/root/tk1129-verify-replay4`); the made records are written by my script, not by the tool's `made`. The joined program merged in is not read here.

The merge changed the core (`exits.rs`, `main_loop.rs`): a fresh replay of 28.12 / 14.04 / 04.12 gives the old rows, 67 / 219 / 501, none different ($ apart).

## 1. H1, the room (28.12 / 14.04 / 04.12)

| | live sends | room tried | sent over it | unexplained |
|---|---|---|---|---|
| a right bot | 26 / 46 / 41 | 0 / 1 / 14 | 0 | 0, also beside the engine |
| a bot that never keeps the 500 $ | 26 / 47 / 55 | 0 / 1 / 15 | 0 / 1 / **15** | 0 / 1 / **15**, all named «sent with no room for it» |

The count of sends over the room is the same as my own sum over the lots. 28.12 never tries the room, and the report says so («room tried 0 times»): a hundred sends with 0 there prove nothing of the 500 $.

## 2. H2, the order's price

| spoil, on every send | found |
|---|---|
| one step up / one step down / two steps | 113 of 113, each (26 / 46 / 41; a right bot's sends) |
| the `send` rows gone / the rows file empty / no rows file | 113 of 113, each |
| one step up, the row says another step (x2 / half) | 98 / 113 of 113; the 15 are right prices on that other step |

- **The price is checked beside our replay only: no wrong price passes by that.** A live send counts only if nothing is unexplained beside our replay, and there each send either has our send, whose price is asked, or is «only live» / «sent what our replay refused».
- **What still passes:** a bot that rounds by a wrong tick and writes that tick in its row. With a tick twice ours 53 of 113 orders are one step off, all named «today's tick, one step» and counted. The name rests on the row's own `step`. It is one step at most, it stands by coin in `live.txt`, and the real record has none. **Each time the name appears, hold the row's `step` to the exchange's `tickSize`.**
- The real record with `--money`: 31.12 from the start 13 of 13 equal, 33 of 33 lot rows; 01.01 1 of 1. By my own reading of the files 14 of 14 prices are 5.2's.

## 3. The list of the third reading

| | now |
|---|---|
| `--money` in `day.sh` | passed; 0 more lines on the clean days and the real record |
| `Sized` missing | unexplained, every send |
| a line the reader cannot use (stamp two days off, with its writing time too, or 0; cut short; another first word) | each one unexplained; «lines read N, used M» printed |
| a build not named | «STEP (a) STOPS: build … is not named», also on a clean day |
| a new `start` after a fault | «a count was closed with 2 unexplained», also through two starts |
| days never compared | each «day … left out», inside a count and between two |

## 4. The program's `hole` line

`the_programs_hole_line_is_the_readers` takes the line from `alpha_bot_live::disk::hole_line` itself, reads it and has it proven by an archive of four ids. It is unix only; both ubuntu jobs of GC ran it on this SHA, «ok» in the log.

## 5. G1 - G5 once more

| | now |
|---|---|
| G1 extreme with extreme, real record | 14 of 14 equal |
| G2 first lot never closed, 24 / 44 / 39 later sends refused `NoRoom` | 0 / 0 / 0 cleared, and the lot is a line of its own |
| G3 no send all day under a silence each 15 min, a hole line a send, «no coin open» | 0 of 113 cleared, each of the three |
| every send refused `NoRoom`, `Busy`, `NotCrypto`, `NotTraded`, `Gap`, `Blind`, `Late` | 0 of 113 cleared, each word; LYNUSDT alone is named for `NotCrypto`, rightly |
| G3 holes with two true ends | 2 of 27 sends go out, at 3 the day does not count: as before |
| G4 no start, unknown build, a day twice, torn rows, a broken hole line | held: an error, or a stop, or one line |
| G5 whole lots at the tape's own price (12 kinds, 52 lots) | the same counts as in the third reading, kind by kind: 43 of 52 sold 1 ms after the fill, 49 / 51 / 51 / 51 late, 46 early, 28 of 35 nearer stop |
| G6 no `Sized`, sent half | 113 of 113, each (full half / double on 28.12: 26 of 26) |
| pairs: wrong side, 20 ms late with a hole, two coins exchanged, doubled, an extra send | all found |
| ms +1 / -1 | every send |

A claimed silence no longer reads the store each time: a day with 96 claims now takes seconds, not over two minutes.

## Costs a look

- Two sends of one ms on two coins do not see each other's room (`held_usd`, `send_ms < at`). None of the 128 sends of the three days has such a twin.
- **Before step (b):** the rows `held`, `unfilled`, `sold`, `would` are read and passed over. 26 orders all held back by the program's own gate are «26 equal, 26 counted». The dry form has no such gate (`held_back` is called from `hands/rig.rs` alone), so step (a) is not touched; the live count has to print them.
- An empty line in `sends-` or `events-` is a line that cannot be used: unexplained. The real files have none.
- 31.12: the running build writes the old hole lines. Expect false lines at its 7 `Blind` blows by a hole, and a new `start` with the joined build (in the page now). That build must be in `builds.tsv` before its first day, or the count stops.
- The cut beside a thin book: still not held, before step (c) (in the page).

Not checked: the archive of 31.12 (not out); today's `tickSize` against the live `step`; the joined program.

Scope vs owner words: «нужна максимальная правдоподобность движка» - the delta of the tool and its page only, five items, nothing built.
Speed first: the old build directory reused (1 min instead of 10 min 37 s), spoils applied to all sends of a day in one run, two `nice` processes on a loaded srv.
