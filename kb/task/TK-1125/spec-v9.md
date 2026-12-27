# TK-1125: the spec, v9 (27.12.2026) - built from the code, so that a stranger gets the same trade

Owner: «не забывай проверять себя в спеке на хуйню» · «чек спеки. калибровка» · «нужна максимальная правдоподобность движка».

Replaces v2 - v8. No rule moved and no engine line changed. Versions written: **1** (live, the ruler) and **4** (third taken at 2.5 %, as on the site). The August - September pass runs on the code as it is.

**Why.** A second engine written from the old text alone (`docs/research/reviews/tk1125-verifier-2026-12-27-second-engine.md`) got 78 and 65 % of the fills and no equal stop. The twelve holes `H1` ... `H12` and the two unsaid `U1`, `U2` are tagged below and answered from the code.

**Code names.** `E:` = `src/wickentry/`, `L:` = `looks/src/`, both at `d39ea9f8c` (branch `t3/tk1125-assembly`; this page's own branch does not hold all of it). `P:` = `a6524e963` (`t3/tk1125-post-only`). The stored lots were made by the binary of `8cbdf80ab` + `assembly/engine-touch.patch`; keys added after it are off by default (the run's gate compared cell 1504 only). Run scripts: `tools/p42/tk1125/assembly/srv.sh`, `bounce-grid/asm.sh`.

