# TK-1125: the spec, v14 (1.01.2027) - built from the code, checked against two replays

Owner: «не забывай проверять себя в спеке на хуйню» · «чек спеки. калибровка» · «нужна максимальная правдоподобность движка» · «пока собираешь параллельно спеку провалидируй» · «меня интересует всегда просадка и риск ревард».

**Version 4 with the launch brake, whole road 4 ms, one 500 $ deposit, seen days: largest fall 7.1 % / risk-reward 1.98 / 4 362 $ (February - July) | 7.1 % / 2.15 / 1 366 $ (1 October - 18 December).**
These are with the repaired charge of R5 (stored lots re-read; before it 4 366 and 1 372 $). Every other $ on this page, the neighbour rows and section 16 included, was counted before R5.
The largest fall is one coin's evening on each range (TACUSDT 41.6 of 50.7 $, POWERUSDT 38.9 of 46.4 $); without that coin 6.9 | 6.7 % (version 4, 4 ms, **no brake**).

v14 corrects C's section and adds its rows to «Ours, not the exchange's» (`tk1125-critic-2027-01-01-new-variant.md`, F1 - F6). Texts only: C stays frozen, nothing in its trade or version 4's changed.

v13 adds 16A.15 - 27: what the written bot does that no sentence held (contracts, size by step, clock, lost prints, the resting stop, the guard). Nothing in version 4's trade changed.

