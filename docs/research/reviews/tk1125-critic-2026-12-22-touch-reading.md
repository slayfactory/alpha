# TK-1125 critic: the reading of the touch count, PS-1474 / PS-1475 (22.12.2026)

Object: `kb/task/TK-1125/macd-exit/touch-reading.md` @ f3223a321, protocol `touch-prereg.md`, notes `touch-count.md` @ 3fe30efbc. Recount from `touch.tsv` with my own scripts (`/data/tk1125/critic-touch/`); prices of later sales from the stored book by the Rust `book quotes` (20 719 moments, 0 fetched; at 100 ms my price equals the stored one on all 3 922 sales).

**Verdict: FIX, 8 edits.** The $ numbers are right and nothing can be named by the registered rule. But the page draws two conclusions its data contradict: the marks **do** tell which touch goes on to −3 %, and the size of the blow does **not** choose the avalanches at the entry. And the sale at the touch is bad for a reason that can be used: 0.15 s later it is better on all four sets.

Scope vs owner words: «нет тут надо конкретно разобраться как убрать лавины» gets «not visible», though the table holds a mark of the avalanche; «торгуя с коротким стопом» is served by the pause of § 3, not by the −3 % stop.
Speed first: stored rows, scripts of up to a minute, 8 s of `book quotes` on 2 threads, nothing downloaded, engine lock not touched.
Drop basis: 3 conditions, 1 checked as a detector, 2 only label (checked: book rows older than the fill; label: LYNUSDT out, 27 touches without a price).
False positive: § 3 is the best of 8 moments on seen days; B longs have −9 $ without their ten best touches a grid.
False negative: the wall F5 was passed over: a thin one goes to −3 % in 32 – 63 % of touches, a thick one in 17 – 40 %.

$ a grid = four grids / 4; Y3 = holding to −3 % against selling at once; 1 Oct – 18 Dec, seen days, 3-day blocks.

