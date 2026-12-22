# TK-1125 verifier: `t3/tk1125-blow-follow` (22.12.2026)

Head `85586bfd81388bc1f2dd41823cb95b909ef65730`, delta to `30b433c36` (in master): 7 files, +560 −23. **Verdict: RETURN, two small items: the branch does not merge into master (`run.rs`), and the taker entry waits for its print without a limit (up to 393 s).** The logic is right: no look ahead, sides mirrored, off = byte-equal. The fill is not the trigger price; it is still 10 – 19 bps too cheap against the real book, so no dollar of these cells may be read before the entry goes through the book.

## To fix
1. **Merge conflict** with `origin/master` in `src/wickentry/run.rs`: one line, the list of keys in the error text (`kd, kw, kl` of keep-distance against `bs, bg`). Merge master, both lists in, CI on the new head.
2. **`take` has no time limit.** The order fills at the first own-side print after the flight, whenever it comes. A real taker order fills at once or not at all. Gate run, LYN out: `bg=n` 28 of 1 635 lots waited over 1 s, 18 over 5 s, the longest 393 s (PTBUSDT, 1000000BOBUSDT, MOVRUSDT); `bg=x` 2 of 1 265. With LYN 111 and 21; those of `bg=n` stand on average 175 bps better than the blow print. Give the order a short life (ours; for example 1 s), write the rest as an order without a fill with its own word, and one tape for it.
3. In the card, no code: the two paragraphs below on the real book and on rule P.

## 1. Look ahead and the fill
**No look ahead, by reading `blow.rs`.** The reference is the last print at or before t − `bw`. The extreme runs over past prints only. `bg=n` is sent at the blow print; `bg=x` at the first print beyond the extreme after the bounce. The order lives from that print + 50 ms and takes the first print from then on. Data: 0 of 3 129 fills before the order is in the book.
One leniency: the wait of `bg=x` ends at the wave's end + 50 ms, the flight of a cancel; nothing is resting there, so a break in these 50 ms should not be sent. Not counted, small.

**The price is not the trigger's.** Print after the flight, two ticks worse, fee 3.5 bps. Against the blow print `bg=n` fills from −231 to +385 bps (5 – 95 %).

**Against the real book.** I asked the vendor's book already in the store (`book quotes`, no download) for the moment each order goes live; book not older than 2 s, LYN out, grid 500:

| | `bg=n` | `bg=x` 1 % |
|---|---|---|
| orders with a known book | 1 543 of 1 635 | 1 219 of 1 265 |
| best price dearer than the model's fill, mean | **4.5 bps** (error 1.0) | **6.1 bps** (error 1.3) |
| 5 / 50 / 95 % | −40 / 0 / +57 | −39 / +0.5 / +61 |
| buys / sells | 7.1 / 1.9 | 9.2 / 3.2 |
| October / November / December | 5.5 / 3.8 / 3.8 | 5.7 / 5.9 / 6.9 |
| walking 500 $ beyond the best price adds | 6 – 13 bps | 6 – 13 bps |
| **whole entry dearer than the model** | **10.5 – 17.6 bps** | **12.0 – 19.1 bps** |

So the fill is optimistic, by a known and modest amount: the direction is not false because of it, but a few dollars a trade decide here. 10.5 – 19 bps are 0.5 – 1 $ on 500 $: 860 – 1 440 $ a grid for `bg=n`, 760 – 1 210 $ for `bg=x`, if every lot is a full 500 $.
**`book walk` does not see this:** it takes `p_in` as given and charges a maker entry (`src/wickentry/book/walk.rs`, line 307, `t3/tk1125-book-rust`). For `bs=f` it must walk the entry too and charge 3.5 bps. That is a gate before any reading.
Smaller: the print's side is read only with `fc` / `fs` (all cells of the files have `fc=100`); with it the filling print needs an own-side print in the same millisecond at our price or better, not to be one itself, so the slip can be under two ticks, never better than a real trade.

## 2. Stop, exit, sides
- The lot is an ordinary lot of its own side in the common code (`gen_core`), the lists are swapped after the pass. Tapes: both sides for `bg=n` and `bg=x`; the stop 1 % above a sell.
- Data: stops at −106 bps in the median (buys −105, sells −108); 13 – 14 % of them worse than −150 bps, 75 of 1 963 in plus (100 ms of flight in a burst). MACD exits: median +59 / +66 bps, buys and sells alike.
- Fees on all lots of the gate run: 7.0 bps for each stop and MACD exit; netted pairs 7.0 on the closed lot and 0 on the consumed one. Right.
- **Rule P does not close the wave the lot enters in.** It waits for a new cross (`В-354`). A lot with the move is in the favourable colour from the start in **74 %** of the lots (against the blow: 8 %). These leave only after the MACD has gone against them and come back: median hold of the MACD exits 15.5 s against 1.4 s for the others. The code does what the key says; the card should say it, for «led by the wave» is not what these cells test. Without the 1 % stop it would be waiting in a loss.

## 3. Off = equal, same blows
- My own `cmp` of the blow gate cells: 18 of 18 tables byte-equal. `equiv.log`: 48 of 48. The binary is of 97c44f27b; the head adds only the card.
- Blows: 1 819 = 1 819, by coin, turned side and time, 0 on one side only, for both forms (my count).

## 4. `b2` and the tapes
- `b2` with `np=1` is refused with a clear text, a test holds it. That closes my finding.
- Deeper extreme: replayed by hand. With the rule the second bounce belongs to 92.9 and nothing fills; a rule that keeps the first bounce fills at 93 at 2 350. The tape fails without the rule.
- Sell-side blow at engine level: entry 106, stop at 111.4 (level 111.3), exit at the centre 101. Right by hand; a wrong sign fails it.

