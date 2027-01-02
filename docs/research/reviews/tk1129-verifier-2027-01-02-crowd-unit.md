# TK-1129 verifier: crowd dummies, second reading (the repairs), 2 January 2027

**LAND `t3/tk1129-crowd-dummies` @ `8eed42b2396858b1c7ab3c64a50b7a8a942e86c0`.** Quality 53252027905 and GC 53252027903 are green on that
sha. Read: the whole diff from `67264bfc4`. The probe ran on the tree merged with master `ba0c4fbdd` (`37dac87a1`, no conflicts).
On that tree all 131 tests of `bot/live` pass, and every `tapes` test of `bot/hands`. Master has moved since to `1a8360920`: it merges clean too, and of `bot/`
brings only `bin/addr-probe.rs`; that tree was not built.

Scope vs owner words: «Получаетсч можно спамить пустышками и когда пустышки начнут проходить - заходить?» - still a measurement; no entry depends on it.
Speed first: one probe on srv at a time, 6 build jobs; build 64 s, the first pass 425 s, most of it the eleven coin-days of tape; then the live tests, some 6 min.

## 1. The unit holds

The branch's own `Crowd::print` over public raw prints, against the true aggregates of the same ten stamps. Eight coins, 29 and 30
December 2026, 11 coin-days; at most one crossing a coin a minute and level.

| level | crossings | true aggregates, middle | under the bar |
|---|---|---|---|
| 295 | 1 178 (1 083 of MAGMAUSDT) | 299 - 321 by coin-day | 74 (6 %) |
| 661 | 385 (381 of MAGMAUSDT) | 659 - 707 by coin-day | 20 (5 %) |

- **Three copies, a cut line, a join of lines** (my model of the roads: a new delay every 20 ms, cuts of 0.02 - 2 s): the same crossings and the
  same middles in every coin-day. At worst 623 of 33.6 million prints came late, all withheld by the engine's own rule.
- **The bot's own record** of 1 and 2 January (70 073 prints, two dummy files and one trigger file): joined in the order heard = joined by id, 0 steps back.
- Over a whole day the joined count is 4 - 21 % above the aggregates (one aggregate can span stamps). At the crossing this is not seen.

## 2. The hot path holds

- Allocations: 0 in 294 prints before the dummy, 0 in 3 000 after it, 0 for 100 coins listed later; the dummy itself 1 (the made link's).
- The crate's own measure: 21.1 ns a counted print, 3.8 ns a joined one (page: 22 - 28 and 5 - 6).
- A burst of 3 000: middle 126 - 134 ns a print with the clock's own, the last hundred the same as the middle. srv was loaded.
- New: once a day, at the first crowd after midnight, every coin's count is put back: 14 µs over 700 coins, after the core's acts.

## 3. The fill ends the crowd kind only

In the made exchange, after a crowd dummy filled: one market sale of its 1.000, the same words as before; a real entry on the same coin and
side goes, and its lot of 3 stays; a stick's dummy and a trigger dummy go; no crowd one that day (their test), one again the next day.
A stick's dummy that fills still ends all three.

**Found, does not hold the landing:** `Crowd::new` leaves `day: None` (`crowd.rs:130`), so if the program starts late in a day and no crowd
comes before midnight, `due` (`crowd.rs:183`) does not see the day change: what the record seeded (the fill, the counts, the coin's six)
holds for the whole next day too (shown: 0 sent on day +1, 1 on day +2). No money, one day without the crowd kind. Repair: give `new` the UTC day.

**The cost of a fill:** an order is 5 - 25 $ (the coin's least), not always 6. Cents for most; at 25 $ and a further move of 3 % some 0.75 $ (arithmetic).
The high band needs about three days by the page; a fill ends the kind for the rest of that day, so more in a stormy week.

## 4. Without the line

By reading: no column, no header change, no count, no question but one check a print; a stick's fill goes the old road; `sent_lines` skips only
the moment `crowd`, which no file without the setting has. Not run as a byte comparison of two builds.

## 5. The first 10 minutes: only what differs from the earlier lists

1. The last column of `dummies-DATE.tsv` is now `aggs_10ms`. Today's file keeps its old header (no such name), new lines carry the number.
2. A sent `crowd` line has 295 or a little more (low), 661 or more (high); not 715 or 1 600. A number of 0 on all `stick` lines = the count does not run.
3. `DummyFilled` on a coin whose line says `crowd` and `filled` is **no reason to go back**: one sale `dc<run>-<n>`, then no sent `crowd` line until
   00:00 UTC, while `stick` lines and trigger dummies go on. On a `stick` line it still ends all three until a restart.
4. At most 6 a coin at each level a day; the same coin a seventh time = wrong.
5. `DummyStuck` after such a fill = look at the position by hand at once.
6. No restart in the last hour before 00:00 UTC, or the crowd kind may stand still the next day (section 3).

## Not checked

The exchange's own price band at 3 %; TLS and the real exchange; the tape on coins outside the eight, and no BTC or ETH.