## 1. Recount
- D equals the page: F5 long −0.70, short +0.17; F14 −0.04, +0.20 (bands within 0.15 $ of the page's).
- The two stops: A long +47 / +364, short −652 / −233; B +38 / +254, +249 / +473. **These are $ a grid. The page says «four grids together»: that would be +188 / +1 457 and so on.**
- 2.11 $ as «the smallest D» is the level of the noisiest marks (F16: 2.8 SE of 2.1 – 3.6 $). For F5 it was 1.1 – 1.4 $. In units of its own noise the largest is still F7 long, 2.65 SE: nothing is named that way either.

## 2. Is it the marks or the median split? Neither: it is the $
**A look, not registered.**

| touches that go on to −3 % | wall thin (F5 under its median) | thick | difference, points |
|---|---|---|---|
| A long | 32 % | 17 % | 14.5 [7.9..21.0] |
| A short | 40 % | 19 % | 21.1 [14.3..28.3] |
| B long | 62 % | 40 % | 21.5 [1.2..40.2] |
| B short | 63 % | 38 % | 24.9 [3.1..46.5] |

- Four of four, in the direction written before the count. The move of the last 250 ms (F3) does the same on A (chance 0.64 to rank an avalanche above a dip on both sides; F5 0.63 and 0.68).
- **Why the $ do not see it:** behind a thin wall those that come back bring twice as much (A long 4.56 against 2.32 $, short 5.34 against 2.81). F5 says **how far** the price will travel, not where to. So no rule «sell or hold» follows, but one on **size** may.
- **Several marks together do not help the $.** 13 marks, ridge and small trees, always scored on blocks left out: long D +1.24 [0.22..2.46] and +0.79 [−0.11..1.86], short +0.06 [−1.03..1.02] and −1.10 [−2.06..−0.13]. The worst fifth by the model has Y3 of −0.10 / −0.15 (long) and +0.87 / +1.78 (short): no group where the sale at the touch is clearly right. In the tails: Y3 is above zero in 120 of 130 fifths.

## 3. The worse half: price or direction? Both, a third to a half is price
- **Not depth.** At 100 ms the mid stands at the level (+0.11 % long, −0.01 % short); half the spread and the walk of 500 $ cost 0.10 and 0.09 %, about 0.5 $ a lot.
- **The first bounce.** The same sale a little later, difference to the page's sale, $ a grid:

| | 0.25 s after the touch | 0.5 s | 1 s | 5 s | −3 % stop |
|---|---|---|---|---|---|
| A long | **+141 [94..197]** | +169 [101..243] | +28 [−92..138] | +281 [104..459] | +317 [107..531] |
| A short | **+194 [117..272]** | +251 [143..371] | +244 [103..377] | +287 [93..486] | +419 [195..662] |
| B long | **+71 [20..133]** | +25 [−39..89] | −88 [−233..41] | +156 [1..314] | +216 [−17..478] |
| B short | **+98 [35..160]** | +103 [2..197] | +94 [−83..253] | +215 [−121..502] | +225 [−119..533] |

- **0.15 s of patience gives 33 – 46 % of what the −3 % stop gives, without its loss:** mean loss at the stop 4.8 – 5.9 $ (at once 5.2 – 6.5, at −3 % about 15), one in twenty worse than 12.2 – 14.7 $ (at once 11.6 – 14.7). Every month is up on all four sets. At 5 $ of risk +144, +140, +69, +115, bands above zero. Touches within 30 ms of the fill gain most (+0.63 to +1.09 $ a lot, 56 – 66 % of the sum on A, about 40 % on B); after 1 s of life +0.20 to +0.95.
- The rest comes in 5 – 10 s: that is the direction, the return the entry lives on.
- **Waiting for a bounce** of 0.5 % above −1 %, else out at −3 % or after 60 s: A +249 [63..421] and +270 [82..450], B +90 and +86 (across zero). It does not beat the plain −3 % stop anywhere (−68 to −149).
- **B shorts and X3:** at equal risk near stop minus −3 % stop is **+39 $ [−135..238]**: not visible. It agrees with X3 in sign and does not explain it; X3's stop is a quarter of the blow, not 1 %.

## 4. «It is chosen at the entry»: does not follow
Set B, all filled lots, by the move in one second when the order stands:

| | 4 – 5 % | 5 – 7 % | 7 % and more | 5 % and more minus the rest, points |
|---|---|---|---|---|
| long, share that goes to −3 % | 29 % | 28 % | 40 % | +4.1 [−8.0..16.7] |
| short | 31 % | 27 % | 27 % | −3.2 [−13.8..8.0] |

**Large blows run into an avalanche as often as small ones.** 5 – 7 % pays more (hold to −3 %: 4.90 and 3.99 $ a lot against −0.44 and 0.98) mainly because the lots that gain bring more. The blow map chooses the prize, not the avalanche; and it had no blows under 4 % in this set.

## 5. The third of A with a book row older than the fill
- **F5 can answer:** the level behind −1 % was not eaten when that row was written. It ranks there too (chance 0.61 long, 0.58 short; fresh rows 0.62 and 0.68).
- **F7 cannot:** it is the spread of the calm book before the sweep. The page should call it that.
- **F14 cannot, and not only there.** 57 % of A's touches come within 1 s of the fill, 68 % within 2 s, 30 % within 4 ms. The windows of 1 and 2 s hold the blow that filled us; only 9.5 % show any drying at all (F14 under 1). MAIN 2 was asked too early. My review of the protocol missed that.

## 6. Edits
1. Header and § 3: $ are **a grid**, not sums of four.
2. § 2: keep the registered sentence, add at once: «the way to −3 % is told by F5 on four of four sets, the $ are not», with the table of § 2 here, marked as a look.
3. § 2: 2.11 $ is the level of the family; for F5 1.1 – 1.4 $.
4. § 3: «we sell with everyone, the thinnest price» → spread and walk 0.1 %, a bounce in the next 0.15 s, the return in 5 – 10 s.
5. § 3: B shorts +39 [−135..238]; delete «the same thing X3 lives on». A longs at equal risk −80 [−253..89] is not visible either.
6. § 4: delete «chosen at the entry» and the agreement with the map; put the table of § 4 here.
7. § 1: F7 on old rows is the spread before the sweep; F14 and F5's second contain the blow.
8. § 5: not «the same 14 marks»: the list below, with two results each, the share that goes to −3 % and the $.

## 7. Which marks go to the moment the order is sent
| mark | |
|---|---|
| **F5** wall over flow | **yes, first:** the only one that tells the avalanche on four of four. Depth alone was tried there (chance 0.43 – 0.57), depth over flow was not |
| **F8 with F15** | yes, as one mark: the blow in the coin's own ranges; for the $, not for the avalanche |
| **F14** drying | yes: after the bounce there is something to dry up |
| F7 spread | yes, as a cost: longs in the widest fifth −1.39 $ a touch |
| F12 volume of the hour | yes, because the owner asked («плюс покрутить дневной объём и объём за час»), with the day's volume |
| F3 burst | no: at the order it is the speed of the blow, read in the map |
| F4 $ taken by the move | no: the flow is in F5 already |
| F11 other coins | no: chance 0.55 and 0.51 |
| F9 histogram | no: 0.54 and 0.56, and it has not turned yet at the extreme |
| F16 day extreme | no: 0.50 and 0.50 |
| F13 liquidations | no: received 1 s late, a fifth unknown |
| F1, F2 | cannot: they start at the fill |

Not checked: the code of the count; F5 at the order itself (needs a Rust pass); the exact delay of a stop order at the exchange. My own looks here: 8 moments, 3 bounces, 14 marks by share, 2 models.

## Development
1. **The stop that looks twice:** −1 % touched, sale 0.25 s after the touch instead of 0.1 s; neighbours 0.15, 0.35, 0.5 s; one main, both sides together on B and X3. The pause of PS-1472 counts from the **fill** (0.05 and 0.25 s were its two good rows); this one counts from the **touch** and works later in the trade too. The trigger stays at −1 %; whether 0.15 s is waiting in a loss (`В-363`) is for the coordinator to settle before the row.
2. **Size by the wall.** If F5 at the order keeps its 15 – 25 points, a thin wall gets a smaller lot. Read on profit against risk, not on $.
3. **Two results for every future mark:** the share that goes to −3 % stands 4 – 6 times above its noise on A (2 on B) where the $ show nothing.
