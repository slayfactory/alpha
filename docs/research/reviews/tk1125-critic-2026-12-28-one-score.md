# TK-1125 critic: one score of all signs sizes version 4's orders (H-634)

Read: `kb/task/TK-1125/one-score.md` @ ec0b71a75 with its tables and `looks/src/assembly/rows/score/`. Seen days only: February - July (FJ) and 1 October - 18 December 2026 (OD); LYNUSDT out; fee 0.014 / 0.035 %; 4 ms; one 500 $ deposit. "Bad" = the one-in-twenty bad case, "per bad" = $ per $ of it. My own counter works on the branch's lots, scores and pieces and gives the page's rows of version 4, the ridge and the trees digit for digit on both ranges. Not checked: 8 ms, the signs' own arithmetic from the tape (I took the stored signs file; the code on srv is this head's).

**FIX: ten texts, no code. The ranking is real and is carried by one sign. The size row is undecided, not refused. No row of this score is worth another count before the launch.**

| question | answer | in one line |
|---|---|---|
| 1. the ceiling | half right | by $ per $ of spread the best weights add 0.5 / 3.2 % (your 3 % holds); by $ per $ of the bad case a true edge of this size is worth about 11 %, not 3 % |
| 1. an outer tenth that loses | none | lowest tenth +0.39 / +0.49 R, highest +1.06 / +1.11 R a stick |
| 1. what falls together | no larger | in-sample +1.0 / +8.1 %, random groups reach +2.3 / +10.8 % |
| 2. is the ranking real | yes, one sign | coin-days drawn whole leave a rho of zero or less in 0.03 / 0.27 % of draws; the stick's $ over the book behind it alone ranks 0.134 / 0.117 against the score's 0.092 / 0.115 |
| 3. the boosted row | noise | +6 % and -9 % per bad where dealing the same shares at random moves it by 12 / 20 points |
| 4. the blind rule | say less | rows agree with an edge of 0 and with one of 0.4 R; "undecided" |
| 5. before the launch | no row | three candidate rows are counted here and show nothing; labels in the live log |

