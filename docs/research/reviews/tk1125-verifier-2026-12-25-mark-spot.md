# TK-1125 verifier: the spot venues behind the index (F3), `t3/tk1125-mark-spot` @ 35073fcb1 - RETURN

25.12.2026. Owner words: «а спот? давай развивать тему в сторону спотов если речь про марк прайс значит механика на спотах» · «только наверно надо выфснить ведущий спот более ликвидный. или агрегат. хз» · «поверхностные выводы ложно положителные ложноотрицательные не нужны».

**How.** A reader of my own (`/data/tk1125/vq-ms/main.rs`, output `out.txt`, 2 cores, about a minute), over the executor's tapes, sources and hours; the tick store read by my own loader; five rows from the raw files (`hand.py`). Nothing of the futures after a row's stamp was read. Bands: 1 000 draws of coin-days (cd) and of blocks of 3 days (bl); the coin counts by 500 draws of blocks and 1 000 of coins.

**It reproduces.** 229 667 rows of 0.3 % and more (his 229 664), spot sum at 950 ms 0.271 on 223 268 rows (0.271 on 223 265), 212 123 forecasts of 0.3 % and more (212 118), the cap 1 534 of 1 622, 163 of 191 coins; 619 of 622 venue cells within 0.002 (the three are SQDUSDT, one source more in mine).

## Verdict on the four sentences

