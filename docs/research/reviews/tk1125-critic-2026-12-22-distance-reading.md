# TK-1125 critic: reading of the registered distance run (PS-1465) — FIX, 9 items; the three labels stand, the way back is twice as large as printed

Date 22.12.2026. Object: `kb/task/TK-1125/macd-exit/distance-reading.md` at e1ed8f167 (`rd` below). Own count from the walk files `/data/tk1125/keep-distance/read/walk.tsv`, `walk-twins.tsv` and my stored look; small scripts `/data/tk1125/critic-dist/w1.py` … `w8.py`, each under 10 seconds. Unit as in the protocol: one 500 $ order, real book, grids 0 and 500 / 2, 3-day blocks, 4 000 draws. All days are seen. **With the nine texts below it is a PASS; the code line of item 1 goes to the verifier with the reader's branch.**

**What repeats exactly:** trades (2 039.5 / 1 267.5 / 1 421.5 / 1 695), every level and difference of § 2, the ladder's dollars, the led pair. My bands differ by a few dollars (other draws).

## 1. The labels

| question | verdict | what is missing |
|---|---|---|
| MAIN 1, D6 − D0 | right on both sides | the widened band by side |
| MAIN 2, D1 − D0 | right; the longs are at the edge | widened lower edge of the longs +4 $ (−5 with my draws); 2.8 SE 213 against +227 |
| MAIN 3, level of D6 | right | 2.8 SE by side: longs 615, shorts 774 |
| D6 against D1 | **«weaker» is right** | the fault is in my own bar: a band wholly below 0 could still pass as «the same». The edge moves from −393 to −383 with the draws, the mark is −393, so the 2 $ mean nothing |
| D7 | right by the letter (+514 above 393) | being late in everything costs 272 $ [81..476], a third of the rule |
| D8 | **half right** | the sum: distance. Shorts: depth alone gives +301 [53..567] of their +560; D1 − D8 for shorts +259 [15..494]. Longs: depth −111, all of it is distance |
| D13 | right | D6 − D0 is not printed there: +538 [335..740]; level of its shorts +34 |

Holm is promised in PS-1465 and absent: p below 0.0001, below 0.0001 and 0.0025, all three hold.

**«In every month, on both sides» (`rd:63`) is more than the days show.** D1 − D0 by month +398 / +318 / **+70**, December [−18..177]; D6 − D0 +256 / +254 / **+25**, December [−61..102]; with the new-impulse re-entry December is −58. The level of D1 is good in December because the plain ladder is.

**The mechanism holds for shorts, not for longs.** The rule does not remove 772 trades: it drops 1 232 and takes 460 others, nearly all of them a later rung of the same ladder.

| D1 against D0 | dropped fills made | new fills make |
|---|---|---|
| short | −555 $ (658) | +5 $ (233) |
| long | **+9 $** (574) | **+236 $** (227) |

For shorts the crept-up limit is the bad fill. For longs it is a zero fill that occupies the order; the gain is the deeper rung that gets it instead.

## 2. The engine against the look, and the unseen lots

| | engine | look | engine − look, by block |
|---|---|---|---|
| D6 − D0 | +534 | +557 | −23 [−70..18]; longs −3 [−31..29], shorts −20 [−57..10] |
| D1 − D0 | +786 | +746 | +40 [−17..102]; longs +17 [−29..62], shorts +23 [−8..56] |

No band is below 0, so «weaker than the look» does not apply. Of the one-order trades 1 208 of D1's 1 268 are the look's own fills; 60 are the engine's alone (+65 $), 24 the look's alone (+32 $). The look comes from the engine's stored fills of the same days: this proves the replay, not the rule.

Lots of the whole ladder that no stored fill of 4034 has: D1 158 a grid, +90 $ (positions of 1 lot 24, +66; 2 lots 55, +124; 3 – 5 lots 66, +17; 6 and more 14, −117); D6 84, −21 $ (6, +21; 24, +29; 44, −35; 9, −36). Scan lots missing in the engine: 2 and 5.

## 3. The way back: the sentence is fair, the table is wrong

