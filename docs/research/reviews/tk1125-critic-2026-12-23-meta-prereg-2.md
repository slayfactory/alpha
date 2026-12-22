# TK-1125 critic: PS-1498, PS-1499, PS-1500 before the money is joined (23.12.2026)

Object: PS-1498 as amended by PS-1499 (eleven features, not eight), the executor's reader on `t3/tk1125-meta` @ 7962f7ddc. My own reader: `/data/tk1125/critic-high/src/` on srv (`meta.rs` features, `msim.rs` and `mmore.rs` draws; Rust). Pool: cell 421 of `/data/tk1125/next-extreme`, 2 447 events (1 144 rises, 1 303 falls), 1 Oct – 18 Dec 2026, seen days, LYNUSDT out.
**No real feature met the real order of the money:** the results were shuffled, shifted in time, or read against random features. The size of the blow served only to form the strata.

**Verdicts.**
- **PS-1498 (second model): FIX, 6 edits (§ 5)**, none changes a feature or the model.
- **PS-1499 (three features more, the overshoot row): FIX, 2 edits (§ 6).**
- **PS-1500 (Binance alone or Bybit too): FIX, 5 edits (§ 7).** As written it can only print «not decidable», and its mark known at the send says how long the blow took, not whether Bybit went along.

With the edits in amendments: PASS for each, the money may be joined without a new reading by me.

Scope vs owner words: «только если пробуешь не упарывайся жестко. сначала мвп собирай на неделю или 2 или 3 или месяц» - stored fills, no engine run; one month alone would need about 1 R (model), so all stored days are right; «механика шорта и лонга отличается закономерно» - two models, two tests; «не только де прадо возьми», «тебе стоит поизучать механику рынка» - PS-1500 asks a real question of mechanics, and is kept.
Speed first: 11 features of 2 447 events off the tape in 60 s on 3 cores; 2 100 draws a side in 30 s; 977 HEAD requests in under a minute; no engine run, no file fetched, no lock.
Drop basis: 8 conditions, 8 checked as detectors, 0 only label (size bin, month, chance, band by days, feature 1 alone, planted halves, file on Bybit, half of the blow known at the send).
False positive: features that are only names of coins raise the alarm on falls in 13 % of draws instead of 5 %; the band by days stops 1 of these 13, a band by coins half.
False negative: a difference of 0.5 R between the halves of one feature is called «Candidate» in 46 % (rises) and 60 % (falls); the plants 0.25 / 0.5 / 1 R miss the place where the test begins to see.

## 1. Power on this pool
Results shuffled inside month × size, then a gap put between the halves of feature 5; real features, ridge, best third, 300 draws, 200 shuffles each. Share of draws that meet **all** conditions of «Candidate» at the first step of Holm (p < 0.025); in brackets the median difference taken less rest, $ a trade.

| gap between the halves | rises (our shorts) | falls (our longs) |
|---|---|---|
| 0 | 2 % | 2 % |
| 0.25 R | 8 % (0.8) | 10 % (0.4) |
| 0.4 R | 27 % (1.3) | 32 % (1.0) |
| 0.5 R | 46 % (1.7) | 60 % (1.4) |
| 0.6 R | 68 % (2.0) | **81 %** (1.8) |
| 0.75 R | **91 %** (2.6) | 97 % (2.4) |
| 1 R | 99 % (3.6) | 100 % (3.4) |

- **Seen in 80 % of the draws: about 0.67 R on rises, 0.6 R on falls** (3.3 and 3.0 $ between the halves; the best third above the rest by 2.3 and 1.8 $ a trade). The draft on 466 fills needed nearly 1 R.
- The floor for any third against the rest, even one named in advance: 1.66 $ and 1.42 $ (2.8 SE). An event swings by 9.5 and 8.6 $.
- **If the same difference is shared by three features (2, 5, 9), 1 R is seen in 29 % and 21 % only.** Features 2 and 5, 2 and 9 pull against each other, the sum of the three is small.
- What it is worth: at 0.6 R the taken third makes about 620 $ a side (before the deposit); the whole pool makes 286 on rises and 235 on falls, 0.25 and 0.18 $ a trade.

## 2. The features
Rank correlation with the size of the blow: 0.17 at most. **None is the size.** Share of a feature that is the coin, the day or the hour (ranks, 0 – 1):

