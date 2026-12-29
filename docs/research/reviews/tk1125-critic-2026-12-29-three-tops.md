# TK-1125 critic: the validation runs of version 4 - three tops, the road in ms (H-638, H-636)

Read: `kb/task/TK-1125/neighbours.md` @ 9c4dbb17b, its tables, `spec-v10.md`, `delay-tail.md`, `clean-2025.md` and its pre-registration, `recheck-map.md`, the stored lots (`tk1125-neighbours-lots.tar.zst`, md5 equal) and the stored October - December stop cells (`/data/tk1125/recheck/walk.tsv`), and the verifier's record @ b17722d49, whose T1 - T5 are not repeated here. Seen days only: February - July | 1 October - 18 December 2026. The closed days of 2025 were not opened.

Owner: «пока собираешь параллельно спеку провалидируй» · «надо доебаться» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «меня интересует всегда просадка и риск ревард».

**Verdict: FIX, texts only (section 6). Version 4 stands: 7.1 / 1.98 / 4 366 | 7.1 / 2.15 / 1 372.**
1. **H-638: «описательно».** February - July's $ are read as they are: the six neighbours' mean is +1.0 % [-2.7 .. +5.2] of the base. October - December's $ carry the choice: about 1 190 $ in place of 1 372 (model).
2. **The rule could not have caught this fit, and the rule is mine** (`tk1125-critic-2026-12-29-spec.md`, section 4). On October - December, where the three numbers were picked, it does not fire either.
3. **Stop 0.15 earns by a larger lot, not by a better exit:** size +1 759 $, exit -544, both together -166. Both ranges have the same signs.
4. **300 ms:** 1.4 of the 1.9 points of fall are one coin (TACUSDT, 7 - 12 July). The rest is inside the noise.
5. **Per ms:** half and more of each gain is new lots filled in the first ms. The launch plan stays on the as-in-life row, about 4 000 | 1 170 $.
6. **A second cell on the closed days: none.** 167 days cannot tell stop 0.15 from a larger lot.

Scope vs owner words: «провалидируй» -> questions 1 and 4; «надо доебаться» -> the rule itself, my own earlier record included; «просадка и риск ревард» -> in every row; «ищем взлом» -> sections 2 and 7. Nothing beyond the five questions was run.
Speed first: no engine pass. Stored lots read by small scripts, each under a minute; the whole count about 3 minutes of machine time.
Drop basis: 4 conditions, 2 checked as detectors, 1 only label, 1 rejects and is not checked. Checked: the 15 % rule (blind, section 1); the full 500 $ deposit (28 of 1 512 lots a grid). Label: a stopped lot without a crossing print (1 engine lot, none of version 4). Not checked: `LYNUSDT` out (his, `В-356`), its lots are not stored.
False positive: version 4, share of the $ in the last three months 55 %, best month 27 %, ten best sticks 5.5 %. Stop 0.15: 58 / 25 / 6.3 %.
False negative: steadier rows with less $: stop 0.35 6.2 / 1.47 / 3 510, won 67 %, worst -16 $ (-856 $); window 300 ms 5.2 / 2.02 / 4 320 (-46 $); stop 0.15 at the base's lot 5.8 / 2.40 / 3 965 (-401 $).

Cells: "February - July's $ are a top of these three numbers" = true minus. "The rule says the fear goes" = a blind bar, right by luck. "Stop 0.15 reads better" = false plus as an exit, true plus as a size. "300 ms has the smaller fall" = false plus. "$ rise with each ms" = true plus; its size in life is not known.

**How it was counted.** The lots of every cell were dealt again (500 $ a grid, four grids / 4, launch brake). Gate: all 13 cells give the page's rows (one $ off at stop 0.15, 5 221 for 5 222). Rows: largest fall % / risk-reward / $. [..] = 95 % of 4 000 redraws by 3-day blocks, paired. No project number rests on these scripts; a bar for any run is drawn again by the Rust reader.

## 1. The rule and H-638

