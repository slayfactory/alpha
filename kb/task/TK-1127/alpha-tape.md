# TK-1127 / H-558, step 1: the trades of Binance Alpha - what came, is it the index's part, does our forecast get better

25.12.2026, executor. Blind: no $ of any lot, no lot split by money. Owner: «а спот? давай развивать тему в сторону спотов» · «оч сильно изучи марк. поверхностные выводы ложно положителные ложноотрицательные не нужны».

## Result
- **Adding Alpha to our forecast: not decidable.** Spot sum, next index row, rows 0.3 % +, 950 ms: skill 0.2591 without, 0.2606 with, difference **+ 0.0015 [- 0.027; + 0.039]**; could have seen 0.033 (written before the answer). Open half: 66 coins, 659 coin-hours, 64 457 rows, 329 coin-days, 14 blocks. **Against a true part it is decided:** a venue that is a part adds + 0.08 ... + 0.16 at weights 0.15 - 0.28 on the same rows; Alpha's trades at 0.30 add at most 0.04 (verifier, `docs/research/reviews/tk1127-verifier-2026-12-25-alpha-tape.md`): they do not stand in for the part.
- **With each answer at its best size, at 950 ms, Alpha adds nothing: + 0.0006 [- 0.012; + 0.016]** (sees 0.014); at age 0 a small gain appears (section 4). Beside futures at full size it looks like + 0.056, at best size - 0.012: the gain was the answer's size, not information. (Best size added after the first opening.)
- **The index's Alpha part is not Alpha's trades.** 169 565 coin-minutes of three free days: equal in **0.0 of 100** under every form and lag tried; the same ruler gives our futures 90, Bybit 93, KuCoin 76, Gate 74, Bitget 52. The part moves in 72 of 100 two-minute steps in which Alpha did not trade at all (verifier): it is not made of trades alone. On Alpha's busiest days it does sit by them (CT 1 Nov 0.006 %, `chain-pools.md`): a quote of Alpha's own is the first candidate (guess).
- **Alpha does not turn first, by its stamps.** At the first print 5 % away nobody had traded it in 59 of 100 (Bybit, Gate: 19). That is a delay: its first answer never comes under about 80 ms (others: 2 - 9), and with 200 ms taken off it is 19 as well (verifier). A late stamp or a slow way in is not told apart.
- Coverage is good: 81 of 81 coins with a part, 6.58 M trades, no refusal, no hole in the trade ids.

## 1 - 2. What came (`alpha/came.txt`)
Public `agg-trades`, no key; 9 917 requests in 38 min, at most 4.5 a second, no 429, no error. Coins with an Alpha part today 81 (72 in the chosen coin-hours).

| window | asked | with trades | empty | met the 1 000 limit (read in pages) |
|---|---|---|---|---|
| blow coin-hour | 1 309 | 1 303 | 6 | 703 |
| full free day (1 Oct / Nov / Dec) | 243 | 243 | 0 | 86 |
| hour of a lot | 179 | 179 | 0 | 107 |

- History: first trade of a pair 17.04.2025 .. 30.09.2026 (median 14.11.2025); all 81 pairs trade before 1 October.
- Trades an hour: blow hours p10 / p50 / p90 = 73 / 1 145 / 7 718 (none: 0.5 of 100); other hours 0 / 15 / 296 (none: 15.4).
- Clock: ms stamps of the trade (whole seconds 0.9 in 1 000, as chance); no two rows in one ms; order kept; duplicates 0; id gaps inside an asked hour 0. The arrival time of a trade to us is not known.
- Blows of 5 % + on these coins to 18.12: 2 144 (327 without an Alpha hour, 30 without a print 5 % away). An Alpha trade in the last 1 / 5 / 60 s: before the blow's first moving print **58 / 74 / 92 of 100**; before the first print 5 % away 60 / 76 / 92.
- Six coins whose part is named `XUSDT` trade at Alpha only in USDC (CTR, ELSA, PHAROS, PLAY, SPORTFUN, TRUST): the USDC pair is taken, unconverted (~ 1.000).

