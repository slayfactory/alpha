# TK-1125 verifier: Bybit's blows where Binance was silent (H-527, PS-1530), 23.12.2026

Object: `t3/tk1125-bybit-alone` @ 1b66cf4e883f100b320e5c82e5f2a16cf9bbf0f4 (10 files). Note: `kb/task/TK-1125/bybit-alone/bybit-alone.md`. Page: `bybit-alone-draft.md` on `t3/tk1125-records-5`, committed 21:39, the count 22:22.
**Verdict: LAND.** Every number I recounted is the note's, and «a row, no word» is the page's own reading: both of its conditions fail. Three texts to add or mend (section 6); no number a decision rests on is wrong.
Scope vs owner words: «да ищем взлом везде где можно, но не там где не можем доказать» - the note claims nothing as proven. It does not say how much of the 49 days is three days of October (section 3).
Speed first: no engine, no build, no fetch; stored lots, prices, blows and Binance's day files, 2 threads. The tape look took 114 s, each recount under a minute.
CI of the head SHA: GC success, Quality success.

## 1. The causal mark, two ways
Own script: send = `t_order_ms` - 4; refused = a blow of cell 1504 in the same coin and side in [send - 60 000, send - 60].

- From the stored blows: 1 118 of 3 332 lots refused, at 0 ms 2 566, at 200 ms 877. The mark, the send and R equal `lots-read.tsv` on 3 332 of 3 332 lots.
- From Binance's raw tape, own decoder, 846 moments on 421 day files, a 5 % move from the last print at least 1 s earlier: 1 166 refused. Equal on every lot. Every lot the list refuses the tape refuses too.
- No look-ahead: the mark reads nothing younger than 60 ms at the send, and the deposit sees the marked lots only in the order of their entries.
- 82 lots (four grids) have no Binance print: the seven coins the note names, none of the fine step.

## 2. The rows
| set | lots | mean R, own | 49 days: lots | mean R, own |
|---|---|---|---|---|
| rule, fine | 187.75 | +0.258 [+0.039 .. +0.527] | 138.75 | **+0.238 [-0.020 .. +0.580]** |
| rule, every contract | 553.50 | +0.126 [-0.023 .. +0.300] | 362.25 | +0.127 [-0.055 .. +0.348] |
| refused, fine | 108.75 | -0.029 [-0.226 .. +0.201] | 88.25 | +0.070 [-0.055 .. +0.344] |
| news at once (0 ms) | 59.00 | +0.665 [+0.210 .. +1.139] | 39.00 | +0.667 [+0.093 .. +1.320] |
| taken, a Binance blow 0 - 60 ms before | 128.75 | +0.071 [-0.200 .. +0.346] | 99.75 | +0.071 [-0.214 .. +0.371] |
| the mark from the tape | 185.75 | +0.275 [+0.053 .. +0.547] | 136.75 | +0.262 [-0.003 .. +0.611] |

- All equal to the note, the months too.
- The word is firm to the seed: with seeds 2 - 9 the lower end is -0.023 .. -0.012; blocks shifted by one or two days -0.037 and -0.014; blocks by coin (40) -0.081.
- Own deposit, 49 days, fine: Binance 723 $, 144.7 %, drawdown 10.5; Bybit 165 $, 33.0 %, 18.5; both 888 $, 88.8 %, 7.35 -> **126.7 %** at Binance's drawdown. 79 days 177.1 against 200.1. Every contract 157.2 against 189.0 and 223.9 against 266.9. Equal.
- Beside it, not in the note: with every Bybit lot, no mark, the pair makes 121.9 % on the 49 days and 162.7 % on the 79. The mark gives back 5 and 14 points of the loss, not the loss.

