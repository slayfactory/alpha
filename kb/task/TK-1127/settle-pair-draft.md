# TK-1127 / H-578: the last half hour of a contract as a pair (page, before the past is opened; no critic yet)

25.12.2026, executor. Nothing registered, **no price of 1.01.2024 - 11.12.2025 read**. Code: `looks/src/settle/` (`alpha-look settle`), fetch `tools/p42/tk1127/settle_fetch.sh`. Tables: `settle-pair/`. Seen work dir on srv: `/data/tk1127/settle-h578/`.

Owner: «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «либо где огромный винрейт типа 90%+» · «только если пробуешь не упарывайся жестко. сначала мвп собирай»

## Result (**measured** on 11 seen contracts, 500 $ a leg; x picked on the same contracts)
- **The answer depends on what the exchange does with a limit far from the mark.** The documented filter has one side per order (buy not above mark × 1.10, sell not under mark × 0.90). Orders past it simply rejected: the pair **loses** at x 2 - 5 % (- 450 to - 580 $, one coin, PUMPBTC, - 690 to - 750 $).
- **Orders past it moved onto the bound** (the trader's own act, the named trade): **x 3 %: + 312 $, 9 of 11 contracts and 5 of 7 half hours above zero**, worst - 65 $. The 7 that could be entered: + 288 $, 6 of 7, worst - 10 $.
- **It leans on one coin:** the 7 enterable without BOB + 121 $, without the two best + 50 $, without the best half hour + 39 $.
- Placebo (the same half hour a day before): 0 of 7 enterable above zero, - 9 $ (fees only).
- Past counted blind: **68 contracts, 36 half hours (= independent bets), 33 posts**.

## The row
**See:** the exchange names the hour T it closes a contract; new positions are forbidden from T - 30 min; forced orders of the last hour go out without the insurance fund; the rest is settled at the index's average of the last 30 min. **Do:** hold a long and a short of one size from before the ban; in the last 30 min keep a sell limit x over and a buy limit x under F (known part of the average + the rest at the current index). **Why:** nobody may open against the forced orders; the price leaves the index and must end at the average. **False if:** the limits are not reached, or the index itself runs so far that the leg left open loses more than x.

## The named trade
- Entry: both legs by market at T - 31 min, or the last minute before the ban if the ban is earlier; a ban less than 60 s after the post: «could not be entered». Worst own-side print of that second, taker 0.035 %.
- Each minute of the last 30: F from closed index minutes (`(open + close) / 2`) and the last close; sell at F × 1.03, buy at F × 0.97, live 1 s after the minute.
- A limit past the documented bound (mark of the last closed minute × (1 ∓ 0.10)) is placed on the bound.
- A fill needs a print strictly beyond the limit, no more than that print's size, at the limit (also when the order is marketable: conservative); maker 0.014 %. The unfilled rest settles at the exchange's own block of prints at T, 0.035 %. Funding between entry and T counted.

## The word (one), on the past
Bets = half hours (moments T), the sum of the contracts of a T; n = 36 as counted.
**«The pair pays»** = all three: (1) the sum without the best T is above zero; (2) T above zero at least 75 % (27 of 36); (3) mean $ per T minus t (one-sided 5 %, 1.69 for 36) × its standard error is above zero.
**«Does not pay»:** mean + t × error below zero. Anything else: «not shown».
If drops change n: 75 % rounded up, the exact t for n - 1.
**Power (model):** against a half, 80 of 100 at a true share of 0.72 (24 of 36 winners). With the seen spread between T (sd ≈ 100 $) a mean of about 40 $ per T is seen 80 of 100; the seen mean is 45 $ (7 T), without BOB about 20 $ (model): **a small effect will read «not shown»**.

### Beside, no word
By year; 30-min and 60-min average apart; without the largest contract and the two largest; x 2, 5, 8, 12 %; bound 15 %; both-sides bound, rejected orders, no bound; long only, short only; start T - 60; legs of 1 000 and 5 000 $; placebo; the second form (last minute before the ban, price d % off F: take the side to F, hold to T).

## Seen contracts (all **measured**)
### The bound, three ways, all 11 contracts, sum $ (500 $ a leg)
| x | both sides (the brief's rule) | documented side, rejected | documented side, moved onto the bound | no bound (my rough look) |
|---|---|---|---|---|
| 2 % | + 180 | - 576 | + 242 | + 195 (rough + 233) |
| 3 % | + 268 | - 493 | + 312 | + 271 (rough + 309) |
| 5 % | + 178 | - 452 | + 325 | + 296 (rough + 334) |
| 8 % | + 836 | + 247 | + 461 | + 450 (rough + 488) |
| 12 % | + 973 | + 571 | + 571 | + 571 |

- The both-sides rule is **not** the documented one and flatters: at x 8 % PUMPBTC is + 488 $ under it and + 101 $ on the bound. It refused a sell far above the mark in the first minutes (the exchange takes such an order), so the long was sold 14 minutes later, higher.
- Rejected orders: PUMPBTC's long is sold early, the buy back is above mark × 1.10 and refused, the index runs from 0.022 to 0.054: the short alone needs 752 $.

### The named trade by contract (x 3 %, on the bound)
| coin | T | entered | $ | long / short filled, % |
|---|---|---|---|---|
| 1000000BOB | 5.10 | yes | + 167 | 100 / 100 |
| PUMPBTC | 5.10 | yes | + 71 | 100 / 100 |
| PROMPT | 5.10 | yes | + 10 | 100 / 0 |
| EPIC | 20.10 | yes | - 10 | 0 / 100 |
| VELODROME | 28.10 | yes | + 16 | 100 / 0 |
| HEI | 14.12 | yes | + 17 | 0 / 100 |
| MOVR | 14.12 | yes | + 16 | 100 / 100 |
| MITO | 23.10 | **no** | + 17 | 100 / 100 |
| PTB | 23.10 | **no** | + 32 | 100 / 100 |
| PNUT | 16.12 | **no** | + 41 | 100 / 100 |
| GUA | 17.12 | **no** | - 65 | 60 / 100 |

### Rows (on the bound unless said; 7 enterable; sum $, contracts above zero)
| x 3 % | $ | above zero |
|---|---|---|
| base | + 288 | 6 / 7 |
| bound 15 % | + 264 | 6 / 7 |
| start T - 60 | + 15 | 3 / 7 |
| long only | + 68 | 4 / 7 |
| short only | + 220 | 5 / 7 |
| leg 1 000 $ | + 575 | 6 / 7 |
| leg 5 000 $ | + 2 877 | 6 / 7 |
| placebo, a day before | - 9 | 0 / 7 |

- x on the bound, 7 enterable: 2 % + 253 (6/7), 3 % + 288 (6/7), 5 % + 293 (4/7), 8 % + 379 (5/7), 12 % + 410 (4/7). Without BOB: + 94, + 121, + 112, + 190, + 190.
- **x 3 % was chosen for the share of winners**, after these numbers; x 8 % brings more money on fewer winners.
- Second form (`second.tsv`): off F by 2 % or more: 4 contracts, 2 enterable (BOB + 234, PUMPBTC + 481, one T), 2 not (+ 60, + 13). **One half hour: no row can be read.**
- Settlement print against the index's minute average: within 0.3 % on 9; PTB - 0.306 %, GUA - 0.319 % (**differ**, named).

## Attack on the look
- **(a) Nothing from ahead:** F, the mark's bound and the limit use closed minutes; the settlement price is used only to settle. The index is taken by minutes, not by seconds (**model**). The first second of a minute has no limit.
- **(b) Funding:** 0 funding moments between entry and T on all 11 (delisting contracts were charged last at 08:00; PNUT's 4-hour schedule has none at 11:00). A pair pays none while both legs are on. The past may differ (counted by the reader).
- **(c) Liquidation and ADL:** loss to cover over entry margin, mark's minute extremes, named trade: **at most 78 $** per 500 $ leg (GUA), next 22 $; maintenance margin not included. The furthest against the leg left alone: 12.3 % (PTB). A short alone: up to 133 $; with rejected orders 752 $. **ADL of the winning leg cannot be measured** from public data: it would leave the other leg naked into a market that moved 2.5 times in minutes (PUMPBTC).
- **(d) Size:** dollars printed beyond the limits at x 3 %: BOB 1.9 M / 0.23 M, PUMPBTC 2.7 M / 0.73 M, EPIC 0 / 251 k, MITO 92 k / 43 k; thin: PNUT 727 / 5 205, PTB 2 222 / 9 274, **GUA 365 / 838**. A leg of 500 $ fills except GUA; thousands fit only the big ones (`rows.tsv`, columns `up_beyond_usd`, `dn_beyond_usd`). Our own order's queue and impact: not modelled.
- **(e) The exchange's own prints:** by the API's documentation aggTrades leave out insurance fund and ADL trades; a liquidation's IOC order is an ordinary taker with no mark. **The share that is forced cannot be told.**
- **(f) Placebo:** above. The four that could not be entered fell inside their ban a day earlier and lose far more there (x 3 % on the bound: - 233 $): not a clean control.
- **(g) Without BOB / the two best:** above; `sums.tsv`.
- **(h) x, one leg, start:** above; `sums.tsv`.
- **Against my rough look:** with no bound the rebuilt sums are 38 $ under the rough ones at each of x 2 - 8 %; most of it is **GUA's entry**: the buy and sell prints of one second stand 6 % apart (- 32 $). The rough numbers hold; the missing bound was the hole.

## The past, blind (**measured**: text, file existence, quote volume; `settle-pair/past.tsv`, `past-counts.tsv`)
| | 2024 | 2025 (to 11.12) | both |
|---|---|---|---|
| contracts used | 29 | 39 | **68** |
| half hours T (bets) | 16 | 20 | **36** |
| posts | 13 | 20 | 33 |
| of them with a 30-min average: contracts / T | 9 / 5 | 39 / 20 | 48 / 25 |

- 69 contracts found; 1 out: SNT in the 2025 vote post has no futures contract any more (no files).
- **20 of the 69 are told by spot or swap posts**, not by a «Futures Will Delist» title: `binance-past/` on master did not have them.
- All 68: trading (quote volume) ends at T, so the moments are confirmed; CVX, RAD, AUDIO, MDT now read a day later from their texts; OMG moved to 31.01.2025 by its two postponements (`mend.tsv`).
- All 68 could be entered (a ban at least 60 s after the post). The ban of one (STRAX) is not in its post: T - 30 assumed.
- Dollars traded in the last 30 min, per contract: min 12 k, quarter 79 k, **median 239 k**, three quarters 693 k, max 20 M.
- Before 11.11.2024 the average was 60 min (the exchange's announcement): F uses 60, limits still the last 30.

## Traps named beforehand
- The bound's handling was settled **after** seeing that rejected orders lose: the past must print rejected, moved and both-sides beside each other.
- x, the bound's rule and the whole form were chosen on 11 contracts of autumn 2026; the ban's length, the insurance fund rule and the filter of 2024 may differ. The bound of each past day is unknown: 10 and 15 %.
- A coin's index can run 2 - 3 times within the half hour: one such contract with a rejected or unfilled order decides the sum.
- Seen 7 of 11 enterable; since autumn 2026 the ban sometimes starts with the post (PTB, MITO, PNUT, GUA): **the trade may be closing for us**.
- Part of the past lies in the П-42 tick store of 2025, read by other passes, never against a delisting.

## What the owner would get (**model**: seen mean per contract × the past's frequency; x picked on seen)
Past frequency (measured): 68 contracts, 36 half hours in 23.4 months = **2.9 contracts, 1.5 half hours a month**.

| leg | $ a month, with BOB in the mean | without BOB |
|---|---|---|
| 500 $ | ≈ 120 | ≈ 60 |
| 1 000 $ | ≈ 240 | ≈ 120 |

Capital: two legs of the size plus spare margin of about 80 $ per 500 $ of leg (seen worst, ADL not counted).

## Drop basis
| filter | whose | formula | checked as a detector | removes |
|---|---|---|---|---|
| LYNUSDT | owner, В-356 | the symbol | named by him | 0 past, 1 seen post line |
| ban before our entry | brief | ban - post < 60 s | the four seen posts whose ban starts within 9 s | seen 4 of 11, printed apart and in «all»; past 0 |
| TradFi | owner, В-175 | - | - | 0 |
| 12.12.2025 - 30.09.2026 | brief (closed days) | post or file day in the range | - | not counted |
| no files | ours | a daily file of T or T - 1 missing | SNT has no contract | past 1 |
| trading does not end at T | ours | last minute with volume outside [T - 30, T + 2 min] | found the four wrong moments before the parse was mended | past 0 |

No filter on size, coin, spread or volume.

## Deviations from the brief
- **Added a third bound rule** (on the bound) and named it the trade; the brief's «cannot be placed» is kept as a row. «Both sides» is not the documented filter.
- Settlement average before 11.11.2024: confirmed by the announcement on quarterly delivery; the delisting FAQ was not read.
- One file of a closed day was fetched by mistake and removed: AIAUSDT 12.12.2025 klines, cut to time and quote volume before the disk; its volume entered no number (no trade after T). The reader no longer asks such days.
- The past's posts are the 102 bodies picked for H-570: a settlement told only in another post is not counted.