Scope vs owner words: «меня интересует всегда просадка и риск ревард»: the page leads with both and is right that version 4 stays first. «напоминаю что мы ищем взлом а не опровержение предыдущей версии»: this score is not the break; at the same $ even a true 0.4 R edge takes the fall from 10.1 to about 9.1 %. «поищешь взлом для сокращения риска»: the larger lever counted here is the number of separate bets (below).
Speed first: no engine run, two threads, stored lots; the counter builds in 15 s, each table takes under a minute except the planted worlds with their own random deals (about 5 minutes).
Drop basis: 1 condition (the score's third), 1 checked as detector (question 2), 0 only label. No lot is removed.
False positive: risk / reward up on both ranges and both sides (l.63). True and not income: at the thirds' shares the row still earns no more per bad than version 4 on FJ (-3.4 %), and risk / reward rises whenever any ranking of this strength is used.
False negative: "not kept" reads as "sizing by the score does not pay". Worlds with a true 0.4 R edge give the ridge's result or less in 14 % (FJ) and 32 % (OD) of draws, worlds with no edge in 70 / 66 %. The data do not separate the two.
Axes: "the score ranks" = true plus on both ranges. "Smaller orders on the low thirds do not beat version 4" = true as a measurement, unproven as a rule. "No choice of sticks can cut the fall much" = true for this score, open for one twice as strong. "Add on the top third" = minus at 500 $, open at a larger deposit.

## 1. The ceiling

**The groups** (equal groups inside a side, by the ridge, unread range; R a stick, spread of R, share lost, share of the risk, share of the losses inside the ten deepest falls):

| third | FJ | OD |
|---|---|---|
| low | +0.46 · 1.30 · 45 % · 32 % · 27 % | +0.49 · 1.36 · 46 % · 34 % · 34 % |
| mid | +0.70 · 1.36 · 34 % · 34 % · 33 % | +0.43 · 1.45 · 49 % · 34 % · 45 % |
| top | +0.82 · 1.41 · 34 % · 35 % · 40 % | +0.90 · 1.38 · 30 % · 32 % · 20 % |

The errors are 0.06 (FJ) and 0.11 R (OD) a third. On FJ the top third carries the largest share of the losses in the deepest falls, on OD the smallest. Fifths: 0.47 / 0.58 / 0.63 / 0.74 / 0.88 and 0.37 / 0.62 / 0.45 / 0.68 / 0.90. Tenths: the lowest +0.39 ± 0.10 (49 % lost, still +1.78 $ a stick) and +0.49 ± 0.20; the poorest one is not at the end (FJ third +0.36, OD second +0.24). **No tenth loses, so there is nothing to drop.** Top less low by the page's borders +0.39 R on both; with whole days drawn again 0.25 - 0.54 and 0.15 - 0.64 (5 - 95 %).

**$ per $ of spread, the best weights chosen on the reading range itself** (so an upper bound):

| groups | FJ | random groups, 95 % | OD | random groups, 95 % |
|---|---|---|---|---|
| thirds | +0.5 % (weights 0.79 / 1 / 1) | +0.6 % | +3.2 % (0.67 / 0.56 / 1) | +1.5 % |
| fifths | +0.3 % | +0.9 % | +2.6 % | +2.6 % |
| tenths | +1.3 % | +1.7 % | +3.4 % | +4.8 % |

Your 3 % is right in this measure: fair on OD, generous on FJ.

**Where your reading breaks.** The owner's measure is the fall, and the fall answers an edge much more than the spread does: poor sticks taken smaller shorten the losing stretch. I planted an edge between random thirds and gave each world its own best weights (200 worlds; change against version 4 in the same world):

| true edge, top less low | rho about | per bad, FJ: 10 - 50 - 90 % | per bad, OD: 10 - 50 - 90 % | the page's 1/3, 2/3, 1: median FJ / OD |
|---|---|---|---|---|
| 0 | 0 | 0 | 0 | -10 / -2 % |
| 0.2 R | 0.07 - 0.09 | -4 · +3 · +10 % | -5 · +2 · +12 % | +1 / +9 % |
| **0.4 R (as measured)** | 0.12 - 0.13 | -2 · **+11** · +23 % | -4 · **+11** · +38 % | +13 / +18 % |
| 0.6 R | 0.18 (by proportion) | +5 · +26 · +52 % | -1 · +26 · +77 % | +27 / +29 % |
| 0.8 R | 0.24 (by proportion) | +19 · +46 · +83 % | +5 · +49 · +119 % | +42 / +40 % |

So the ceiling of a score of this strength is about **+11 % per bad**, three to four times your 3 %, with a width that a single range cannot resolve. What the actual sticks gave at their own best thirds: +0.3 % FJ, +26 % OD. "NO choice of sticks can cut the fall much" is too wide; what the count carries is: *a score with rho 0.1 is worth about a tenth of the fall at the same $; a quarter of the fall needs a third more $ per bad, an edge near 0.7 R, rho near 0.2, twice this score*.

**What falls together.** With the days' common swings inside the best weights the thirds give +1.0 / +8.1 % (one day) and +2.0 / +2.7 % (three days); random groups reach +2.3 / +10.8 and +6.7 / +16.0 % in one deal of twenty. Not above chance. A score taught on "what a stick adds to a common fall" has rho -0.009 / +0.039 with it on the unread range, and its size row gives +19 % and -33 %. The reason: a stick's result times that of its neighbours within 12 hours is slightly negative (-7 / -11 % of its own square; the same coin +3 / -7 %). Daily sums swing 1.63 / 2.01 times as much (squared) as separate sticks would because sticks come many at once (8.4 / 6.3 a day, the spread of the count squared is 6.6 / 5.8 times its mean), not because they lose together.

**The ten deepest falls** (mean of the four grids): 51 … 24 $ on FJ, 47 … 17 $ on OD; 4 - 25 sticks each, 1 - 9 coins, mostly inside a few hours; the three worst sticks are 35 - 90 % of the losses. Four of the ten FJ falls sit on 1 - 3 coins (one: 16 sticks of a single coin in hours). But a coin's fourth and later stick inside 24 hours makes +0.58 ± 0.08 / +0.64 ± 0.12 R and carries 36 % of these losses at 22 % of the risk on FJ, 18 % at 30 % on OD: opposite, so a label, no rule.

**More separate bets.** One stick in two taken at random: per bad 48.9 against 87.2 (FJ), 19.4 against 27.5 (OD). Read backwards, twice as many like bets give about +40 … +80 %. That is the larger lever, as you say; it is a count of thinning, not a proof that more like sticks exist.

## 2. Is the ranking real

| draw | FJ, rho 0.092 | OD, rho 0.115 |
|---|---|---|
| results turned round in time / by coin: share under the score | 100 / 100 % | 98.9 / 98.5 % |
| a coin's day drawn whole: rho of zero or less | 0.03 % (5 - 95 %: 0.050 - 0.133) | 0.27 % (0.048 - 0.188) |
| days whole / coins whole: zero or less | 0.05 / 0.00 % | 0.12 / 0.30 % |

**Not a few coins.** 212 / 109 coins; 118 help and 94 hurt (66 / 43). Without the five that help most 0.064 / 0.069; without the five that help and the five that hurt most 0.096 / 0.152; without the ten with most sticks 0.102 / 0.198. Inside a coin 0.063 / 0.107, between coins 0.112 / 0.199.

**It is one sign.** Less the stick's $ over the book behind it, with no model at all: rho **0.134 / 0.117**, zero or less in 0.00 / 0.20 % of coin-days. Its thirds: 0.46 / 0.68 / 1.05 R and 0.35 / 0.61 / 0.75 R. The ridge with that sign taken out of both keeps 0.074 / 0.054. Every other sign that ranks on FJ is weak or turned on OD (turns -0.146 / +0.012, speed -0.119 / +0.002, the hour's turnover -0.148 / -0.035). Fifteen columns add nothing to the one.

