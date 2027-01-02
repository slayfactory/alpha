# TK-1129 verifier: the hands under load, second reading (2 January 2027)

**RETURN t3/tk1129-hands-under-load e83992fe9b57fe989db7a4ab523347fa3510fc7f.** The new shared budget holds back first cancels, in silence, on an ordinary busy day with nothing refused. On the busiest 30 s of eleven months entries rest up to 10 s instead of 1, and lots leave up to 8 s late. Nothing is sold twice.

GC 53268097404 and Quality 53268097389: success on this head; master 719822cc3 is inside it. Three builds on the same made exchange: old = master 719822cc3, first = 7251a3d44, new = this head; and a trial of my repair.

Scope vs owner words: «избежать либо частично нивелировать хотяб» - the cap was my own request of the first reading; the way it was made adds the delay he wants to avoid.
Speed first: the base is 22 s for 40 seeds x 29 worlds on two builds at 12 threads, not 20 min. This time 33 worlds and six more tests on four builds: 187 s at 3 threads, builds 179 s, `nice -n 15`.

## 1. The cap: RETURN

A cancel or a question goes only while ALL order messages of the last 10 s are under 140 (600 a minute). Entries, stops, takes, sales and dummies count there too. So the busier the market, the sooner the cancels stop.

**A held cancel is silent.** The page and the comment in `put` say «a held cancel is refused and paced»; `Desk::refuse` answers only for `Act::Send`. The lot waits 1 s, asks, and the question is held too. `own_cancel` swallows a stop's cancel the same way.

**The storm of 22 August 2026, 05:10 UTC** (34 entries in 10 s, the most in the engine's sends of 2 February - 30 December), nothing refused, own stops on as live; 27 entries unfilled, 19 lots left:

| | old | first | new | trial repair |
|---|---|---|---|---|
| messages in 10 s | 178 | 178 | 152 | 178 |
| an unfilled entry rests, middle / p90 / max ms | 1 004 / 1 004 / 1 004 | the same | 1 004 / **7 062 / 8 236** | 1 004 / 1 004 / 1 004 |
| entries past 1.1 s | 0 | 0 | **10 of 27** | 0 |
| a lot flat after the exit, middle / p90 / max ms | 12 / 12 / 12 | the same | 12 / **6 070 / 7 070** | 12 / 12 / 12 |

Lots held 2 s instead of 300 ms: entries up to 10 178 ms, lots up to 8 244. Without own stops the same storm makes 86 messages and nothing is held.

**Ten lots leaving under `-1008`** (12 seeds), position zero, middle ms:

| world | old | first | new | trial repair |
|---|---|---|---|---|
| all refused 300 ms | 386 | 376 | **10 442** | 376 |
| all refused 2 s | 2 610 | 2 556 | **11 110** (two thirds 8 562, old 2 602) | 3 556 |
| all refused 15 s | 16 706 | 15 556 | **21 640** | 16 556 |
| half refused 2 s, p90 | 802 | 52 | 52 | 52 |

It starts at 8 lots for 300 ms and at 4 lots for 2 s. So yes to both questions of the brief: a close is held (the 290 is shared with up to 140 cancels), and the cap keeps lots open longer. A close is never held while a cancel passes: cancels stop first.

**Repair 1.** Keep the lot's own pace (20 refused cancels a minute, then 1 a second): it does the whole job. Take away the shared budget: cancels and questions counted, never held; closes held at 290 by the count of orders alone; entries by orders alone, as before. Trial (`trial-fix.py`, two lines of `limits.rs`): ten lots, all refused for 70 s: 290 orders in 10 s, 570 messages in 10 s, 1 560 a minute against 2 400 weight. The trial still counts cancels against entries (twice the storm: 10 of 57 entries not sent); the repair should not. If any cancel can still be held, the core must be told.
Price of the lot's own pace: after 1.5 s of refusals the last third leaves up to 1 s later (5 s, all: 5 634 old, 6 556 new). Acceptable.

## 2. REST surely not sent: works for long cuts, slower for short ones

Two lots, 40 seeds, position zero, middle / max ms:

| world | old | first | new |
|---|---|---|---|
| 3 s, REST surely not sent | 3 568 / 4 070 | 4 020 / 4 070 | 3 584 / 4 070 |
| 10 s, REST surely not sent | 10 575 / 11 070 | 11 070 / 12 004 | 10 591 / 11 070 |
| 3 s, REST silent | 3 568 / 4 070 | 4 020 / 4 070 | 3 113 / 6 004 |
| 10 s, REST silent | 10 575 / 11 070 | 11 070 / 12 004 | 10 153 / 11 560 |
| 100 - 600 ms, REST silent or 2.5 s late | 1 070 / 2 012 | the same | **3 012 / 3 012** |
| 300 ms, REST 429 | 1 070 / 2 012 | the same | **3 012 / 3 012** |

**Repair 2a.** The window is counted twice: `road` sets `born` to now + 500 + 600 ms, and `surely_not_coming` adds the close's window and 500 ms again. A short cut, the commonest kind, then costs one more second. Set `born` to now + the age alone.
**Repair 2b.** A 429 / 418 on a close is surely not carried out, but `rest_call` returns it as `Err`, so it comes as `Got::Failed` = no word. Tell the core as for `NOT_SENT`. The tapes answer 429 as `Got::Rest`, which the live hands never do: that is why no test shows it.

Nothing sold twice: 33 worlds x 40 seeds x 2 lots, sold never passes the position; a new lot right after (23 worlds x 40 runs): an old close sold its coins 0 times. A missing answer stays unknown. 800 calm runs of two lots: every byte sent is the same as by the old build. By reading: the age is checked before the stamp, so a late sale cannot arrive after its window.

## 3. The harness

`docs/research/reviews/tk1129-verifier-2027-01-02-hands-under-load-2/` on this branch. `faulted-worlds.rs.txt` is added to the end of `bot/hands/tests/tapes.rs` (80 coins instead of 2, a silent REST comes as `Got::Failed`; `shim.rs.txt` only for older builds); `build.sh` and `run.sh` show how. Tests: `h1_` faulted worlds, `h2_` a new lot right after, `h3_` limits, `h5_` the question, `h8_` a busy minute, `h9_` ten lots leave, `h11_` how many lots, `h12_` the storm of August. To keep: as `bot/hands/tests/faulted.rs`, with `h12_` (entries over 1.1 s = 0) and `h9_` (ten lots, 300 ms: flat under 1 s) as asserts.

World 11 (closed by another) leaves the books holding in every build: my exchange sends no word of that close. My first reading's silent REST was played as an empty reply; for the first build both give the same.

## 4. First 10 minutes

Unchanged from the first reading; add: no order with a reason «our order limit», and no entry resting over 1.1 s in `orders-DATE.tsv` against its cancel.

## Not checked

The share of own stops that really stand beside an entry in such a storm live (my lots arm one each); the exchange's real count of cancels; the two check days were not run again.