| sentence | verdict |
|---|---|
| 1. The aggregate leads, 163 of 191 | **stands, smaller**: 85 % as counted, 71 % when each answer has its own best size |
| 2. The larger-turnover venue is best in 94 of 189, chance 65 | **wrong, a fault of the code: 129 of 188, chance 71** (trades to the row's own moment; the delta below has the count to quote) |
| 3. A row carries prices 1 - 2 s old | **stands**, no clock error can make it |
| 4. Way right 75 of 100 | true only of rows that moved; **known beforehand: 63 of 100 (index), 71 (mark); no size reaches the cap's 95** |
| the note's «Beats our futures» | **wrong way round**: at equal size our futures beat the spot sum |

## 1. The aggregate
- Same rows for the sum and every venue: yes. Our futures are not in this sum. The sum of this table is divided by the covered weight, so «the rest stands still» does not shrink it. The hindsight speaks for the single venue, as thought.
- But a mean of several venues is a smaller, calmer answer than one venue, and the error in % rewards a smaller answer. So each answer was given a factor (0 - 1.5, the best one afterwards, coin by coin):

| the answers' size | sum better in | mean skill, sum / best single | difference, blocks |
|---|---|---|---|
| as they are (the executor's) | 163 of 191, 85 % [coins 80; 91] | 0.221 / 0.189 | + 0.032 [+ 0.010; + 0.032] |
| both x the covered weight | 137 of 191, 72 % [66; 79] | 0.256 / 0.242 | + 0.014 [- 0.001; + 0.013] |
| each at its own best factor | 135 of 191, 71 % [64; 77] | 0.271 / 0.265 | + 0.006 [- 0.008; + 0.005] |
| **venue chosen on the coin's other days** | **125 of 137, 91 %** | 0.199 / 0.138 | |

- Draws of blocks favour the venue picked afterwards, so their bands lie low: 163 / 191 has [74; 84] by blocks, the count itself outside. The coins' band is the one to quote.
- Pooled over rows of 0.3 %, 950 ms, every answer at its best factor: the spot sum over the single venue + 0.022 [+ 0.019; + 0.025] (Binance spot), + 0.038 Gate, + 0.044 KuCoin, + 0.049 Bitget, + 0.050 OKX, + 0.056 Bybit; every band off zero.
- **Reading:** take the sum. Against a venue one can name beforehand it wins almost always; against the best one named afterwards the gain is small.

## 2. The more liquid venue
- `leaders.rs`: a coin may have two tapes of one venue (Binance spot in USDT and a cross pair): 46 of the 191 coins. Both get the turnover of the first (`list.iter().find(venue)`), `max_by` then takes the last of two equals, the cross pair, and a hit on the main pair is counted as a miss. His own `leaders-coins.tsv`, where names are compared, gives 132 of 191.
- By the name of the venue: **129 of 188 (69 %), chance 71 +- 6 (38 %)**; on the 142 coins with one tape a venue 92, chance 52 +- 6. Its mean skill is **0.17**, not 0.12 (sum 0.22, best 0.19).
- 1 / venues, summed, is the right chance once venues are counted by name (71, not 65).
- «Binance spot is best in 86 of the 157 coins that have it»: 157 counts the cross pairs too. It is on **111** coins: **86 of 111, 77 %**. (One tape a venue: 48 of 65.)
- Turnover or Binance? Where Binance spot is there, another venue is larger in 2 coins only, so the two cannot be told apart. Without Binance spot the larger turnover is best in 44 of 78, chance 32: turnover says something of its own.
- **Answer to the owner's question:** the more liquid venue is the best single one in two coins of three (Binance spot in 77 % of its coins); the aggregate is still better than it in 126 of 135.

## 3. The age of the prices
- The whole index on tape, rows of 0.3 %, skill by L: 0.15 at 1 000, 0.27 at 1 500, **0.30 at 1 800**, 0.28 at 2 000, 0.08 at 3 000 ms. The best L over draws of the blocks: 1 600 - 1 800.
- Rows of 1 % and more after a row under 0.2 %, when a tape had gone half of the move: the crowd at 1 750 - 2 000 ms before the stamp for our futures, Bybit, Bitget, Gate, KuCoin and OKX, flat from 1 750 back for Binance spot. Later than 500 ms before the stamp: 1.8 % for our futures, 0.6 - 4.3 % for the venues. A row takes in a second, so half of the move is seen about half a second before the row's own moment: 1.25 - 1.5 s.
- **Clock:** our futures' prints carry the stamp's own clock and stand where the six venues stand. And one clock for all, the vendor's recorder: in the drawn rows the prints reached it 117 - 138 ms after the trade, the mark rows 183 - 230 ms after the stamp. When a row came, the recorder already had futures prints of 7 - 47 ms before its stamp. A clock error of a second is not possible.
- The moment is not one number: in the drawn rows AINUSDT's holds prices younger than 1 750 ms, `龙虾USDT`'s (25.11) had not taken in a jump of 5.7 % that stood 1 750 ms before.

## 4. What is known beforehand

| the spot sum said, 950 ms before | forecasts | index that way | index 0.3 % + that way | **mark that way** | mark 0.3 % + that way |
|---|---|---|---|---|---|
| 0.3 % and more | 212 123 | 63 | 33 | **71** | 35 |
| 0.5 % and more | 84 106 | 65 | 45 | **74** | 48 |
| 1 % and more | 19 957 | 68 | 56 | **78** | 62 |
| 2 % and more | 3 945 | 70 | 62 | **82** | 71 |
| 3 % and more | 1 290 | 71 | 65 | **84** | 75 |
| the cap's catch-up | 1 622 | | | **95** [93; 97] | |

- **No size of the forecast tells as well as the cap.** 3 - 5 %: mark's way 84 [81; 87]. Best corner found: 5 % and more with futures and spot one way, 89 [84; 95] on 183 rows. With our futures added, at 500 ms, or by the level against the last row instead of the move: not better (81 - 86 from 2 % on; 60 - 77 by the level).
- It says about twice what comes: said 1.33, came 0.64; said 3.69, came 1.71. Halve it.
- All of this in hours of blows of 5 %, chosen afterwards. Other hours were not read; there it can only be worse (a guess).

## 5. Bands for the headline numbers
- 0.27 (spot sum, 950 ms, 0.3 % +): cd [0.254; 0.288], bl [0.240; 0.299]. All tapes 0.30: [0.285; 0.320], [0.269; 0.332].
- All rows, - 0.21: [- 0.234; - 0.190]; at a fifth of its size + 0.017, that is nothing.
- 163 / 191: 85 % [80; 91] by coins.

## 6. Size, not form
- «Renormed 0.11, median 0.10, far worse than the rest stands still»: that is the size of the answer. The renormed sum at half its size has **0.293**, better than 0.271. The same for «each venue alone»: at half size Binance spot 0.34, Gate 0.31, OKX 0.30, Bybit 0.27, KuCoin 0.25, Bitget 0.24. (Binance spot's 0.16 / 72 on 85 327 rows holds the cross pairs; the main pair alone 0.20 / 75 on 59 142.)
- **Futures against spot**, same 111 685 rows (89 coins with our futures in the index), each at its best factor: futures alone 0.304, spot sum 0.267 (renormed 0.284): the spot is behind by 0.037 [0.026; 0.047], renormed 0.020 [0.007; 0.032]. Way 78 against 72. Both together 0.315: + 0.011 [+ 0.005; + 0.019] over the futures alone. The note compares a futures answer of full size with a spot answer already shrunk.

## 7. Five rows by hand (drawn by a hash of coin and stamp among rows of 0.5 % and more with half the index on tape)
From the vendor's hour files, Gate's and KuCoin's archives:

| coin, stamp | index | spot sum by hand / by the reader |
|---|---|---|
| VELVETUSDT 1795786773001 | + 1.109 | + 1.328 / + 1.328 |
| `龙虾USDT` 1795624733000 | + 0.942 | + 2.848 / + 2.848 |
| AINUSDT 1791066574000 | + 0.809 | + 0.480 / + 0.480 |
| EVAAUSDT 1796390848000 | + 0.844 | 0.000 / 0.000 (Bitget stood still, the index 15 % off the futures) |
| `龙虾USDT` 1796425883005 | - 0.888 | - 0.470 / - 0.470 |

Every price of every venue at the three moments is equal.

## To do before landing
1. **`leaders.rs`**: compare the best and the larger-turnover venue by name (or merge a venue's tapes, or drop the cross pair), count `on` once a coin, chance by distinct venues. Then read again (the 250 / 500 ms and the 1 250 tables carry the same fault; I did not count those).
2. **CI is red on the head:** GC `very complex type` at `read.rs:961, 962`; Quality float comparisons at `fetch.rs:83`, `read.rs:448, 489`; the lint budget 198 against 8.
3. **Merge master:** conflict in `looks/src/main.rs`.
4. Texts of `mark-spot.md`:
   - Result, «Beats our futures» → "**Our futures tell more than the spot sum** where they are in the index (89 coins, same rows, each answer at its best size): 0.30 against 0.27 - 0.28, way 78 against 72. Both together 0.32."
   - Result, «Who leads» → "**Who leads: the aggregate.** It beats the best single venue, chosen with hindsight, in 163 of 191 coins (85 % [80; 91]); 135 of 191 when each answer is given its own best size; a venue chosen on the coin's other days in 125 of 137. The venue of the larger turnover is the best single one in **129 of 188** (chance 71). Binance spot is the best in **86 of the 111** coins that have it."
   - Result, «The next row is told partly» add → "Bands: 0.27 [0.24; 0.30]. Known beforehand: of forecasts of 0.3 % the index goes that way in 63 of 100, the mark in 71; of 1 %, 68 and 78; of 3 %, 71 and 84. The cap's catch-up: 95. The forecast says twice what comes."
   - § 3, «Forms of the sum» → "the renormed sum is too large, not worse: at half its size 0.29."
   - § 3, «Each venue alone», Binance spot → "0.20 / 75 (main pair)"; add "at full size; at half size 0.24 - 0.34".
   - § 4, table: Binance spot on 111 coins, larger-turnover skill 0.17; last line → "a more liquid venue is best in two coins of three; take the aggregate."

## What was not checked
- Quotes in place of trades; the weights of the days counted; the plan and the fetch beyond the five rows; the `rebuild` numbers beyond L; the pages of § 5 (places of the venues).
- The factor of an answer is chosen afterwards on the same rows, for both sides alike.
- srv `/` had 8.6 - 11 GB free while I worked, under the 15 GB agreed: not mine (1.3 MB), somebody should look.
- The build hook of the owner's PC (`alpha_one_build.py`, line 77) refuses builds by ssh too: its exemption holds two backspace bytes where `\b` was meant. The reader was built on Sofia by a script; the hook was not touched.

---

# Delta @ dd32ea35a (25.12.2026) - LAND

**1. The leader count: both are right, the executor's set is the better one.** All leader numbers of the record above (129 of 188, 86 of 111, 163 of 191) were read with trades **to the row's own moment**, stamp - 1 750, as his first table was. I did not say so: my omission. My reader, run again at both horizons:

| | row's moment (stamp - 1 750) | **950 ms before the stamp** |
|---|---|---|
| larger turnover is the best, my first set | 129 of 188 | 119 of 188 |
| the same, coins of two and more venues by name | 123 of 182 | 113 of 182 |
| the executor (SQDUSDT added, a hit) | 124 of 183, chance 66 | **114 of 183, chance 66** |
| Binance spot the best where it is, first set / his | 86 of 111 / 80 of 105 | 76 of 111 / **70 of 105** |
| the sum beats the best single, first set / his | 163 of 191 / 157 of 185 | 167 of 191 / **162 of 185** (mine 161: SQDUSDT) |

- **Six coins differ**: ACE, AT, EDEN, GUN, THE, TST have only the two Binance tapes, one venue. There «the larger is the best» cannot fail: six free hits in my 129. He is right to drop them.
- **SQDUSDT**: his reader drops its KuCoin tape without a word (`read.rs:479`, heard at fewer than three rows of the unit check), mine keeps it. One coin, no sentence hangs on it.
- Every other cell of his new `leaders-coins.tsv` equals mine within 0.002 at both horizons (1 618 of 1 626, all eight are SQDUSDT: seven cells and its row count).
- **The sentence for the owner:** «0.95 s before the row the more liquid spot is the best single one in 114 of 183 coins (chance 66); the sum of the spots beats even the best single one in 162 of 185.» At the row's own moment, 1.75 s before the stamp: 124 of 183 and 157 of 185. The 129 of 188 he was told is of that moment and holds six coins that have no second venue: the direction stands, 69 % becomes 62 %.

**2. `leaders.rs`:** hits by the venue's name, `on` once a coin, chance by distinct venues, coins of one venue out, a cross pair has no turnover of its own. The test holds a coin with two tapes, the hit on either, and a venue without a turnover. Right.

**3. Texts:** all as asked, or changed with the reason given (his set, both horizons). Left over:
- § 4, «Against the verifier's own count»: "SQDUSDT (one venue more in this reader, a hit)" → "SQDUSDT (one venue fewer in this reader: its KuCoin tape is heard at under three rows of the unit check; a hit)".
- § 4, last line → "a more liquid venue is best in 62 of 100 coins at 950 ms (68 at the row's moment); take the aggregate."
- The card has no line on F3, and `mark-study.md` § 5 still says «F3 | being counted». Card: "35. **25.12.** **The spot venues behind the index** (F3, `kb/task/TK-1125/mark-spot.md`): a row carries prices 1 - 2 s old; the sum leads (162 of 185 coins at 950 ms), the larger-turnover venue is the best single one in 114 of 183 (chance 66); forecasts of 1 % go the mark's way in 78 of 100, the cap in 95." § 5: "counted, blind".

**4. Code and CI.** GC and Quality are green on dd32ea35a, read, not rerun. No computing line changed by the lints (float comparisons by bits, two type names); the tables of the rebuild, the clock and the cap are the old ones byte for byte after the new read, the 969 committed lines of `foretell.tsv` all stand in it, the leader tables equal the files on srv. The module's allow has a reason; **two `#[allow(clippy::too_many_arguments)]` have none** (`Lead::row`, `pass2`), the only ones in `looks/`: add `, reason = "one call, every argument another table"`. Master 15a81024b is merged, the only change outside the look is `Cargo.lock` and this record. `kb.py check`: 0 errors.

**5. `hand.md`** against the raw files: NIGHTUSDT and 1000SATSUSDT, every price at the three moments and every weighted sum equal; BANUSDT the same for Gate and Bybit (KuCoin silent, he leaves it out). The column «its last trade, ms before» is the age of the last kept price, not of the last trade (36 against 18 ms, 255 against 243): nothing hangs on it.