**Version 4 does not already use it.** Its weight is full on 82 / 92 % of the sticks; its rho with the sign is 0.07 / 0.09. With the weight taken out the sign keeps 0.134 / 0.108. The guess in the brief is not borne out: the weight thins by our order's share of the book, the sign is the stick's own $ over it.

**And still it sizes nothing here.** Per bad against version 4, and the share of random deals under the row:

| low, mid, top | one sign, FJ / OD | the score, FJ / OD |
|---|---|---|
| 1/3, 2/3, 1 | -10.8 (57 %) / -0.7 (48 %) | -3.4 (78 %) / +8.0 (70 %) |
| 2/3, 5/6, 1 | -3.3 (42 %) / -0.4 (46 %) | +1.2 (78 %) / -0.1 (50 %) |
| 2/3, 1, 1 | -3.7 (48 %) / +0.9 (57 %) | -4.1 (56 %) / -7.2 (30 %) |

## 3. The boosted row

FJ 92.6 against 87.2 is +6.1 %: over version 4 in 55 % of paired redraws, over 93 % of random deals. OD 25.2 against 27.5 is -8.5 %: 34 % and 43 %. The same shares dealt at random spread by 12.0 / 19.7 points (one standard deviation), so against version 4 both gaps are inside one. Taught without one month the FJ row gives 83.8 / 85.4 / 88.6, all three under 92.6; leaving any one sign out of the ridge moves its FJ row between 77 and 102 while the rho stays. The low fall of 5.7 % is one path; its bad case is 32.9 against the ridge's 37.8. **Noise, no lead.** The trees' ranking itself (0.086 / 0.089) holds, at 0.03 / 1.5 % of coin-days.

## 4. What the page may say

- May: "the score ranks unread sticks both ways, and this survives whole coin-days"; "at the thirds' shares it did not beat version 4: -3.4 / +8.0 %"; "version 4 stays because nothing was shown to beat it".
- May not: "not kept" as a finding about the edge, or "the smaller fall is the smaller order, not the pick" as a proof. The rule asks for the random deal's 95 % point (+7 % FJ, +34 % OD), while a true 0.4 R edge gives +13 / +18 % in the middle: at OD it asks for about twice what such an edge gives.
- In numbers: my planted worlds pass the rule at 0 / 0.4 / 0.8 / 1.2 R in 0 / 21 / 56 / 60 of 60 on FJ and 2 / 23 / 40 / 52 on OD. It is an instrument for an edge near 1 R.
- The form is part of it: 1/3, 2/3, 1 costs 10 - 15 % per bad on FJ before the score adds anything, being far steeper than the best weights for 0.4 R (0.54 / 0.77 / 1).

## 5. Before the launch

**No row.** The page's three next steps were the candidates, and two are counted here:
- adding on the top third (1, 1, 1.5): -24 / -6 % at 500 $, because the deposit then refuses other lots (FJ earns less, 4 144 $); with the limit lifted to 1 000 $ +0.7 / +11.3 %, random deals under it 78 / 84 %. Undecided, and not a row for a 500 $ start;
- the one sign as a size: nothing at three strengths (table above);
- new days with frozen weights: right, and free if it is a label.