| lever | base / better neighbour, February - July | base / neighbours' mean | base / better neighbour where it was picked (October - December, version 1) |
|---|---|---|---|
| stop | -16.4 % [-22.0 .. -10.2] | 0.0 % [-4.5 .. +5.2] | +20 % |
| exit | -2.5 % [-6.7 .. +0.8] | -1.1 % [-4.2 .. +2.0] | +13 % |
| window | -4.5 % [-13.7 .. +4.2] | -1.8 % [-9.1 .. +5.8] | +7 % |

- **What the rule sees.** With a planted top of 10 % on a lever it fires in 0 - 5 of 100 redraws, of 15 % in 26 - 28, of 20 % in 68 - 94. It asks for all three levers at once. So it sees only a fit of 20 % and more on each.
- **It looked at the wrong range.** These three numbers were picked on October - December. There two of the three tops are under 15 %, so the rule says "the fear goes" on the very days of the choice.
- **What does speak** is the paired interval: a cut of February - July's $ by more than about 3 % is outside it. No cut: 4 366 $ stand.
- **The same count says the choice did not carry over.** The base is the best of none of the three on the other range. The exact values hold no edge; the neighbourhood does.
- **October - December:** the six neighbours' mean is 898 of 1 039 $ (0.864). Taken over to version 4: 1 372 -> **about 1 190 $** (model: version 1's ratio; version 4's own neighbours were never run there).
- **An error of mine.** The spec record calls the 1 248 $ row "the whole blow". It is cell P22, a fixed stop of **1 % of the price**, nearer than the base's (1.25 % and more). So on October - December a nearer stop also read more $ (1 248 against 1 039), and 0.25 was the top only between 0.15 and 0.35.

**The Chronicle's word: «описательно»**, class true minus for "the $ of February - July are a top". Not «работает»: nothing is adopted and the bar was blind. Not «не работает»: version 4 pays at all six neighbours. Not «не ясно»: the paired interval is narrow.

## 2. The stop's share

| February - July, brake | 0.15 | 0.25 | 0.35 |
|---|---|---|---|
| as run | 7.7 / 2.39 / 5 221 | 7.1 / 1.98 / 4 366 | 6.2 / 1.47 / 3 510 |
| mean lot of version 4, $ (the page's 482 / 331 / 241 is wrong: verifier, T2) | 384 | 283 | 212 |
| $ per 100 $ of lot | 0.972 | 1.075 | 1.149 |
| at the base's lot size | **5.8 / 2.40 / 3 965** | 7.1 / 1.98 / 4 366 | 7.4 / 1.50 / 4 565 |
| the base's exits at this cell's lot size | **9.0 / 2.03 / 5 859** | - | 6.4 / 1.95 / 3 325 |
| lots at the full 500 $ | 37.6 % | 0 | 0 |

- **Open the +1 049 $ (before the deposit):** larger lot at the old exit +1 759, the exit at the old size **-544 [-826 .. -278]**, both together -166. The same money in the base's stop earns 638 $ more, for 1.3 points more fall.
- **Why the exit is worse:** 651 lots a grid are stopped under both and lose less (+793 $ at equal size). 218 lots that the base sells by colour are shaken out (-1 323 $).
- **Risk-reward 2.39 is mostly arithmetic:** a nearer stop makes a loss smaller and wins rarer (won 58.9 against 62.3 %).
- **Not a few big sticks:** the ten best sticks of the difference +159 $, the ten worst -223; 943 sticks up, 532 down. All six months up (+53 .. +270, July the most). Long +907, short **-52**. List lots +392, still coins +464, where no size rule holds the lot.
- **The -40 $ lot** is AZTECUSDT, 11 February, on two grids: no book, a print 8.5 % under the fill. The base's limit was met on the way back (-4.93 $), the nearer one was not. Without it the fall is 7.4, the worst lot -30 $ (FIOUSDT; the base's -20.6 x 500 / 343).
- **A late stop** (market sale in place of the limit, model):

