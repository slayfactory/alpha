# TK-1125 critic: the reading of the entry with the blow, PS-1473 step 1 (22.12.2026)

Object: `kb/task/TK-1125/macd-exit/blow-follow-reading.md` @ 3399b5d51, protocol `blow-follow-prereg.md`. Recount from `fills.tsv` and `blow-orders.tsv` of both grids with my own script (`/data/tk1125/critic-follow/`), not from the tables.

**Verdict: FIX, 6 edits. The refusal stands:** six main sides below zero, no step 2, nothing for the site. The explanation does not: on shorts the direction is not against us, the costs are the whole loss; and the other side of the same moments does not earn either.

Scope vs owner words: «либо в этом со стопом, но если сджелки реально охуевше приносят» and «либо где огромный винрейт типа 90%+» are both answered with no: best share of wins 40 %, 2 – 3 % of the trades make 3 R.
Speed first: recount in seconds, 5 590 moments quoted from the stored book in 4 s on 2 threads, nothing downloaded, engine lock not touched.
Drop basis: 5 conditions, 2 checked as detectors, 3 only label (checked: one deposit drops 4 of 811 lots, unknown books 0 – 3 %; label: LYNUSDT out, the coin list, one blow a minute).
False positive: 0 sides are named; 0 of 444 above zero in my recount too.
False negative: the one main side that touched zero at the model price, `o1` long [−482..70], is at −336 [−609..−59] with 500 $ walked through the book.

$ on 500 $ a trade, two grids / 2, 1 Oct – 18 Dec 2026, seen days, 3-day blocks.

## 1. Is the entry what it says
- **Side:** the sign of the blow equals the side of the lot in 388 599 of 388 599 lots. No sign error.
- **Moment and price:** the order goes 50 ms after the trigger (150 and 300 in the delay rows); it fills 2 ms later at the median, 27 ms at 90 %. From the middle of the book our price is 0.02 – 0.09 % worse at each end.
- **Fee:** 0.07 % on every stop and MACD exit, to the last digit.
- **100 ms and the stop's own print:** not the cause. Stops triggered within 4 ms are 0.2 – 1.1 % of the lots; a stopped lot loses 0.8 – 1.0 % between the middles of the book, no more than the stop. The touch count of § 3 has neither and loses too.
- **Tables:** 443 of 444 sides within 5 $ of mine, one 8 $ apart. Different: the largest loss a trade is 1.40 % of the planned lot, not 1.36 (plain mean 1.66); the medians by form, size and stop are 0.32 – 0.44 %, not 0.30 – 0.48.

## 2. Direction or costs
Real quotes at our own entry and exit moments, 97 – 100 % of the lots known:

| main cell | side | direction alone (middle to middle) | with the blow, 500 $ walked | the other side, same moments, walked |
|---|---|---|---|---|
| `n` | long | **−0.23 %**, −913 $ [−1 338..−495] | −0.56 % | −0.09 %, −338 [−871..153] |
| | short | **−0.01 %**, −20 [−451..453] | −0.35 % | −0.33 %, −1 270 [−2 099..−564] |
| `a1` | long | −0.16 %, −228 [−400..−20] | −0.48 % | −0.16 %, −234 [−549..13] |
| | short | −0.07 %, −100 [−276..61] | −0.41 % | −0.25 %, −339 [−556..−132] |
| `o1` | long | −0.14 %, −97 [−342..227] | −0.47 % | −0.21 %, −151 [−559..115] |
| | short | −0.02 %, −15 [−163..174] | −0.39 % | −0.33 %, −206 [−495..−13] |

- **Costs are about 0.33 % a trade** (spread, depth, fees). On shorts they are the whole loss; on longs 60 – 70 % of it.
- **The mirror earns nowhere.** Its best case, `n` long turned into a short at the best quotes without depth, is +218 $ [−200..622]. (It keeps our exits: the stop becomes a target of 1 %, its own losses run to the MACD exit.)
- So a market order after such a blow pays in **either** direction. The entry against does not live on «the blow ends more often than it goes on»; it lives on a limit that stands at the extreme and pays no spread.
- Even free of all costs none of the six sums is above zero (the bands of the shorts reach both ways): a resting order with the blow would save the spread, and nothing visible stands under it to earn.

## 3. Is it the exit
No. The exits are very short: the ridden wave ends 1.2 – 2.2 s after the fill (median), `e12` after 4 – 16 s. But the stored first touches run up to an hour and know no exit, no stop order and no 100 ms:

| | `n` long | `n` short | `a1` long | `a1` short | `o1` long | `o1` short |
|---|---|---|---|---|---|---|
| +1 % before −1 % (even: 50 %) | 36 % | 42 % | 37 % | 43 % | 32 % | 45 % |
| +2 % before −1 % (33 %) | 24 % | 28 % | 26 % | 30 % | 20 % | 24 % |
| +3 % before −1 % (25 %) | 18 % | 20 % | 20 % | 19 % | 16 % | 17 % |

Every one of the 18 loses 0.8 – 2.4 $ a trade after fees, all bands below zero. Targets of 1 to 1, 1 to 2 and 1 to 3 held up to an hour are answered with it. (About 1 % of the touch values stop earlier than an hour, verifier's remark 1.)

## 4. Edits
1. § 3, second bullet: «the direction itself is against us, not only the costs» → longs yes, shorts no; put the table of § 2.
2. § 4, last bullet: «it fits the reading of the entry against» → «the other side of the same moments does not earn either: a market order pays both ways».
3. § 3, «Later is better»: right for `n` long (+1 145 $ [699..1 627] at 300 ms) and `a1` (+188 [28..353] long, +192 [10..419] short); not visible for `n` short (+177 [−224..555]) and `o1`. The reading names longs only. It is the better entry price (0.22 of the 0.28 %), not a better trade; at 300 ms all six stay below zero in R, `o1` short with a band up to +0.01.
4. § 3, first bullet: «0 of 444» is one answer, not 444: three nested lists of blows on two sides, seen through eight forms, three stops and three exits.
5. § 4, «Not asked»: a longer hold with fixed targets is answered now (§ 3). A resting order with the blow has no direction to earn on (§ 2). What really was not asked is in § 5.
6. § 1 (d) and § 3: the two figures of the tables that differ (§ 1 here).

## 5. Forms of «with the blow» the 222 cells never tested
- **Other coins.** The list is the site's: at most 25 coins, chosen by the number of their wicks, that is by moves that came back. Following was tried only where returning is the reason for being on the list. This is the largest gap.
- Blows of 8 % and more by themselves, and moves of 5 s to minutes.
- A reason outside the blow: the whole market moving, a day's extreme broken, liquidations. No cell filters by one.
- A stop behind the last turn instead of a fixed percent.

Not checked: grids 250 and 750; the mirror with exits of its own; entries later than 300 ms.

## Development
1. **The rest of the market:** the same `n` and `a1` cells on coins outside the list. It fits his «искать взлом рынка в другом месте». The 0.33 % of costs says first which coins can pay at all: count the spread before the engine.
2. **Use the costs, do not fight them:** 0.33 % a round trip is what a limit at the extreme does not pay. Any candidate of the entry against should print how much of its result is this saving.
3. **`n` long is the one clear direction** (−0.23 %, band below zero): after a blow upwards the price falls back within seconds. For a short with a limit already standing this is a tailwind; compare X3 shorts filled by such blows.