| feature | coin | day | hour | says in truth |
|---|---|---|---|---|
| 4 price step | **0.77** | 0.3 | 0.1 | the name of the coin |
| 3 $ of the second over the day | 0.34 – 0.39 | 0.24 | 0.05 | partly the coin |
| 10 in company | 0.30 | **0.40 – 0.52** | 0.3 | the hour of the market |
| 8 BTC in 10 s | 0.1 – 0.2 | 0 – 0.2 | 0.1 | dead on rises: ± 0.06 % at 10 / 90 %; on falls half the same as 10 |
| 2, 5, 6, 11 | 0 – 0.2 | 0 – 0.2 | 0.1 | **one thing: how long the extreme lasted** |

- 2 against 6: −0.65 and −0.61; 2 against 5: −0.33. In 46 % of the signals the bounce prints in the millisecond of the extreme, in another 26 % within 4 ms. There feature 2 is 0.94 and 5 is 0.0002 at the median; in the slow 28 % they are 0.5 and 0.1 – 0.15.
- Feature 9 is its own thing: 0.41 at most with any other (2, rises); its values are wild (0.3 / 1.4 – 1.8 / 31 – 55 at 10 / 50 / 90 %: a quiet coin gives a tiny denominator), the ranks take care of that.
- Feature 10 goes with 8 on falls (+0.35), with 7 (−0.30 on rises, +0.29 on falls) and with 4 (+0.25, +0.30): the day of the market.
- Feature 11 is mostly that clock: median 0 at 0 ms, 1.3 – 1.8 at 1 – 4 ms, 0.45 later. It does not measure a burst that dies.
- This harms no test (ridge shares the weight), only the words: if the model takes something here, it takes «short spike» or «slow blow».
- **Past the send: no,** with one crumb. In 48 resent orders (2 %) the reader takes the last print of the send's millisecond. Everything else ends at the reference, the blow print or the bounce print; BTC and the company are strictly before.
- A look ahead of another kind: October is read by a model of November and December. H-287 fell exactly there (+67 / +55 $ with months to come, −20 $ in honest order). In my draws a model that passes also passes in honest order every time, so it costs nothing to print.

## 3. Is the rule fair?
| nothing is there | rises: p < 0.05 / «Candidate» | falls |
|---|---|---|
| shuffled inside month × size | 5 % / 2 % | 4 % / 2 % |
| real results moved in time against the features | 6 % / 3 % | 7 % / 3 % |
| random features, two a coin, two a day | 5 % / 2 % | 5 % / 3 % |
| all eleven only names of coins | 2 % / 0 % | **13 % / 8 %** |

- Fair but for one hole: on falls the results of one coin are alike (0.026 of the spread), the shuffle breaks that and calls it chance. Three of the eleven features lean on the coin.
- **The band by 3-day blocks does nothing:** it stops 0 – 2 of 100 draws that passed the chance. A band that draws **coins** cuts the last row from 11 % to 6 % (p < 0.05) and 8 % to 5 %, and costs 0 – 1 % of the true ones.
- **«Above the best third by feature 1 alone» throws away no true model:** 0 – 1 draws of 100, never at 0.6 R. It stops no false one either: a sum that beats the chance is already above it. Keep the row, it is for the owner's eye.
- The two tests together: a false «Candidate» in 4 – 6 % of cases, a false «Leans» in about as many more.

## 4. The rest of the event-driven kit, by what it can bring
1. **After-shocks (Hawkes): when does the second hit come after the bounce.** The money of the 2 ms robot over the 4 ms one, +687 $ [352..1071] on the known list, is made there; one curve off the tape, no engine (`tk1125-critic-2026-12-23-line-wait-reading.md`, Development). Not in the bank.
2. **Signals at the same time (concurrency, size of the bet):** a ceiling only. Without any limit of the deposit the 5 % rule makes 1 070 instead of 952 $, the 4 % rule 521 instead of 509: at most 118 $. Not worth a model.
3. **Answered, do not repeat:** signs and toxicity of the flow (H-070, H-071, H-271: «не ясно» on breakouts, no $; features 3 and 5 carry the idea here), a filter of losers (H-287: −20 $ in honest order), the event clock for the exit (L-1085: −830 $).