| all stops at | 0.15 | 0.25 |
|---|---|---|
| 4 ms | 8.3 / 2.15 / 5 199 | 6.7 / 1.77 / 4 349 |
| 8 ms | 8.5 / 1.94 / 4 259 | 7.8 / 1.64 / 3 790 |
| 16 ms | 10.0 / 1.65 / 3 326 | 8.3 / 1.47 / 3 234 |

  With the measured tail (14 of 100 at 8 ms, 4 at 16): -119 against -86 $, so the gain stands. If every stop is at 16 ms it is gone (+92 $) and the fall is 1.7 points deeper.

**Why the ranges disagree: they agree on the exit, not on its price.** October - December, version 1, list lots, before the deposit:

| stop | mean lot, $ | $ per 100 $ of lot | against 0.25: size / exit / together |
|---|---|---|---|
| 0.15 | 444 | 0.500 | +487 / -451 [-778 .. -166] / -208 = -173 [-511 .. +108] |
| 1 % of the price | 464 | 0.689 | +581 / -193 [-387 .. -26] / -160 = +227 [-4 .. +472] |
| 0.25 | 299 | 0.885 | - |
| 0.35 | 216 | 0.983 | -293 / +112 [-37 .. +269] / -31 = -212 [-332 .. -91] |

On both ranges a nearer stop is a worse exit and a wider one a better exit per $. The nearer stop cost 43 % per $ there and 10 % here, so there the larger lot did not cover it. 121 of the -173 $ are one coin (IRYSUSDT). The limit at the stop is not the reason: without it 0.15 still leads on February - July (5 199 against 4 349). Range or version is **not separated**: version 4's cells were not run on October - December.

## 3. Window 300 ms

- Without TACUSDT of 7 - 12 July the fall is 5.7 (1 s) against 5.2 (300 ms); without the brake 6.9 against 6.2. So 0.5 of the 1.9 points is left.
- In redraws the difference is -0.8 points [-3.3 .. +2.2], under zero in 80 of 100. Not distinguishable (it sees about 3 points).
- **It does not pick better sticks:** the 201 lots a grid it drops earn 3.03 $ each, the average lot 3.04. It is one lot in nine fewer.
- 3 s: 326 new lots at 2.85 $; its fall is another coin again (RAVEUSDT, SYSUSDT, April).

## 4. The ms

| with the brake | 2 ms | 3 ms | 4 ms |
|---|---|---|---|
| February - July, as run | 6.5 / 2.16 / 5 639 | 6.0 / 2.01 / 4 944 | 7.1 / 1.98 / 4 366 |
| $ of fills in the first ms | 1 454 (26 %) | 1 294 (26 %) | 876 (20 %) |
| half of them missed | 6.8 / 2.13 / 4 848 | 6.3 / 2.00 / 4 255 | 7.4 / 1.97 / 3 882 |
| all missed | 7.0 / 2.09 / 4 094 | 6.6 / 1.99 / 3 593 | 7.6 / 1.97 / 3 443 |
| October - December, as run | 4.8 / 2.45 / 2 092 | 4.9 / 2.32 / 1 685 | 7.1 / 2.15 / 1 372 |
| $ of fills in the first ms | 1 235 (59 %) | 858 (51 %) | 727 (53 %) |
| half of them missed | 4.4 / 2.39 / 1 479 | 5.0 / 2.37 / 1 263 | 6.1 / 2.16 / 1 046 |
| all missed | 3.2 / 2.25 / 872 | 3.3 / 2.37 / 845 | 5.0 / 2.14 / 708 |

