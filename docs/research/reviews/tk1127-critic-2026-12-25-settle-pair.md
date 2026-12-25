# TK-1127 critic: H-578, the last half hour of a contract as a pair, before the past is opened, 25.12.2026

**Verdict: FIX, 10 texts; with them taken PASS, no second reading needed. The lead is alive and better than the page says, but three things under it are wrong: the bound (10 % belongs to none of the 11), the list (16 contracts and 12 half hours are lost), and the word (it would say yes in 4 of 10 cases even if the past equals the seen).**

Read: `settle-pair-draft.md`, `settle-pair/`, `looks/src/settle/` @ 683983792a (full: 683983792429a938c6e095a9e744188e41c9c34e; GC and Quality are green on it). Code and output: `kb/task/TK-1127/settle-pair-critic/` (`sp.rs` the pair by own code, `pw.py` the power from the stored sums, `lost.tsv`, `bounds.tsv`).

Scope vs owner words: «сначала мвп собирай» - one trade, one read, no new source beyond one public address; «огромный винрейт типа 90%+» - the seen share is 8 to 9 of 11 contracts, 5 of 7 half hours, so 90 is printed as a line and not claimed; «реально охуевше приносят» - 40 $ a contract on 500 $ a leg (x 8 %), 26 $ without BOB.
Speed first: every pass over the 11 contracts took under 5 s on srv in RAM; the list was checked by file names, the scan that counts took 52 s (a first one by minute files was slow and useless: they go on after the closing).
Drop basis: 7 conditions (LYNUSDT, ban under 60 s, TradFi, closed days, no files, trading not ending at T, **post among the 102 picked bodies**), 2 checked as detectors (the ban, the end of trading), 0 only label; the seventh is not in the page's table and removes 16 contracts - text 2.
False positive: of x 3 % (+ 284 $) BOB is 59 %, the one half hour of 5.10 79 %, and all of it is one quarter; of x 8 % (+ 446 $) 42 % and 70 %. The named trade is 1 of 90 variants in `rows.tsv`.
False negative: x 8 % has the smaller worst loss (- 10 $ against - 65 $) and 162 $ more, for one contract less above zero (8 against 9 of 11) - the page left it beside. The word as written misses the seen mix itself in 6 of 10 cases (model).

**Opened by me:** prices of the 11 seen contracts only. Of 2024 - 11.12.2025: names, closing times, existence of files, and for 16 contracts the minutes of the closing day cut to open time and quote volume in the pipe. No price. Closed days: the exchange's public contract list also holds 62 contracts closed in them; the script left them out before printing, no file of those days was asked. A web search returned some titles of 2026 posts; not used.

## 1. Is the edge real

**The page's sums stand.** Own code, own fills: + 242 / 312 / 325 / 461 / 571 $ at x 2 / 3 / 5 / 8 / 12 %, rejected - 576 / - 493 / - 452 / + 247 / + 571. Equal to the dollar.

**The fill rule is honest.** A print beyond a resting limit must have passed through it. Where the order is marketable the page gives the limit, though the market was better (PUMPBTC: bought back at the bound, the market stood 17.6 % under F).

**What the profit is made of** (own bound of each contract, no gain at the entry, $):

| | distance of the limits from F | F running while one leg is alone | entry and fees | sum |
|---|---|---|---|---|
| x 3 % | + 280 | + 50 (BOB + 146, the other ten - 96) | - 46 | + 284 |
| x 8 % | + 516 | - 24 (BOB + 132, the other ten - 156) | - 46 | + 446 |

- The distance is the edge: above zero on 11 of 11 at x 3 %, on 10 of 11 at x 8 % (HEI had no fill).
- F running is chance; over the other ten contracts together it cost 96 $. **BOB's + 167 $ is 146 $ of index falling while the short stood alone.** So at x 3 % the «best» contract is luck, at x 8 % the sum does not need it.