**Words.** Long = a stick down, our order buys. Short = the mirror (every sign turns). `side` = +1 long, -1 short. Time = the exchange's ms of a print. The tape = Binance USDT-M aggregate trades with the taker's side (one record can join up to 100 ms of fills of one price and side under the first one's time). Flight = **4 ms** each way (order, news, cancel, exit). «Beyond» = strictly past a price by **more than half a price step**.

## The trade, in the order it lives

### 0. Data
- 0.1 Days read: 1 February - 31 July and 1 October - 18 December 2026. `U1` **1 February is in no row**: the still window reaches back 1 440 min into a closed day (`L:assembly/rows.rs:prepare`, `L:longline/still.rs:floor`). **30 September is read** for the lots of 1 October (`L:assembly/read.rs:374`, floor = first day - 1), as 31 January would be without its own floor. No lot of version 4 on grid 0 rests on it (no still long fills before 04:00 UTC that day); the August - September pass opens that day.
- 0.2 `LYNUSDT` is in no list (`L:riskset/lots.rs:DROPPED`).
- 0.3 **One fill is removed by hand**: BABYUSDT short of 5 June, fill ms within 1 500 of 1 780 651 800 842 (`L:fastturn/load.rs:BROKEN`, `L:longline/deal.rs:Rule::class`). No old page of the rules says it. At 4 ms it is not listed, so versions 1 and 4 do not feel it.
- 0.4 Four bar grids are one sample: $ = sum of the four / 4. `H3` They are four starts of the 0.25-s bar: **125, 187, 0, 62 ms** past the quarter second for grids 0 / 250 / 500 / 750 (`srv.sh --grid-mo`, key `mo`). A robot has to be given one.

### 1. Coin list
- 1.1 `H11` Price step of a coin and UTC day: the coarsest of {1, 2, 5} x 10^k (in 1e-8 of price), not over a tenth of the day's first print, that **at least 80 %** of the day's prints are multiples of: at most floor(n/5) of n prints off it, equality passes (`E:blowlist.rs:grid_step`). Not the exchange's tick size and not a common divisor.
- 1.2 Day D uses the step of **D-1**; its own day's only where D-1 has none (`tools/p42/tk1125/new-days/ctx_db.py`).
- 1.3 A lot is **on the list** when step / **our order's price** < 0.0001, strictly; no step for the day = not listed (`L:fastturn/load.rs:read`, `fine`). The day is the blow's day.
- 1.4 The engine itself takes every contract (`topn=0`): no volume, volatility or age filter. The list is applied to the lots afterwards, by 1.3.
- 1.5 The step used in order and level arithmetic (rounding, «beyond») is that of the day on which the engine's window of the coin starts (`E:retune/driver.rs`, `E:io.rs:tick_on`); it can differ from 1.2's day near midnight.
- 1.6 **Still coins (version 4 only):** a long on a coin not on the list, whose minute closes of the **240 complete minutes before the stick's minute** give (highest - lowest) / **lowest** < **0.10**, strictly (equal 0.10 is out) (`U2`; `L:longline/still.rs:windows`, `L:longline/deal.rs:Rule::class`). Closes come from the minute bars (`/data/bars/m42`); a minute without a bar is skipped; a short history is judged on what there is; only with no bar in the 1 440 minutes is the last print of each minute read from the tick store. Nothing before 1 February.

### 2. Blow
- 2.1 Reference = the last print **at or before** t - **1 000 ms**, t = the print judged; no print that old on the tape = no blow (`E:blow.rs:ref_print`). In a silent coin the reference is older than 1 s.
- 2.2 Blow = a print **5 %** or more below the reference (long); equal 5 % counts in the rule, binary rounding can miss it (`E:blow.rs:short_of`; repair list R1).
- 2.3 `H10` One blow a coin and side: it counts when t - (the last **counted** blow's t) is **strictly more than 60 000 ms**. It counts, and opens a new minute, whether or not an order follows (`E:blow.rs:take_quiet`).

### 3. Extreme
- 3.1 `H4` The furthest price of the prints **from the reference print on**, not from the blow's print: it can be older than the blow (`E:blow.rs:flight_fill`, `ext` starts at `ref_p`).
- 3.2 A print makes a new extreme when it is beyond the old one (more than half a step). Prints off the price grid count.

### 4. Bounce
- 4.1 A print **after** the blow's print with price / extreme - 1 >= **0.02** (long; equal counts, R1) (`E:blow.rs:flight_fill`).
- 4.2 The whole millisecond is read: none of its prints from that one on makes a new extreme, and its **last** print is also >= 2 % back (`E:blow.rs:whole_ms`, key `br=w`).

### 5. Send
- 5.1 At that ms: one post-only limit, priced from the extreme known then (the whole ms).
- 5.2 Version 1: **at the extreme** (the print's own price, not rounded: R2). Version 4: **0.05 % short of it**, nearer to the market: long extreme x 1.0005 rounded **down** to the step, short extreme x 0.9995 rounded **up** (tolerance 1e-9 step) (`E:blow.rs:order_price`, `E:filter.rs:tick_round`, key `bo=-0.05`). The rounding goes towards the extreme.
- 5.3 A later extreme does not move an order already sent.

### 6. Arrival and refusal
- 6.1 Arrival = send + **4 ms**. `H5` Prints of the arrival's ms stand **before** our order: they can refuse it and cannot fill it (`E:blow.rs:flight_fill`, `bi` off).
- 6.2 **Stored rule (old; every stored lot and $):** refused when the **last print** at or before the arrival is beyond our price (under our buy, over our sell) (`E:blow.rs:flight_fill`, `bx=2`).
- 6.3 **Rule of the coming pass (H-621, new):** refused only when the other side's **best quote crosses or equals** our price at the arrival: long best ask <= price (+ half a step), short best bid >= price (- half a step). Best = the book picture at the arrival, moved past the prints since it (long: ask = max(picture's ask, those prints)); the last print alone refuses nothing; **no picture = the order rests** (`P:looks/src/bgrid/quote.rs:crosses`, `crossed_list`; `P:src/wickentry/blow.rs:flight_fill`, `bx=4`; `P:src/wickentry/crossed.rs:has`). The engine reads no book: the refused sends are listed from a run's own sends and the run is repeated. Plan: `post-only.md` on that branch (no result on it at `a6524e963`).
- 6.4 The robot learns of a refusal at arrival + **4 ms**.
- 6.5 `H9` At that news it sends again **at once** if since the latest extreme some ms has already ended >= 2 % back, **wherever the price is now**, at the latest extreme; otherwise at the next such ms. Only while the order's life (12) is not over (`E:blow.rs:flight_fill`, `bounced`, `known`). A second send refused is treated the same, without limit.

### 7. Fill
- 7.1 `H5` The first ms **after** the arrival's ms that holds a print **beyond** our price (more than half a step, either side's print) **and** a print of the taker who would meet us (long: a seller) at our price or lower (`E:blow.rs:flight_fill`, `E:fillcap.rs:ms_has_match`). A touch never fills. Price = ours; time = that ms.
- 7.2 A second lot of one coin and side at the same price (within half a step), or an 11th open on a side, is refused (`E:engine.rs`, `same_side`, cap `10:1`).

