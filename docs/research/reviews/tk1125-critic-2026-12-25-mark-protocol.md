# TK-1125 critic: the study of the mark price, its protocol and what fills it, 25.12.2026

**Verdict: FIX, 9 texts. The cut did its work: the best of about 150 cells was not taken for a rule. The closed half is now spent for every lot against the wave. The fine step is a label with a number, not a proof: its border was found on these very days.**

Read: `mark-study.md`, `mark-fade-draft.md`, `mark-anatomy-draft.md`, `mark-event-draft.md`, `own-mark-draft.md` (master 15a81024b); the anatomy's record 7e8b053b8; `mark-mechanics.md` 90a0720cb; `mark-spot.md` 35073fcb1; `mark-fade.md` and `read.txt` 96b201b02; H-543 .. H-548. Own count: `lots.tsv`, two single-file Rust readers.

Scope vs owner words: «пока ток начали проверь протокол исследования и наполнение» - protocol, filling and order only; no new rule, no new cell on the closed half beyond the loss of one hour that the brief asked about.
Speed first: stored lots only, 1.4 s and under 1 s a reader, no tape, no engine, no lock, no price after 18 December.
Drop basis: 7 conditions (LYNUSDT, last half hour before a delisting, the row reader's resets, 1 % in 10 s, push 0.3 %, hours without mark rows, lots without 500 $), 5 checked as detectors or counted, 2 only label (hours outside the store, resets over 15 %: 196 047 rows on the closed half, never opened).
False positive: rule 1 kept out (open + 0.350, closed + 0.156, band over zero). Open: the fine step read as confirmed; two batches at 5 % each make 9.8 %, not 5.
False negative: if rule 1's true size is 0.35 % the closed half said yes in 79 of 100, at 0.25 % in 51 of 100 (model, the measured band); the page promised near 100.

Labels: «measured» = counted on stored lots; «model» = a chance from a band. All fills are others' prints.

## 1. The protocol

**It works where it was used as written:** one frozen rule, another hand reads, lots equal one by one (3 774 of 3 774), blind count committed before the read, the word kept although a better row stood beside it. My own means from `lots.tsv` agree: all + 0.156, fine step + 0.438, the rest + 0.022.

| # | where it is broken or thin | measured | what it costs |
|---|---|---|---|
| 1 | **«Sees X %» is taken from the open half's spread.** That half has no crash minute | promised 0.12 - 0.14 %, came 0.35 % (rule 2: 0.057, came about 0.10). 13 blocks drawn from the open half give a spread of 0.050; the closed half's own is about 0.13 - 0.15 | every «sees X» of the study is 2 - 2.5 times too good for a half with such a minute: T1 «sees 0.21», the debt «1.3 %» |
| 2 | **Two reads, two Holm families.** Rules 1 and 2 were judged at 5 %; «a third is kept ... whatever rule 1 says beside it» gets a new 5 % | 1 - 0.95² = 9.8 % | the promise «at most four, judged together» is gone |
| 3 | **The third rule would go to an opened half.** Its stop, way out, size and entry moment are already printed there | 34 rows x 5 columns, and 13 blocks x 5 | a read of the traded form there proves nothing |
| 4 | The same critic found rule 1 and judged the anatomy; about 150 cells are one line of the ledger | ledger: 8 lines | harmless for the word (another hand, another half); the size of the open number was the best of many: it shrank from 0.350 to 0.156 |
| 5 | Rows without a word will be read as words | the note already carries the fine step in bold beside the word | text 4 below |
| 6 | **The four controls hold no control for the whole market falling.** Twins are matched by the coin's own speed, gap, $ | in the hour of 4 December the lot - 0.88 %, its quiet twin - 0.49 % (before fees) | «given back within 5 s» does not hold in such a minute, and no page says so |
| 7 | Bands by 3-day blocks: right, and the only thing that saw the crash | by coin-days alone the closed mean is + 0.156 [+ 0.03; + 0.27], a false yes | keep «the wider» |
| 8 | «Not decidable» has no next step | two of the four frozen questions so far | text 3 |

- The page changed after its SHA (PS-1556, 13 minutes before the read): six silent places, no rule moved, the code did it so already. Harmless.
- A B B A dealt by the runs of foretelling rows, not by crowds: block 22 alone holds 919 of the 4 013 lots (23 %). Dealing blind could not know it. No redeal.

## 2. Rule 1 and the fine step

**The hour.** 4 December 22 - 23 h UTC: 344 lots, 152 coins, 277 of them buys, - 301 % of a lot before fees. One minute, 22:47, holds 193 lots and - 296. All other 743 hours of the half: + 1 209. This is one event, not 344. It is a diagnosis: rule 1 without this hour is not a result, and nobody may print it as one.

**A filter on crowds would not have been chosen beforehand.** Open half, other coins with a lot in the 60 s before (known at the stamp), before fees: none + 0.43 (3 189 lots), 1 - 4 + 0.28 (466), 5 - 9 + 0.36 (36), 10 and more **+ 1.00 (69 lots, 2 blocks)**. On the open half crowds pay. So «leave out the falls of the whole market» would be written from the closed half's loss.

**What the fine step is.**

| question | count | reading |
|---|---|---|
| named before the read? | yes, by formula, in PS-1555; no earlier table of either half holds this split | not a pick after the fact. The note's line «seen after the read» is wrong for this row |
| is it a test? | no word, no place in Holm, no «sees X» | not a declared reading either |
| one of many rows? | 34 rows named. Over 13 blocks its mean stands 5.5 standard errors off zero: p about 0.0001, times 170 cells about 0.02 (model) | the number of rows does not explain it |
| better than the other coins? | fine less rest + 0.42 [+ 0.04; + 0.68] closed, + 0.32 [+ 0.18; + 0.45] open; the label dealt among coins gives as much in 0 of 10 000 on each half | the gap is there on both halves |
| only because it missed the crash? | without the hour the gap is + 0.29 | no; but see the next line |
| **was it in the crash?** | **5 lots of 344 in the hour, 3 of 193 in the minute** | its narrow band never met a falling market. «At least + 0.28» is a statement about ordinary days |
| **is the border independent of these days?** | **no.** L-1092 (23.12): «the border of 0.01 % was found on these days: not proven», 1 October - 18 December, the closed half included, on lots that also fade a stick | set before this study, not before these days |
| the same trades again? | 126 of 1 294 have a live lot of the same side within 10 s; the other 1 168 make + 0.497 | other trades, same coins and days |

So: **a label of our own with a number on both halves; a candidate for new days with one rule and one word.**

**The sentence for the owner:**

> «Против волны марка, отложенная половина дней: +0,16 % на лот после комиссий, от −0,11 до +0,39, не решено. Больше всего съела одна минута 4 декабря, когда падал весь рынок. На монетах с мелким шагом цены +0,44 %, от +0,28 до +0,59. Но границу шага мы нашли на этих же днях, а в ту минуту на них пришлось 3 лота из 193. Это кандидат, решат только новые дни.»

Not to be said: "confirmed on the closed half"; "works on the coins we trade"; "works without 4 December"; "the wave does not pay".

**What may NOT be done with the closed half now**
1. No second read of the lot against the wave: no fine step as a rule, no 60 s, no «a blow over within the hour», no «no live lot beside», no push border, no day or hour left out.
2. No choice of a stop, a way out, a size, an entry moment or a crowd filter from its rows; the traded form is not sent there.
3. No pooling of the halves into one mean with one band as a proof.
4. Still allowed: byte checks of the reader; mechanics blind to price (M3, the wall's clock, forecasts of the row); a question whose lots were never opened there (T5, the wall), as a rule of its own.

## 3. What fills it

| question | state by the page | what it really is |
|---|---|---|
| § 1, the clock, the cap, F1 | counted | **answered**, number and control |
| A1, A2: the wave pushes, given back | read | **answered on both halves** (rule 2 closed + 0.135 [+ 0.068; + 0.210]); not for a minute when everything falls |
| A3: is the last wave the end of the stick | «read» | **not answered.** First / second / later row + 0.20 / + 0.28 / + 0.46 is told; whether the stick ends there is not. T2 was the test, its sign went the other way, sees 0.57 |
| M1, M4 | counted | **answered**; contracts on stocks do not follow the clock (0.27 in the window) |
| M2, the 5 % of the index | «counted» | **half:** three coins; the line stands somewhere in 2.5 - 5 %; jumps not decidable |
| «почему там именно 5%» for our entry | - | **not asked at all.** M2 speaks of the exchange's rule, nobody laid our lots over it |
| **M3: stops set by the mark, the wall's own step** | not in the table of § 5 | **missing, no count** |
| F2 | counted | **answered**, bands present |
| F3, «ведущий спот … или агрегат» | «being counted» | the aggregate leads as a reading (best in 163 of 191 coins); **no band drawn**, only hours of blows, weights of one day; Binance Alpha and MEXC absent, Gate without December |
| T1, T2, T3, T4 | not sent | right; T3 is «closed by its own gate», not «no» |
| T5, the wall | waits | nothing counted |

**Asked by the brief, one by one**
- **Coins without our futures in the index:** counted now, open half. Rule 1 at weight 0: **+ 0.323 [+ 0.23; + 0.42], 1 898 lots, 207 coins - half of all lots**; under 0.25: + 0.352 (817); 0.25 and more: + 0.441 [+ 0.27; + 0.63] (952). The push given back: + 0.20 / + 0.23 / + 0.26. The stick that drags its own mark (H-546) is not needed for the wave; a small extra is not told apart. The fine step leads in all three groups (+ 0.50 / + 0.57 / + 0.64), so it is not the weight in another dress. One more line of the ledger (12 cells).
- **When the exchange reads the mark (M3):** missing. The wave may be liquidations or stops; the push cannot be sized before that is known.
- **Open interest, liquidations' size:** open interest did not call our lots off (L-1117) and comes every five minutes. The size of the liquidations is known only inside the wave or after it. A label at most.
- **Hours outside the store:** unknown. The 5 026 hours make only the rows at the cap whole; rows of 1 - 2.9 % elsewhere are not seen. The random hours were read for the formula and not for the number of such rows; that set is no longer in memory, fetching it took 14 s.
- **A day of the whole market falling:** one minute on the closed half, two crowds on the open one, opposite signs. Not decidable on 79 days by any cut.
- **Another season:** nothing. Both halves are one autumn; weights are of 24 December. Whether the vendor holds second marks for February - July was not checked; `В-358` keeps those months closed until his word.

## 4. The order of what is left

| # | question | the cheapest count | what it sees | what it changes |
|---|---|---|---|---|
| 1 | Can our own 500 $ be had at + 250 ms? | open half, rule 1's lots against the stored books, fine step and the rest apart; lots without a book counted | the cost a lot to a few hundredths of a % | cost over 0.35 % (fine: 0.55): no trade, stop here |
| 2 | Do the row and the prints reach us by then? | the vendor's own arrival stamps on the same rows, 50 / 90 / 99 of 100; the recorder had rows at 206 ms, the spot venues' prints at 118 - 129 (median) | directly | the entry moment. At + 500 ms the fine step still made + 0.38 open, all coins + 0.22 |
| 3 | The traded form: stop, way out without a clock, one deposit | open half only, few cells, a page frozen for **new days** | 0.13 % on all lots, 0.17 on the fine step (model, no crash in it) | whether a lot exists at all; as it stands the 500 $ are lost once (894 $) |
| 4 | Does it hold? | new days, one rule, fine step, one word; **his word first** (`В-358`) | 39 days see 0.22 %, seven days 0.52 (model, no crash) | money or none |
| 5 | M3: who is thrown out by the mark | bursts of one side at + 50 .. 250 ms with and without a liquidation row, $ of each, blind, all days | shares to about 2 points (model) | size of the push before it comes; where a limit stands |
| 6 | The wall's own step (H-547), then T5 | 75 blows near the wall: ms of the first print past the old wall | 16 points (model) | when the order before the wall is moved |
| 7 | «Почему 5» for our entry | stored live lots by the gap futures / index at the fill, weight 0 against 0.25 and more | not counted: lots a cell first | a step at 5 % only with weight: the exchange's rule; none: our grid's number |
| 8 | F3 with bands; a live record of the venues | bands on the ready table; the record only if 2 says we are late, on his word | bands: minutes of work | our own mark, H-543 |

**Drop:** T1, T2, T4 in these forms; T3; more jump tests in M2; the weight as a gate (H-546); the rest of M1 and PREDICT's 1 % hours; the third slot on the closed half.

## 5. The bank and the Chronicle

| row | stale | should say |
|---|---|---|
| H-543 | «register the page, step 1» | steps 1 and 2 done; spot sum foretells 0.27 of the next row; next: 4.8, then T5 |
| H-544 | «the anatomy, then T1 / T2» | the wave pushes + 0.270, given back in 5 s, both halves; T1 not sent; next: M3 |
| H-545 | in work / new, «if liquidations are bunched» | they are; T2 the other way (sees 0.57), T3 23 lots a grid: a label, not pursued in this form |
| H-546 | «new» | M2: three coins; rule 1 the same at weight 0 (open half) |
| H-547 | «new» | stays, count 4.6 |
| H-548 | open half's number only, «closed half once, then the traded form» | closed + 0.156 [- 0.107; + 0.387], not decidable; fine step + 0.438, border found on these days; next: 4.1 |

Missing rows: stops set by the mark (M3); the index's own limit of 5.000 % a row (633 steps, 109 coins, passed by 407 others); why our entry's number is 5; rule 1 on the fine step as a hypothesis of its own for new days.
Missing entries in the Chronicle: results of the anatomy, the mechanics, the spot, rules 1 and 2 (four). Each with its own «not checked».

## Texts

1. `mark-study.md` § 3, second point, replace the first sentence: "One family of at most four rules; each is judged at 5 % / 4 whenever it is read. **After 24.12, 21:12 UTC the closed half is open for every lot against the wave: no rule about it goes there again.**"
2. § 4, last sentence: "A half sees 0.35 % a lot for rule 1 (measured, closed half). An X from the open half's spread is a lower edge: that half has no crash minute; write it as «sees X % without a crash, about 2.5 X with one»."
3. § 4, add: "«Not decidable» always carries the count that would decide it and its days. If X is not smaller than the effect the rule was sent with, the test was too weak, and the rule is neither better nor worse for it."
4. `mark-fade.md`, "What stands against it", third point: "The fine step was named on the page before the read, without a word; its border was found on 1 October - 18 December, these days included; 5 of the 344 lots of the crash hour are its own. A candidate, one word on new days. «A blow over within the hour» and 60 s: rows of the same read, no more."
5. `mark-fade.md`, add there: "4 December 22:47 UTC: 193 lots in one minute, - 1.53 % a lot, quiet twins - 0.51 (before fees). In a fall of the whole market the push is not given back in 10 s."
6. `mark-fade-draft.md`, the sentence «A third is kept for the traded form»: struck by an amendment: "The traded form is found on the open half and goes to new days."
7. `mark-study.md` § 5, rows: M3 "not counted"; A3 "not answered"; F3 "a reading, no bands"; rules 1 and 2 with their closed numbers; "why 5 in our entry: not asked".
8. § 6, ledger, lines: rule 1 by our futures' weight (12 cells, + 0.32 / + 0.35 / + 0.44); by the crowd in the last 60 s (4 cells, 10 and more + 0.93 after fees on 69 lots). Both open half, 25.12.
9. § 4a: replaced by the table of point 4 here.

## Development

- Best working form: rule 1 on the fine step. Both parts of it repeat: the push is given back (rule 2, both halves), and the fine step gives more of it (both halves, three weight groups).
- What to try: a limit as the way out, because a push given back in 5 s is a place and not a time; one lot at a time over all coins, which cuts the closed half's furthest fall from 2 436 to 894 $ (the note's table): not enough on 500 $, so a stop is needed beside it.
- The crash minute is a question of its own: when the whole market falls the wave goes on. Our live lots stand in the same minutes. The open half's two crowds and older falls would tell, on new days only.

## Not checked

- Entry on the book, arrival, any stop. The vendor's marks for other months. The code of `mark-fade` (no verifier yet; I recounted the means only).
- How many fine-step coins had mark rows in the crash hour: their absence may be the store's, not the market's.
- The coin's weight is today's. The crowd is counted on lots, not on the market's own fall.
- The mechanics and spot notes: tables read, nothing recounted.

## Reproduce

srv `/data/tk1125/critic-small/mk.rs`, `wt.rs` (`rustc -O`, argument `lots.tsv`; `wt` also `mark-mech/tables/stored/coins.tsv`), outputs `mk.txt`, `wt.txt`; copies in `kb/task/TK-1125/mark-protocol-critic/`.