## 5. Edits
1. **Rule, «Candidate»** → "chance p < 0.05 after Holm; $ a trade of the taken events above that of the rest by a band that draws **coins** (4 000 draws) off zero; sum above that of the best third by feature 1 alone. The band by 3-day blocks is printed beside."
2. **«Can it see?»** → "then **0.5, 0.6 and 0.75 R** put between the halves of feature 5 …, 200 draws each; printed: the share with p < 0.025 and the share that meets every condition of «Candidate». The critic's count: 46 / 68 / 91 % on rises, 60 / 81 / 97 % on falls."
3. **«Not seen»** → "«Not seen»: anything else; the sentence is: a difference under about 0.67 R (rises) or 0.6 R (falls) between the halves of one feature, or a larger one shared by several, these fills cannot show."
4. **Pool** → "its result = the mean over the grids that have it, **times their number / 4**" (85 of 2 447 events are not in all four grids).
5. **Reading, add** → "**In honest order:** November by the model of October, December by October and November: taken against rest, no gate. And one line: features 2, 5, 6 and 11 are one mark, how long the extreme lasted (0 ms in 46 % of the signals); 4 is the coin, 10 the hour of the market. For a resent order the features end strictly before the millisecond of the send."
6. **After the rule** → "The pool is the plain order. A candidate goes to the engine with the order that waits for the end of the millisecond (`br=w`), the one proposed for the site, not with this one."

## 6. PS-1499
**Is 9, 10 or 11 one of the first eight under another name?** 9: no. 10: no, but it is the day and the hour of the market. 11: yes in substance, together with 2, 5 and 6 (§ 2). Keep all three; the words change, not the count.
**The overshoot row needs another bar.** Random turns of the same coin and day are slow turns in calm hours; ours come in a rush and in jumps. The row would measure the rush and call it the place. The law itself gives a bar without any draw.

7. **«The same for random turns …»** → "Measured from the **line** 2 % off the extreme, not from the bounce print, which already lies beyond it. Bars: the pure random walk (mean 1, median 0.69, 37 % above 1, 14 % above 2); and turns of 2 % after a move of 2.5 – 4 % within 1 s of the same coins (`/data/tk1125/blow-elsewhere/blows.tsv`, windows up to 1 000 ms), as many as events, seed fixed: the same rush, a smaller blow. Random turns of the day stand beside, no bar. 2.8 SE of the mean is about 0.08 a side (spread 1 by the law)."
8. **Feature 11, name** → "**how long the extreme lasted** (the wish was: the burst dies out; at 0 ms it is 0 at the median, at 1 – 4 ms 1.3 – 1.8, later 0.45)". The formula stays.

## 7. PS-1500
**The pool.** Of 977 coin-days with a signal 731 have a Bybit file (15.6 GB packed). Without one: AGT 43 days, BULLA 24, AIN 22 and 47 more names, among them some that Bybit may list under another name, so this is a floor.

| | rises (our shorts) | falls (our longs) | together |
|---|---|---|---|
| events with a file | 779 of 1 144 (156 coins) | 943 of 1 303 (213 coins) | 1 722 |
| 2.8 SE, half against half, $ a trade | **1.94** | **1.51** | **1.21** |
| the same, a third against the rest | 2.06 | 1.61 | 1.28 |
| at the first step of Holm over four tests | 2.3 | 1.8 | – |

- The protocol says «not decidable» above 1.5 $: **all four tests are above it before the first file is read.** Both sides together, one test: 1.21.

**Half of the blow is not yet there when the news leaves.** I read our own tape with the age of the news. If Bybit did exactly what Binance did, `both_known` would be:

| age of the news | 20 ms | 35 ms | 50 ms | 70 ms | 100 ms |
|---|---|---|---|---|---|
| rises: at least half of the blow known at the send | 42 % | 37 % | 36 % | 35 % | 34 % |
| falls | 37 % | 34 % | 33 % | 31 % | 29 % |
| nothing known yet (under a tenth), rises / falls | 35 / 40 % | 42 / 44 % | 44 / 46 % | 46 / 47 % | 48 / 48 % |