## 3. Is it the index's own part? (`alpha/index.txt`, `index-lags.tsv`, `index-weights.tsv`)
Tardis `indexConstituents`, free days, every 2nd minute (it takes under 50 symbols a request). The moment compared is **the row's own stamp** `data.time`; the vendor got the row 8 / 30 / 54 s later (p10 / p50 / p90): the exchange refreshes this REST snapshot about once a minute (seen live).

| form (best lag of 29, - 10 .. + 60 s) | equal, of 100 | within 0.01 % | within 0.1 % | median error |
|---|---|---|---|---|
| last trade (15 s) | 0.0 | 3.7 | 31.2 | 0.19 % |
| the trade before it (25 s) | 0.0 | 2.8 | 25.2 | 0.24 % |
| time means 1 - 60 s | 0.0 | 3.6 - 4.0 | 31 - 32 | 0.19 % |
| volume means 1 - 60 s | 0.0 | 3.5 - 3.6 | 30 - 31 | 0.19 % |

- Even where Alpha traded within 1 s of the stamp: within 0.1 % in 41 of 100, median 0.13 %.
- A hand probe on live answers (25.12, a few coins, not a reading): the part is not the order book's mid either, not the 1-minute candle's close, not the token list's on-chain price; ARC's part sat 4.9 % from its last USDT candle. **What the part is: not found.**
- Weights of those days against today's (mean Alpha part): 0.335 / 0.325 / 0.318 then, ~ 0.325 today; |difference| p50 0.022 / 0.025 / 0.000, p90 0.13 / 0.21 / 0.07. The part existed for 77 / 79 / 80 of 81 coins.

Control (verifier): last trade at the stamp less 1 s, our futures 94 593 rows, equal 90 of 100. Tried beside: a multiplier (0.995 - 1.018 by coin), a factor common to the minute (-0.05 %), BNB, means of 2 - 60 minutes, the other parts of the row: none nearer than 0.09 % at the median.