**Labels for the live log**, all known at the send: the stick's $ over the book behind it; the frozen score and its third (`weights.tsv`); steps back of 0.5 %; the hour's $ and prints a second; how many sticks this coin had in 24 hours; sticks open and sent in the last hour. No order depends on any of them.

## FIX

1. `one-score.md:11` "By the rule written before: **not kept** (…). The rule is nearly blind (below), so this is «not shown», not «no edge»." → "By the rule written before it does not pass (…). **Undecided**: worlds with a true edge of 0.4 R give this result or less in 14 / 32 % of draws, worlds without one in 70 / 66 %."
2. `one-score.md:13` "The smaller fall is the smaller order, not the pick" → "Most of the smaller fall is the smaller order; what the pick adds is not separable from noise here"; add at the end: "The best weights by these thirds add 0.5 / 3.2 % of $ per $ of spread (February - July / October - December); a true edge of 0.4 R is worth about 11 % of $ per $ of the bad case."
3. `one-score.md:22` and `:27`, a line under the table: "The trees' +6 / -9 % per $ of bad case is noise: the same shares dealt at random spread by 12 / 20 points, and taught without one month the February - July row gives 84 - 89."
4. `one-score.md:39` add: "With whole coin-days drawn again the ridge's correlation is zero or less in 0.27 % (October - December) and 0.03 % (February - July) of draws."
5. `one-score.md:47` add: "No tenth loses either: the lowest makes +0.49 / +0.39 R a stick, the highest +1.11 / +1.06 (October - December / February - July)."
6. `one-score.md:51` add: "Alone and without a model it ranks 0.117 / 0.134 (October - December / February - July), as well as the whole score or better; the other fourteen columns add nothing to it. Version 4's weight does not hold it already (rank correlation 0.09 / 0.07)."
7. `one-score.md:55` replace the item by: "Shuffles move sticks one at a time; the critic's draws of whole coin-days, days and coins keep the ranking (zero or less in at most 0.3 % of them)."
8. `one-score.md:64` replace (1) - (3) by: "(1) labels in the live log: the stick's $ over the book behind it and the frozen score; (2) adding on the top third loses at 500 $ (-24 / -6 % per $ of bad case, the deposit refuses other lots) and is open at a larger deposit (+1 / +11 % at 1 000 $); (3) the one sign as a size is counted at three strengths and adds nothing."
9. `one-score.md:131` "So «does not pass» below is not «no edge»." → add: "It becomes a fair instrument near 1 R (56 and 40 of 60 at 0.8 R, 60 and 52 at 1.2 R)."
10. `kb/task/TK-1125.md:18` "but smaller orders on its low thirds are not kept" → "carried by one sign, the stick's $ over the book behind it; sizing by it is undecided (the possible gain, about a tenth, is under the noise) and goes into the live log as a label".

Beside the count: `one-score/thirds.tsv`, the columns `median_usd24h` / `median_usd1h` are in the stored scaled units, not in $ (3.3e13); name the unit in the header or the page.

## Development

- **What works:** a sign known at the send that ranks sticks on two unread ranges with whole coin-days kept, without a model. It says the same thing as the stick's own story: a stick that spent little against the book behind it bounces further.
- **Why it does not cut the fall yet:** sticks at both ends earn. The poor third is only half as good, so making it smaller sells income nearly as fast as risk. The falls are short bursts of ordinary losing sticks, spread over all thirds.
- **What to try next, by size of the lever:** (1) more separate bets of the same kind, + 40 … 80 % per bad for twice as many: smaller sticks (H-633) and more coins are judged by R a stick *and* by how many they add on days that are thin now; (2) the same sign where it can act by more than size: which exit a stick gets (a further target on the top third at +1.05 / +0.75 R, the nearer one on the low third), not counted; (3) a second sign with rho 0.1 that is separate from this one: with one such the sum is about 0.16, with two about 0.19, which is where the fall begins to move by a quarter (arithmetic, not a count). The fourteen here are not separate from it or do not hold on both ranges.
- **When the live log settles it:** the one sign's rho of 0.12 is read at two errors after about 300 sticks, seven weeks at the present 6 a day.

Counts tried here: groups 3 / 5 / 10 by two scores, three ways of common swings, about 15 size forms (ten of them at two deposit limits), 15 signs alone, two sets of planted worlds. None was chosen for the page.

Label for H-634: works as a ranking (one sign), undecided as a size, next = labels in the live log.

FIX