## 3. What the +0.238 stands on (not in the note)
- **Three days.** 1 - 3 October hold 12 of the 138.75 lots at +1.69 R: 101 of the 165 $. Without them the 49 days are +0.101 [-0.061 .. +0.289], the 79 days +0.160 [+0.002 .. +0.335].
- **The coin.** The row «without BTWUSDT» takes out the largest coin of the 79 days. On the 49 days the largest is QUSDT (62 $ against 43 $): without it +0.163 [-0.160 .. +0.551].
- **The mark itself is not told apart from no mark on these days:** taken less refused +0.168 [-0.204 .. +0.552]. On November, the month the idea was seen in, +0.768 [-0.074 .. +1.547]; on the 79 days +0.287 [-0.038 .. +0.660].

## 4. The 128.75 and the 129.25 lots
**128.75 (a blow of Binance under 60 ms before the send).** Right, and the sentence «mostly not alone on the tape» is right: 128.75 of 187.75. Binance's blow is 20 ms before the send at the median (6 and 43 at the quartiles). None less these: +0.596 [-0.018 .. +1.142] on the 49 days, [+0.079 .. +1.059] on the 79.

What the way of the news is worth, fine, 49 days (lots / mean R): 0 ms 39 / +0.67 · 2 ms 40 / +0.62 · 5 ms 56 / +0.32 · 10 ms 70 / +0.14 · 20 ms 86 / +0.21 · 40 ms 103 / +0.18 · 60 ms 138.75 / +0.24 · 200 ms 160.75 / +0.24. The gain is gone by 5 - 10 ms; from there to 200 ms the row is flat. The clocks of the two tapes differ by 2 ms at the median, so the first two are no measure of what we would get.

**129.25 (the forward half of the old row): the numbers are right, the name is not quite.** Own split: kept 100 / 32.5 lots at +0.613 / +0.316, late 87.75 / 41.5 at -0.147 / -0.149, known 29.5 at -0.301, both 5.25 at +0.307. The 129.25 are -0.148 [-0.397 .. +0.146].
- Of the 129.25, 39.75 have Binance's entry in the last 60 ms **up to** the send, 16 within 60 ms after it, 29 later within 1 s, 44.5 later within 60 s. So «a later Binance lot» holds for 89.5; the other 39.75 were earlier, only too late to be known. The code says it right («came too late to be known»), the note's table does not.
- That the removal «is what made the old +0.54» is right by the sum: 132.5 lots at +0.540 and 129.25 at -0.148 are +0.200 together.

## 5. A look with hindsight, for the next idea only
Of the 59 lots with no Binance blow up to the send, Binance blows within the next 60 s in 21: -0.465 [-0.829 .. -0.009]. In the other 38 it never does: +1.290 [+0.670 .. +1.845]. The entry cannot know it, an exit can: «Binance blows after our Bybit entry -> leave» is a rule without look-ahead. Not counted: how much of the -0.465 is still open when Binance's blow is known 60 ms later. The cut was found by me after seeing R, on seen days.

## 6. Texts
1. Note, the table of the old row, both lines «removed only by a later Binance lot» -> «removed only by a Binance lot too late to be known (39.75 of the 129.25 entered in the last 60 ms up to the send, 89.5 after it)».
2. Note, under «The other exit prices, the best coin …», add: «On the 49 days the largest coin is QUSDT (62 $): without it +0.163 [-0.160 .. +0.551]. 1 - 3 October give 101 of the 165 $ on 12 lots: without them +0.101 [-0.061 .. +0.289].»
3. Note, after the refused rows, add: «On the 49 days the refused lots are +0.070 [-0.055 .. +0.344] (88.25 lots); taken less refused +0.168 [-0.204 .. +0.552]: the mark is not told apart from no mark there. With every Bybit lot the pair makes 121.9 % at Binance's drawdown, with the mark 126.7 %.»

## Not checked
Whether Binance's blows are missing for coins delisted there (the note says «likely»); a clock correction by the day; the second owner quote of the page («Проверь спеку, нагенерь гипотез и погнали») is on no card or decision I could search.

LAND t3/tk1125-bybit-alone 1b66cf4e883f100b320e5c82e5f2a16cf9bbf0f4
