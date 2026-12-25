# TK-1127 verifier: the trades of Binance Alpha (H-558 step 1), `t3/tk1127-alpha-tape` @ d56f300d5 - RETURN

25.12.2026. Owner words: «а спот? давай развивать тему в сторону спотов» · «оч сильно изучи марк. поверхностные выводы ложно положителные ложноотрицательные не нужны. нужно прям исследование» · «отложенные задачи для поиска - выяснить какие данные еще можно собрать чтобы построить на них гипотезы».

**RETURN: texts and a conflict in the card, no run.** Every number checked reproduces and both «no» stand. But the note leaves out why they stand (no control), calls «not decidable» what is decided against a true part, and reads a delay of 0.2 s as «nobody traded».

**Correction, 25.12 (H-565, `tk1127-verifier-2026-12-25-chain-pools.md` § 3):** «a live price of another market» (text 2) goes too far. The part moves without Alpha's trades and equals them in 0.0 of 100, but on Alpha's busiest days it sits by them (CT 1 November 0.006 %, ON 0.010 %): a quote of Alpha's own fits both (guess).

**CI** of d56f300d5: GC and Quality success. **`kb.py check`** on the branch: 0 errors. **Merge** with master a827d0844: one conflict, «Next» of `kb/task/TK-1127.md` (text 7).

**How.** Own Rust reader (`kb/task/TK-1127/alpha-verify/alv.rs`, no crate of the project; outputs `ix.txt`, `fc.txt`, `tn.txt`): stored rows and tapes, no fetch. Bands: the wider of coin-days and 3-day blocks, 2 000 draws. Open half only for the forecast and the blows. Measured unless marked.

Scope vs owner words: «в сторону спотов» and «какие данные еще можно собрать»: this source is collected and answers for itself; what the index takes in its place is not found. No money of any lot read.
Speed first: three passes on 3 threads, 7 + 10 + 17 s. No second fetch, no engine run.

| claim | verdict |
|---|---|
| spot sum 0.2591 -> 0.2606, +0.0015 [-0.027; +0.039]; best size +0.0006 | exact: +0.0015 [-0.026; +0.040], +0.0006 [-0.012; +0.017]; 64 457 rows, 66 coins, 329 coin-days |
| the base is `mark-spot`'s | the same code gives 0.2713 on its 223 266 rows (its page: 0.27 on 223 265); 0.2591 is the same sum on Alpha's coins in the open half, which that page does not print |
| the index's part is not Alpha's trades | **true no, and the control is now there** (§ 1) |
| Alpha does not turn first, 59 of 100 against 19 | the numbers hold; **the 59 is a delay of 0.2 s**, not a market that sleeps (§ 2) |
| «not decidable», could have seen 0.033 | right against zero; **decided against a true part**: that adds 0.08 - 0.16 (§ 3) |

## 1. Is «not the index's part» a false no

**The control, not in the note:** the same comparison for the parts whose trades we hold (last trade at the stamp less L, equal to 1e-7):

| part | our futures | Bybit | KuCoin | Gate | Bitget | OKX | **Alpha** |
|---|---|---|---|---|---|---|---|
| rows | 94 593 | 61 | 945 | 676 | 823 | 8 | 169 565 |
| equal, of 100 | **90** | 93 | 76 | 74 | 52 | 88 | **0.0** |
| at L, ms | 1 000 | 250 | 500 | 1 000 | 1 000 | 1 500 | any |

The ruler works: a right tape comes out at 50 - 93. Alpha's does not at any lag.

**Why, and this settles it:** the part **moves while Alpha is silent**. In 91 277 steps of two minutes with no Alpha trade in them (nor in the two minutes before) it changed in **72 of 100**, on 79 of 80 coins. ARC on 1 December: Alpha's last trade three hours old, the part goes 0.02788, 0.02797, 0.02786, 0.02779. In those steps it goes with our futures (correlation 0.80 where they moved 0.3 %+). It is a live price of another market.

Tried, none near (median error, Alpha traded within 60 s; the last trade itself 0.110 %):
- a multiplier: part over trade by coin 0.995 - 1.018, no coin out of 0.98 - 1.02 (so no wrong token either, GUA and TAC included);
- another quote: a factor common to all coins of a minute is -0.05 % (-0.11 ... 0.00), taking it off leaves 0.092; the last trade carried on by BNB 0.112;
- longer means: 2 / 5 / 15 / 60 minutes 0.16 / 0.22 / 0.33 / 0.58;
- another part of the row: Gate's 0.16, MEXC's 0.19, our futures' 0.27, the PancakeSwap pool's 0.92: equal in 0.0 each;
- any Alpha trade of the last hour at that very price: 0.4 of 100.

Not tried: the token's pools on the chain and its USDC or BNB pair at Alpha (no tape held). The pools are the first candidate (guess).

## 2. The clock

| ms from the futures' first print 2 % away to the venue's own, at 1 / 5 / 10 / 25 / 50 of 100 blows | |
|---|---|
| **Alpha** | **82 / 123 / 150 / 212 / 379** |
| Gate | 2 / 3 / 4 / 7 / 37 |
| KuCoin | 2 / 3 / 5 / 12 / 119 |
| Bitget | 2 / 7 / 14 / 34 / 201 |
| Bybit | 3 / 9 / 21 / 57 / 787 |

