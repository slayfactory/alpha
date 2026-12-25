# TK-1127 verifier: is the index's Alpha part the token's pool (H-565), `t3/tk1127-chain-pools` @ 7af858656 - RETURN

25.12.2026. Owner words: «оч сильно изучи марк. поверхностные выводы ложно положителные ложноотрицательные не нужны. нужно прям исследование» · «марк прайс же зависит от спота, даже если спота нет на бинансе. как это вообще работает?»

**RETURN: texts only, no run.** The word «no» stands: every number checked reproduces. But the note stops at the word and leaves out what lies under it, and one landed sentence of mine is wrong too:
- for CLO and ON the part is **made around** the pool: a level that creeps, and within an hour 0.020 / 0.028 % left;
- on the days Alpha itself is busy the part sits **by Alpha's own trades** (CT, 1 November: 0.006 %, the nearest other venue 0.048 %). Both together look like Alpha's own quote (a guess, § 3).

**CI** of 7af858656: GC and Quality success. **`kb.py check`**: 0 errors. **Merge** with master 6540472ee: clean.

**How.** Own Rust reader (`kb/task/TK-1127/chain-pools-verify/cpv.rs`, no crate of the project; outputs beside it), the stored events, rows and tapes, no fetch. 2 160 rows a coin (six repeated stamps of 1 December taken out; the note has 2 166). Measured unless marked. Sections 2 - 3 are post hoc.

Scope vs owner words: «ложноотрицательные не нужны»: the «no» was attacked first and turned out half of the answer; «как это вообще работает»: one step nearer, not finished. No money of any lot read.
Speed first: six passes of 5 - 30 s on 3 threads. No second fetch, no engine run.

## 1. The six questions

| # | asked | answer |
|---|---|---|
| 1 | is the swap read right | **yes.** 167 120 events; the price lies inside the event's own tick in all 158 805 v3 / Infinity ones; block time never goes back; token order by address right for all nine pools |
| 1 | a fee, a tax | CLO, ON: no (fee 0.007 / 0.01 %; price paid instead of price after: 0.085 -> 0.086, 0.091 -> 0.090). **哈基米: yes, in part**, fee 0.25 %: the part stands + 0.08 % after a buy and - 0.20 % after a sale; against the price **paid** the median falls 0.181 -> 0.124 (0.115 with BNB as it stood at the swap), within 0.1 % 27 -> 42 - 44 of 100. The note tried the price paid for CLO and ON only |
| 1 | the USDT rate | no: by USDCUSDT it goes - 0.02 ... + 0.02 / - 0.05 / - 0.06 ... - 0.04 % on the three days and hardly moves inside a day; the hourly levels move by 0.05 - 0.5 % inside a day |
| 1 | a factor free for every minute, common to the coins | no, the rest does not fall: 0.181 -> 0.182, 0.085 -> 0.098, 0.091 -> 0.137 % |
| 1 | an older price of the pool | no: equal to ANY price of the last 60 s / 10 min / hour in 0.1 - 10 of 100, the same as with the prices of an hour earlier; Q's control 98 - 100 |
| 1 | longer means | no: 2 / 5 / 15 / 60 minutes only worse |
| 2 | controls: same code, same lag | same code; Q at L 2 s: 95.3 exact, SIREN 75.0. SIREN's L 2 s goes with **BNB at 0 s** (the note does not say so; with BNB at 2 s: 27.5). Q has 1 October alone because its index names the pool on that day only: not a choice. Both controls are PancakeSwap v3: Infinity and v2 had none (the tick check above closes Infinity; v2 is two reserves) |
| 3 | a blend, fitted on one day, read on the others | **nothing at 0.02 %**: 哈基米 0.113 - 0.162, CLO 0.039 - 0.060, ON 0.120 - 0.203; equal 0.0 - 0.1 of 100. On its own day it does get there (CLO 0.016 / 0.012 / 0.034, ON 0.021 / 0.016 / 0.043): the weights do not carry over. On 1 November ON's fit puts 0.87 on **Alpha's own trades** (§ 3) |
| 4 | one row set | **no**: MEXC on 1 439 of 2 166 rows for 哈基米. One set below. The mark is a **circle**, not said: 0.50 - 0.74 of it is this very part |
| 5 | «silent pool, a lead» | too weak for CLO, see § 2 |
| 6 | gates | requests as told: 315, a refusal ends the script, 529 waited out (212 times, not said), each refused node left for another provider, not for another door of the same one; no key, no name sent; the word was committed 1.5 min before the first candle came. Card and `alpha-tape.md` not touched: texts 9, 10 |

