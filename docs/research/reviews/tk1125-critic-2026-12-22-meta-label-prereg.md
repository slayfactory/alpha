# TK-1125 critic: protocol of the meta-label on the blows (22.12.2026)

Object: `kb/task/TK-1125/macd-exit/meta-label-prereg.md` @ 5569748ed (below «ml»). Counts: stored fills of cell 56 (678 events, 648.8 fills a grid), the stored walk of the book (`/data/tk1125/map-read/walk.tsv`), the outside run (cell 58), my scripts in `/data/tk1125/critic-meta/` on srv. No tape, no engine run. $ = four grids / 4, 1 Oct – 18 Dec 2026.

**Verdict: FIX, 9 edits.** The question may be asked, the rule cannot answer it. With the threshold at zero, a real difference of 1 R between good and bad blows is reported in 23 % of the draws, while the protocol's own check would say 93 %, because its plant lifts the whole pool. Take the best third instead, and the same 466 trades see 1 R in 9 draws of 10. A pool to confirm on is already stored: 1 120 small blows outside the list.

Scope vs owner words: «сначала мвп собирай на неделю или 2 или 3 или месяц» - served: stored fills, one model, one pass; «если сджелки реально охуевше приносят» - the rule must print win / loss and the share of wins, edit 4.
Speed first: the power check needs no tape and is done here (four scripts of about a minute each); the tape pass shrinks from ten features to eight; the outside pool is walked only if the first step passes.
Drop basis: 3 features dropped, 2 checked as detectors here (ms to the bounce, hours since a wick), 1 only label ($ of 24 h: read on blows of 5 % and more, not on this pool).
False positive: the plant of 1 R as written makes the rule fire in 93 % of draws by taking 423 of 492 events, only 58 % of them from the good half: it sees a richer pool, not a choice.
False negative: at threshold zero the null model takes 6 events (2 – 18), size alone takes 0 of 492, and of the working line itself 26 of 186: «Not seen» would be printed whatever the features are worth.

## 1. Can about 466 events answer it?
Labels shuffled inside month × size, then a gap put **between the halves** of one feature so that the pool keeps its mean; ten features, 60 draws, 100 shuffles each (the last column: the rule of edits 1 – 4, eight features, 100 draws, 200 shuffles).

| gap between the halves | events taken at zero | rule as written | without the month gate | same, chance on the sum | best third, edits 1 – 4 |
|---|---|---|---|---|---|
| 0 | 6 | 0 % | 0 % | 0 % | 2 % |
| 0.5 R | 33 | 0 % | 0 % | 10 % | 24 % (50 % without «sum above zero») |
| **1 R** | 97 | **23 %** | 27 % | 77 % | **92 %** |
| 1.5 R | 156 | 88 % | 88 % | 98 % | 100 % |

- The largest defect is the statistic: **$ a trade favours tiny takes.** A shuffled model takes a handful of events, and a handful can have any mean. The sum costs nothing and repairs most of it.
- The month gate of −25 $ is noise: about 50 trades of 7 $ spread give ± 50 $ a month. On the best third it cuts 1 R from 83 % to 62 %.
- **What would be needed:** a pool at −1.66 $ a trade after cost has to be split by about 1 R before its better half is above zero. Below 0.5 R these trades cannot tell. Fewer features do not help: four or eight, the same shares.
- What separates the pools: under 5 % wins 30 % at win / loss 1.32, from 5 % on 51 % at 1.33. **The size of the wins is the same, the share is not:** the model has to lift 30 % above 43 %.

## 2. Where the small blows lose (new, looks ahead, a label and no rule)
| under 5 %, model $ | events | $ | a trade |
|---|---|---|---|
| the same coin and side makes a blow of 5 % within 60 s | 106 | **−384** | −3.68 |
| it does not | 386 | −254 | −0.73 |

**60 % of the loss is an early entry into a larger blow.** But even a perfect forecast of the growth leaves −254 $: this pool does not turn into profit by avoiding it. The reading of the map said the same about 4 %; it is measured here for 5 %. Print this table beside MAIN: does the best third simply avoid the blows that grow?

## 3. The features
- **6 and 7 contain the blow** if their window ends at the order: then they are feature 1 again. End them at the reference print of the 1 s window. The daily mean of 3 must end there too.
- **8 is dead here:** on coins of the list the hours are 0.3 / 6.4 / 18.6 at 10 / 50 / 90 %, 68 at most, so «held at 720» never acts. Thirds: −1.18 / −1.81 / −1.08 $ a trade, nothing.
- **4 says nothing:** thirds −1.28 / −1.11 / −1.68 $ a trade; the median of the first third is 0.0 s, one print. It is also the clock inside 5.
- **9 repeats the lower half of 3**; on the line 70 M$ a day and more against the rest gave +0.30 $ [−1.35..2.22].
- I have now seen the thirds of 4 and 8 on this pool. That is a second reason to drop them.
- **Missing: the price step in % of the price**, the only property of a coin that ever leaned on the line (finest step +2.33 $ a trade [0.29..4.59] on the old list; not repeated on the added one, +0.41 [−2.55..2.65]).
- No leak from «fills only»: an order that was not filled is 0 $, and the model acts at the send.