- Alpha has a floor. With its stamp moved 200 ms earlier «nobody traded» falls from 59 to **19 of 100, the other venues' own number**; 100 ms: 43, 250: 13. Where the 5 % took a second and more it is 3 of 100. A late stamp or a slow way in: the tape cannot tell them apart.
- So «does not turn first» stands by its stamps; with 0.2 s off it is level with the others.
- **Does the delay hide a gain in the forecast?** Alpha read later by 100 / 250 ms: best size +0.001 / +0.007 [-0.004; +0.023]: no. By 750 - 1 500 ms +0.023 ... +0.028, off zero; but a stamp cannot be late by that much when a quarter of the blows are answered within 212 ms: those are trades of the future. Earlier by 0.1 - 3 s: nothing at best size.
- **Alpha was read by the other venues' moment of the row (stamp - 1 750), never fitted for it.** Its own best is 1 000 (alone 0.157; KuCoin, Bybit, OKX 1 000, Gate, Bitget, futures 1 250). Given 0 ... 2 500 ms of its own, known 950 before: best size -0.006 ... +0.006, every band over zero. No false no there.

## 3. What a part could add

| known 950 ms before, rows where it is heard | weight | skill without -> with | at best size |
|---|---|---|---|
| OKX | 0.28 | +0.164 [+0.03; +0.25] | +0.026 |
| Gate | 0.20 | +0.113 [+0.09; +0.14] | +0.065 |
| Bybit | 0.19 | +0.120 [+0.07; +0.15] | +0.084 |
| Bitget | 0.18 | +0.091 [+0.07; +0.13] | +0.052 |
| KuCoin | 0.15 | +0.084 [+0.06; +0.11] | +0.060 |
| **Alpha's trades** | **0.30** | **+0.0015 [-0.026; +0.040]** | **+0.0006 [-0.012; +0.017]** |

- The most a part of 0.30 can add: if it went the index's own way, 0.259 -> 0.491, **+0.23** [+0.20; +0.28].
- So 0.033 was enough to see a true part three to seven times over. Alpha's trades bring at most a quarter of what this weight should. The word against zero stays «not decidable»; the word «Alpha's trades stand in for the part» is **no**.
- A look, no word: beside spot and futures the unseen part is filled better by our own futures' move than by Alpha's trades (best size +0.0085 [+0.001; +0.015]), and that is not off zero against leaving it out (+0.0045 [-0.003; +0.011]).

## 4. Refusals, keys, sources

Read in the code: 403 / 418 stops the run, 429 waits; no key, cookie or variable read; three public Binance addresses and the vendor's free days. Alpha: 0 refusals, 0 waits. The vendor's 406 asks for an encoding header and it was named; its limit of 50 symbols is met by two requests: rules of the address kept, not gone round.

## 5. Texts to paste

1. «Result», first point, add: "**Against a true part it is decided:** a venue that is a part adds + 0.08 ... + 0.16 at weights 0.15 - 0.28 on the same rows; Alpha's trades at 0.30 add at most 0.04 (verifier, `docs/research/reviews/tk1127-verifier-2026-12-25-alpha-tape.md`): they do not stand in for the part."
2. «Result», third point → "**The index's Alpha part is not Alpha's trades.** 169 565 coin-minutes of three free days: equal in **0.0 of 100** under every form and lag tried; the same ruler gives our futures 90, Bybit 93, KuCoin 76, Gate 74, Bitget 52. The part moves in 72 of 100 two-minute steps in which Alpha did not trade at all (verifier): it is a live price of another market."
3. «Result», fourth point → "**Alpha does not turn first, by its stamps.** At the first print 5 % away nobody had traded it in 59 of 100 (Bybit, Gate: 19). That is a delay: its first answer never comes under about 80 ms (others: 2 - 9), and with 200 ms taken off it is 19 as well (verifier). A late stamp or a slow way in is not told apart."
4. Section 3, after the table: "Control (verifier): last trade at the stamp less 1 s, our futures 94 593 rows, equal 90 of 100. Tried beside: a multiplier (0.995 - 1.018 by coin), a factor common to the minute (-0.05 %), BNB, means of 2 - 60 minutes, the other parts of the row: none nearer than 0.09 % at the median."
5. Section 4, add: "Alpha was read by the other venues' moment (stamp - 1 750); with a moment of its own, 0 ... 2 500 ms, best size -0.006 ... + 0.006, every band over zero (verifier)."
6. Section 6, add: "«Alpha under 1/3» holds the 0.2 s delay: a lot sent within it of the turn reads «not printed yet» as «stood still». Not counted how many of the 55 and 66; count them with the way read at the send and Alpha's stamps moved 200 ms before any page is built on this cell."
7. The card's conflict: keep master's «Next» (the list of `data-sources.md`), drop the old list the branch still carries, and put in place of its item 1: "1. Alpha trades: done 25.12 (H-558 step 1, `kb/task/TK-1127/alpha-tape.md`): fetched for 81 of 81 coins; they are not the index's part (equal 0.0 of 100, futures by the same ruler 90) and add nothing to our forecast (+ 0.0015 [- 0.027; + 0.039], a true part + 0.08 and more). What the part is: not found, the pools on the chain first (guess)." `t3/tk1127-notice-trade` and `t3/tk1125-spot-market` conflict in the same place.

**The one sentence for the owner:** «Сделки Binance Alpha собрали по всем 81 монете, но индекс берёт не их: совпало 0 из 100, а наш фьючерс той же линейкой даёт 90; эта часть индекса двигается, даже когда на Alpha никто не торгует, и нашему прогнозу эти сделки ничего не дают.»

## Development

- What works: a true part of weight 0.15 - 0.28 adds 0.08 - 0.16. The unseen 0.30 is worth finding; the pools on the chain are the next tape to lay beside the three free days, three coins first, by this same ruler.

## Not checked

- Sections 1 - 2 of the note (counts of the fetch) beyond the totals, the weights by day, the lots of section 6, the mark's row, ages 500 and 0.
- The controls of Bybit (61 rows) and OKX (8) are thin; the futures' and the other three are not.
- Skill given by a part is by today's weights and by leaving one venue out: linear, a model.