**One row set** (all sources present, median %):

| coin | rows | pool | Alpha's trades | futures | Gate | MEXC | the mark | the mark, this part taken out |
|---|---|---|---|---|---|---|---|---|
| 哈基米 (1 Oct, 1 Nov) | 1 438 | 0.190 | 0.158 | 0.162 | 0.179 | 0.401 | 0.131 | 0.436 |
| CLO | 2 158 | **0.085** | 0.202 | 0.275 | - | 0.165 | 0.256 | 0.638 |
| ON | 2 158 | **0.091** | 0.118 | 0.349 | 0.163 | 0.191 | 0.323 | 0.648 |

## 2. What lies under the «no»: CLO and ON are made around the pool

- **The rest is mostly a level that creeps.** Against the last price paid in the pool (5 s back), with the hour's own median taken off: CLO **0.020 %**, ON **0.028 %** (0.004 - 0.018 % through 1 October); 哈基米 0.090. Taken off by the day (price after the swap): 0.034, 0.044, 0.158.
- **The two-minute steps go together:** correlation 0.88 (CLO) and 0.96 (ON), slope 0.88 and 0.93; 哈基米 0.41, SIREN 0.05.
- **A silent pool stops the part.** With no swap in the step itself: CLO moved in **10 of 150** steps (110 separate silences, 95 of 100: 4 - 16), our futures' part in 129; ON in 1 of 33 (30 silences, 0 - 17), futures 19. The note's «1 of 40» asks for two more silent minutes and throws most steps away.
- It is not each swap that is copied: of CLO's 237 steps in which the part stood still, 94 had a swap.
- 哈基米 moves in 31 of 100 silent steps (840), SIREN in 69 (1 918): there it is not so.

## 3. When Alpha is busy the part is by Alpha's own trades

**1 November, ON:** Alpha made $84 M in 236 280 trades, «the dominant pool» $8.3 M. The part stood 0.15 % **above** that pool (below it on the two other days) and **0.010 %** from Alpha's last trade. That is why November is «the worst day» with the most swaps: the price was not made in that pool.

| busiest coin-days | Alpha trades | part to Alpha's last trade, % | nearest other venue, day's level off, % | part between the lowest and highest Alpha trade of 3 s, of 100 (window moved by 20 s / 60 s) |
|---|---|---|---|---|
| CT 1 Nov | 493 773 | **0.006** | 0.048 | **83** (16 / 11) |
| ON 1 Nov | 236 280 | 0.010 | 0.091 | 55 (22 / 10) |
| RIVER 1 Dec | 343 730 | 0.037 | 0.174 | 55 (23 / 9) |
| PIEVERSE 1 Oct | 64 765 | 0.018 | 0.058 | 19 (14 / 8) |
| CT 1 Dec | 29 054 | 0.018 | 0.056 | 14 (16 / 8) |

Not on every busy day: CT 1 October 0.062, PIEVERSE 1 December 0.063, EVAA 0.089, FIGHT 0.161. Over all coins the part is 0.076 % from a trade of the last second and 0.588 % from one over an hour old (futures 0.25 and 0.36 on the same rows).

**So my sentence in `alpha-tape.md` («it is a live price of another market») goes too far.** «Equal in 0.0 of 100» and «moves without a trade» stand; «another market» does not follow. A quote does all of it: it moves without trades, brackets them when they are many, and is set around the pool where the pool is the market (CLO, ON). **Guess: the part is Alpha's own quote (the middle of its book or near it).** Against it: the hand probe in `alpha-tape.md` («not the order book's mid either», a few coins, not a reading), and the middle of the last two sides is no nearer than the last trade (CT 0.0062 against 0.0058).

## 4. Texts to paste