- **A bug in the reader.** `read.rs:570`, `:737`, `:829` look up the twin by cell, grid, coin, side and millisecond. Several rungs often fill in the same millisecond; the last one overwrites the first, and the one-order trade is compared with a deeper lot. With that key I get the printed table to the dollar (−1 471, +80, 3.0 not stopped); with the lot's price in the key the way back is **twice as large**:

| | beyond −5 % (all) | with a twin | their $ | the twin's $ | way back | of the cell | long | short |
|---|---|---|---|---|---|---|---|---|
| D0 | 67.5 | 61.5 | −1 392 | −1 546 | **+155** [−28..327] | 47 % | +148 (25 %) | +7 |
| D1 | 64.5 | 58.5 | −1 307 | −1 461 | **+153** [−37..333] | 14 % | +144 (18 %) | +9 (3 %) |
| D6 | 67.5 | 60.5 | −1 346 | −1 517 | **+171** [−10..344] | 20 % | +151 (21 %) | +21 (15 %) |

- **The coordinator's sentence is fair and survives the bug.** What the rule added to the way back: D1 − D0 −1 [−44..43], longs −4 [−17..8]; D6 − D0 +17 [−17..58], longs +3 [−9..16]. The column «share of the difference» is my formula from the protocol, and it is a wrong one: it divides the whole way back of the cell by a difference that contains almost none of it. It goes out.
- **What the table does hide is the line itself.** −5 % is ours, he never named a depth. By my model (each trade beyond the line leaves at the line plus nothing, as the twins do on average at −5 %), at −3 %: D1 +411 of 1 116 (longs 21 %, shorts 81 %), D6 +487 of 864 (longs 31 %, shorts more than all), D0 +561 of 330. Exact, without a model: 28 trades of D1 stood 3 % and more in minus and ended in plus, +198 $. The rule makes this smaller, not larger, but **a good part of every level here lives on sitting out 3 %**.
- Losing trades are held longer than winning ones: 6.0 against 4.8 s in the median. That belongs beside the way back.

**Seconds in minus: need not hold the dollars back, the bug must.** They cannot exceed the hold: no losing trade of D1 or D6 lasted over 16.8 s, 95 % under 9.8 s; the longest winning trade 46.5 s. That bound is a true sentence today. The exact seconds need the price path, which the risk run has. The reading must say that PS-1465 asked for them before any dollar and did not get them.

## 4. The first sentence

Right, and not sufficient. It hides that one trade can cost what 14 average wins bring (mean win 5.6 $, worst −80 $ = 16 % of his deposit), and that the last month hardly shows the rule. «Earns» is nowhere used: good. Too much: `rd:46` (last sentence), `rd:63`.

**The only row «above 1 to 1» is not one.** 1.17 is per cent of each position's own money, so the win of a one-lot position weighs as much as the loss of a ten-lot one. In dollars the same ladder has **0.71** [0.58..0.89] (long 0.72, short 0.71): losing positions carry 2.67 lots, winning ones 2.10; positions of 6 and more lots lose −2 557 $. It also needs up to 5 000 $.

## 5. The missing pair and the unit of 1 to 1

- **Unit: one 500 $ order, in dollars.** «500 одна лимитка», deposit 500 $. A whole ladder counts only if all its rungs fit into the 500 $, one position at a time, and then in dollars: ten rungs of 50 $ give D14 +172 [−77..393] at 0.72, D1 +226 [38..410] at 0.53. No ladder row reaches 1.
- **The pair is known to 87 % from the stored lots:** 87.4 % of D12's trades stand in D14 with the led exit. There led − rule = **+172 [68..276]**, 2.8 SE 149; ratio **0.86** [0.74..1.04] at 62 % (longs 0.93, shorts 0.81); on four grids 0.87, +215 [107..322]. With the rest on the old exit: +1 155 [530..1 748] against +983.
- **So no registered pair now.** The two levers add up in dollars and do not reach 1 to 1; the led exit has 0.93 on all fills and 0.86 on the fills the rule keeps. The place for it is the risk run, where a stop defines the risk: one row, `kd=1;kw=e` on the first rung with the 1 % stop and the led form, beside the same row without `kd`.

## FIX list (exact text)

