# TK-1127 / H-578: the last half hour of a contract as a pair (page, before the past is opened)

25.12.2026, executor. Critic: FIX, 10 texts, then PASS with no second reading (`docs/research/reviews/tk1127-critic-2026-12-25-settle-pair.md`); all ten are in. Not registered yet; **no price of 1.01.2024 - 11.12.2025 read**. Code: `looks/src/settle/` (`alpha-look settle`), fetch and the past command in `tools/p42/tk1127/`. Tables: `settle-pair/`. Work dir on srv: `/data/tk1127/settle-h578/`.

Owner: «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «либо где огромный винрейт типа 90%+» · «только если пробуешь не упарывайся жестко. сначала мвп собирай»

## Result (**measured** on 11 seen contracts, 500 $ a leg; x picked on the same contracts)
- **The named trade, x 8 %: + 446 $, 8 of 11 contracts and 5 of 7 half hours above zero**, worst - 10 $; moved or rejected gives the same (the bound touches no order). The 7 that could be entered: + 364 $, 3 of 4 half hours.
- **x 3 %, the line of the larger share: + 284 $, 9 of 11**, worst - 65 $; with orders past the bound rejected - 49 $.
- **It leans on one coin:** x 8 % without BOB + 257 $, without the best two + 168 $, without the best half hour + 133 $.
- Past counted blind: **84 contracts, 48 half hours (= independent bets)**.

## The row
**See:** the exchange names the hour T it closes a contract; from T - 30 min new orders may only close; the rest is settled at the index's average of the last 30 min. **Do:** hold a long and a short of one size from before the ban; in the last 30 min keep a sell limit x over and a buy limit x under F (known part of the average + the rest at the current index). **Why:** «After the ban new orders may only close; orders from before it may still stand. From 6.08.2025 forced orders of the last hour are one IOC order without the insurance fund, the rest goes to ADL. Before that date no post says so. Both parts are printed apart (30 and 18 half hours): the same sign in both speaks for the ban as the reason, only the later one for the fund's rule.» **False if:** the limits are not reached, or the index itself runs so far that the leg left open loses more than x.