- **4 -> 3 ms:** +578 [399 .. 762] | +313 [170 .. 481] $. New lots filled in the first ms 293 | 140 $ (51 | 45 %). The lots held under both roads bring +285 | +198: they enter or leave earlier.
- **3 -> 2 ms:** +695 [481 .. 924] | +407 [167 .. 662] $. New first-ms lots 400 | 344 $ (**58 | 85 %**), the lots held under both +298 | +50.
- **It is not the queue that can refuse them.** A fill asks for a print past our price, so everybody at our price is filled. What can fail is standing in the book one ms later than the model says.
- **The falls of these rows rank nothing:** at 4 ms one coin makes it (7.1 -> 5.7 | 7.1 -> 5.7 without TACUSDT | POWERUSDT); at 2 and 3 ms no single coin does (3 ms: 6.0 -> 5.8 | 4.9 -> 4.8 without the largest), as the verifier's T3 says.
- **The plan's row:** as in life with the measured tail, 7.4 / 1.91 / about 4 000 | 7.2 / 2.04 / about 1 170 $. The 3 ms row with half of the first-ms fills missed comes to nearly the same $ from another side (4 255 | 1 263).
- 3 ms as run is the goal, once the live count of the fast lots holds (30 promised, at least 22 filled). 2 ms carries no plan: the road's measured middle is 2.2 ms in quiet and 2.7 in the crowd, and the tail is on top.

## 5. A second cell on the closed days: none

Histories of 168 days drawn from February - July (480 draws, brake replayed in each; model), 2.5 / 50 / 97.5 %:

| stop 0.15 against | $ | $ per point of fall, ratio |
|---|---|---|
| version 4 | +395 / +792 / +1 197 | 0.83 / **1.04** / 1.26 |
| version 4 with 0.15's lot sizes | -912 / -506 / -72 | 0.79 / **1.02** / 1.21 |
| version 4, 0.15 at version 4's lot size | -687 / -407 / -123 | 0.85 / 1.05 / 1.26 |

- "More $" would pass almost surely and only says that a larger lot earns more. Risk-reward would pass by construction.
- The one question that would change the robot, "a cheaper way to carry a larger lot", is seen only from a ratio of about 1.25; the seen days give 1.02 - 1.04.
- For the launch it is no candidate: 38 % of the lots take the whole deposit, and one lot lost 8 % of it, more than the switch-off line of 7.5 %.
- **Pushed the other way:** the days are blind only once, and the cell would cost no mark of PS-1575. That speaks for a cell whose answer is open. This one's is not.

If it is opened all the same, the rule I accept: its own pre-registration before the first file is opened; its own pass after the 4 ms word and the 7 ms row of PS-1575 are sealed and pushed; cell = G with `rs=0.15`, nothing else moved. **Keep:** at 4 ms $ per $ of one-in-twenty bad case >= 1.25 of G's, and $ >= G's + 400, and at 7 ms $ not below G's. **Drop:** $ not above G's at 4 ms. **Between:** too few to say. A keep adopts nothing: it becomes a second paper row on forward days. By the draws above (they use the largest fall, not the bad case) a keep comes in about 3 of 100 histories even if February - July repeats.

## 6. Exact texts

Lines are those of 9c4dbb17b; the verifier's T1 - T5 go in first.

**`neighbours.md:70`**, add after the line (old: «the ms from 3 to 2 is worth 695 | 407 $ (February - July | October - December).») new:
> - **New lots filled in the first ms after the arrival are 51 | 45 % of the gain from 4 to 3 ms and 58 | 85 % of the gain from 3 to 2** (critic). With half of all first-ms fills missed: 2 ms 4 848 | 1 479 $, 3 ms 4 255 | 1 263, 4 ms 3 882 | 1 046. The launch plan stays on the as-in-life row (about 4 000 | 1 170 $); 3 ms is the goal, 2 ms carries no plan.

**`neighbours.md:150`** old: «## Item 2: the base is the top of no lever - by the rule the fear of a fit goes» new:
> ## Item 2: on February - July the base is the top of no lever; these $ stand, October - December's carry the choice

**`neighbours.md:161`** old: «The mean of the six neighbours with the brake is 4 409 $ against the base's 4 366 $: the $ of version 4 are not a top.» new:
> The mean of the six neighbours with the brake is 4 409 $ against the base's 4 366 $: +1.0 % [-2.7 .. +5.2] (critic, paired redraws). **The $ of February - July are read as they are.** By the rule as written the fear of a fit goes, but the rule was blind: it sees only a top of about 20 % and more on every lever, and it does not fire on October - December either, where the three numbers were picked (+20 / +13 / +7 % over the better neighbour, version 1). That range carries the choice: 1 372 $ are read as about 1 190 (model: the six neighbours' mean there is 0.864 of the base). H-638: «описательно».