1. `src/wickentry/book/read.rs` (branch `t3/tk1125-book-rust`): the key of `Exits` gets the rung or the fill price of the lot; a test with two rungs filled in one millisecond. Then `rd:35-41` →
> | | trades beyond −5 % | with a twin | their $ | the twin's $ | way back | share of the cell |
> |---|---|---|---|---|---|---|
> | D0 | 67.5 | 61.5 | −1 392 | −1 546 | +155 (long +148, short +7) | 47 % (long 25 %) |
> | D1 | 64.5 | 58.5 | −1 307 | −1 461 | +153 (long +144, short +9) | 14 % (long 18 %, short 3 %) |
> | D6 | 67.5 | 60.5 | −1 346 | −1 517 | +171 (long +151, short +21) | 20 % (long 21 %, short 15 %) |
>
> The rule adds nothing to the way back: D1 − D0 −1 [−44..43], D6 − D0 +17 [−17..58]. The first print of this table was half as large: the reader took the exit of another rung filled in the same millisecond. The share of the difference is not printed: it divided the way back of the whole cell by a difference that holds almost none of it. **The line of −5 % is ours.** At −3 % (a model from the twins' slip) the way back is +411 $ of D1 and +487 of D6, against +561 of D0; 28 trades of D1 stood beyond −3 % and ended in plus, +198 $. So a part of the level lives on sitting out about 3 %, with the rule less than without it. No label of his exists yet for a share or for the line (he is asked).

2. `rd:42` →
> - «МПУ» / «МПП» in %, median · 5 % · 1 % of the trades: D0 −0.68 · −4.1 · −8.3 / +0.85 · +2.9 · +5.0; D1 −0.79 · −5.0 · −10.4 / +1.18 · +3.4 · +6.1; D6 −0.78 · −4.8 · −9.9 / +1.11 · +3.2 · +5.6. Worst 5 % by side: D1 long −4.3, short −5.5; D6 −4.2, −5.3; D0 −3.6, −4.5. The deepest −21.0 % in all three (AIN 04.10). **The rule does not remove the deep trades:** beyond −5 % 64.5 stay of 67.5. It drops 1 232 trades and takes 460 others, mostly a later rung of the same ladder.

3. `rd:44`, from «Seconds in minus» →
> Losing trades are held longer than winning ones (6.0 against 4.8 s). Seconds in minus are **not computed**, the table of fills has no price path; PS-1465 asked for them before any dollar, so this is a deviation. They cannot exceed the hold: no losing trade of D1 or D6 lasted over 16.8 s, 95 % under 9.8 s; the longest winning trade 46.5 s. The risk run prints them.

4. `rd:46`, last sentence →
> The unit is one 500 $ order, in dollars. The whole ladder with the led exit shows 1.17 only in per cent of each position's own money; in dollars it is 0.71 (long 0.72, short 0.71), since losers carry more lots, and it needs up to 5 000 $. Squeezed into 500 $ (ten rungs of 50 $, one position at a time): 0.72, +172 $ [−77..393]. **No row of this run reaches 1 to 1.**

5. `rd:20-24`: widened bands and 2.8 SE by side →
> MAIN 1 long ([−113..387]), 239; short ([200..594]), 188. MAIN 2 long 213, short 298. MAIN 3 long 615; short ([−670..950]), 774. Level of D1 ([249..1 983]). Holm over the three sums: p < 0.0001, < 0.0001, 0.0025, all hold; it decides nothing.

6. `rd:28-30` →
> - **D6 against D1: «weaker».** −252 [−391..−112] on two grids, −283 [−424..−138] on four; shorts −163 [−287..−48], longs −90 [−184..1] cannot be told apart. The protocol's «the same» would pass by 2 $ on two grids; that bar was badly made (a band wholly below 0 can pass it) and is not used.
> - **Distance or depth:** the control by depth, D8 − D0, +189 [−136..527]. For longs the effect is distance (depth −111). For shorts depth alone gives +301 [53..567], about half of their +560.
> - **Not a race, but speed costs:** late in everything, D7 − D0 +514 [248..783], above half of D1 − D0; against D1 it loses 272 $ [81..476], a third.

7. `rd:55`, add; `rd:63` →
> The differences by month: D1 − D0 +398 / +318 / +70 (December [−18..177]), D6 − D0 +256 / +254 / +25 (December [−61..102]), D12 − D11 +377 / +297 / −58.

> - **Works:** the engine repeats the look through the real book, on four grids and on one 500 $ order. For shorts the limit the price creeps up to is the bad fill: the dropped ones had made −555 $. For longs the dropped fills made +9 $; the gain (+236) comes from the deeper rung that gets the order instead. The gain is October's and November's; December shows almost none.

8. `rd:65-66`, from «the led exit together» →
> The led exit together with the rule was not run; 87 % of its trades stand in the stored lots: led − rule +172 $ [68..276], ratio 0.86 at 62 % of wins (longs 0.93, shorts 0.81). It adds dollars and does not reach 1 to 1, so it is one row of the risk run, not a run of its own.
> - **Engine against the look, block by block:** D6 − D0 −23 $ [−70..18], D1 − D0 +40 [−17..102]: neither is «weaker than the look». The look is made of the engine's own stored fills of these days, so this checks the replay, not the rule. **Lots the scan could not see:** D1 158 a grid, +90 $ (in positions of 6 and more lots 14, −117 $); D6 84, −21 $ (9, −36 $). They do not eat the gain. In the one-order reading 60 trades of D1's 1 268, +65 $.
> - The trades beyond −5 % without a twin (6 a grid in D0 and D1, 7 in D6) are in `unmatched.tsv`.

9. `rd:7`, after the second sentence; `rd:48`, add →
> One trade can cost 14 average wins: mean win 5.6 $, mean loss 7.3 $, the worst −80 $, 16 % of a 500 $ deposit. In December the rule added almost nothing (+70 of +786 $).

> D6 − D0 in the same reading +538 [335..740]; its shorts stand at +34 $.

## Record lines

- Scope vs owner words: «соответствующий риску профит должен быть тогжа» is not met by any row, and after item 4 no row pretends to it. «запрещено пользоваться пересидкой»: answered with a table that was half of the truth; after items 1 and 3 it is whole except for the exact seconds. «в анализе используй мпп и мпу тоже»: D1 only, now D0 and D6 as well. «лонги надо отделить от шортов»: the two sides turn out to gain for different reasons. «500 одна лимитка»: the unit is right, the ladder's 1.17 broke it.
- Speed first: no engine run and no pass over the tape; stored tables, under a minute in all. Fixing the reader and printing again is a run of `book read` alone.
- Drop basis: 10 conditions, 1 checked as detectors, 2 only label; the distance rule rejects 1 232 one-order trades (shorts −555 $, longs +9 $) and lets 460 others in. The twin's line of −5 % is ours and rejects nothing (control).
- False positive: 1.17 for the ladder (0.71 in dollars); a way back of 7 % (14 %); «in every month» (December +70, band across 0). Best month of D1 37 % (December), of D1 − D0 51 % (October).
- False negative: the bar «the same» would have kept D6 as equal to D1; the shorts' depth (+301) was written off as «distance, not depth»; the longs' second reason (the deeper rung) was not seen.
- Stability (VESSELS § 7): level of D1 +378 / +331 / +408, three of three; the difference two of three.

## Development

**What works and why.** One order stands in the ladder's way: whoever fills first holds the 500 $. The rule refuses the crept-up fill; for shorts that avoids a loss, for longs it hands the order to a deeper rung.
1. **Longs: test the reason directly.** If the deeper rung is the gain, a first limit placed deeper only for longs should give it without any distance; the control by depth gave longs −111, so it is the later fill that pays, not a deeper place in advance. That is worth one look over stored lots.
2. **Shorts: distance and depth together** (`kd=1;kw=e` with the 4 % floor): each alone gives +397 (D6) and +301; whether they add up is one cell.
3. **The risk run with D6 as the filter,** 1 % stop, led form: the only place where 1 to 1 can appear, because there the loss is cut.
4. **December:** the plain ladder earned +337 there and the rule could add nothing. What differs in the market of December is a question for the bank, not for another setting on these days.
5. Outsiders that stay: 1.5 % (+802), the new-impulse pair D12 (+983 at 0.76), the ladder of ten 50 $ rungs (+226 [38..410]).

Not checked: exact seconds in minus, the queue in front of the order, days outside October – December, the other tables of `book read` for the same key (levels, months and hold repeat; `tails`, `beyond` are taken from the lots themselves).