## 4. Our own forecast with it (`alpha/mark-see.txt`, `mark-open.txt`; open half only)
As `mark-spot`: the next row = the row before times (1 + sum of weight x move of each heard source since that row's moment), the rest standing still; skill = 1 - errors / moves; heard = a trade in the last 10 s. Bands by coin-days and 3-day blocks, the wider.

| index row, rows 0.3 % +, 950 ms | without Alpha | with | difference |
|---|---|---|---|
| spot sum (primary) | 0.259 | 0.261 | + 0.0015 [- 0.027; + 0.039] |
| our futures alone | 0.221 | 0.277 | + 0.056 [+ 0.030; + 0.079] |
| spot and futures | 0.314 | 0.248 | - 0.066 [- 0.083; - 0.049] |
| **best size:** spot sum | 0.272 | 0.273 | + 0.0006 [- 0.012; + 0.016] |
| best size: futures | 0.290 | 0.278 | - 0.012 [- 0.033; + 0.011] |
| best size: spot and futures | 0.318 | 0.314 | - 0.004 [- 0.011; + 0.003] |

- Only rows where Alpha traded in the last 5 s (57 832): + 0.0017 [- 0.030; + 0.042]. Alpha at any age: + 0.004.
- Ages 500 / 0, spot sum: full size - 0.014 / - 0.038 (not decidable); best size + 0.002 / + 0.009 (not decidable).
- The mark's row instead of the index's (beside): spot sum - 0.0035 [- 0.034; + 0.042], best size - 0.001; futures at best size **- 0.026 [- 0.044; - 0.006]** and spot and futures - 0.010 [- 0.017; - 0.003]: worse with Alpha there.
- **For a later look, post hoc, not a word:** of 24 spot-sum cells at best size 6 are above 0 on both bands, all at age 0 (our clock with no delay): + 0.013 .. + 0.023. None at 500 or 950.
- Right way of 100 (index, spot sum): 73.0 -> 76.5: more rows get an answer, the errors do not fall.

Alpha was read by the other venues' moment (stamp - 1 750); with a moment of its own, 0 ... 2 500 ms, best size -0.006 ... + 0.006, every band over zero (verifier).

## 5. Who turns first (`alpha/turn.txt`; open half, the 1 088 blows with Alpha on tape)
Way of a source from its last price before the blow's first print, in shares of the futures' way at the first print 5 % away (T). Cells: nobody traded since the blow began, of 100 / median share of those that traded / traded and under 1/3, of 100.

| after T | futures | Alpha | Bybit spot (64) | Gate (525) | KuCoin (670) | Bitget (666) | OKX (93) |
|---|---|---|---|---|---|---|---|
| 0 | 0 / 1.02 / 4 | 59 / 0.47 / 29 | 19 / 0.43 / 31 | 19 / 0.35 / 48 | 19 / 0.39 / 42 | 15 / 0.35 / 47 | 4 / 0.39 / 45 |
| 100 ms | 0 / 0.98 / 1 | 44 / 0.43 / 40 | 2 / 0.51 / 18 | 2 / 0.60 / 16 | 1 / 0.59 / 15 | 2 / 0.51 / 21 | 2 / 0.46 / 31 |
| 250 ms | 0 / 0.96 / 2 | 14 / 0.58 / 25 | 0 / 0.54 / 16 | 1 / 0.61 / 17 | 1 / 0.62 / 14 | 1 / 0.58 / 15 | 0 / 0.46 / 28 |
| 1 s | 0 / 0.95 / 3 | 6 / 0.73 / 15 | 0 / 0.57 / 16 | 0 / 0.61 / 19 | 1 / 0.68 / 13 | 1 / 0.63 / 17 | 0 / 0.59 / 22 |
| 10 s | 0 / 0.88 / 11 | 2 / 0.72 / 20 | 0 / 0.51 / 34 | 0 / 0.62 / 24 | 0 / 0.67 / 23 | 0 / 0.62 / 27 | 0 / 0.56 / 38 |

The venues' clocks are their own: differences under ~ 100 ms say nothing about who was first.

## 6. Counts for the next page (`alpha/lots.txt`; open half, no $ joined)
«Fresh» = an Alpha trade in the 5 s before the send; way = futures and Alpha over the 60 s before the send.

| book | lots | on coins with a part | fresh | fresh, futures' way 1 % + | of them Alpha under 1/3 | Alpha 2/3 + | coin-days of «under 1/3» |
|---|---|---|---|---|---|---|---|
| live strategy (cell 3404, grid 0) | 241 | 214 | 186 | 180 | **55** | 86 | 34 |
| against the wave (stop 1 push, O1) | 1 620 | 1 188 | 1 154 | 1 125 | **66** | 928 | 13 |

«Alpha under 1/3» holds the 0.2 s delay: a lot sent within it of the turn reads «not printed yet» as «stood still». Not counted how many of the 55 and 66; count them with the way read at the send and Alpha's stamps moved 200 ms before any page is built on this cell.

## 7. Attack
- **A false yes:** the full-size measure rewards a larger answer (+ 0.056 beside futures vanishes at best size); «right way of 100» rises by answering more rows.
- **A false no:** the index reads something that is not these trades, so a tape of trades cannot reproduce the part; the 10 s silence rule (any age: the same); 1 818 rows have Alpha as the only spot; the band has 14 blocks; USDC pairs unconverted.
- **A thin tape read as «stood still»:** kept apart as its own column; in step 4 silence = stands still, as for every venue.
- **Arbitrage after our own futures:** Alpha is silent at T in 59 of 100 and adds nothing beyond futures: it looks like a follower (a guess, not proven).
- **Today's weights:** 10 % of coins differ by 0.13 - 0.21 in October - November; step 4 uses today's.
- **Not checked:** order books of Alpha (no history), the part's formula, when a trade reaches us, the closed half, days after 18.12, MEXC.

## Deviations
Every 2nd minute of the free days, not every one. Full free days and the hours of lots fetched beside the plan's coin-hours. The best-size rows are post hoc. Live probes were by hand (python), nothing rests on them but «not found». Slow: `came` 268 s and `lots` 440 s open a tick tape per blow and per lot on one thread.

## Reproduce
`alpha-look mark-spot --work /data/tk1127/alpha/work --stage alpha-fetch | alpha-tardis | alpha-came | alpha-index | alpha-see | alpha-open | alpha-turn | alpha-lots` (`looks/src/markspot/alpha/`); `alpha-fetch --only <coins>` re-reads some. Tapes `/dev/shm/tk1125-spot-tape/binance_alpha{,_raw}` (303 MB, lost on a restart); the free days `work/tardis-*.zst` (4.6 MB).
