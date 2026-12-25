# TK-1127 critic: the reading of H-578 (PS-1574), before it reaches the owner, 25.12.2026

**Verdict: FIX, 7 texts. The word «the pair pays» stands. Fill size, queue, a late order, ADL, the bound and the settlement price only scale it. Two things take the word away: closing limits that cannot be moved after the ban (+ 1 111 $ becomes + 124 $), and an entry at the worst print of a whole minute (+ 474 $; entering hours ahead avoids it). The page names neither, gives the wrong side as the earner, and sells «4.7 % a month» that nobody can collect as such.**

Read: `settle-pair-result.md`, `settle-pair/past-read/`, the page, the first critic record, `looks/src/settle/` @ cdae71f7a9fd53b11762789984590eada1112ea9. Own counts: `kb/task/TK-1127/settle-pair-reading-critic/` - `tables.py` / `tables.txt` (committed tables only), `sens.rs` / `sens.txt` (own code over the files of the one read still on srv; its base gives + 1 111.4, 22 of 48, + 11.45). These rows are sensitivity after the read, not new variants to pick from.

Scope vs owner words: «искать взлом рынка в другом месте, либо в этом со стопом» - this trade has **no stop**; «огромный винрейт типа 90%+» - 26 of 84 contracts, 22 of 48 half hours; «минимум 5 прибыль» - all pluses 1 341 $ against all minuses 229 $. One trade, one read: minimal.
Speed first: the sensitivity pass took 10 - 15 s on srv (4 threads, files already in RAM); the tables under 1 s.
Drop basis: 7 conditions (the page's), 2 checked as detectors, 1 only label (not enterable, printed apart), 4 reject; on the past they removed 1 contract (SNT, no files). The reading adds none.
False positive: the last quarter (from 1.10.2025) holds 36 % of the sum, the best month (02.2025, AMB) 22 %, the ten best contracts 78 %; the 15 best of 48 half hours have to go before the sum is zero. Cell: true+ on paper, open on whether the order can be placed.
False negative: x 2 % has 38 of 48 half hours and 61 of 84 contracts above zero for 158 $ less (- 14 %), worst contract - 101 against - 78; three equal parts at 5 / 8 / 12 % have 29 of 48 and 42 of 84 for 64 $ less (- 6 %).

## 1. Can the trade be done
Base + 1 111, mean - t × error + 11.45. «Turns» = the word is lost.

| assumed fact | count | scales or turns | cheapest probe |
|---|---|---|---|
| **a closing limit may be placed and moved after the ban** | set once at T - 30, never moved: **+ 124 (- 8.78)**; every 10 min + 404 (- 5.80); every 5 min + 770 (+ 3.98) | **turns** | record the public book of the next closing: new asks after the ban = closing orders are taken; then one pair of the smallest size |
| both closing orders stand in hedge mode | only the sell limit works: about + 1 065; only the buy limit: about - 99 | the sell limit decides, the buy limit is spare | the same pair, first minute |
| the order is there in time | live 5 s after the minute: the same; 10 s + 1 008; 20 s + 808 (+ 3.82); 40 s + 673 (+ 1.46) | scales | own clock |
| queue | the rule asks a print beyond the limit, so price priority covers it; a tenth of each print + 1 149, 3 % + 1 050 | scales | none needed at 500 $ |
| bound of the day | 1 order touched (LEVER); rejected + 954 (+ 6.27) | scales | the public contract list on the day |
| ADL takes the winning leg, orders are cancelled, the other leg goes by market 5 s later | (model) once the mark ran 10 / 15 / 20 / 30 % off the entry: + 862 / 906 / 969 / 1 021, all above + 10; 10 contracts hit at 10 %, 1 at 20 % | scales; AMB + 245 falls to + 53 | rare: the mark ran 10 % in about 1 of 8 closings. Not counted: the real ADL price in place of the mark |
| leverage of the last day | 22 of 22 stored closing posts keep the right to change leverage and margin «without further announcement» | scales the capital only: at 1× about 5 times more, under 1 % a month | one signed read of the leverage table that morning, no order |
| ban with the post | 4 of 11 seen; those enterable gave 364 of 446 $. Past 0 of 84 | scales the count of bets | the posts themselves |
| **entry price** | 43 of 84 have a late print; they are booked at a mean spread of 0.04 %, the 41 on time at 0.39 %. Worst own-side print of 5 / 15 / 55 s: + 1 009 / 851 / **474 (- 0.95)** | the last row turns (it also holds the minute's own move, so it is a floor) | the public book in the last minute before the ban. Remedy: enter hours ahead, T - 240 gives + 1 138 |
| settlement price | all at the average + 1 282; the two large minuses become BNX - 23 and NEIROETH - 24 | scales, upwards | what the account is booked at |

Together, mild (a tenth of each print, live after 5 s, entry at the worst print of 5 s): **+ 1 033, + 10.21**; with ADL at 20 % + 776 (+ 8.10), at 10 % + 591 (+ 5.73). The word holds.

## 2. Size
- A limit **is** modelled: a fill takes no more than the print's own size. What is not: that we would get the whole of it. That is why 5 000 $ looks linear.
- 36 filled legs; dollars printed beyond the limit over the half hour: smallest 537 (SKATE), 620 (FLM), 2 076 (LEVER), 2 547 (REEF); half are above 50 000. At 500 $ only 5 legs are short of volume at a tenth.

| leg | whole print | a quarter | a tenth | mild case above | word in the mild case |
|---|---|---|---|---|---|
| 500 | 1 111 | 1 106 | 1 149 | 1 033 | + 10.21 |
| 1 000 | 2 223 | 2 294 | 2 250 | 1 974 | + 18.66 |
| 2 000 | 4 425 | 4 578 | 4 061 | 3 482 | + 27.88 |
| 5 000 | 11 487 | 10 154 | **7 381** | 5 526 | + 9.65 |
| 10 000 | 22 497 | 16 109 | 10 858 | 7 606 | **- 40.64, lost** |

(A tenth can give more than the whole: it leaves unfilled some legs that lost, LEVER first.)
- Entry: in the minute before the ban one side printed under 500 $ on 12 of 84, under 5 000 $ on 38.
- **Honest leg: 500 - 1 000 $, 2 000 $ at the most.** 5 000 $ costs half of its printed sum. At 2 000 $ the mild case is about 150 $ a month at the past's pace (model): that is the ceiling to plan with.

## 3. Who pays, and why it stays
- After the ban nobody can open, so nobody new can sell a contract that stands over F: only a holder of a long can. Those who buy there are shorts closing, by market or by bids standing over F (taker buys are 18 % of the dollars beyond AMB's limit, 41 % NEIROETH, 90 % and more on MDT, BSW, SKATE). Why they do not wait for the average: my reasoning (they look at the last price), not counted.
- **What happened at the 22 sells:** in 14 F had fallen 4.5 - 23.5 % below the entry and the contract lagged; in 8 the contract stood over F with F down 2.5 % at the most, or up. Money of these contracts: 593 $ and 383 $; contracts with only a buy filled 194; no fill - 59.
- **It lives on coins that move:** 9 contracts whose index moved 15 % or more in the hour before T: all filled, + 620 (56 %); 47 under 3 %: 6 filled, + 138.
- **The growth is not the fund's rule.** With the 30-min average, before 6.08.2025: 15 half hours, + 29.7 each (alone too few for the word, - 1.28); from it: 18, + 34.2. The jump is between 60- and 30-minute days (+ 3.4 against + 32.1), and there the coins differ too: the median index move of the hour is 0.69 % against 4.98 %. Fills: 2 of 25, then 27 of 59, seen autumn 10 of 11.
- For 2027: the ban on opening is what the trade needs, and it is still there; a ban with the post takes bets away (4 of 11). Closings by half year 19, 15, 17, 33. Whether others crowd in: not counted; the seen autumn (41 $ a contract against 13) shows no crowd.

## 4. «One side carries it» is read wrongly
By leg the short has + 1 099 and the long + 12, but that is the coin's fall cancelling between two legs. By what each order adds:

| part | $ |
|---|---|
| both legs held, no limit (fees, entry) | - 146 |
| **the long's sell limit** | **+ 1 211** |
| the short's buy limit | + 47 |

- The long is there because after the ban it is the only way to sell; the short is there so that the long costs nothing while it waits. Without the short: + 12, fall 299 $.
- **The short alone is another trade:** a bet that the coin falls in its last half hour. Held with no order at all after the ban: + 1 055, + 6.37, 32 of 48 half hours above zero, worst - 119; with the buy limit + 1 099, 33 of 48, worst half hour - 41, worst contract - 85. Ten contracts hold 93 % of it. The entry's worst print of 55 s takes its word too (- 2.47).
- Riskier in kind: it stands bare from the first second, against a coin that can double; the pair is bare only after a fill. In these 84 it was not worse. Correlation of the two by half hour 0.77: not two incomes.
- So the pair's sum is mostly **the contract lagging a falling coin**, less a jump over F.

## 5. The money sentence
«4.7 % a month» is not honest: 1 008 $ is the one half hour with 5 contracts at an assumed 5×, the 47 $ is a mean over months of which 12 of 24 were above zero, and the size cannot grow past a few thousand. Dollars, not per cent.
- 47 $ mixes two worlds: 51 $ in all from the 60-minute days, 1 060 $ from the 13 months since, 82 $ a month. Less the 4 of 11 that cannot be entered: about 52 $ (model). So 47 is a fair number by luck.
- Contracts with a fill: **26 of 29 above zero** (90 %; with 29 cases anything from 73 to 98 %), half hours with a fill 22 of 25. A miss costs 1.07 $ on average. «22 of 48» hides that; «90 %» would hide the 55 misses. Say both.
- Average plus 52 $, the three minuses of filled contracts - 78, - 71, - 22. **- 78 is the worst seen, not a cap:** the price ran 28.1 % against a leg left alone, LEVER's index stepped 48 % in one minute.

**The sentence for the owner:** «Да, в прошлом платит, руками не проверено: + 1 111 $ за 23 месяца при 500 $ в каждую сторону, около 47 $ в месяц (измерено на прошлом). Закрытий 84, ордер сработал в 29, из них в плюс 26, в среднем + 52 $; промах стоит 1 $. По получасам в плюс 22 из 48, твоих 90 % нет. Худший минус - 78 $, стопа нет. Честный размер до 1 000 $ в сторону, больше 2 000 $ стакан не даёт.»

## The texts (`kb/task/TK-1127/settle-pair-result.md`)
1. `:35` → «By order: the long's sell limit + 1 211, the short's buy limit + 47, the pair held with no limit - 146. At 14 of 22 sells F had fallen 4.5 - 23.5 % and the contract lagged; at 8 the contract jumped. The short alone is a bet on the coin's fall, another trade.»
2. `:12` → add «Of the 29 filled 26 are above zero, average plus 52 $, minuses - 78, - 71, - 22; a miss costs 1 $.»
3. `:48` → add «the whole print is taken; at a tenth of each print 5 000 $ gives + 7 381 (critic)»; leg named for the owner: 500 - 1 000 $.
4. `:56-60` → the column «4.7 %» out; «47 $ over 23.4 months; 82 $ since the 30-min average; 12 of 24 months above zero».
5. `:63` → add «the worst seen, not a cap: the trade has no stop».
6. `:85` (entry prints late) → add «late ones are booked almost without a spread (0.04 % against 0.39 %); at the worst print of 5 / 15 / 55 s the sum is + 1 009 / 851 / 474, the last without the word».
7. `:91` (Not checked) → first line: «whether closing limits may be placed anew after the ban: never moved, the sum is + 124 and the word is lost»; ADL → «(model) + 862 to + 1 021, the word holds».

## 6. What next, by $ × chance
All on new closings or other data. Chance is a guess; $ is the past at 500 $.

| # | path | $ | chance |
|---|---|---|---|
| 1 | **Cover of the lone leg on spot:** the sell fills, buy the coin for the share of the average not yet known. Without F running: + 1 272, all 29 filled contracts above zero, worst half hour - 3. His «винрейт» and «стоп» in one. Its price (spot spread, distance from the index) is on data not yet opened | + 161; how much larger a leg it allows: not counted | high |
| 2 | **Public record of the next closing,** no key: book from T - 35 to T, index per second. Speaks to the moved limits and the entry price (§ 1) | decides 1 111 | high |
| 3 | Limits moved more often than once a minute: every 10 / 5 / 2 / 1 min gave 404 / 770 / 959 / 1 111, the slope has not ended | not counted: needs the index per second (path 2) | medium |
| 4 | **Short alone, held to T:** needs no order after the ban, so the largest unknown falls away; a cap by a stop on the index can be tried | + 1 055 | medium |
| 5 | Leg in three parts (5 / 8 / 12 %) or x 2 %, for the share above zero | - 64 / - 158; 29 and 38 of 48 | high, small gain |
| 6 | Second form (off F by 2 % before the ban, held): also no order after the ban; 7 contracts, + 543, 244 of it AMB, the same event as the pair's | + 543 | medium, 7 cases |
| 7 | The same event on OKX or Bybit | not counted: closings a month, their ban, their average | unknown |
| 8 | Bans with the post: hold the pair before the post on coins under the Monitoring Tag, about 1 $ of fees a coin | not counted: share of closed contracts that carried the tag | low |
| 9 | Limits laid before the ban, no pair: - 161 from 6.08.2025 | + 220 | low |

## 7. A live try: yes, worth asking, after path 2 or beside it
- Size: 20 - 25 $ a leg (above the exchange's 5 $ minimum order; the minimum of the coin on the day to be read, not checked). The worst past contract is - 16 % of a leg, about - 4 $; a miss costs 5 cents.
- **Answers at the first closing, whatever the price does:** are both closing limits taken after the ban, may they be moved each minute, what leverage stands, what the entry costs, what price the contract is settled at.
- **Answers only with luck:** the fill (27 of 59 since 11.11.2024: 71 % after two contracts, 91 % after four).
- **Does not answer:** whether it pays (that needs dozens of closings), nor ADL (about 1 of 8 closings).
- Stop rule before the start: if the exchange refuses the moved limit, the pair in this form rests; paths 4 and 6 stay.
- The question to him: his key and his word for one pair of 25 $ at the next closing, at a risk of about 4 $.

## Framing check
| condition | whose | decides? |
|---|---|---|
| pair, x 8 %, 500 $, moved each minute | ours | yes: the moving is the trade |
| no stop | ours; his is «со стопом» | yes - text 5, path 1 |
| bets = half hours | ours | gives 22 of 48; by filled contract 26 of 29 |
| «pays» = mean - t × error above zero | ours, registered | the word |

## Development
What works: selling a contract that lags its own coin while nobody new may sell it. Why: the ban on opening, still in force. Next: cover on spot (path 1), the public record (2), the faster limit (3), the short alone and the second form as the two trades that need nothing after the ban (4, 6). Outsiders kept: x 2 % (38 of 48), the three-part leg, limits laid before the ban.