**What Binance's own pages say:**
- **Order of closing** ([post of 1.12.2025](https://www.binance.com/en/support/announcement/746056ce732d43dda12c1e5ae1b7a059)): «Any such liquidation triggered during the final hour will be executed as a single Immediate or Cancel order» · «any unfilled portion of the position will be resolved through the Auto-Deleveraging (ADL) process».
- **This rule is new.** In the 99 stored bodies it stands in 15, the first of 6.08.2025. None before has it. The page gives it as the reason for all of the past: it covers 18 of 48 half hours - text 3.
- **ADL** ([FAQ](https://www.binance.com/en/support/faq/360033525471)): the queue is by profit x leverage, «based on symbol level», leverage by the whole account. A whole pair nets to zero; a leg left alone in a large cross account ranks low (my reading). Not on the page: with ADL «All open orders for all tokens (in cross margin mode) … will be canceled», so our second limit goes too.
- **The mark** ([delisting FAQ](https://www.binance.com/en/support/faq/dd60dfbf654d4055aa6b217ea6d5ddba)): in the last 30 minutes it is «the average of the price index every second over the last 30 minutes». Measured: within 0.5 % of the known part of the average in 70 of 76 readings. So the bound hangs on the average already known, not on the index of the moment. «Last Price Protected» may replace it «without further announcement».
- **«Nobody may open» is not what the FAQ says:** «If you have successfully placed any open orders before the trading restriction time, the open orders could be matched and executed when the orders meet the conditions», and «There is a 30-second window period in the actual trading restriction». Others may stand there with orders from before - text 3. The FAQ calls itself possibly outdated.
- **Hedge mode:** `reduceOnly` cannot be sent in it (Binance's order page, through a search extract; the page itself did not load for me). The closing order is the opposite side with `positionSide` LONG or SHORT.
- **A small holder against market makers:** no page found gives anyone an exception; the posts say «users». Absence, not proof.
- aggTrades leave out insurance fund and ADL trades ([docs](https://developers.binance.com/docs/derivatives/usds-margined-futures/market-data/rest-api/Compressed-Aggregate-Trades-List), the same extract). The page is right.

**Only a live hour tells:** whether ADL takes a leg of a pair; whether both closing orders stand in hedge mode after the ban; whether an order from before the ban fills after it; the place in the queue at the bound.

## 2. The bound

**The rule** ([FAQ of failed orders](https://www.binance.com/en/support/faq/360039707291)): «The buy price of Limit orders should be less than or equal to (1 + cap ratio)* current Mark price» · «The sell price of Limit orders should be higher or equal to (1 - floor ratio) * current Mark price». One side per order, as the page says. A sell far above and a buy far below: nothing forbids them. The exchange refuses; it moves nothing. For a limit that would fill at once the same two lines hold; only market orders have a further test, against the other side's best price.

**The ratio is known for each contract and it is not 10 %.** The exchange's public list (`fapi/v1/exchangeInfo`) keeps closed contracts with their own `PERCENT_PRICE`: BOB 25 %, GUA 20 %, the other nine 15 %. Of the 84 past contracts it holds 65: 47 at 15 %, 13 at 10 %, 5 others. «The bound of each past day is unknown» falls; what stays unknown is whether it was changed near the end.

| own bound, 11 contracts, $ | x 2 | x 3 | x 5 | x 8 | x 12 |
|---|---|---|---|---|---|
| moved onto the bound | + 218 | + 288 | + 301 | + 450 | + 571 |
| rejected | - 567 | **- 46** (page - 493) | + 87 | **+ 450** (page + 247) | + 571 |

- **From x 8 % the bound touches no order of the 11.** The page's first line «the answer depends on what the exchange does» is true only under x 8 %.
- **Can a trader do it each minute:** yes, the mark is public each second; one order a minute. It needs a margin: an order exactly on the bound is refused when the mark moves on the way.
- **PUMPBTC:** at x 3 % one order of the whole set stood on the bound, in the first minute; it bought back 6 % under F instead of 3. That is a close at the market, better than the rule. The same trade, but it has to be shown by name.

## 3. The leg left alone

Holding to T is right. One proposal, beside, no word: **when one leg is filled in full, the other's limit moves to 1 % off F.**

| own bound, 11 contracts | held to T | then 1 % off F | then at F |
|---|---|---|---|
| x 3 %: $ / contracts / half hours | + 284 / 9 / 5 of 7 | + 259 / 9 / 5 | + 231 / 9 / 5 |
| x 8 %: $ / contracts / half hours | + 446 / 8 / 5 of 7 | + 406 / 8 / 6 | + 392 / 8 / 6 |

It costs 25 - 40 $ of 284 - 446 and turns EPIC from - 10 to - 1 $ at x 3 %. GUA's - 65 $ stays under all three.

## 4. The word

- **The power line is for another bar.** «80 of 100 at a true share of 0.72» belongs to 24 winners of 36. The word asks 27: at 0.72 it is seen in 43 of 100, and it needs a true 0.80 for 83.
- **The seen itself is under the bar:** 5 of 7 = 71 %. Drawn from the seen half hours, the three conditions together say yes in 39 of 100 cases; without the share, in 94 (x 3 %) and 100 (x 8 %).
- **Without the half hour of 5.10** the sum conditions see x 3 % in 47 of 100, x 8 % in all (model; six half hours, an optimistic number).
- **x 8 % should be the named trade.** The bound touches it nowhere, so the word does not hang on an unknown handling; its sum is distance, not luck; its worst is - 10 $. It is picked on seen contracts just as x 3 % is. x 3 % stays beside as the line for his «огромный винрейт».
- **90 %** is 44 of 48. No seen variant is there: the best is 9 of 11 contracts, 6 of 7 half hours. Print the line, do not promise it.
- **The 60-minute average (15 of 48 half hours):** at T - 30 half of it is known, so F runs half as far. The same trade with less chance in it. Apart, as the page does.

## 5. The entry

- **Paid honestly where that second has prints:** BOB, PUMPBTC, EPIC, HEI, MOVR, 0.05 - 0.80 % of a leg. The other six have a print 1 to 23 s late. On VELODROME (13 s and 2 s) the pair «earns» 0.68 % by opening, 3.4 $ of its 16; a pair cannot do that - text 6.
- GUA's 6.5 % (- 32 $) is prints 23 and 18 s after the moment, in a contract that could not be entered.
- **Hours earlier is the same trade:** entry at T - 45, 60, 120, 240, 480 min gives 9 of 11 each time and + 317 / 242 / 264 / 315 / 426 $ (x 3 %, against + 284); the differences are the number of coins for 500 $ and the pump of 5.10 (BOB's spread 5.6 % at T - 60, 0.9 % at T - 240). Both legs on, funding nets to zero.

## 6. The list of the past

**16 contracts are lost, all with files, trading ending at T, 102 k to 16 M $ in the last half hour** (`lost.tsv`): STRAX, AGIX, OCEAN, GAL, KLAY, DAR, FTM, LIT, BNX, EOS, LOKA, MEMEFI, MKR, OMNI, ALPHA, AI16Z. Found by two roads: the exchange's list of closed contracts, and the last day with a trade file.

- Most are token swaps whose posts were not among the 102 picked. Two are in the stored bodies and lost by the reader: MEMEFI (written without USDT) and STRAX (the page speaks of its ban, `past.tsv` has no row of it). ALPHA's own «Futures Will Delist» title is stored, its body was not fetched.

| | page | full | half hours, full |
|---|---|---|---|
| before the rule of 6.08.2025 | 41 | 52 | 30 |
| under it | 27 | 32 | 18 |
| both | 68 | **84** | **48** (page 36) |

- **Not doubled:** no USDC or COIN-M twin is in. SNT stands once with files. OMG's moved hour agrees with both roads. DEFI, BLUEBIRD and FOOTBALL are indices and belong in.
- A contract closed and listed again would be missed by both of my roads; the page has five such (AERGO, CTK, CVX, MAVIA, SLP), so some may still be missing.
- **One T = one bet is right**, and strict: BOB and PUMPBTC ran apart. 9:00 and 9:30 of 5.12.2025 are two bets on one morning; harmless.

## Framing check

| condition | whose | decides? |
|---|---|---|
| a pair, both legs before the ban | ours (the coordinator's idea) | the trade itself |
| x 3 %, bound 10 % | ours, picked on 11 | yes - texts 1, 4 |
| 75 % of half hours | ours; his is «90%+» | yes - text 4 |
| the fund's rule as the reason | ours | yes - text 3 |
| 500 $ a leg | ours | no, 5 000 $ gives ten times on the seen |

## The texts

1. **The named trade, bound:** «A limit past the documented side of the contract's own bound (`PERCENT_PRICE` of the exchange's public list, 25.12.2026; 15 % where the contract is no longer in it) is placed on the bound. Beside: rejected. Each contract with an order on the bound is named. The 11 seen: BOB 25 %, GUA 20 %, nine 15 %.» The table of the bound and the first two lines of «Result» are reprinted with own bounds: at x 3 % moved + 288, rejected - 46; at x 8 % + 450 either way. Out: «The bound of each past day is unknown: 10 and 15 %».
2. **The list:** «84 contracts, 48 half hours: the 68 and the 16 of `settle-pair-critic/lost.tsv`. For each of the 16 the post and the ban are read from its own post before any price; a post not found: ban T - 30, marked. Whoever could not be entered is printed apart.» Drop basis gets the row «post among the 102 picked bodies · ours · not checked · removed 16, now back».
3. **The row, «Why»:** «After the ban new orders may only close; orders from before it may still stand. From 6.08.2025 forced orders of the last hour are one IOC order without the insurance fund, the rest goes to ADL. Before that date no post says so. Both parts are printed apart (30 and 18 half hours): the same sign in both speaks for the ban as the reason, only the later one for the fund's rule.»
4. **The named trade is x 8 %. The word:** «Bets = half hours, n = 48. **“The pair pays”** = the sum without the best T is above zero and mean $ per T minus t (one-sided 5 %, 1.678 for 48) x its standard error is above zero. **“Does not pay”**: mean plus t x error below zero. Else “not shown”. Printed under it, no condition: T and contracts above zero, and whether the share reaches his 90 % (44 of 48). x 3 % beside, as the line of the larger share.»
5. **Power:** «(model) If the past is like the seen, the word says yes in about 100 of 100 cases, without the half hour of 5.10 too; six half hours stand behind this, so it is a ceiling. The 18 half hours under the rule alone: 96.»
6. **Entry:** «If the sell print of the entry is above the buy print, both legs are booked at the middle of the two. An entry print more than 1 s late is counted and named.» Beside: entry at T - 240.
7. **Beside, the leg alone:** «When one leg is filled in full the other's limit stands 1 % off F.» No other rule for the lone leg.
8. **Beside, what the profit is made of:** «distance of the limits from F, F running while one leg is alone, entry and fees - by contract and in sum. A yes that rests on the second part is named so.»
9. **Traps, ADL:** «ADL also cancels our open orders. A lone leg in a large cross account ranks low (the exchange's formula), not zero. Closing in hedge mode goes by `positionSide`; `reduceOnly` is refused there.»
10. **What the owner would get:** «84 contracts, 48 half hours in 23.4 months = 3.6 and 2.1 a month. At 500 $ a leg, x 8 %: about 145 $ a month, 90 without BOB; x 3 %: 95 and 40 (model). Four of the 11 seen could not be entered.»

## Development

- **What works:** the distance. 11 of 11 contracts paid it at x 3 %, 10 of 11 at x 8 %. **Why:** closers cross an empty book while the end price is half known.
- **What spoils it:** F running while a leg is alone, - 96 to - 156 $ over ten contracts. That is an index, and an index can be held elsewhere.
- **Outsiders kept:** x 12 % (+ 571, 7 of 11); entry eight hours before (+ 426); the last minute before the ban towards F (BOB + 234, PUMPBTC + 481: one half hour).

**What could pay more in the same half hour:**
1. Cover the lone leg with spot or another exchange's contract for (minutes left / 30) of its size: the distance stays, F's run goes (seen, x 3 %: the other ten together + 96 $, BOB - 146 $).
2. The leg in three parts at x 3, 8 and 12 %: at x 8 % BOB and PUMPBTC printed 73 k to 1.6 M $ beyond the limit, a 500 $ leg is nothing there.
3. Ordinary limits far from F laid before the ban, no pair at all, if the FAQ's sentence holds: no entry, no lone leg from the start; one smallest order in the next closing decides.