## 4. The model, the cost, the held loss
- Size alone, best third: 160 events from 3.67 % up, −150 $. Shuffling inside «under / over 5 %» keeps this gradient (−1.7 $ a trade under 4 %, −0.2 at 4 – 5 %) as if it were found. Hence three strata and a comparison with feature 1 alone.
- At zero the reading «beside» would advise to drop 160 of the 186 events of the line, which earns 176 $ after 0.30: the penalty pulls every prediction to the mean of the pool. It has to be read in thirds.
- **The flat 0.30 $ is fair under 5 %** (measured 0.27) and three times too high from 5 % on (0.10). No assumption is needed: all 2 595 lots of cell 56 are walked, 98 % with a price.
- Holding the label at −1.5 / +3 moves the mean of the pool from −1.66 to −1.42 $: harmless for a third, a bias for a threshold at zero. Keep it.
- «5 $ at risk» is not true for small blows: the cap of 500 $ leaves 3.6 $ at 2.5 – 3 % and 4.5 $ at 3 – 4 %. The label in $ / 5 is still the right one, the question is in $.

## 5. Already known, do not count again
Size gradient and «under 4 % loses» (`blow-map-reading.md`); a wick in the last 24 h, rank and volume (`blow-elsewhere-reading.md`); 13 marks with ridge and trees on the touches of the ladder gave no stable group (touch reading): the prior for this count is low. `event-bars-reading.md` gave no direction, so the meta-label stands on its own words. `minus-look-2026-12-22.md` is about the lots of the ladder, not about blows: not a source for this pool.

## 6. Edits
1. **ml:33** «An event is taken when the predicted label is above zero.» → "An event under 5 % is taken when its prediction lies in the best third of the predictions for the training events under 5 % (the cut comes from the two training months, never from the month being read)."
2. **ml:38** → "**Chance:** labels shuffled inside (month × under 4 / 4 – 5 / 5 % and more), the whole fit and choice repeated 1 000 times: how often the **sum** of the taken events is as high."
3. **ml:39** → "**Can it see?** Labels shuffled as above, then 0.5, 1 and 1.5 R put **between the halves** of feature 5: half of it added to the upper half, half taken from the lower, so the pool keeps its mean; 200 draws each. The critic's count with random features: 24 / 92 / 100 %."
4. **ml:41** → "**Rule.** «Candidate»: chance ≤ 5 %, sum above the sum of the best third by feature 1 alone, and sum > 0 at the real book. «Leans»: the first two, sum not above zero. «Not seen»: anything else. Months, sides, share of wins and win / loss are printed beside the owner's bar (`В-369`), no gate on them. If the planted 1 R is seen in fewer than 80 % of the draws, the sentence is «466 trades cannot tell». A «Candidate» or «Leans» goes to § 5a, not to the engine."
5. **After ml:42, new § 5a** → "**Confirmation, once.** The model fitted on all of cell 56 is frozen with its cut and applied to stored fills it has not seen: cell 58 of `/data/tk1125/blow-elsewhere/run` (all contracts, blow ≥ 3 %), under 5 %, moments that are not in cell 56: 1 120 fills on one grid, −0.27 $ a trade at the model price. It holds if the best third is above the other two by a band (3-day blocks) above zero, and above zero after 0.27 $ of cost. These are the same days and other coins or hours, not a new period."
6. **ml:14** «net $ at the model price **less 0.30 $** (the measured cost of the real book: 0.19 – 0.37 $ a trade on the lines read so far)» → "`real_net_usd` of the lot in `/data/tk1125/map-read/walk.tsv` (cell 56, 98 % of the lots known; the rest: model price less 0.27 $ under 5 % and 0.10 $ from 5 % on)". ml:13, last sentence → "So the pool of MAIN starts at −1.67 $ a trade at the real book."
7. **ml:12** «5 $ at risk» → "5 $ at risk, at most 500 $ a lot: 3.6 $ at risk at 2.5 – 3 %, 4.5 $ at 3 – 4 %".
8. **ml:17-30** Drop rows 4, 8, 9 and put the price step in: "| 4 | price step / price, % | how coarse the coin is |". Row 3: "$ of the blow second / the coin's $ a minute over the 24 h **ending at the reference print**". Row 5: "$ against the blow from the extreme to the bounce print, that print included / $ of the blow second". Row 6: "range of the 10 minutes **ending at the reference print of the blow**, %". Row 7: "move of the hour **ending at the reference print**, with the blow, %". «ten» → "eight" in ml:8, ml:16 and ml:33.
9. **ml:9** → "Beside it, without a rule: the events of 5 % and more in thirds of the same prediction, and MAIN split by «a blow of 5 % of the same coin and side within 60 s, yes / no» (looks ahead, a label only: 106 yes, −384 $; 386 no, −254 $)."

## Development
- **If not here, the money of the blows is in how many large ones are reached, not in saving the small ones.** From 5 % on a trade wins in 51 % of cases with wins no larger than those of the small blows. The look with the best ceiling is stored: blows of 5 % and more on coins with a wick in the last 24 h or never listed, +591 $ [275..924] on 466 trades against +337 on 223 (seen days, model price, about 60 cuts looked at).
- For the small ones the useful label is not the $ but «will it grow to 5 % within the minute»: 106 of 492, far less noisy. Its use is to hold the order back for the larger blow, not to earn on the small one.