### 8. Size and cap
- 8.1 `H7` $ = min(500, **5** / (s + **0.00049**)): s = the stop's distance (9.1), 0.00049 = maker 0.014 % + taker 0.035 % (`E:riskexit.rs:lot_usd`, `rq=1`, `rd=500`).
- 8.2 `H6` Cap: not over the $ of the takers who would meet us, at our price or past it, in **[fill's ms, fill's ms + 1 000 ms)**: the whole ms of the fill counts, the last instant does not. Lots of one side that only the same prints could fill share them, in the order of the fills (`E:fillcap.rs:matching_usd`, `CapBook::grant`, `fc=100`). Nothing granted = no lot.
- 8.3 **Version 4, list lots only:** x min(1, B / border). B = the $ in the book between the extreme and our stop, in the last book stamped before the send (send - 1 ms), bids for a long, asks for a short. Border **35 425 $ long, 50 067 $ short**; equal = 1. No book, a level the book cannot bound, or a stop **over 10 %** from the best price: factor 1 (`L:riskset/books.rs:answer`, `L:riskset/money.rs:scale`). Still-coin lots: not shrunk.

### 9. Stop
- 9.1 `H1` s = **a quarter of the blow's per cent**: 0.25 x abs(extreme sent / reference - 1), reference = that of the first 5 % print; held in **[0.3 %, 5 %]** (`E:engine.rs`, `moved`; `E:riskexit.rs:risk_of`, `rs=0.25`).
- 9.2 Level = **our fill price** x (1 - side x s), not rounded to the step.
- 9.3 `H12` Fires on the first print **at or through** the level (either side's; tolerance 1e-12), from the fill's print on (`E:walk.rs:stop_hit`).
- 9.4 `H12` Nothing is sent before the news of the fill (fill + 4 ms). Fired earlier: the market order leaves at fill + 4 and takes the first print of the exit's side from **fill + 8 ms**; fired later: from trigger + 4 ms (`E:book/stopnews.rs:moved_exit`). Its price: 11.4.
- 9.5 **Version 4 (list and still lots): a limit first.** Trigger = max(first print at or through the level, fill + 4). If the print the stored market sale takes, made two price steps (1.5) worse, is at the level or better, the stored sale stands; the book's price is not asked (`L:assembly/read.rs:190`, `p_out`). Else a limit **at the level** arrives trigger + 4 and waits **100 ms**; it fills on the other side's takers **a whole step** past it, up to their coins; maker fee. The rest goes to market, priced by the walk's sale at trigger + 108 ms against its sale at trigger + 4 (`L:assembly/read.rs:stop_limit`, `L:fastturn/saw/turns.rs:quals`).

### 10. Take (version 4, list lots only)
- 10.1 A **third** of the coins at fill price x (1 + side x **0.025**), rounded **away** from the entry to a whole step (`L:riskset/walk.rs:limit`).
- 10.2 Sent at the news of the fill, stands from **fill + 8 ms**; filled by the other side's takers **a whole step** past it, at most their coins, **strictly before** the stored exit's ms; maker fee (`L:riskset/walk.rs:read_one`, `L:riskset/money.rs:taking`; share: `P:looks/src/assembly/rows/versions.rs:versions`).
- 10.3 The rest leaves by 9 or 11. The take's window ends at the exit stored before 9.5, also when 9.5 moves that exit.

### 11. Colour exit
- 11.1 MACD **12 / 104 / 42** on closed **0.25-s** bars (0.4), a bar without a print keeps the last price, warmed over 40 x 104 bars (1 040 s) (`E:macd.rs`, `WARM_MULT`, `RULE_P`).
- 11.2 First the histogram must **cross into our favour** (previous <= 0, this > 0, in our direction) on the fill's bar or later; in our favour already at the fill does not count.
- 11.3 Then the first **later** closed bar lower, in our favour, than the one before it (which was in favour). Lot in plus or minus alike; there is no other target.
- 11.4 Sent at the **bar's end by the clock**, not when a later print proves the close; **4 ms** of flight, taker. It takes the first print of the exit's side at or after bar end + 4 ms; that may be the very print that proves the bar over (`E:macd.rs:end_of`, `E:riskexit.rs:signal_at`). The order's life (12.1) also ends at the bar's end, + 4 ms. Price: the book as of the ms of the print taken, walked for our size (`E:book/walk.rs`), held to our own side's print. A book older than **2 000 ms** is none (`MAX_AGE_MS`). Without a book: the print of our side, 2 steps worse, less the worst quarter of the model-to-walk gaps in the coin's band of the day before's volume, borders **5 / 20 / 70 / 850 M$** (`E:book/recheck.rs:BANDS`, `price`, `mt=2`); the gaps are those of cell **1504**, every contract, whatever version is priced (`L:fastturn/load.rs:CHARGE`).

### 12. Order life
- 12.1 `H2` The order lives until a position opened at the extreme's print would leave by rule 11.2 - 11.3 with **MACD 6 / 52 / 21** on the same bars, plus **4 ms** of cancel. A print exactly at that end still fills. Never ending on the tape = never taken away (`E:blow.rs:Life`, `E:engine.rs:wave_end`, `bl=w`).
- 12.2 `H2` The life starts at the **blow's print**, also where the extreme is older than the blow (3.1) (`E:blow.rs:flight_fill`, `anchor: i`). Until an order is in flight every **new extreme after the blow starts it again**; an extreme during the flight or while it rests does not. After a refusal it starts at the latest extreme's print.
- 12.3 `H8` **Version 4, list lots:** the lot is dropped when fill ms - **arrival** ms of its (last) send is **over 1 000** (1 000 stays) (`L:assembly/rows.rs:prepare`, `LIFE`). This is a sieve of the lots, not a cancel in the engine. Still-coin lots keep 12.1.

### 13. One deposit
- 13.1 A grid = one **500 $** deposit, no leverage, no reinvestment. Lots in the order of their **fill** ms (tie: coin name). A lot is taken only if the $ still open + its size <= 500 (equal fits, tolerance 1e-9), else dropped whole. A part frees its $ when it leaves, at or before the next fill's ms (`L:riskset/money.rs:granted_capped`). Resting orders hold nothing.
- 13.2 $ = sum of the four grids / 4. Largest fall = per grid, the largest fall of closed $ in the order of exits, mean of four. Risk / reward = mean winning lot / mean losing lot (`P:looks/src/assembly/rows/versions.rs:reward`).

### The two versions
| | version 1 (live, the ruler) | version 4 (site) |
|---|---|---|
| coins | list, long and short | list, long and short; + long on still coins (1.6) |
| limit | at the extreme (5.2) | 0.05 % short (5.2) |
| life | 12.1 | list lots: 12.1 and 12.3; still: 12.1 |
| size | 8.1, 8.2 | list: 8.1 - 8.3; still: 8.1, 8.2 |
| stop | 9.1 - 9.4, market | 9.1 - 9.5, limit then market |
| take | none | list: a third at 2.5 % |
| engine cell | 3404 (1504 one clock) | 7101 (6101 one clock) |

## Where the record and the code disagree
1. **The 1 s.** `risk-set.md` counts it from the blow's print: that is the H-601 lever (engine `bl=1000`). Version 4 counts fill - arrival (12.3). The frozen table says only «taken away after 1 s».
2. **`H9`** the verifier's «if the bounce still stands»: the code asks whether it was seen since the last extreme, not whether the price is still there (v8 place 8 says it right).
3. **`H5`** «a whole price step beyond»: the entry needs more than **half** a step (the same on grid prices, not off the grid); the take and the stop's limit need a whole step.
4. **«within 10 %»** is strict (< 0.10) and its base is the lowest close (1.6). The record's four lots (23 $) read «over in one, within in the other»: both divide by the lowest, so the base does not explain them (R3).
5. **`H11`** the record gives the border as between 12.6 and 21 %: it is 20 % (at most floor(n/5) off), with the second limit of a tenth of the price and the two days of 1.2 and 1.5.
6. The BABYUSDT fill (0.3) and `LYNUSDT` (0.2) are not in the frozen table.

## Ours, not the exchange's
«his» = the owner's word or card; «us» = we chose it. A page named = it read the neighbours; no page = «neighbours not read».

| number | where | who chose | neighbours read |
|---|---|---|---|
| 5 % blow | 2.2 | us. He: «ключевая задача — это убрать фиксированные 5%…» (В-376): still standing | 3 / 4 / 6 %: `spec-v8-draft.md` row 2 |
| in 1 s | 2.1 | us | 0.3 / 3 s: `spec-v8-draft.md` row 2 |
| 60 s quiet | 2.3 | us, against his «таймер мне совсем не нравится» | 15 / 300 s: `spec-v8-draft.md` row 3 |
| 2 % bounce | 4 | his notion «можно на этой заходить когда откат пошел», the 2 ours | 1 - 3 %: `bounce-grid.md` |
| 0.05 % short | 5.2 | us | offsets -1.5 ... +0.5 %: `bounce-grid.md` |
| 4 ms each way | all | his: «4мс даже длинная задержка для колокации» (В-372) | 2 - 16 ms: `flight-feb-jul.md`, `assembly.md` |
| quarter of the blow | 9.1 | place his («за импульсный хай от которого лимитки»), the quarter ours | 0.15 - 0.5: `spec-v8-draft.md` row 10 |
| stop floor 0.3 % | 9.1 | us | neighbours not read |
| stop cap 5 % | 9.1 | us. He: «стоп 5% нигде не может быть» | neighbours not read |
| 100 ms at the stop | 9.5 | us | 20 / 500 ms: `stop-slip.md` |
| take 2.5 % | 10.1 | us | neighbours not read (`exit-ahead.md` varied the take's clock) |
| a third | 10.1 | us (the site's row) | none / half: `tk1125-verifier-2026-12-27-second-engine.md` §4 |
| 1 s of life | 12.3 | us | 50 ms and MACD: `life-flight.md` |
| life MACD 6 / 52 / 21 | 12.1 | us | the exit's own periods: `spec-v8-draft.md` row 9 |
| exit MACD 12 / 104 / 42 | 11 | rule his («выход должжен был быть как только тренд зеленых прервется»), periods ours | 2/39/15, 8 - 12 s clocks: `exit-clock.md` |
| 0.25-s bar | 11 | us | neighbours not read |
| 35 425 / 50 067 $ | 8.3 | us: the lower third of the seen lots | neighbours not read (five rules of size, not other borders: `behind.md`) |
| 10 % in 240 min | 1.6 | numbers ours; the task his: «просто поищи как бороться с такими пидорасами как сирен» | 5 - 20 %, 60 - 1 440 min: `long-line.md` |
| step under 0.01 % | 1.3 | us; stands in place of his list | 0.008 - 0.015 %: `spec-v8-draft.md` row 1 |
| 80 % of prints on the step | 1.1 | us | neighbours not read |
| 5 $ at the stop, fees in | 8.1 | 1 or 2 % of the deposit his, as an example (В-368: «1 или 2%»); the 1 % and the fees in it ours | not a lever |
| 500 $ deposit and lot | 8.1, 13.1 | his («почему депозит 8000 если депозит 500?», «500 одна лимитка», В-364) | not a lever |
| `LYNUSDT` in no list | 0.2 | his (В-356) | not a lever |
| fees 0.014 / 0.035 % | 8.1 | his (В-269) | 0.02 / 0.05 %: `spec-v7-draft.md` row 14 |
| cap of prints 100 % | 8.2 | us | a tenth: `tk1125-critic-2026-12-27-true-to-life.md` §4 |
| 10 % stop-from-best, no factor | 8.3 | us | neighbours not read |
| 10 lots a side, one a price | 7.2 | us | neighbours not read (never acted on the seen days) |

## Known only afterwards: what the backtest uses that a robot does not have then
| what | where | which way it errs |
|---|---|---|
| the size cap: prints of the second after the fill | 8.2 | cuts only. A real order stays and may fill more later; it may also get less, having a queue ahead (the cap gives it every print). $ either way per lot |
| the 1 s of version 4 is judged by the arrival's ms, and at the fill | 12.3 | the robot learns the arrival 4 ms late and its cancel flies 4 ms: fills just past 1 000 ms would happen and are dropped; sign unknown, small |
| which of several resting orders fills first, so which one the 500 $ drops | 13.1 | optimistic: a robot must cancel or hold margin in advance, the model never does |
| the refused sends of 6.3 are listed from a first run; a send new in the second run is not judged and rests | 6.3 | optimistic in fills; $ sign unknown |
| the book of the size rule is the last one stamped before the send, not the last one received | 8.3 | a fresher book than a robot has; sign unknown |
| an exit without a book is charged the worst quarter of the gap over the whole run, later lots too | 11.4 | harsh side |
| a coin's first day takes its own day's step | 1.2 | reads ahead; rounding and the list only, a few lots |
| the BABYUSDT fill taken out after it was seen | 0.3 | no number at 4 ms (a coarse short); at 8 ms a listed lot of +95 $ is out: harsh |
| `LYNUSDT` out of every list, decided after its trades were seen (thin volume, `В-356`) | 0.2 | not counted |

Orders, refusals, fills and exits otherwise need only earlier prints (the second engine, 0 differences on cut tapes). **The stored engine itself was not run on a cut tape.**

## To repair (no code changed now)
| # | defect | file:function | $ by the record |
|---|---|---|---|
| R1 | exactly 2 % and exactly 5 % are missed by binary rounding (LABUSDT .135 -> .1377, BULLAUSDT, PORTALUSDT) | `src/wickentry/blow.rs:short_of`, `flight_fill` / `whole_ms` | none to speak of; one order sent 1.7 s later and not filled |
| R2 | an order can stand at a price off the coin's grid: with no offset the print's own price goes out, and off-grid prints make extremes (ARIAUSDT, KGENUSDT) | `src/wickentry/blow.rs:order_price` | 10 lots, 3 $ together |
| R3 | the still line: four lots are over 10 % in the second engine, within it in the stored one. Cause not established: minute bars against prints, a short history accepted, < against <= | `looks/src/longline/still.rs:windows` | 4 lots, 23 $ |
| R4 | found in this reading: the stop's crossing has tolerance 1e-9 in the reader of the stop's limit and 1e-12 in the engine | `looks/src/assembly/read.rs:stop_limit`, `src/wickentry/walk.rs:stop_hit` | not counted |

Not established by this page: that a robot's order stands after 4 ms, and its place in the queue (both assumed).