1. «Result», after the word: "**Under the «no»:** for CLO and ON the part is made around the pool. Against the last price paid there, with the hour's own median taken off, 0.020 / 0.028 % is left; two-minute steps go together (0.88 / 0.96); with the pool silent in the step the part moved in 10 of 150 (CLO; futures 129) and 1 of 33 (ON; futures 19). Post hoc, verifier: `docs/research/reviews/tk1127-verifier-2026-12-25-chain-pools.md`."
2. «Day by day», add; and in «Attack» replace «A thin day» by the same: "1 November, ON: Alpha itself made $84 M against this pool's $8.3 M; the part stood 0.15 % above the pool and 0.010 % from Alpha's last trade. The pool is dominant by the list of 25.12, not by that day."
3. New point beside the word: "**On Alpha's busiest days the part sits by its own trades:** CT 1 Nov 0.006 % (nearest other venue 0.048), ON 0.010, PIEVERSE 1 Oct 0.018, CT 1 Dec 0.018; not on all (CT 1 Oct 0.062). It moves without trades too: a quote of Alpha's own is the first candidate (guess)."
4. «Against what else we hold»: put in the table of § 1 (one row set) and under it: "The mark is a circle: 0.50 - 0.74 of it is this part; with the part taken out it is 0.44 - 0.65 % away. ON's 0.118 for Alpha's trades hides 0.010 on 1 November." Drop «哈基米 the mark 0.15» from the line after it.
5. «A silent pool» -> the counts of § 2, second half: "哈基米 31 of 100 (840 steps), SIREN 69 (1 918). Strong for CLO, thin for ON, not so for the other two."
6. «Post hoc, the price each swap executed at», add: "哈基米 (from the pair's reserves, fee 0.25 %): median 0.181 -> 0.124, with BNB as of the swap 0.115; the part is + 0.08 % after a buy, - 0.20 % after a sale." Take «BNB turned into USD at the swap's own moment» out of «Not tried».
7. «Attack», add: "A blend (pool, its 2-minute mean and its price 2 minutes ago, Alpha's trades, futures, the other parts; fitted on one day, read on the others): 哈基米 0.113 - 0.162, CLO 0.039 - 0.060, ON 0.120 - 0.203 %, equal at most 0.1 of 100. A factor free for every minute and the USDT rate: the rest does not fall."
8. Control table: "SIREN: L 2 s for the swap, 0 s for BNB (with BNB at 2 s 27.5)"; "no control for Infinity and v2; Infinity's price lies in the event's own tick in 17 919 of 17 919". Coins table: "weights of 25.12; on the rows 0.70 - 0.74 / 0.60 / 0.50".
9. `alpha-tape.md`, third point, the last clause «it is a live price of another market» -> "it is not made of trades alone. On Alpha's busiest days it does sit by them (CT 1 Nov 0.006 %, `chain-pools.md`): a quote of Alpha's own is the first candidate (guess)."
10. Card, item 1, the last sentence -> "What the part is: not the pool's price (H-565, `kb/task/TK-1127/chain-pools.md`: equal 0.0 - 0.1 of 100 on three coins), but made around it on CLO and ON, and by Alpha's own trades on its busiest days. Next: Alpha's book and the index's parts read live in the same second." H-565 in the bank: the same words in place of «unverified».

**The one sentence for the owner:** «Доля Binance Alpha в индексе - это не цена пула на блокчейне: совпало 0 из 100. Но у двух монет из трёх она ходит вслед за пулом с медленным сдвигом (остаток 0,02 - 0,03 %), а в дни, когда на Alpha много торгуют, стоит вплотную к её же сделкам (до 0,006 %). Похоже на собственную котировку Alpha - это догадка, проверяется живой записью.»

## Development

- What works: the pool's last price paid with a creeping level gives CLO's and ON's part to 0.02 - 0.03 %; the bar of «near» was 0.05. For a **move** of the index the level falls out, so the pool's swaps may stand in for the part on such coins. Count the forecast on them (written before any number).
- Alpha's trades added nothing over all coins (H-558); on its busy coin-hours alone they are the part to 0.01 - 0.02 %. Not counted there; the same forecast on those hours, registered first.
- One live reading of ten minutes: Alpha's best bid and ask and the index's parts, same second, three coins. It decides the guess.

## Not checked

- The rough check's candles, the 2nd and 3rd pools beyond their use in the common search, «35 coins' indices name such a part today», the swaps of ON's other pools on 1 November (not downloaded).
- Whether the creeping level is the maker's skew, a fee of the route or something else.
- The hour's median is taken from the same hour: 0.020 / 0.028 describes, it does not foretell.