- **With two exchanges moving as one, `both_known` is under one half in 65 – 69 % of the events.** The split would be «short spike / slow blow» again (§ 2), under the name of an exchange.
- **70 ms is the way there and back, not one way.** Published figures for Tokyo – Singapore are 66 – 71 ms (AWS blog, Economize); a one-way signal needs about 27 ms in fibre for 5 300 km, so a feed is 33 – 35 ms old plus a few ms of the exchange. Fair: **40 ms**, 70 beside. It hardly matters: 37 against 35 %.
- What the news can serve is the time after the send: 44 – 46 % of the fills come within 39 ms of the bounce print, the others later.

**Clocks.** The best match of 100-ms returns cannot find an offset of a few ms, and it mixes the offset with the true lead of one exchange. The way itself is the ruler: nobody can answer the other exchange in under about 30 ms.

**A silent coin.** Bybit trades some of these coins once in many seconds. «0 = nothing there» then means «no trade», not «the price stood». And `gap` holds the standing price difference of the two exchanges.

9. **Reading, first two sentences** → "**One test: does it matter at all?** Both sides together, each result less the mean of its side and month; `both` (up to T, without the age) under against above one half; band by 3-day blocks; 2.8 SE before it (about 1.2 $ on 1 722 events). This is a look with perfect knowledge, an upper bound and never a rule. Longs, shorts, thirds of `gap` stand beside with their 2.8 SE (1.5 – 2.1 $) and carry no word."
10. **Mark 2** → "`both_known` = the same with Bybit **40 ms** old (70 beside), **over the move of Binance itself at that age**, only where Binance had made at least half of the blow by then (about 290 rises and 320 falls); the others = «not knowable at the send», their own row. No test."
11. **Clock offset** → "Per day: the median difference of the ms at which the two exchanges pass half of the blow, over events where it is under 30 ms; printed, taken off. `first` has three values: together (within 30 ms: one hand on both, or one cause), Binance, Bybit."
12. **Mark 3** → "`gap` … less the median of the same difference over the 10 minutes ending at `ref`". And: "An event with no Bybit print from `ref` to T is «silent», its own row, not `both` = 0; the age of the last Bybit price is printed."
13. **Where next** → "The test says no: no filter is built, and the other exchange is not the next step for this entry. It says yes: the mark is known about 40 ms after the send, so it goes to the resting order (take it back) and to the first second of the trade, not to the choice of the signal; that needs its own section."

**What can decide the sides apart, if edit 9 says yes:** the engine at a blow of 3 % and more, 4 ms, all contracts. On the old order 3 % gave 2 140 fills where 4 % gave 1 475, so about 3 500 are to be expected (model), 2 450 with a file: about 1.5 $ a side (model). Or the price instead of the $: the 5 661 orders of one grid, filled or not, against the way of the price after the send: no choice of the fill, no noise of the exit.
**Cost:** 15.6 GB as a stream is minutes on srv, but only 731 of the files; do not ask for the 246.

## Development
**What the count can bring at best:** a third that carries the money of the pool, about 600 $ a side at 0.6 R, against 286 and 235 $ now. The prior is low: 13 marks on the touches gave no stable group, H-287 fell, the results of a pool at 0.2 $ a trade swing by 9 $.
**The better question for the same tape:** not «which signal», but «short spike or slow blow» as **one** split named in advance: the extreme lasted up to 4 ms (72 %) or longer (28 %). One feature, one test a side, no model. Power: 1.7 $ a trade on rises, 1.5 on falls (2.8 SE; 798 against 346 and 973 against 330 events, 9.5 and 8.6 $ a trade): as sharp as the model at 0.6 R and read in one line. If it leans, the two kinds need two exits, not one filter. Print it as the first row beside MAIN; it has no word in the rule.

## Not checked
The Bybit files themselves (only their presence and size; a coin may be named otherwise there); how old the public feed of Bybit really is at a robot in Tokyo; the executor's feature table against mine (theirs is not on srv yet); whether 538 coins of `blows.tsv` cover every hour for feature 10; the real difference of any feature: not looked at, on purpose.

Sources for the way Tokyo – Singapore: <https://aws.amazon.com/blogs/industries/ultra-low-latency-cross-region-crypto-trading-with-avelacom-and-aws/>, <https://www.economize.cloud/resources/aws/latency/ap-northeast-1-vs-ap-southeast-1/>; Bybit in AWS Singapore: <https://docs.tardis.dev/historical-data-details/bybit>. They do not say «round trip»; the length of the fibre does.