v12 adds «The robot, where it differs from the backtest» (16A; the critic's 14 sentences, `tk1125-critic-2026-12-31-spec-final.md`) and its repairs; the file is `spec.md` from now on. **The hand-removed fill, the print cap of 8.2, the four grids and the charge of an exit without a book are the backtest's, not the robot's.** v11 added the candidate **C** (its own section below; git keeps v10); version 4's text is v10's with the second engine's eight sentences (2.2, 4.1, 6.3, 8.3, 9A, 10.1, 11.3, 12.1). v10 replaced v9 (`docs/archive/TK-1125-spec-v9-2026-12-27.md`). No threshold, coin or size moved. One engine-side line changed: the charge of an exit without a book (R5, 11.4). Versions written: **1** (live, the ruler) and **4** (third taken at 2.5 %). Records: `docs/research/reviews/tk1125-verifier-2026-12-29-spec.md` (trades equal 60 of 60), `tk1125-critic-2026-12-29-spec.md` (version 4 earns at every neighbour counted).

**Blind check, 31.12** (`tk1125-verifier-2026-12-31-spec-final.md`): a second engine written from sections 0 - 14 alone found 156 of 157 sends and 68 of 68 lots of version 4 equal in ms, price and exit on five seen days; size and $ equal on 55 of 68, on 66 with its eight sentences (now in the text). Not tested: refusals (2 of 691 sends), an exit without a book (11.4), the live rule of 4.2 and section 15, the last half hour, three of the four grids outside the deposit and brake count, 2025 and 31 December. It proves the text, not the edge.

**Why.** A second engine written from the old text alone (`docs/research/reviews/tk1125-verifier-2026-12-27-second-engine.md`) got 78 and 65 % of the fills and no equal stop. The twelve holes `H1` ... `H12` and the two unsaid `U1`, `U2` are tagged below.

**Code names.** Code: master `ee64d042a` (and this page's branch for R5). `E:` = `src/wickentry/`, `L:` = `looks/src/`, `S:` = `looks/sitecount/src/`. The post-only rule (H-621) is on master. Cells 3404 and 7101 are the runs 2504 and 9101 of rule `bx=4` under the old names. August - September was read once (`exam`). The site's road is set by its own task: 4 ms, months to 28 December (`week-dec28.md`). Run scripts: `tools/p42/tk1125/post-only/`, `assembly/srv.sh`, `bounce-grid/asm.sh`.

**Words.** Long = a stick down, our order buys. Short = the mirror (every sign turns). `side` = +1 long, -1 short. Time = the exchange's ms of a print. The tape = Binance USDT-M aggregate trades with the taker's side (one record can join up to 100 ms of fills of one price and side under the first one's time). Road = **4 ms** from the exchange's stamp of a print to our order standing there (news and order together; section 16). After our own fill or refusal the page charges it twice, 4 for the news and 4 for the order (6.4, 9.4, 10.2): harsher than the measurement. «Beyond» = strictly past a price by **more than half a price step**.

## The trade, in the order it lives

### 0. Data
- 0.1 Days read: 1 February - 31 July and 1 October - 18 December 2026. August - September and 19 - 28 December 2026 are open since. The engine drops a window that ends less than 1 860 s before the end of the last readable day (`E:retune/driver.rs:1507`), so **the last half hour of a range has no lots** (R6). `U1` **1 February is in no row**: the still window reaches back 1 440 min into a closed day (`L:assembly/rows.rs:prepare`, `L:longline/still.rs:floor`). **30 September is read** for the lots of 1 October (`L:assembly/read.rs`, floor = first day - 1); no lot of version 4 on grid 0 rests on it. A range that starts before February takes its own first day as the floor (`L:longline/still.rs`, `floor_from`).
- 0.2 `LYNUSDT` is in no list (`L:riskset/lots.rs:DROPPED`).
- 0.3 **One fill is removed by hand**: BABYUSDT short of 5 June, fill ms within 1 500 of 1 780 651 800 842 (`L:fastturn/load.rs:BROKEN`, `L:longline/deal.rs:Rule::class`). At 4 ms it is not listed, so versions 1 and 4 do not feel it.
- 0.4 Four bar grids are one sample: $ = sum of the four / 4. `H3` They are four starts of the 0.25-s bar: **125, 187, 0, 62 ms** past the quarter second for grids 0 / 250 / 500 / 750 (`srv.sh --grid-mo`, key `mo`). A robot has to be given one. They are not four samples: 1 477 of 1 488 | 473 of 475 sticks are the same in all four.

### 1. Coin list
- 1.1 `H11` Price step of a coin and UTC day: the coarsest of {1, 2, 5} x 10^k (in 1e-8 of price), not over a tenth of the day's first print, that **at least 80 %** of the day's prints are multiples of: at most floor(n/5) of n prints off it, equality passes (`E:blowlist.rs:grid_step`). Not the exchange's tick size and not a common divisor.
- 1.2 Day D uses the step of **D-1**; its own day's only where D-1 has none (`tools/p42/tk1125/new-days/ctx_db.py`). The robot: 16A.3.
- 1.3 A lot is **on the list** when step / **our order's price** < 0.0001, strictly; no step for the day = not listed (`L:fastturn/load.rs:read`, `fine`). The day is the blow's day.
- 1.4 The engine itself takes every contract (`topn=0`): no volume, volatility or age filter. The list is applied to the lots afterwards, by 1.3.
- 1.5 The step used in order and level arithmetic (rounding, «beyond») is that of the day on which the engine's window of the coin starts (`E:retune/driver.rs`, `E:io.rs:tick_on`); it can differ from 1.2's day near midnight.
- 1.6 **Still coins (version 4 only):** a long on a coin not on the list, whose minute closes of the **240 complete minutes before the stick's minute** give (highest - lowest) / **lowest** < **0.10**, strictly (equal 0.10 is out) (`U2`; `L:longline/still.rs:windows`, `L:longline/deal.rs:Rule::class`). Closes come from the minute bars (`/data/bars/m42`); a minute without a bar is skipped; a short history is judged on what there is. With no bar in the 1 440 minutes, or no bars of a day the 240 minutes touch, the last print of each minute is read from the tick store; a day that neither holds stops the reader with an error if the coin has bars of an earlier day; a coin with none before (a new listing) is judged on what there is (`still.rs`, `windows`, `hole`). Nothing before 1 February.

### 2. Blow
- 2.1 Reference = the last print **at or before** t - **1 000 ms**, t = the print judged; no print that old on the tape = no blow (`E:blow.rs:ref_print`). In a silent coin the reference is older than 1 s.
- 2.2 Blow = a print **5 %** or more below the reference (long); equal 5 % counts in the rule, binary rounding can miss it (`E:blow.rs:short_of`; R1). Count in whole price steps: exactly 5 % and exactly 2 % count. The stored engine misses them (R1).
- 2.3 `H10` One blow a coin and side: it counts when t - (the last **counted** blow's t) is **strictly more than 60 000 ms**. It counts, and opens a new minute, whether or not an order follows (`E:blow.rs:take_quiet`).

### 3. Extreme
- 3.1 `H4` The furthest price of the prints **from the reference print on**, not from the blow's print: it can be older than the blow (`E:blow.rs:flight_fill`, `ext` starts at `ref_p`).
- 3.2 A print makes a new extreme when it is beyond the old one. Prints off the price grid count.

### 4. Bounce
- 4.1 A print **after** the blow's print with price / extreme - 1 >= **0.02** (long; equal counts, R1) (`E:blow.rs:flight_fill`). Count in whole price steps: exactly 5 % and exactly 2 % count. The stored engine misses them (R1).
- 4.2 The whole millisecond is read: none of its prints from that one on makes a new extreme, and its **last** print is also >= 2 % back (`E:blow.rs:whole_ms`, key `br=w`).
  A robot learns that a ms is over from a later print or from silence. **Its rule: ms t is judged on the prints in hand at the first print of a later ms, or when 1 ms has passed since the last print heard of ms t, whichever comes first.** The closing print only closes: the order goes at the extreme of ms t even if that print is already past it (5.3). Messages with `X` other than `MARKET` are dropped first; with several connections a print counts once, by its trade id, when first heard, and a ms is closed by the first connection that shows a later ms. On our sends of 2 - 10 November this gives the engine's ms and extreme in 98.6 of 100 (sticks 98.8); a clock from the first print of the ms gives 90.8 (93.0), a send at each print 36.9 (47.4).
  A print of an older ms heard late counts for the extreme, never becomes the last price, and starts the 1 ms of silence again.

### 5. Send
- 5.1 At that ms: one post-only limit, priced from the extreme known then (the whole ms).
- 5.2 Version 1: **at the extreme** (the print's own price, not rounded: R2). Version 4: **0.05 % short of it**, nearer to the market: long extreme x 1.0005 rounded **down** to the step, short extreme x 0.9995 rounded **up** (tolerance 1e-9 step) (`E:blow.rs:order_price`, `E:filter.rs:tick_round`, key `bo=-0.05`). The rounding goes towards the extreme. The robot rounds every price to `tickSize` (16A.2).
- 5.3 A later extreme does not move an order already sent.

### 6. Post-only: arrival and refusal
- 6.1 Arrival = send + **4 ms**. `H5` Prints of the arrival's ms stand **before** our order: they can refuse it and cannot fill it (`E:blow.rs:flight_fill`, `bi` off).
  The 4 ms row holds for an order that reaches the exchange before 5.0 ms from the start of ms t, the wait of 4.2 included: a road under 4.0 ms without the wait.
- 6.2 Old rule (`bx=2`, the last print alone): no stored lot of today stands on it.
- 6.3 Refused when, at the arrival, **either** of two prices crosses or equals ours (long: at or under our price + half a step; short: the mirror):
  (a) the best quote of the other side from the last book picture, moved past every print since it;
  (b) the last print since that picture whose taker met the other side (long: a buyer), moved past the prints after it.
  No picture = the order rests. The last print alone refuses nothing (`L:bgrid/quote.rs` `crosses`, `judge`, `listed`; `E:crossed.rs`). On the exchange this is `GTX`: rejected (-5022) only when it would match on arrival. The engine reads no book: refused sends are listed from a first pass and the engine runs again, a third time only if the new sends are over a tenth of the list. Sends new in the last pass are not judged and rest: at 4 ms **6** in February - July (after a third pass) and **2** in October - December, four grids together (8 ms: 11 and 2).
  The picture is the last one stamped at or before the arrival's ms, of any age; prints after its stamp, the arrival's ms included, move it.
- 6.4 The robot learns of a refusal at arrival + **4 ms**.
- 6.5 `H9` At that news it sends again **at once** if since the latest extreme some ms has already ended >= 2 % back, **wherever the price is now**, at the latest extreme; otherwise at the next such ms. Only while the order's life (12) is not over (`E:blow.rs:flight_fill`, `bounced`, `known`). A second send refused is treated the same, without limit. The robot sends no second time (16A.8).
  To equal this the robot holds the re-send until ms (arrival + 4) is judged by 4.2; all lots after a refusal are 10 | 6 a grid, -14 | 0 $ raw.

### 7. Fill
- 7.1 `H5` The first ms **after** the arrival's ms that holds a print **beyond** our price (either side's print) **and** a print of the taker who would meet us (long: a seller) at our price or lower (`E:blow.rs:flight_fill`, `E:fillcap.rs:ms_has_match`). A touch never fills. Price = ours; time = that ms.
- 7.2 A second lot of one coin and side at the same price (within half a step) is refused; so is an 11th open on a side, which never happened (`E:engine.rs`, `same_side`, `10:1`). The robot: one a coin and side (16A.6).

### 8. Size and cap
- 8.1 `H7` $ = min(500, **5** / (s + **0.00049**)): s = the stop's distance (9.1), 0.00049 = maker 0.014 % + taker 0.035 % (`E:riskexit.rs:lot_usd`, `rq=1`, `rd=500`).
- 8.2 `H6` Cap: not over the $ of the takers who would meet us, at our price or past it, in **[fill's ms, fill's ms + 1 000 ms)**: the whole ms of the fill counts, the last instant does not. Lots of one side that only the same prints could fill share them, in the order of the fills (`E:fillcap.rs:matching_usd`, `CapBook::grant`, `fc=100`). Nothing granted = no lot.
- 8.3 **Version 4, list lots only:** x min(1, B / border). B = the $ in the book between the extreme and our stop, in the last book stamped before the send (send - 1 ms), bids for a long, asks for a short. Both ends are counted, the extreme and the stop (`L:riskset/books.rs`). Border **35 425 $ long, 50 067 $ short**; equal = 1. No book, a level the book cannot bound, or a stop **over 10 %** from the best price: factor 1 (`L:riskset/books.rs:answer`, `L:riskset/money.rs:scale`). Still-coin lots: not shrunk. B is the sum of the book's real levels from the extreme to the stop, both included; the 14 distances of 11.4 are not used here.

**A setting of the robot with two values** (`tk1125-critic-2026-12-31-version4-2025.md` §3; the default of this page is unchanged):

| value | border, long \| short | lots it shrinks |
|---|---|---|
| **x1** (every row of this page and of `launch.md`) | 35 425 \| 50 067 $ | list only |
| **x2** | 70 850 \| 100 134 $ | every lot of version 4: list lots, both sides, and the still coin's longs (the long border); it has no other lots |

- B, equality, the three cases of factor 1 and the order (the brake's share of 8.1, then 8.2, then this factor with its full border) are the same for both. The two borders and «still coin yes / no» are settings, not code; the log writes both factors, x1 and x2, at every send.
- **PS-1575's mark F says x2** (2025 without the brake: fall 14.4 % for 16.4, risk-reward 1.98 for 1.89, 2 525 $ for 2 655). **Beside the brake it costs 24 | 18 | 8 % of the $** on February - July | August - September | October - 18 December, for 0.7 | 3.3 | 1.9 points of bad case (the critic's replay, the table under «Open»).
- **The owner chooses the value before step (c)** of the ladder; none is chosen here. Steps (a) - (b) send 20 $ flat.

**Open** (the critic's T3):

- F and the brake together is not a registered row. Seen figures, the critic's replay (not verified by a second reader; to be repeated by the pinned reader, `G` dealt over `F`, stored lots, no engine pass, before a page prints them), fall % / risk-reward / $ / bad case:

| days | brake, x1 | brake, x2 |
|---|---|---|
| February - July 2026 | 7.7 / 1.98 / 4 350 / 7.6 | 6.6 / 1.95 / 3 312 / 6.9 |
| August - September 2026 | 5.9 / 1.85 / 1 263 / 11.5 | 7.9 / 1.94 / 1 036 / 8.3 |
| 1 October - 18 December 2026 | 7.1 / 2.15 / 1 366 / 7.5 | 5.2 / 2.23 / 1 256 / 5.7 |
| 2025, a label | 9.0 / 1.84 / 2 188 / 10.1 | 8.5 / 1.99 / 2 217 / 9.6 |

  (February - July's 7.7 % is the site's counter, `brake.md`; `launch.md`'s 7.1 % is the reader of PS-1575 on the same lots: one stop of TACUSDT, 7 July, is 1.43 $ apart.)
- `launch.md`: every $, fall and bad case with the brake is on version 4's borders; with F expect about 3 312 | 1 256 $ for 4 350 | 1 366.
- P1 («P1 stays») was read on «version 4, border grown», not on F's. One count of `sizeplan` with the brake and the weight «every lot, border x 2» is needed at step (d), not before.
- C's and B's words belong to version 4's borders as frozen. Their joining with F's borders is a new row on new days. Nothing of the doubling changes.
- For new days: G and FG side by side from the first replayed day of the robot, F's four conditions, one reading; the length from the widths, written before.

### 9. Stop
- 9.1 `H1` s = **a quarter of the blow's per cent**: 0.25 x abs(extreme sent / reference - 1), reference = that of the first 5 % print (`E:engine.rs`, `moved`; `E:riskexit.rs:risk_of`, `rs=0.25`). The engine holds s in [0.3 %, 5 %]: the floor cannot act (the smallest stop sent is 1.23 %), the cap acted on one lot of 1 963 (CTUSDT, 19 October, a blow of 20.7 %: -5 $).
- 9.2 Level = **our fill price** x (1 - side x s), not rounded to the step.
- 9.3 `H12` Fires on the first print **at or through** the level (either side's; tolerance 1e-12), from the fill's print on (`E:walk.rs:stop_hit`).
- 9.4 `H12` Nothing is sent before the news of the fill (fill + 4 ms). Fired earlier: the market order leaves at fill + 4 and takes the first print of the exit's side from **fill + 8 ms**; fired later: from trigger + 4 ms (`E:book/stopnews.rs:moved_exit`). Its price: 11.4. Version 1 ends here: a market order. The robot arms the stop by its own print (16A.11).

### 9A. The limit at the stop and its charge (version 4, list and still lots)
- Trigger = max(first print at or through the level, fill + 4).
- The stored market sale stands only if **both** the exit's print made two price steps (1.5) worse **and the price the lot is charged by 11.4** are at the level or better (tolerance 1e-9; `L:assembly/read.rs` `limit_sale`; at the lot's own size `S:count.rs` `leave`).
- Else a limit **at the level** arrives trigger + 4 and waits **100 ms**; it fills on the other side's takers **a whole step** past it, up to their coins; maker fee.
- What is left goes to market at: the charged price + (the book's sale at trigger + 108 less the book's sale at trigger + 4), both held to the tape's last print of any side.
- The book's sale at trigger + 4 and + 108 = the price of 11.4 for the whole size of 8.1 - 8.2 in the ms of the first print of the exit's side at or after that moment, held to the last print of any side of that ms.
- The limit takes prints from trigger + 4, that ms included, to trigger + 104, that ms not. The share it fills = those coins / the coins of 8.1 - 8.2.

### 10. Take (version 4, list lots only)
- 10.1 A **third** of the coins at fill price x (1 + side x **0.025**), rounded **away** from the entry to a whole step (`L:riskset/walk.rs:limit`). A third of the coins the lot has after 8.3.
- 10.2 Sent at the news of the fill, stands from **fill + 8 ms**; filled by the other side's takers **a whole step** past it, at most their coins, **strictly before** the stored exit's ms; maker fee (`L:riskset/walk.rs:read_one`, `L:riskset/money.rs:taking`; `L:assembly/rows/versions.rs:versions`). The robot sends it when the entry has ended (16A.10).
- 10.3 The rest leaves by 9 or 11. The take's window ends at the exit stored before 9A, also when 9A moves that exit.

### 11. Colour exit
- 11.1 MACD **12 / 104 / 42** on closed **0.25-s** bars (0.4), a bar without a print keeps the last price, warmed over 40 x 104 bars (1 040 s) (`E:macd.rs`, `WARM_MULT`, `RULE_P`).
- 11.2 First the histogram must **cross into our favour** (previous <= 0, this > 0, in our direction) on the fill's bar or later; in our favour already at the fill does not count.
- 11.3 The exit is the first later bar whose histogram is lower than the bar before it, if the bar before it was in our favour; the lower bar itself may already be at or under zero. Lot in plus or minus alike; there is no other target.
- 11.4 Sent at the **bar's end by the clock**, not when a later print proves the close; **4 ms** of flight, taker. It takes the first print of the exit's side at or after bar end + 4 ms; that may be the very print that proves the bar over (`E:macd.rs:end_of`, `E:riskexit.rs:signal_at`). The order's life (12.1) also ends at the bar's end, + 4 ms.
  **Price.** The book as of the ms of the print taken. Take the last print of **our own side in that ms**, if it is newer than the book; without one, the last print of any side (`E:book/walk.rs` `tape_at`, `own_caps`). Everything the book shows better than that print is gone. Our coins are sold into what is left, never better than that print. The book is kept as the $ within 14 distances of the best (0.05, 0.1, 0.2, 0.3, 0.5, 0.75, 1, 1.5, 2, 3, 4, 5, 7, 10 %), spread evenly between them; past 10 %, the first book after the moment, else 12 % (`S:book.rs` `through_tape`, `BEYOND`). Our coins = the engine's size (8.1 - 8.2, before 8.3) and the other lots of the position leaving in that ms. A book older than **2 000 ms** is none (`MAX_AGE_MS`).
  **No book:** the print of our side, 2 steps worse, less the mean of the worst quarter of the gaps between the print price and the walked price in the coin's band of the day before's volume, borders **5 / 20 / 70 / 850 M$** (`E:book/recheck.rs` `BANDS`, `price`, `mt=2`). **An unknown volume of the day before, or a band with fewer than 20 walked lots (four grids together, so about five sticks), takes the charge of all bands together** (R5, repaired: `BAND_MIN_LOTS`). The gaps are those of cell **1504**, every contract, over the whole range, whatever version is priced (`L:fastturn/load.rs:CHARGE`).

### 12. Order life
- 12.1 `H2` The order lives until a position opened at the extreme's print would leave by rule 11.2 - 11.3 with **MACD 6 / 52 / 21** on the same bars, plus **4 ms** of cancel. A print exactly at that end still fills. Never ending on the tape = never taken away (`E:blow.rs:Life`, `E:engine.rs:wave_end`, `bl=w`). The life bounds the first send too: a bounce after its end sends nothing.
- 12.2 `H2` The life starts at the **blow's print**, also where the extreme is older than the blow (3.1) (`E:blow.rs:flight_fill`, `anchor: i`). Until an order is in flight every **new extreme after the blow starts it again**; an extreme during the flight or while it rests does not. After a refusal it starts at the latest extreme's print.
- 12.3 `H8` **Version 4, list lots:** the lot is dropped when fill ms - **arrival** ms of its (last) send is **over 1 000** (1 000 stays) (`L:assembly/rows.rs:prepare`, `LIFE`). This is a sieve of the lots, not a cancel in the engine. Still-coin lots keep 12.1. The robot: 1 s on every order (16A.9).

### 13. One deposit
- 13.1 A grid = one **500 $** deposit, no leverage, no reinvestment. Lots in the order of their **fill** ms (tie: coin name). A lot is taken only if the $ still open + its size <= 500 (equal fits, tolerance 1e-9), else dropped whole. A part frees its $ when it leaves, at or before the next fill's ms (`L:riskset/money.rs:granted_capped`). In these figures resting orders hold nothing. A robot's resting order holds margin: -27 | -54 $ for version 4 (`robot-room.md`). A long and a short of one coin stand together three times a grid: the account is in hedge mode. The robot judges the 500 $ at the send (16A.5).
- 13.2 $ = sum of the four grids / 4. Largest fall = per grid, the largest fall of closed $ in the order of exits, mean of four, **in % of 500 $**. Risk / reward = mean winning lot / mean losing lot (`L:assembly/rows/versions.rs:reward`).

### 14. The brake
- Fall = the highest running sum of closed results / deposit, less the sum now, over closed pieces. The next order is a **half** from a fall of **4 %** until under **2 %**, a **quarter** from **7 %** until under **3.5 %**. The share is set **at the send**, by the pieces closed by that ms; the third taken off is a piece of its own. It is a share of the $ of 8.1; the cap of 8.2 and the factor of 8.3, with its full border, come after it. Each grid has its own sum (`brake.rs`, `Replay::size`). No clock; open lots are not counted. The sum, its highest and the two marks are written to disk and survive a restart. Lots are counted with it and without it; the row says which (`S:brake.rs` `LAUNCH`, `brake.md`).
- The second step does not move the fall on the seen days (20 | 22 lots a grid at a quarter, -38 | -40 $); on 2025 about 134 of 1 360 lots. It is kept for a broken robot.

### 15. The launch rule (the robot's, not in the backtest's $)
- From the 20th lot on, a fall **over 8.6 %** sends the orders to **20 $**; the count goes on, on paper, as if the quarter had been sent. Back to the quarter under 7 %. After **100** small lots in all, off.
- The line of the lots won (0.540 x lots - 13.6) is only logged.
- Drawn on stored lots at a **6 ms** road, February - July and October - December together (`launch.md` §5): a sound robot is called within 300 lots in 2.4 | 0.4 % of histories at 6 ms (February - July | October - December) and 0.0 % at 4 ms (`launch.md` §5; 3.0 | 25.3 % is the won-share line, only logged).

### 16. The road
Version 4 with a third, **with the brake**; largest fall % / risk-reward / $; February - July | October - December; seen days; rows counted before the R5 repair (`delay-tail.md`).

| road | February - July | October - December |
|---|---|---|
| **headline: the whole road 4 ms** | 7.1 / 1.98 / 4 366 | 7.1 / 2.15 / 1 372 |
| the plan: as in life with the measured tail (the critic's model) | 7.4 / 1.91 / 3 997 | 7.2 / 2.04 / 1 165; $ to plan with about 1 073: the stop, the exit and the window were picked on this range, their six neighbours give 0.921 of the base at 4 ms (`neighbours.md`, item 4), carried over by arithmetic |
| as in life, autumn news, the order's way 3 ms flat (`В-396`, 24 draws) | 8.2 / 1.80 / 3 135 | 6.8 / 1.93 / 941 |
| the hard side: the whole road 7 ms | 9.0 / 1.76 / 2 922 | 6.4 / 1.93 / 832 |

- Beside the exchange news and order take about 2.2 ms at the middle, 2.7 in a crowd (the order timed in quiet minutes, the robot's own work not in it).
- **The robot hears raw `@trade` on `/public`**, several connections, the first heard wins; never `@aggTrade` on `/market` (130 - 150 ms late).

### 16A. The robot, where it differs from the backtest

From the critic's record of 31.12 (`tk1125-critic-2026-12-31-spec-final.md`). Prices are its replay of the stored 4 ms lots with the brake (measured, not verified by a second reader); February - July | August - September | 1 October - 18 December | 19 - 30 December 2026, or the first three, or the first and third of these; all seen days.

1. The hand-removed fill, the print cap of 8.2, the four grids and the charge of an exit without a book are the backtest's; the robot has none of them. *Price of the cap (partial fills are whole lots here): for us, 88 | 23 $.*
2. Every price sent is rounded to the exchange's `tickSize`; the 80 % step only makes the list. The entry goes towards the extreme (5.2), the take away from the entry (10.1), the stop's limit as in 12.
3. A coin without a whole previous day is not traded, neither as a list coin nor as a still one; a robot without a whole previous day waits for the next midnight; yesterday's list holds until the new one is ready, at most 5 minutes (the robot written, dry and live: while D-1's step is not out, the step of D-2 stands, never finer than the exchange's tick now; owner's question of 1.01, «А почему по сегодняшнему шагу нельзя понять ничего?»). *Listing days: 27 | 0 | 3 | 0 lots a grid; without them 4 287 | 1 264 | 1 352 | 135 $, falls equal. The first 5 minutes of a day: 6 | 1 | 2 | 0 lots, 26 | 0 | 19 | 0 $.*
4. No send unless the contract is `TRADING` with no settlement date set. *48 of the 334 coins of our lots carry `SETTLING` in the file of 28.12; a lot caught inside costs at most its size, 385 $ (arithmetic).*
5. The 500 $ are judged at the send: open lots, resting orders and this one; what does not fit is not sent and not kept. *-27 | -54 $.*
6. One lot or order a coin and side. *0 $: it has never happened.*
7. No book at the send, or no depth feed: full size, written to the log. The border is x1 until the owner says otherwise, his word before (c). *The whole depth feed lost, every order full: 7.7 / 1.96 / 4 634 | 5.7 / 1.87 / 1 343 | 7.5 / 2.08 / 1 334. Not sending list orders with no book would cost 47 | 0 | 14 | 0 $.*
8. A refused order ends that blow: no second send. *(A change of the rule.) The second send loses: 9 | 4 lots, -17 | -2 $ raw; without it 7.1 / 1.98 / 4 380 | 7.1 / 2.16 / 1 372.* **A new counted blow does not replace one that still waits for its bounce: both wait and the older sends first, as the engine does (item 6 above then refuses the second while the first's order or lot is open).**
9. An order lives 1 s from the exchange's stamp of its answer, on still coins too, and is dead only by the exchange's answer; a later fill is a lot like any other. The cancel leaves 1 s after that stamp, by our own id, and the rest of a part-filled order stands until then. **Before the send 12.1 still holds:** a bounce after the end of the 6 / 52 / 21 life sends nothing. *(A change of the rule for still coins.) 1 s for all: 7.2 / 2.01 / 4 332 | 5.7 / 1.85 / 1 265 | 6.4 / 2.19 / 1 390 | 4.5 / 2.17 / 138, that is -30 | +1 | +24 | +3 $. Keeping a fill made while the cancel flies: +18 | -5 $. The replay reads stored lots, so a fill after the end of 12.1 and inside the 1 s is not in these figures: not counted.*

**8 and 9 are the robot's simpler form: version 4's figures were read with the second send and with 12.1 on still coins; 7.2 / 2.02 / 4 350 | 6.4 / 2.20 / 1 389 against 7.1 / 1.98 / 4 362 | 7.1 / 2.15 / 1 366, seen days.** If they are not wanted, `H9` and 12.1 stay as written and the other twelve sentences are enough.

10. All fills of one order are one lot; its stop stands from the first of them and does not move; the take is a third of what is filled when the entry has ended; an order or a take under 5 $, its coins rounded down to the quantity step, is not sent. *Under 5 $: 6 | 6 | 0 | 0 lots, 0.3 $; a list order under 15 $ (its take under 5 $): 9 | 12 | 0 | 0, at the brake's quarter 26 | 32 | 1 | 0. The take of a part-filled order stands up to 1 s later than in 10.2: not counted.*
11. The stop is armed by the first print past our price; if the close is refused, again at the fill message. *The stop crossed before the news of the fill: 162 | 74 | 71 | 10 lots, -265 | -128 | -144 | -21 $.* **The bars of a coin with a lot close by the clock N ms after their end, so that prints still on the road are in them: N = 0 in the replay, live it is the feed's 99th percentile, to be set by the count of step (a).**
12. The order at the stop is one plain limit at the level, not post-only, for the lot less the take's coins; at 100 ms from its arrival (9A) it is cancelled and the rest goes to market. **Its price is the level of 9.2 rounded to `tickSize` towards our fill price: up when a long is closed, down when a short is; the trigger stays the unrounded level (9.3).** Any exit first cancels the entry's rest and the take. The take's unfilled coins go by market on the cancel's answer. What the exchange leaves unsold goes again until the position is zero. *The rounding: 9A never sells worse than the level and fills only on a print a whole step past it; on the price grid that is an order at this price. Rounded the other way it sells one step worse and fills one step earlier. One step of a list coin is under 0.01 % of the price (1.3): at most 0.04 $ on the largest lot, 385 $ (arithmetic, where `tickSize` is the list's step). Still coins and the change in fills: not counted. The limit itself (all by market instead): 7.6 / 1.68 / 3 908 | 9.4 / 1.60 / 990 | 7.2 / 1.67 / 1 105 | 5.9 / 1.91 / 122. A take print within 8 ms before the exit: 18 | 16 | 13 | 2 lots. A market order past the price band: -80 | -25 $.*
13. All connections silent for 1 s: cancel all, sell all, warm up again. News later than 16 ms: no send. *A fall at 1 s of silence 8.7 | 9.8 %, at 60 s 36 | 14 %. At 12 ms of road the $ are still +1 092 | +245, at 16 ms +781 | +461 (old refusal rule).*
14. The brake and the switch-off line start at 0 with the first lot of (c), in shares of the step's deposit, live on disk, and take in the lots closed at a restart.

**15 - 27, 1 January 2027** (`tk1129-critic-2027-01-01-bot-spec.md`: the rule book against the written bot; prices are its count on stored 4 ms lots, seen days, not verified by a second reader).

15. Traded: perpetual contracts on a crypto coin, quoted in USDT. No stock, metal, currency or index, no USDC / USD1 / U twin (В-175), not `LYNUSDT` (В-356).
16. The exchange's list is read again every 10 minutes: a contract that is leaving gets no entry. New `tickSize` and `stepSize` hold from the moment the coin has no lot; a new contract is heard at once and not traded before its first whole day is over (16A.3).
17. The size is 20 $ flat at (a) and (b), the rule of 8.1 with the brake and the line from (c). A flat size over 20 $ is refused at the start. The deposit is a setting: 250 $ at (c), 500 $ at (d). (c) begins with an empty count.
18. No depth feed; the factor of 8.3 is 1. *At most 0.6 points of fall, +272 | -32 $.*
19. No entry unless the clock is known within 2 ms (offsets only from round trips under 5 ms) and the quickest print of the last minute was heard 0 - 4 ms after its stamp.
20. An entry request is void 100 ms after its stamp, a close after 1 s.
21. (To 9.) «No such order», said twice 3 s apart after the request is void, is the exchange's answer. A fill that comes later is still a lot.
22. (To 13.) After a silence the 240 candles are asked again: still coins wait no longer than list coins.
23. A print number missing: no entry on that coin until it comes; after 2 s it is lost, no entry for 1 040 s. An open lot goes on.
24. A bar is closed 5 ms after its end.
25. At the news of the first fill a market stop rests on the exchange 10 % from that fill, for the whole position, by the last price; it is cancelled when the lot is flat. A coin with a resting entry carries `countdownCancelAll`. *0 of 8 033 stored lots touched.*
26. The guard cancels and sells all after 1 s without a pulse, at more held than the step's room and 1 %, or on a coin the bot did not name; then both stay off until a person starts them. Leverage and margin mode are set by a command of its own before the first day (cross, 10x or the coin's maximum where lower) and read at the start: a coin that is otherwise is not traded, a wrong position mode is no start.
27. An unsold close goes again after 50 ms, doubling to 1 s, at most 80 a minute. A coin the account holds and the bot does not know is sold after two equal words 500 ms apart.

Decided by the coordinator on them: 18 leaves the border of 8.3 out of the bot, so the choice x1 / x2 (8.3, 16A.7) falls away until somebody orders a depth feed; the 0.6 points of fall are his to know. In 26 one wrong coin does not stop the others (nobody sets 515 by hand); the guard and the bot live on one machine, which is why 25 rests on the exchange.

**The verifier's three questions** (room at the send; the orders at the stop; the cancel and a part fill): answered by 5, 6, 9, 10 and 12; the rounding of the stop's price in 12 is the verifier's (`tk1125-verifier-2026-12-31-spec-v12.md`), not the critic's.

### 17. One trade told in order
MAGMAUSDT short, 28 December 2026, UTC; version 4, road 4 ms, no brake; price step 0.00001. The $ are the verifier's replay; the engine's stored lot of that day gives the same +19.11 $ (`week-dec28.md`).

| time | what happens, and what is known by then |
|---|---|
| 17:42:52.196 | the price one second before: **0.98501** (the reference) |
| 17:42:53.182 - .195 | buyers run it from 0.99 to 1.0235 in 14 ms |
| .196 | 226 prints, 126 332 $ bought, up to 1.0351: **5 % above the reference (1.03426), the stick counts** |
| .197 | the top is 1.0353; the last print of the same ms is 0.966. **More than 2 % back: we send** a sell limit at 1.0353 less 0.05 % = **1.03479** |
| .198 - .200 | on the road. The price prints 1.0406; our price does not move |
| .201 | the order arrives. Best bid 0.9901: **not refused**. This ms also prints 1.0413, but the prints of the arrival's own ms do not fill us |
| .204 | a print at 1.04338, past our price: **filled at 1.03479**. The top was 5.105 % above the reference, a quarter of it is the stop, 1.276 %: **1.04800**. Size 5 / (0.01276 + 0.00049) = **377.25 $**, 364.6 coins (the cap of 8.2 is read only now, over the next second) |
| .206 | the worst moment: 1.04487, 0.3 % short of the stop |
| .208 | we hear of the fill and send the take: a third at 2.5 % |
| .212 | the take stands at 1.00892; the price drops to 1.00187 in the same ms: **121.5 coins bought back, +3.14 $** |
| 17:42:56.625 | the MACD of the 0.25-s bars turns our way (-5.6) and deepens to -190.6 at 17:43:00.125; the price has been at 0.9493 |
| 17:43:00.375 | the bar closes at -186.6, **the first one weaker than the one before: exit** |
| 17:43:00.379 | the market order buys 243 coins at **0.96846** (first print 0.96586, the ms ends at 0.96611, the book is dearer): +16.12 $ |
| | fees -0.15 $. **Total +19.11 $** in 7.2 s |

## The two versions
| | version 1 (live, the ruler) | version 4 |
|---|---|---|
| coins | list, long and short | list, long and short; + long on still coins (1.6) |
| limit | at the extreme (5.2) | 0.05 % short (5.2) |
| life | 12.1 | list lots: 12.1 and 12.3; still: 12.1 |
| size | 8.1, 8.2 | list: 8.1 - 8.3; still: 8.1, 8.2 |
| stop | 9.1 - 9.4, market | 9.1 - 9.4 and 9A, limit then market |
| take | none | list: a third at 2.5 % |
| engine cell | 3404 (1504 one clock) | 7101 (6101 one clock) |

## C: version 4 + the 3 - 5 % sticks (a candidate, not the first robot)

`H-639`, `H-642`; the frozen cell `d4 life=40 caps=300 room=500`, launch brake, 4 ms, judged at the **send** (`double-set.md`, `double-days.md`). Code: master `af3c070d5` (the line numbers below are of it), `resting=on`: master `41972b5ec`; rows are replayed by `alpha-rows` (`looks/lots/src/`), the sticks' lots come from `looks/src/assembly/rows/sticks/`.

**Figures (backtest).** February - July | 1 October - 18 December: 8 170 | 1 701 $ (version 4: 4 387 | 1 370), fall 7.17 | 5.88 %. 1 February - 29 December, one deposit: x 1.66 of version 4, fall 7.25 against 7.17 %; on the 72 days it was not chosen on x 1.44, fall 6.73 against 6.38 %. With every sent order holding its room, as a robot must: 8 143 | 1 643 $, falls the same; 1 February - 29 December 11 731 $ against version 4's 7 082 (x 1.66), the 72 days 1 950 against 1 404 (x 1.39). **The bot trades version 4. C has no order code yet:** the bot only notes the 3 - 5 % sticks it sees (`Note::Stick`, `bot/src/main_loop.rs:740`); the 300 $ ceiling, the 40 ms cancel, the shared room and the refusal are not written. **C is not chosen by the owner:** whether it joins is his word, none is given (`launch.md`, «Ladder»). Before any order of C: a blind rebuild from this section alone (critic, F7).

**The year to 31.12, as a robot must count it** (1 February - 31 December, one 500 $ deposit, mean of four grids, launch brake, 4 ms, every sent order holding its room):

| | largest fall % | risk / reward | $ | February - August $ | September - December $ | source |
|---|---|---|---|---|---|---|
| **C** | 7.27 | 1.85 | **11 910** | 9 393 | 2 517 | `dec31.md`, table «all»; split: the critic's replay |
| version 4 | 7.17 | 2.01 | 7 158 | 5 088 | 2 070 | the same |
| B (registered; version 4 beside the stick) | 7.83 | 1.86 | 12 622 | - | - | the critic's replay; to 29.12 `room-left.md`: 7.83 / 1.85 / 12 442 against C's 11 731 |

C over version 4: x 1.66 on the year, **x 1.85 February - August, x 1.22 September - December**.
**The fall equals version 4's at 4 ms only** (C | version 4): 3 ms 7.2 | 6.1 %, 6 ms **13.5 | 8.3 %**, every stop at the market at once **10.4 | 7.7 %** (3 and 6 ms: filled orders only, to 29.12).

**2025, read once 31.12 (PS-1576): keep, not a pass** (29 June - 11 December, 166 days, 4 ms, every sent order holding its room; `double-2025/result.md`, `tk1125-critic-2026-12-31-doubling-2025.md`). Read on version 4's borders of 8.3; with F's doubled borders not read.

| 2025 | largest fall % | risk / reward | $ | bad case % |
|---|---|---|---|---|
| C | 10.23 | 1.77 | 2 951 | 13.0 |
| B (registered; too few to judge) | 10.17 | 1.76 | 3 007 | 13.0 |
| version 4 | 9.10 | 1.84 | 2 107 | 11.4 |

### What differs from version 4
Version 4's rules are unchanged; **about 550 of its 2 612 lots a grid are not taken beside the sticks** (in C version 4 earns 5 399 $ in place of 7 158). Beside it a second stream, the **sticks**:

| step | the stick's order | code |
|---|---|---|
| coins | list: long and short. Off the list: **long only, still** (1.6) | `looks/src/assembly/rows/sticks/double.rs:171-207` |
| blow | **3 %** in 1 s, its own 60 s quiet; version 4's engine cell with `be=3`, the rest the same | `tools/p42/tk1125/small-sticks/engine.sh:40` |
| stick or not | at the send: (extreme of the order sent / reference - 1) **< 5 %**, else it is version 4's blow | `looks/src/assembly/rows/sticks.rs:334`, `src/wickentry/blow.rs:1228` |
| bounce, price | as version 4: 2 %, post-only 0.05 % short | 4, 5 |
| stop | a quarter of the blow: 0.75 - 1.25 %; limit at the stop 100 ms, then market | 9, 9A |
| size | 8.1 (385 - 500 $), list × thin book 8.3 (still: no), × brake, **then at most 300 $** | `looks/lots/src/measure.rs:46-58` |
| life | the order at the exchange: **40 ms from arrival** (a resent order: from its own). How long a bounce or a resend may still send: 12.1, as version 4 | `looks/lots/src/roads.rs:361` |
| take | list: a third at 2.5 %; still: **none** | `looks/src/assembly/rows.rs:352-430` |
| exit | the colour exit, 11 | - |
| room | both streams together hold **at most 500 $**, judged at the send. Every open lot counts, and **every order from its send until it is filled or gone**, at its $ after the brake and the ceiling. Gone: a stick 40 ms after its arrival, version 4 on a list coin 1 s after it, on a still coin at the end of its wave; plus 4 ms, the cancel's way. An order that does not fit is dropped whole and holds nothing. The figures above count filled orders only; `resting=on` counts all | `looks/lots/src/deal.rs`, `measure.rs` |
| one lot a coin and side | a stick is refused while **any** lot of that coin and side is out; version 4 is refused while a **stick or a stick's order** is out. Version 4 against itself: as before | `looks/lots/src/deal.rs:167-172` |
| both signals of one coin | the 3 % one comes first. **Version 4 is refused while a stick's order rests** (rule (a)): from the stick's send until 44 ms after its arrival, and if it fills, until the stick has left. The refused order is dropped, not sent later; the stick is not cancelled for it. After that version 4 goes. Same ms: version 4 first | the same |
| brake | one brake over both streams, the share set at the send: at a half the order is 0.5 × 8.1 × 8.3 (193 - 250 $ with a full book), so the ceiling does not act | `looks/lots/src/deal.rs:144-160` |

### One trade of C (stored lot): PIEVERSEUSDT short, 20 April 2026, 05:00:00 UTC; C's worst lot
| ms | what happens |
|---|---|
| 1 s back | reference **1.4522** |
| .525 | 3 % above it: a blow |
| .530 | 2 % back from the top 1.5209 (**4.73 %**, under 5): **send** a sell limit at **1.5202** |
| .534 | arrives |
| .535 | **filled**. Stop 1.183 % (1.5382). Size 5 / (0.01183 + 0.00049) = 406 $, the ceiling makes it **300 $**. The 5 % mark is crossed in this ms |
| .543 | a market stop here would be -2.85 % |
| .569 | version 4 sends its own sell (its third; two before were refused post-only) at 1.6764 (a blow of 15.5 %): **refused**, the stick is out. Version 4 alone takes it, 127 $, -5.0 $ |
| .765 | the limit at the stop did not fill; out at about 1.677, **-10.38 % = -31.15 $** |

### Known only afterwards, C
Every input of a stick's send but one (the first row) is in hand at the send: the reference and the extreme (hence the 3 - 5 % test), the list (D-1's step), the still coin's 240 **completed** minutes before the stick's minute, the book stamped before the send, the brake (pieces closed by the send). No volume is read at a send. What does look ahead or is not modelled, $ February - July | October - 18 December:

| what | which way, $ |
|---|---|
| **the whole ms of the bounce** (4.2; version 4 the same): the send reads every print of its ms; a robot knows the ms is over only from a later print or a wait | closed by the rule of 4.2. Its cost against a robot that knows the ms is over: 23 - 33 $ for version 4, 73 - 121 $ for C, October - 18 December (a mixture of stored roads, model). A robot that sends at each print makes 853 \| 791 $ against 1 370 \| 1 701. |
| **the room of the figures above counts only orders that later fill**; a robot holds room for every order on its way | **for us: 27 \| 58 $**, 47 $ on the 72 days, 131 $ on 1 February - 29 December; C's fall and risk / reward move by 0.02 at most (`robot-room.md`, `resting=on`) |
| version 4's signal while a stick still rests: the table lets it go only if the stick never fills; a robot must choose (refuse, or cancel the stick) | the choice is made: refused (rule (a)). The refusal itself costs 0 \| 0 $; what is lost is the room's, the row above |
| the 40 ms is a sieve of filled lots, not a cancel: a robot's cancel flies and may still fill | against us: with 1 / 2 / 4 ms of flight +11 / +15 / +28 \| 0 / 0 / +1 $ (August - September -3 / +9 / +15; 19 - 29 December 0) |
| the size cut by the prints of the second after the fill (8.2) | a lot: cuts only, 80 of 2 156 \| 32 of 584 sticks; in the room, which holds the cut size: for us, 0 \| 13 $ |
| a coin's first day takes its own day's step (1.2) | version 4: 27 \| 3 lots a grid, for us 75 \| 14 $; not counted for C |
| (not look-ahead) first-ms fills missed | C 6 918 \| 1 094 $ against 8 170 \| 1 701 |
| (not look-ahead) **the year's largest lot is in neither fall**: 4 September 12:30:11 UTC, ROBOUSDT long, refused on all four grids because CFGUSDT held 366 of the 500 $: version 4's 380 $ order -15.1 % = -57.5 $, C's 300 $ stick -12.1 % = -36.2 $ | had it been taken: **largest fall C 9.34 %, version 4 13.21 %** (the critic's record). A re-run that lets only ROBOUSDT's orders in beside the full room gives 10.08 and 14.19 %; the record's way is not written down |

Everything in version 4's list below holds for the sticks too; its $ are not counted for C.

### Where C's record and code differ
1. «Lives 40 ms»: no cancel exists in the engine or the reader; a filled lot with fill - arrival over 40 is left out.
2. «At most 300 $»: the ceiling is applied **after** the thin book and the brake, so a braked order is not 300 × the share.
3. «Judged at the send»: only `alpha-rows` does it (`judge=send`); `alpha-look`'s reader (`looks/src/assembly/rows/sticks/double.rs`), which `fast-rows.md` calls the source of truth, judges at the fill (C there: 8 621 | 1 888 $).

## Where the record and the code disagree
1. **The 1 s.** `risk-set.md` counts it from the blow's print: that is the H-601 lever (engine `bl=1000`). Version 4 counts fill - arrival (12.3).
2. **`H9`** «if the bounce still stands»: the code asks whether it was seen since the last extreme, not whether the price is still there.
3. **`H5`** «a whole price step beyond»: the entry needs more than **half** a step; the take and the stop's limit need a whole step.
4. **«within 10 %»** is strict (< 0.10) and its base is the lowest close (1.6).
5. **`H11`** the record gives the border as between 12.6 and 21 %: it is 20 % (at most floor(n/5) off).
6. The BABYUSDT fill (0.3) and `LYNUSDT` (0.2) are not in the frozen table.

## Ours, not the exchange's
«his» = the owner's word or card; «us» = we chose it. Largest fall, % of 500 $ / risk-reward / $, **version 4, 4 ms, no brake**; February - July | 1 October - 18 December (the rows marked «version 1» are version 1's; the brake rows are with the brake). A neighbour's smaller fall does not rank it: the largest fall is one coin's evening on each range.

| number | where | who chose | neighbours read |
|---|---|---|---|
| 5 % blow | 2.2 | us. He: «ключевая задача — это убрать фиксированные 5%…» (`В-376`): still standing | not where the edge starts: lots of 5.0 - 5.5 % bring 1 389 \| 613 $; 3 - 5 % beside it +78 \| +35 % (`small-sticks.md`) |
| in 1 s | 2.1 | us | 300 ms / 1 s / 3 s: October - December a top, version 1 858 / 1 039 / 972 $, version 4 with the brake 1 113 / 1 372 / 1 353; February - July no top, version 4 4 320 / 4 366 / 4 572 |
| 60 s quiet | 2.3 | us, against his «таймер мне совсем не нравится» | 75 - 900 s flat (4 594 - 4 280 \| 1 451 - 1 333 $); shorter not read on version 4 |
| 2 % bounce | 4 | his notion «можно на этой заходить когда откат пошел», the 2 ours | 1 - 3 %: `bounce-grid.md` |
| 0.05 % short | 5.2 | us | offsets -1.5 ... +0.5 %: `bounce-grid.md` |
| 4 ms, the whole road | all | his: «4мс даже длинная задержка для колокации» (В-372) | 2 - 16 ms: `flight-feb-jul.md`, `assembly.md`, section 16 |
| quarter of the blow | 9.1 | place his («за импульсный хай от которого лимитки»), the quarter ours | October - December, version 1: 0.15 853, a fixed 1 % 1 248, 0.25 1 039, 0.35 865 $, version 4 with the brake 0.15 1 358, 0.25 1 372, 0.35 1 175 $; February - July, version 4 with the brake: 0.15 5 222, 0.25 4 366, 0.35 3 510 $. A slope of the lot's size: per $ of lot the wider stop earns more on both ranges |
| 100 ms at the stop | 9A | us | 20 / 500 ms: `stop-slip.md` |
| take 2.5 %, a third | 10.1 | us | 24 rows: flat in $ (4 349 - 4 810 \| 1 318 - 1 483); no take 11.2 / 1.88 / 4 618 \| 9.7 / 2.10 / 1 484 |
| 1 s of life | 12.3 | us | flat in $ from 0.5 s to never; never: 8.1 / 1.89 / 4 677 \| 11.7 / 2.01 / 1 561 |
| life MACD 6 / 52 / 21 | 12.1 | us | the exit's own periods: `spec-v8-draft.md` row 9 |
| exit MACD 12 / 104 / 42 | 11 | rule his («выход должжен был быть как только тренд зеленых прервется»), periods ours | 8/70/28, ours, 18/156/63: October - December a top, version 1 1 039 $ against 922 and 919, version 4 with the brake 1 264 / 1 372 / 1 320; February - July no top, version 4 4 350 / 4 366 / 4 477. In practice 7 - 16 s after the fill |
| 0.25-s bar | 11 | us | phase flat (the four grids: 4 556 - 4 684 \| 1 467 - 1 487 $); length not read on version 4 |
| 35 425 / 50 067 $ | 8.3 | us: the lower third of the seen lots | a slope: x0.5 10.6 % and 4 798 $ \| 10.2 % and 1 462 $; x2 9.5 % and 4 180 $ \| 6.7 % and 1 454 $ |
| 10 % in 240 min | 1.6 | numbers ours, the task his («просто поищи как бороться с такими пидорасами как сирен») | a slope: 5 % 6.8 / 1.99 / 3 895 \| 8.0 / 2.12 / 1 318; 15 % 11.8 / 1.93 / 5 005 \| 9.1 / 1.97 / 1 470 |
| step under 0.01 % | 1.3 | us; stands in place of his list | 0.0095 - 0.0105 % flat; 0.015 % +685 $ \| -16 $ with a fall of 9.7 \| 15.2 % |
| 80 % of prints on the step | 1.1 | us | neighbours not read |
| 5 $ at the stop, fees in | 8.1 | 1 or 2 % of the deposit his, as an example (В-368: «1 или 2%»); the 1 % and the fees in it ours | not a lever |
| 500 $ deposit and lot | 8.1, 13.1 | his («почему депозит 8000 если депозит 500?», «500 одна лимитка», В-364) | not a lever |
| `LYNUSDT` in no list | 0.2 | his (В-356) | not a lever |
| fees 0.014 / 0.035 % | 8.1 | his (В-269) | 0.02 / 0.05 %: `spec-v7-draft.md` row 14 |
| cap of prints 100 % | 8.2 | us | a tenth: `tk1125-critic-2026-12-27-true-to-life.md` §4 |
| 10 % stop-from-best, no factor | 8.3 | us | neighbours not read |
| brake 4 / 2 % | 14 | us | on at 3 - 6 %, let go at 1 - 3 %: fall 7.0 - 7.8 \| 6.7 - 8.2 % |
| brake 7 / 3.5 % | 14 | us | does not move the fall on the seen days (20 \| 22 lots a grid at a quarter, -38 \| -40 $); on 2025 about 134 of 1 360 lots; kept for a broken robot |

**C's own numbers** (the sticks and the shared room; C, 1 February - 31 December, 4 ms, brake, sent orders holding room; largest fall % / risk-reward / $, C as it stands 7.27 / 1.85 / 11 910; `tk1125-critic-2027-01-01-new-variant.md`, section 1):

| number | who chose | neighbours read |
|---|---|---|
| sticks from **3 %** | us, invented; found on October - December (H-539). **Not checked as a detector** | 3.25: 7.67 / 1.86 / 11 135; 3.5: 7.24 / 1.89 / 10 656; 4: 7.43 / 1.92 / 9 338; under 3 not counted: an edge of the data, not a top |
| **300 $** at most | us, invented as insurance, chosen on February - July | 250: 6.88 / 1.85 / 11 103; 350: 7.66 / 12 706; 400: 8.69 / 13 312; 500: 10.35 / 14 099 |
| **40 ms** of life | us, invented after the $, then checked | 20: 7.38 / 11 753; 30: 7.38 / 11 822; 60: 7.24 / 11 921 |
| the sticks' **60 s** quiet | us, against his «таймер мне совсем не нравится». **Not checked as a detector** | 120: 7.17 / 11 785; 300: 7.17 / 11 534; 900: 7.17 / 11 091; shorter not counted |
| **500 $ shared** by both streams | his deposit, the sharing ours | 400: 7.17 / 11 798; 600: 7.32 / 12 010; 1 000: **10.71** / 12 082 |
| **who waits for whom**: a stick for version 4's lot, version 4 for the stick | us. **Version 4 waiting is not checked as a detector**: it drops 534 filled version 4 orders a grid worth +1 984 $ | B (version 4 beside the stick) 7.83 / 12 622; A 8.70 / 13 104; who goes first in one ms: 7.27 / 11 918. C stays frozen, B is read beside it |

The coin's step (1.3) for the sticks and «off the list longs only» are version 4's, carried over to C and **not checked as a detector** on the sticks.

## Known only afterwards: what the backtest uses that a robot does not have then
| what | where | which way it errs, $ February - July \| October - 18 December |
|---|---|---|
| the whole ms of the bounce: the send reads every print of its ms; a robot knows the ms is over only from a later print or a wait | 4.2 | closed by the rule of 4.2. Its cost against a robot that knows the ms is over: 23 - 33 $ for version 4, 73 - 121 $ for C, October - 18 December (a mixture of stored roads, model). A robot that sends at each print makes 853 \| 791 $ against 1 370 \| 1 701. |
| the whole-ms road: a print in the first ms after the arrival fills us | 6.1, 7.1 | the largest: 933 \| 776 $ (20 \| 53 %) are filled in that one ms. Half of them missed: 3 924 \| 1 039 $ with the brake against 4 366 \| 1 372 |
| `LYNUSDT` out of every list, decided after its trades were seen | 0.2 | not counted; no lot of it is stored |
| the size cut by the prints of the second after the fill | 8.2 | harsh, 88 \| 23 $ |
| an exit without a book pays the worst quarter of its band's gaps over the whole range | 11.4 | harsh; 180 \| 20 $ stand on such exits (before R5 a coin with no volume for the day before was charged 50 bps in February - July, from 99 walked lots of such coins, and nothing on 1 October, from one; now 92 and 138 bps) |
| the 500 $ dealt in the order of the fills | 13.1 | for us: 27 \| 54 $ with every sent order in the room (`robot-room.md`) |
| the 1 s judged at the arrival | 12.3 | +18 \| -5 $ if the cancel flies 4 ms |
| a send new in the last pass is not judged | 6.3 | 6 \| 2 sends |
| the last book stamped, not the last received | 8.3 | nothing: 250 ms older -4 \| -8 $ |
| a still coin with less than four hours of history | 1.6 | 7 \| 0 lots, 21 \| 0 $ |
| a coin's first day takes its own day's step | 1.2 | 27 \| 3 lots a grid, for us 75 \| 14 $ |
| a send with no picture of the book is never refused and never shrunk | 6.3, 8.3 | for us: 38 \| 3 lots, 79 \| 20 $. On 2025 the registered row without such sends makes 2 458 $ for 2 655 (no brake, 7 %), and all of them stand on a coin's first day in the store |
| a record of the archive joins up to 100 ms of fills under the first one's stamp: the coins that fill the take, the limit at the stop and the cap of 8.2 are partly later than their stamp | Words | for us in the take and the limit; $ not counted |
| the BABYUSDT fill taken out after it was seen | 0.3 | nothing at 4 ms |
| the exit's price is held to the last print of its ms | 11.4 | harsh, 8 % of the $ on 57 lots |
| sticks of a range's last half hour are not read | 0.1 | sign unknown |

Orders, refusals, fills and exits otherwise need only earlier prints (the verifier: 1 216 decisions made again on a cut tape and book, 9 change, all of them the size cap). The stored engine was run on February alone, without the later months: every lot equal («Not checked yet», 1).

## To repair
| # | state | $ |
|---|---|---|
| R1 | exactly 2 % and exactly 5 % are missed by binary rounding (`E:blow.rs:short_of`, `flight_fill`, `whole_ms`) | 0 $ on the verifier's sample: 1 of 664 sends moved by 1 ms |
| R2 | version 1 only: its limit can stand off the coin's grid | 0 $ for version 4's limit price |
| R3 | still coins: closed for two of four lots, the stored side was right (CHIPUSDT 1776323900288, ARXUSDT 1782191629228); AZTECUSDT and GENIUSUSDT not checked | 22.4 of the 23 $ closed |
| R4 | the reader takes the stop from a per cent rounded to 1e-4 % (up to 3e-7 of the price); no stop crossing moved among those both readings have | 0 $ |
| R5 | **repaired** (11.4): an unknown volume or a thin band takes the charge of all bands | version 4, 4 ms, February - July \| October - December: with the brake 4 366 → 4 362 $ \| 1 372 → 1 366 $; without it 4 608 → 4 604 \| 1 477 → 1 470; fall unchanged, risk-reward -0.006 at most. 8 ms with the brake: 2 348 → 2 345 \| 694 → 688. **7 lots move at 4 ms:** 5 in February - July (AZTECUSDT long 11.02, BSBUSDT short 25.03, STARUSDT short 14.05, SLXUSDT long 01.06, ZESTUSDT short 04.06; -4.1 $), 2 in October - December (CTUSDT long and short of 1 October, -3.9 and -2.2 $). The reading of 2025 (`clean-2025.md`, PS-1575) runs on binaries pinned before R5 and keeps the old charge. The site's feed and `week-dec28.md` were also counted before R5: about 10 $ of the 500 $ fixed view on grid 0 (verifier, on the 4 ms feed of 28.12: 3.4 in February - July, 6.8 on 1 October) go at the next build. |
| R6 | **not repaired:** a range's last half hour is not read (`E:retune/driver.rs:1507`; `wins_dropped_at_tape_end`). One stick of MAGMAUSDT on 28 December is missing from the store; the 28th is not complete without the 29th's tape, which is closed | about +12 $ on 28 December, one grid (the verifier's estimate from prints) |

## Not checked yet
1. The coin-day list and the contexts on a cut range. The chain itself was run on February alone (engine, crossed list, walk; branch `t3/tk1125-three-tops`, `neighbours.md`): 387 of 387 lots of version 4 equal in time, side, size, entry and exit; one lot without a book differs in $ on two grids (the charge pool of the range).
2. The three tops on February - July (the stop's quarter, the exit MACD, the 1 s window), with the quiet time and the bar's length. **Running on another branch (`t3/tk1125-three-tops`).**
3. `LYNUSDT` under version 4 (how much the word that keeps it out is worth).
4. That a robot's order stands after 4 ms, and its place in the queue (both assumed).