## 5. Unproven, since no mutant was run on item 16
- `maker = false` in both places of `engine.rs` (which print may fill, the volume cap): no tape has aggressor sides. Weak support from the book: with a spread of 3 ticks and more the print is exactly at the taker's side in 12.4 %, at the other in 1.9 %.
- `bl=w` with `bg=x`: the tapes have a wave that never ends; only the clock is tested. 438 orders of the gate run end by it.
- The MACD exit of a lot with the move, rule P's new cross for it, and the fee inside the driver: no tape, only the data above.
- `lad_*` on the blow's side: no tape; labels only.
- Killed by reading the tapes: flight one print early or late, sign of the slip, break before a bounce, touch taken as a break.

## Checks
GC and Quality: success on the head SHA. No secrets, no Python. `kb.py check` on the merged tree: 0 errors, 5 warnings.
Not checked: grids 0, 250, 750; the cells (not started; since 06:17 UTC the files hold 132, four rows with a flight of 150 and 300 ms are new, the card says 128); months outside October – December; the book in 138 of 2 900 orders.

Scope vs owner words: «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» - the other side of the same events, with a stop; «короче покрути по всякому необязательно заходить прям на сведующей свече где все уже кончилось» - `bg=x` waits for a bounce and a new extreme
Speed first: no engine run by me; stored tables and 1 443 short reads of the stored book, 7 s. The cells are about a minute or two a grid.

RETURN t3/tk1125-blow-follow 85586bfd81388bc1f2dd41823cb95b909ef65730: conflict with master in run.rs; the taker entry has no time limit

---

# Re-check: `9325d7e3d0226bd9a7ee726e042712fa1018bb4f` (22.12.2026)

12 files, +1 173 −41 against master (c4d28d2b8). **Verdict: LAND. The three points of the RETURN are closed; every order, MACD exit and first touch of the gate cells was counted again on the raw tape. One sentence of the card is wrong for 1 % of the touch values (remark 1).**

## 1. The points of the RETURN
1. Merge: no conflict with master, and none with `t3/tk1125-rr-read`.
2. Life of the taker order: `bt`, 1 000 ms by default, else `no print`. In the gate cells no fill is later.
3. The two paragraphs (real book, rule P) stand in the card.

## 2. The merges
The branch's own delta before the merges (eb562fe09) set against today's delta to master, line by line: nothing lost, nothing of master deleted. New by the merges only: the grant call in its present form, both key lists in the error text, the refusals with the risk exits.

## 3. Off = equal
- Gate cells of the entry against, old and new binary: 18 of 18 tables byte-equal by my own `cmp`; `equiv.log` 48 of 48.
- My engine run with the new binary, grid 0, LYN out: the 46 gate cells of the risk exits give all 25 tables of master's gate byte for byte; six cells of the registered risk run (ladder steps, part exits, MACD, site entry) give the stored rows of six tables byte for byte (3 106 lots, 1 426 parts).
- Binary 8d25411b is the head's code: the build key computed again from the worktree's files is the one it is stored under.

## 4. The new keys on the raw tape (gate cells 1 - 5, grid 500, 71 coins, LYN out)
| | counted | differ |
|---|---|---|
| orders: bounce, break, time sent, time filled, «no print», «not sent» | about 5 300 | 0 (one exact tie at 2.000 %, AINUSDT) |
| MACD exits with and without `pa=1` (own 12 / 104 / 42 on 250 ms bars) | 2 024 | 0, the same bar each |
| stops later than my MACD signal + 100 ms | 11 rows, 7 lots | 0: no print on the exit's side stood in between |
| first touches, 4 levels | 11 104 | 112, remark 1 |

- Bounce and break read past prints only; the fill's own bar is never a signal bar.
- The price is two ticks worse than the print; the real book is still 10 - 19 bps dearer (first record).
- `book moments --entry taker` reads the wider `fills.tsv`: all 2 910 entries and all 3 212 taker exits of the gate cells are in its list, no moment twice, none foreign.
- The six mutants of the card: each read against its named test, each fails it. Not run again by me.

## 5. The prepared cells
222 a grid, md5 of the three files as in the card. Every name says what its keys say. **The run was started at 09:29:46 UTC, before this verdict, with this binary; both grids ended at 09:48:31.** Since the code lands unchanged, it needs no repeat. Gate before any dollar: `book walk --entry taker` on both grids.

## 6. Remarks, none stops the landing
1. **`t_m1_ms` ... `t_p3_ms`: «0 = not there» is not true for 112 of 11 104 values (1 %).** The stored window ends sooner than an hour after the fill (17.5 min at the earliest), the tape goes on and touches later. By level: +2 / +3 % 82, +1 % 28, −1 % 2, so far targets look a little rarer than they are. A reading of touches says «not within the window», or leaves out fills whose window ends within the hour.
2. `bf=0` would let a print of the trigger's own millisecond fill the order. No cell uses it.

## Checks
GC and Quality: success on the head SHA. `kb.py check` on the merged tree: 0 errors, 5 warnings. No secrets, no Python in the branch.
Not checked: the results of the run itself; grids 250 and 750; months outside October - December.

Scope vs owner words: «искать взлом рынка в другом месте, либо в этом со стопом» - the other side of the same blow, always with a stop; «необязательно заходить прям на сведующей свече где все уже кончилось» - the bounce and break forms
Speed first: two engine probes, 3.5 minutes together behind the lock; the tape recounts 10 - 20 s on four threads

LAND t3/tk1125-blow-follow 9325d7e3d0226bd9a7ee726e042712fa1018bb4f