## The named trade (x 8 %)
- Entry: both legs by market at T - 31 min, or the last minute before the ban if the ban is earlier; a ban less than 60 s after the post: «could not be entered». Worst own-side print of that second, taker 0.035 %. «If the sell print of the entry is above the buy print, both legs are booked at the middle of the two. An entry print more than 1 s late is counted and named.»
- Each minute of the last 30: F from closed index minutes (`(open + close) / 2`; a 60-min average before 11.11.2024, 30-min after) and the last close; sell at F × 1.08, buy at F × 0.92, live 1 s after the minute.
- «A limit past the documented side of the contract's own bound (`PERCENT_PRICE` of the exchange's public list, 25.12.2026; 15 % where the contract is no longer in it) is placed on the bound. Beside: rejected. Each contract with an order on the bound is named. The 11 seen: BOB 25 %, GUA 20 %, nine 15 %.» The bound is against the mark of the last closed minute; table `settle-pair/bounds.tsv`.
- A fill needs a print strictly beyond the limit, no more than that print's size, at the limit (also when the order is marketable: conservative); maker 0.014 %. The unfilled rest settles at the exchange's own block of prints at T (no print at or after T: the index's average, named), 0.035 %. Funding between entry and T counted.

## The word (one), on the past
«Bets = half hours, n = 48. **“The pair pays”** = the sum without the best T is above zero and mean $ per T minus t (one-sided 5 %, 1.678 for 48) x its standard error is above zero. **“Does not pay”**: mean plus t x error below zero. Else “not shown”. Printed under it, no condition: T and contracts above zero, and whether the share reaches his 90 % (44 of 48). x 3 % beside, as the line of the larger share.»

- Read over the contracts that could be entered; if drops change n, the exact t for n - 1. The reader writes the word into `word.txt` (`looks/src/settle/word.rs`).
- **Power:** «(model) If the past is like the seen, the word says yes in about 100 of 100 cases, without the half hour of 5.10 too; six half hours stand behind this, so it is a ceiling. The 18 half hours under the rule alone: 96.»
- On the 11 seen the same code says «not shown»: 4 half hours that could be entered.

### Beside, no word
- Orders past the bound rejected; x 2, 3, 5, 12 %.
- Before / from 6.08.2025 apart; 30-min and 60-min average apart; by year; without the best contract and the best two.
- «When one leg is filled in full the other's limit stands 1 % off F.» No other rule for the lone leg.
- **What the profit is made of** (`split.tsv`): «distance of the limits from F, F running while one leg is alone, entry and fees - by contract and in sum. A yes that rests on the second part is named so.» Named so by the reader: the word says «pays» and distance + entry + fees alone would not.
- Entry at T - 240; long only; short only; start T - 60; legs of 1 000 and 5 000 $; placebo (the same half hour a day before); the second form (last minute before the ban, price d % off F: take the side to F, hold to T).
- **«Limits laid before the ban, no pair»:** the same two limits as opening orders placed at the entry moment, not moved after (a moved order is a new one), each fill held to T. Allowed by the delisting FAQ: «If you have successfully placed any open orders before the trading restriction time, the open orders could be matched and executed when the orders meet the conditions. Binance Futures Exchange will not cancel any open orders placed before the trading restriction time.»

## Seen contracts (all **measured**)
### The bound, two ways, all 11 contracts, sum $ (500 $ a leg, own bound)
| | x 2 | x 3 | x 5 | x 8 | x 12 |
|---|---|---|---|---|---|
| moved onto the bound | + 215 | + 284 | + 298 | + 446 | + 568 |
| rejected | - 571 | - 49 | + 83 | + 446 | + 568 |

- 3 - 4 $ under the critic's table at x 2 - 12: its rows without the «middle» entry rule (+ 288 and + 450 at x 3 and 8); with it the critic's own code gives + 284 and + 446.
- From x 8 % the bound touches no order of the 11. At x 3 % one order stands on it: PUMPBTC, first minute, bought back 6 % under F instead of 3.

### The named trade by contract (x 8 %)
| coin | T | entered | $ | long / short filled, % |
|---|---|---|---|---|
| 1000000BOB | 5.10 | yes | + 189 | 100 / 100 |
| PUMPBTC | 5.10 | yes | + 89 | 100 / 100 |
| PROMPT | 5.10 | yes | + 35 | 100 / 0 |
| EPIC | 20.10 | yes | + 15 | 0 / 100 |
| VELODROME | 28.10 | yes | + 38 | 100 / 0 |
| HEI | 14.12 | yes | - 1 | 0 / 0 |
| MOVR | 14.12 | yes | - 1 | 0 / 100 |
| MITO | 23.10 | **no** | + 80 | 100 / 100 |
| PTB | 23.10 | **no** | + 4 | 9 / 100 |
| PNUT | 16.12 | **no** | + 9 | 25 / 0 |
| GUA | 17.12 | **no** | - 10 | 60 / 100 |

### What it is made of ($, all 11)
| | distance from F | F running while a leg is alone | entry, fees, funding | sum |
|---|---|---|---|---|
| x 3 % | + 280 | + 51 (BOB + 146) | - 46 | + 284 |
| x 8 % | + 516 | - 23 (BOB + 132) | - 46 | + 446 |

### Beside ($, all 11; contracts above zero)
| row | x 3 % | x 8 % |
|---|---|---|
| named trade | + 284 (9) | + 446 (8) |
| lone leg's limit 1 % off F | + 259 (9) | + 406 (8) |
| entry T - 240 | + 315 (9) | + 466 (8) |
| limits laid before the ban, no pair | + 150 (8) | + 476 (10) |
| start T - 60 | + 88 (7) | + 719 (9) |
| long only | + 95 (7) | + 110 (5) |
| short only | + 189 (7) | + 337 (8) |
| leg 1 000 $ | + 560 (9) | + 872 (8) |
| leg 5 000 $ | + 2 625 (9) | + 4 119 (7) |
| placebo, a day before | - 305 (0) | - 291 (0) |

- Second form (`second.tsv`): off F by 2 % or more: 4 contracts, 2 enterable (BOB + 234, PUMPBTC + 481, one T), 2 not (+ 60, + 13). **One half hour: no row can be read.**
- Settlement print against the index's minute average: within 0.3 % on 9; PTB - 0.306 %, GUA - 0.319 % (**differ**, named).
- Entry print more than 1 s late (s, buy / sell): PROMPT 0 / 1, VELODROME 13 / 2, MITO 7 / 11, PTB 0 / 13, PNUT 12 / 9, GUA 23 / 18.

## Attack on the look
- **(a) Nothing from ahead:** F, the mark's bound and the limit use closed minutes; the settlement price is used only to settle. The index is taken by minutes, not by seconds (**model**). The first second of a minute has no limit.
- **(b) Funding:** 0 funding moments between T - 31 min and T on all 11. The past may differ (counted by the reader).
- **(c) Liquidation and ADL:** loss to cover over entry margin, mark's minute extremes, named trade: **at most 51 $** per 500 $ leg (GUA); maintenance margin not included. The furthest against the leg left alone: 12.3 % (PTB). **ADL cannot be measured** from public data.
- **(d) Size:** dollars printed beyond the limits at x 8 %: BOB 1.6 M / 73 k, PUMPBTC 1.5 M / 0.83 M, EPIC 0 / 89 k, MITO 69 k / 41 k; thin: **PTB 45 / 917, PNUT 131 / 0, GUA 365 / 616**. Our order's queue and impact: not modelled.
- **(e) The exchange's own prints:** by the API's documentation aggTrades leave out insurance fund and ADL trades; a liquidation's IOC order is an ordinary taker with no mark. **The share that is forced cannot be told.**
- **(f) Placebo:** above. The four that could not be entered fell inside their ban a day earlier and lose far more there: not a clean control.

## The past, blind (**measured**: text, file existence, quote volume; `settle-pair/past.tsv`, `past-counts.tsv`)
«84 contracts, 48 half hours: the 68 and the 16 of `settle-pair-critic/lost.tsv`. For each of the 16 the post and the ban are read from its own post before any price; a post not found: ban T - 30, marked. Whoever could not be entered is printed apart.»

| | contracts | half hours T |
|---|---|---|
| all | **84** | **48** |
| before 6.08.2025 / from it | 52 / 32 | 30 / 18 |
| 30-min / 60-min average | 59 / 25 | 33 / 15 |
| posted in 2024 / 2025 | 36 / 48 | 22 / 27 (one T in both) |

- All 16 posts were found, each with its ban (`settle-pair/lost-posts.tsv`; STRAX says «suspend trading» at 08:30, closing allowed). No ban is assumed; all 84 could be entered.
- 1 out: SNT has no futures files. All 84 traded to T.
- Own bound: the list holds 65 of the 84 (47 at 15 %, 13 at 10 %, 5 others), 19 take 15 %.
- Dollars traded in the last 30 min, per contract: min 12 k, quarter 88 k, **median 308 k**, three quarters 1.0 M, max 20 M.

### The one command (not run on a price)
`tools/p42/tk1127/settle_past.sh <alpha-look> <workdir> read <register number>`: files by name, volume, the count, prices and funding, every table and `word.txt`. Without a register number it stops. On srv: `cd /data/tk1127/settle-h578 && TABLES=in bash in/settle_past.sh /data/tk1127/settle-bin/alpha-look past-read read <N>`.
- `dry` (names and HEAD requests only): 508 of 510 files there (the 2 are SNT's), 352 MB zipped, wall 28 s.
- The reading stage was run end to end on made-up flat prices under the same 84 file sets: 84 contracts, 48 bets, every table written.

## Traps named beforehand
- «ADL also cancels our open orders. A lone leg in a large cross account ranks low (the exchange's formula), not zero. Closing in hedge mode goes by `positionSide`; `reduceOnly` is refused there.»
- x, the bound's rule and the whole form were chosen on 11 contracts of autumn 2026; the ban's length, the insurance fund rule and the filter of 2024 may differ. The list's bound is today's: a change near the end is not seen.
- A coin's index can run 2 - 3 times within the half hour: one such contract decides the sum.
- Seen 7 of 11 enterable; since autumn 2026 the ban sometimes starts with the post: **the trade may be closing for us**.
- A contract closed and listed again could still be missing from the list.
- Part of the past lies in the П-42 tick store of 2025, read by other passes, never against a delisting.

## What the owner would get (**model**)
«84 contracts, 48 half hours in 23.4 months = 3.6 and 2.1 a month. At 500 $ a leg, x 8 %: about 145 $ a month, 90 without BOB; x 3 %: 95 and 40 (model). Four of the 11 seen could not be entered.»

Capital: two legs of the size plus spare margin of about 50 $ per 500 $ of leg (seen worst at x 8 %, ADL not counted).

## Drop basis
| filter | whose | formula | checked as a detector | removes |
|---|---|---|---|---|
| LYNUSDT | owner, В-356 | the symbol | named by him | 0 past, 1 seen post line |
| ban before our entry | brief | ban - post < 60 s | the four seen posts whose ban starts within 9 s | seen 4 of 11, printed apart and in «all»; past 0 |
| TradFi | owner, В-175 | - | - | 0 |
| 12.12.2025 - 30.09.2026 | brief (closed days) | post or file day in the range | - | not counted |
| no files | ours | a daily file of T or T - 1 missing | SNT has no contract | past 1 |
| trading does not end at T | ours | last minute with volume outside [T - 30, T + 2 min] | found the four wrong moments before the parse was mended | past 0 |
| post among the 102 picked bodies | ours | - | not checked | removed 16, now back |

No filter on size, coin, spread or volume.

## Deviations from the brief
- Rows of the first page that the own bound replaces are gone: the bound on both sides, a flat 15 %, no bound.
- A contract with no print at or after T settles at the index's average, named (the critic: EOS and LIT stop trading at 08:59).
- The reader's test of «a yes that rests on F running» is mine (above).
- One file of a closed day was fetched by mistake in the first round and removed: AIAUSDT 12.12.2025 klines, cut to time and quote volume before the disk; its volume entered no number.
