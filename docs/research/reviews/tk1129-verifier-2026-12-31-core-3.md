# TK-1129 verifier: the core of the live bot, third reading, 31.12.2026

**RETURN `t3/tk1129-loop` @ `6f08c24671b075d21615b4ffd17d695e024fda5d` for orders. Step (a), no orders, `sim` as the exchange: yes.** N1 - N5 are repaired. One new fault loses coins with no word of the account at all (F1), and the new position road forgets or sells coins on an old or equal stamp (F2 - F6). None of them can happen in step (a): `sim` tells a fill before any state of it and never speaks for the account.

- **Scope vs owner words:** the brief's items 1 - 4, the diff `4a7e664ee..6f08c2467`; «надо доебаться»: my own tapes, not the writer's. Not read: `bot/live`, `bot/wire`, `bot/hands`, beyond the lines named here.
- **Speed first:** tapes under 0.1 s, 100 000 lots 1.4 s, the loop 4 s, five days in 7 parts about 2 min. CI (GC, Quality) is green on the SHA.
- Tests: `kb/task/TK-1129/core3-attack.rs.txt` (tapes), `core3-changes.diff.txt` (what changed in my walk, loop and five-day runner).

## 1. My originals (only the arm for `AskPosition` added)

- N1 - N5, h1 - h5: all pass. The first 14: all but A6 as first written, which 16A.11 replaced (`h2` passes).
- `t_how_long`, ms with coins past the stop: nothing wrong 116 (as before); closes refused 7 s: 7 592 (was 16 592), 17 s: 17 672 (26 600); away 60 s: 60 104 (64 220); the market order lost and its questions always refused: 4 060 (was never).
- The loop at 120 $ with wrong «unknown»: at most 499.94 $ held (was 662), 0 second orders (4), nothing left (4 places). **With faults and no lie it is worse than before:** 508 $, 3 second orders, coins left in 1 place. The cause is F1.
- **The dropped assert is a weaker promise.** In 66 000 lots with coins the bot had more in live closes than the exchange held 198 times (0 before), 942 - 1 503 with the account's word on. The account cannot sell more than it holds in either world, but that is **the exchange's doing** (it trims, or answers `-2022`), no longer the bot's. The sends name `positionSide`, so it stands on hedge mode.

## 2. Faults

| # | what happens | where (`exits.rs`) | tape |
|---|---|---|---|
| **F1** | A close's fill is learned from `State`; the next close takes its slot; then the fill message comes and is **counted again**. The lot is `done()` with 200 coins at the exchange, no alarm. | `late` 543 - 556, `put` 1234; `free_slot` 1329 gives away the dead slot before an empty one | `p10` |
| **F2** | A fill or sale learned from `State` or `Cancelled` does not move `last_fill_ms`. An older word is then believed: 1 000 coins forgotten, or 1 000 sold again by market. | 391, 426; moved only at 549, 897 | `p2`, `p2b` |
| **F3** | Two fills in one ms, the word after the first has the same stamp, the word after the second is lost: 700 of 1 000 coins forgotten, the stop sells 300. | 391, 426: `<` | `p1` |
| **F4** | One wrong smaller number: after 1 s the lot is done and the core never asks again. The coins have no stop until someone else polls. | 461 | `p5` |
| **F5** | An entry dead by two «unknown» 3 s apart, then `Cancelled` with 600 of 1 000 bought, fills lost: ignored, **no alarm**. | 936 | `p3` |
| **F6** | A position told before the coin's first print is counted at price 0: a short of 1 000 $ enters the brake as -1 000.85 $ and trips the half **and** the quarter; a long as +1 000.15 $, a false peak. | `main_loop.rs:454` | `p6b` |
| F7 | After a cut, a sale learned from `State` eats the cut: 100 coins that do not exist are sold. Heals by `-2022` and the next word. | 834, 1016 | `p4` |

- **How often, in my made-up world** (1 answer in 12 lost, 1 in 12 late by 1 - 2.5 s): F1 breaks the books of 39 lots of 66 034, 13 of them with coins left. **Proof of the cause:** on a throwaway copy that does not count such a fill twice, all six walks end with 0 broken and the loop holds at most 500.00 $ with 0 second orders. F2 - F3 with a poll each 5 s: 228 lots of 66 054 done with coins still held, until the next poll.
- F1 needs a `State` before the fill message. `hands.md` says that which of a fill's two news comes first is not known yet.
- **Foreign position:** sold by market after 1 s, long and short alike (`p6a`). Right on a sub-account of the bot's own; on an account where anyone trades by hand it sells their coins.

**Held:** a word older than the last fill message; the word before the fill message; the word, then the `State` (once); 1 000 one-coin fills with copies 40 messages old; closes: 78 in the worst sliding minute, 18 in the worst second, for one lot.

**The second waiting blow:** 60 made coins, 466 blows over a waiting one, against my own detector: in 341 both turn back in the same ms and the older one sends, in 125 neither sends, 0 other differences. The case «only one of the two sends» did not come up.

## 3. Step (a): yes

- Five days again: 685 of 690 bounces equal (the same 5 as before: ARIA 2, DOS 3, my engine's half-step rule), 61 of 68 lots fill in the same ms and the other 7 are the known ones, last coin within 60 ms but one (103 ms earlier), 249 of 249 coin tapes end with no lot, no order, no alarm.
- «Close a bar N ms after its end»: with N = 100 and 1 000 at most 3 ms differ on the days run, because the coin's next print closes the bar anyway. The colour's order is still stamped with the bar's end, not with the decision (`on_bar`), so with N > 0 «would have been late by» reads up to N ms too much. N is 0 now.
- With N = 0 a bar can close before its last prints are heard: the record then has another colour exit than the tape. That is what step (a) is there to count, not a fault.
- **Two conditions outside this SHA:** the live branch already carries +56 lines in `main_loop.rs` (`past_closes`), which this reading does not cover; and `risk.tsv` of the paper run must not start step (b), its brake and launch count are paper.