**`neighbours.md:164`** (after T2) old: «so these $ are not on equal money in a lot. It is the one lever with a slope: risk-reward 2.39 / 1.98 / 1.47.» new:
> so these $ are not on equal money in a lot. **The gain is the lot, not the exit** (critic): size +1 759 $, exit -544 [-826 .. -278], together -166. At the base's lot size 5.8 / 2.40 / 3 965; the base's exits at 0.15's lot size 9.0 / 2.03 / 5 859. 38 % of its lots stand at the full 500 $. The -40 $ is one lot without a book (AZTECUSDT, 11 February, two grids). It is the one lever with a slope: risk-reward 2.39 / 1.98 / 1.47, $ per 100 $ of lot 0.97 / 1.08 / 1.15.

**`neighbours.md:165`** old: «- **Window 300 ms:** fall 5.2 against 7.1, risk-reward 2.02, $ 4 320.» new:
> - **Window 300 ms:** fall 5.2 against 7.1, risk-reward 2.02, $ 4 320. 1.4 of the 1.9 points are TACUSDT of 7 - 12 July (without it 5.7 against 5.2); redrawn -0.8 [-3.3 .. +2.2]. The lots it drops earn the average lot's $ (critic).

**`spec-v10.md:176`** old: «a top on October - December, version 1 (0.15 853, 0.35 865, 0.25 1 039 $); not read on February - July» new:
> October - December, version 1: 0.15 853, a fixed 1 % 1 248, 0.25 1 039, 0.35 865 $; February - July, version 4 with the brake: 0.15 5 222, 0.25 4 366, 0.35 3 510 $. A slope of the lot's size: per $ of lot the wider stop earns more on both ranges

**`tk1125-critic-2026-12-29-spec.md:36`** (my error) old: «the whole blow 1 248 $ with a deeper fall» new:
> a fixed 1 % of the price, nearer than the base's stop, 1 248 $ with a deeper fall (P22)

**Chronicle, H-638:** «описательно; true minus. February - July, version 4, 4 ms: six neighbours' mean 4 409 against 4 366 $, +1.0 % [-2.7 .. +5.2], no cut. October - December carry the choice: 0.864 of the $, model. The rule was blind under about 20 % a lever.»

## 7. Development

- **What works, and why.** The sale into the end of the stick pays at every stop, exit and window counted. The three numbers move size and fall, not whether it pays.
- **Next, on seen days:** the same six cells of version 4 on 1 October - 18 December. It fills the one hole left (range or version, and the real cut of the 1 372 $). Eight cells on February - July took 2 653 s of engine; the shorter range has not been timed.
- **The hack is the other end of the lever.** A wider stop earns more per $ of lot on both ranges: 0.35 at the base's lot +321 [74 .. 581] | +112 [-37 .. +269] $, won 67 | 64 %. The price is risk-reward: 7.4 / 1.50 / 4 565. To try: stop 0.35 with an earlier third (at the base's stop the third lifts risk-reward by 0.08, `tk1125-critic-2026-12-29-spec.md`).
- **The 218 shaken-out lots** cost 0.15 its exit (-1 323 $), while the 651 stopped under both save 793. A sign at the 0.15 line (does the crowd still sell?) that tells the two apart is worth more than any fixed share. Not counted.
- **Still coins have no size rule:** 464 of the 855 $ of stop 0.15 come from there. If a larger lot is wanted, that is the place to look, and the place where it hurts.
- **Outsiders kept:** 0.15 at a smaller lot (5.8 / 2.40 / 3 965) is a fair second form for an owner of risk-reward; 300 ms loses 46 $ and takes one lot in nine off the robot.
- **The ms:** the live count of the fast lots decides between about 4 000 and 4 900 $ on February - July; no further cell does.
