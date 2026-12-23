# TK-1125 critic: H-534, the order at the exchange's own wall (`bound-order-draft.md` @ fdd8a67eb), 24.12.2026, before registration

**FIX, 8 texts. The wall is real as far as it can be seen, but it walks: about 0 % in the first second after the blow, 0.7 % after two, 5 % after five. The minute mark draws it in the wrong place, an order that stands still is filled when the wall has left it, and the fills are too few to see less than about 1 R.**

Scope vs owner words: «как взять палку ближе к ее концу» is met, this end is known before the stick. «Действительно ли  причина в магическом числе» is not answered by it: no blow of the list is on a coin with a wall at 5 %.
Speed first: stored tables, three scripts of seconds, one pass over the recorded mark stream of 8 and 9 December (awk, 2 threads); no run, no pass over the tape.
Drop basis: 3 conditions, 0 checked as detectors, 0 only label; LYNUSDT is the owner's word, no signal and «the price is already there» are ours and get counted.
False positive: n/a - a protocol before the run.
False negative: n/a - a protocol before the run.

## 1. The mechanics
- **The rule is Binance's own:** a buy passes at or under mark x `multiplierUp`, a sell at or over mark x `multiplierDown` ([definitions](https://developers.binance.com/docs/derivatives/usds-margined-futures/common-definition)). So our sell just before the upper wall is accepted. It is checked when an order is sent: an old bid may stand beyond the wall after the mark has come back. That is the one other way to a print beyond it.
- **«The mark moved in all 56, in 55 it covers the excess» proves little.** At walls that do not exist the mark's extreme of the minute covers 87 % (10 %: 304 of 350; 12.5 %: 154 of 180), at the real one 98 %. The mark follows any big stick.
- **The stream does show it** (our recorded one-second mark, 19 blows of 8 % and more on 8 and 9 December). Two of them ended beyond the minute's wall: HEIUSDT by 1.39 %, IOTXUSDT by 9.66 %. From the mark of the last second both ended **0.10 % and 0.04 % before the wall.** Two blows, no more.
- Of the 81 blows that end at the wall or beyond, 47 are over 0.25 % beyond, 26 of these within 1 s of the first print of 2.5 %, when the mark has hardly moved. In all 26 the price had already gone the blow's way before the blow, by 0.35 - 13 % from the minute's mark. An old mark explains them; a broken wall is not needed.

**Is the minute mark good enough: no.** At the blow it is off by 0.08 % (median), by more than 0.25 % in 4 of 19, by 1.6 % at most, while the order stands 0.1 % before the wall. Inside the blow's own minute the mark goes 13 % the blow's way (median of 70), nearly all of it afterwards. I agree with the second-by-second stream of the vendor. **A row is known later than its stamp says:** all rows carry the whole second, and on our own line they came 207 ms after it when trades came 116 ms after theirs (medians of 20 000 stored lines). So next to Binance a row is about 90 ms late, not 4.

**The wall walks by a rule too.** The mark is the median of the index with funding, the index plus the mean basis of 30 s, and the contract's price ([Binance](https://www.binance.com/en/support/announcement/detail/c00588a7e8504b3eb28d02a2da00530b)). A stick of 15 % that stands adds about 0.5 % a second even if the spot does not move (model). Measured after the blow, medians of 19:

| seconds after | 1 | 2 | 5 | 10 |
|---|---|---|---|---|
| the mark went the blow's way, % | 0.01 | 0.73 | 5.2 | 8.5 |

So «beyond it the reason is gone» is not right: beyond it the reason has moved on. A still order sells to those whom the walked wall lets through.

## 2. Selection and power
- Signal of 5 % in 1 s: 58 of 70 blows at the wall have one, in **30** the extreme comes later than 4 ms after it. So at most 30 fills inside the stick, plus the later touches in the same second (99 touches against 70 extremes).
- Signal of 2.5 % in 1 s, the list that exists: 47 of 81 later than 4 ms.
- The listed extreme is the one before the first bounce of 2 %. In 170 of 775 blows the stick went over 0.1 % further, in 68 over 1 %. The crowd stays with the full extreme: 4.11 instead of 4.03.
- Spread of R at a stop of 1 %: 2.5 (stored lots of 1504 under that stop). Seen at 80 %: 1.4 R with 25 fills, 1.1 with 40, 0.9 with 60. **«25 fills» is not a bar, it sees nothing under 1.4 R.**

## 3. The stop
- By the thesis the stop stands just behind the wall, 0.25 % from the entry. It cannot live: 5 $ would need about 1 700 $, the cap is 500 $, and fees with slip take half of such a stop.
- **Main cell: 1 %.** It is the smallest stop where 5 $ fit under 500 $; costs are about 0.15 R. It means «the wall has walked by 0.9 %», about two seconds.
- 37 of the 81 blows (46 %) go 1 % past the entry by themselves. The winners must then bring about 1 R after costs; the best point within 1 s is 5.9 %. Not hopeless, not given.

## 4. Placebo walls
Not fair, and one is empty. A wall at 0.8 of the bound (12 %) is reached by 166 blows on 86 coins, at 1.2 (18 %) by 13 on 13 coins: «above both in the point» is a coin toss. 18 % is also behind the real wall, reached only after it has walked. The fair neighbours are the same rule 2 % and 3 % before the wall. From the stored table:

| level against the wall | -3 % | -2 % | -1 % | **the wall** | +1 % | +2 % |
|---|---|---|---|---|---|---|
| blows that reach it | 210 | 164 | 128 | **81** | 37 | 25 |
| of them 1 % further | 78 % | 78 % | 63 % | **46 %** | 68 % | 76 % |

This row is the best evidence of the page so far, better than 0.39 against 2.31: a dip at the wall and nowhere else. It is seen on the same days and by the minute mark. The same blow must not be its own pair: a blow that reached the wall has always gone 2 % past the level before it.

## 5. The word
31 blows made the thesis, the count and the look are on the same days. A cell that wins here has been described, not tested; one that loses here on its own days is a strong no for this form. So the page may refute, it may not nominate.
Left out on the page: our own lots at the wall made **-0.50 R [-1.90, +0.88]**, 4 lots a grid. It says nothing, but it stands against the page and belongs there.

## Texts
1. «The mechanics», last two sentences → «So above the wall nobody can send a buy until the mark moves. It does move: the mean basis of 30 s alone carries it about 0.5 % a second after a stick of 15 %. The end written in the rules holds for a second or two.»
2. «What the count says», added → «At walls that do not exist the mark's extreme covers the prints beyond in 87 %, so that is no proof. Our own lots at the wall: -0.50 R [-1.90, +0.88], 4 a grid.»
3. «Thesis», from «Why» → «Why: at the wall the aggressor is cut off by a rule and not by a mood, for as long as the mark stands. If it is false, the price goes 1 % past our level as often as past a level 2 % before the wall.»
4. «Wall» and «Order» → «**Wall** = mark x (1 +- bound), the mark = the last row of the vendor's one-second stream known by then (event time + 95 ms). **Order:** at the first print of 2.5 % in 1 s, one post-only limit 0.1 % before the wall, 4 ms flight, refused when the price is already there. **It follows the wall:** with every new row it is moved to 0.1 % before the new wall, 4 ms later. It lives by the MACD 6/52/21. Beside: the signal of 5 %; an order that stands still.»
5. «Stop, main» → «**1 % beyond the entry**, the smallest where 5 $ fit under 500 $, market 4 ms late. Beside: 0.5 %, 2 %, the live quarter of the way.»
6. Order of work, new point 0 → «**The wall by the second, before the engine.** For the 775 blows, full extreme: prints more than 0.1 % beyond the wall of the last row before them, expected none but old bids; the crowd of H-503 again; the share that goes 1 % on at the levels -3, -2, -1, 0, +1 %. If more than one in ten of the blows at the wall prints beyond it by over 0.1 %, the thesis is wrong and there is no engine.» Point 1, last sentence → «When 2.8 standard errors of R are over 1 R (about 50 fills) the page has rows and no word.»
7. Point 2 → «**Neighbours:** the same rule with the level 2 % and 3 % before the wall, following it the same way; the lots of the wall against theirs together, one band by 3-day blocks; ms from the signal to the fill beside each.»
8. «Word» and «Reading» → «One cell, one try. **«Stands on its own days»** = R a lot above zero with the wider band and above the neighbours with the band of the difference. That is a description: these days made the thesis. It is told to him as one, and nothing is traded on it before days not seen (В-358: his word opens them). Refuted: the band reaches no higher than +0.1 R, or the neighbours do as well.»

## Development
- **The wall for the live rule:** the distance from our order to the wall of that second is a mark for the lots we already take. Point `wall` of H-535 asks it (Part 2, 3: mostly the size of the blow again).
- The wall as the exit's friend: a stick that stands at the wall falls back or gets a new wall in the next second. If the second-by-second count shows which, the row after the fill decides whether to stay.
- Coins with a wall at 5 % (17) and 10 % (83) meet it more often; 13 blows are too few here, new days add.

## Not checked
- The vendor's stream was not opened; the check used our own recording of two days. IOTXUSDT and HEIUSDT are the only two blows beyond the minute's wall in it.
- «The two numbers are the same on 517 of 517» is taken from the page, the settings of October as well.
- The spread of R is that of the live lots cut at 1 %, not of lots at the wall.
- The size of slip at the wall, when buyers are cut off and the book is empty on their side.

## Reproduce
`exchange-bound/bound-blows.tsv`, `bound-limit.tsv`, `bound-lots.tsv` @ 981968a41; `who-blow/marks25.tsv` (full extreme, its ms); `lev2/x1/p0/blow-orders.tsv` (5 % signal); `lev2/out/f1/lots.tsv` (spread of R); srv `/data/collect/binance/data/2026-12-0{8,9}/mark00-*.tsv.zst` (column 5, time = receipt less lag).

# Part 2. H-535, the stick against the spot (`spot-follow-draft.md` @ a93842c18), 24.12.2026, before registration

**FIX, 8 texts. The spot does come after the stick, and fast: the index has covered half of the way in 51 % of the blows within 5 s. But 70 % of our lots are filled before it can show anything, so `alone` at the send is only the premium before the blow. And leaving at a half of the way would close the lots that win.**

Scope vs owner words: «а спот? давай развивать тему в сторону спотов если речь про марк прайс значит механика на спотах» is kept; the index is a mix of venues, not one spot, and the page says so.
Speed first: stored tables, four scripts of seconds, one pass over our recorded stream of 8 and 9 December (75 blows of 5 %, 27 coins); no run, no pass over the tape.
Drop basis: 2 conditions, 0 checked as detectors, 1 only label (no row within 3 s, counted); LYNUSDT is the owner's word.
False positive: n/a - a protocol before the run.
False negative: n/a - a protocol before the run.

## 1. Our own futures inside the index
- **A gap cannot be faked by it.** With a weight w of our own futures F and the rest S: index = w F + (1 - w) S, so F - index = (1 - w)(F - S). The own weight shrinks the gap, it never makes one and never turns its sign. Marks built on the gap are safe inside a coin; between coins they are scaled by 0.6 - 1.
- **A move of the index can be faked.** At w = 0.4 «the index covered a half of the way» with the futures still at the extreme means the others went 17 % of it; at 0.27 it means 32 %. So step 4 as written may leave on our own echo.
- In the first second the echo is not there: the first row after the blow has moved by 0.00 of the way (median; upper quarter 0.06). Binance's help also says a venue over 5 % from the median of all is capped or gets no weight ([one version](https://www.binance.com/th/amp/support/faq/360033525071/), [another](https://www.binance.com/en-GB/support/faq/margin-trading-index-price-explained-52b5970fc4e54994a7869d9b0db13754); which one is in force is not confirmed).

## 2. What the spot does (75 blows, our stream)

| seconds after the blow | 1 | 2 | 5 | 10 | 30 | 60 |
|---|---|---|---|---|---|---|
| index, share of the way, median | 0.00 | 0.17 | 0.41 | 0.58 | 0.59 | 0.62 |
| blows with a half covered | 1 % | 15 % | 51 % | 65 % | 77 % | 83 % |
| blows with three quarters covered | 0 % | 3 % | 23 % | 45 % | 63 % | 67 % |

(with the own futures inside.) What the spot does it does in ten seconds, and it mostly stays there.

## 3. Which marks can act
| lots of a grid, fine step, 409 with LYNUSDT out | lots | R | R a lot |
|---|---|---|---|
| filled within 20 ms of the blow print | 177 | +143 | +0.81 |
| 20 ms - 1 s | 108 | +53 | +0.49 |
| 1 - 2 s | 41 | -2 | -0.05 |
| later than 2 s | 83 | +14 | +0.16 |

- **`alone` is not what it says.** Between the first moving print and the send a new row falls in only 17 % of the filled lots, and that row has hardly moved. In the rest the last index is from before the blow, so `alone` = 1 + the premium before the blow over the way. That is H-478 («не ясно») again; the premium is +0.05 % (median, -0.5 to +1.3 % for eight in ten). Against the size of the blow it is worse still: the same premium over a longer way.
- **The case speaks against the thesis.** POWERUSDT 11 December was filled at 14:25:24.778 and stopped 4 ms later. No row could have come. And the index had stood still: by the thesis this is the stick to fade, and it is the worst trade of the set.
- **`wall`** at the send = the bound less the way less the premium. On coins with 15 % it is the size of the blow with the sign turned. The dip of H-534 sits within 0.25 % of the wall, about 4 lots a grid: a rank correlation does not see it. A row.
- **`spot first`:** 60 s is not natural, the spot's whole answer takes 10. And the index also rises when the futures had risen before (own weight, arbitrage), which H-488 has asked as `m1`. The question is whether the spot led: the index's move **less the futures' move** over the last 10 s, that is, how much the premium fell. By the formula in § 1 the own weight only scales it.
- **Where the spot can really act: the 124 lots (30 %) filled later than 1 s.** They bring 12 R of 207. For them rows after the blow are known, and the order can still be taken back.

## 4. Leaving when the index has covered a half
Yes, it cuts the lots that win. The spot comes up while the futures come down, both are how a good fade closes.

| open so long after the blow | later in minus | later in plus |
|---|---|---|
| 2 s | 59 lots, -65 R | 175 lots, +333 R |
| 5 s | 35 lots, -38 R | 206 lots, +373 R |
| 10 s | 13 lots, -8 R | 139 lots, +215 R |

(sorted by their result, known only later: a ceiling.) At 5 s the rule has fired on about half of the blows. It can save 38 R there and stands in the way of 373. The big losses, -137 R of the lots closed within 2 s, are over before the second row.
It is also early by the owner's own ratio. The stop is a quarter of the way. At a half covered the spot is still two stops of profit away from an entry at the extreme. The reason is gone when the way left is not longer than the stop: **three quarters covered**, without the own futures.

## 5. The delay of a row
All rows carry the whole second and come about 90 ms later than a trade of the same stamp (our line: 207 against 116 ms, medians). «Event time + 4 ms» gives the robot 90 ms it does not have. Few fills hang on it, but `spot came` below is made of them.

## 6. Power
Correlation seen at 80 %, model, before clustering:

| | all days | one half |
|---|---|---|
| fine step, 409 lots, Holm over 3 | 0.16 | 0.23 |
| every contract, 1 315, Holm over 3 | 0.09 | 0.13 |
| every contract, 1 315, Holm over 2 | 0.085 | 0.12 |
| lots filled later than 1 s, about 400 of 1 315, Holm over 2 | 0.15 | 0.22 |

Marks of this strategy have shown 0.05 - 0.1 at best. So every contract is the main sample and the fine step the row, not the other way round. 0.09 is about 0.35 R a lot between the upper and the lower third.

## Texts
1. «The mechanics», added → «Binance's own futures stand in the index with 0.2 - 0.4. A gap between futures and index is only shrunk by them; a move of the index can be their echo. So marks are built on the gap, and every move of the index is printed twice: as it is, and without them, (index move - w x futures' move) / (1 - w), w = today's weight, 0.4 where it is not known.»
2. «The case» → add: «The lot was filled at 24.778 and stopped 4 ms later: no row of the stream could have helped it. The index had stood still, so by the thesis it was a stick to fade. One case against.»
3. «Object», last sentence → «A row is known from its event time + 95 ms.»
4. Step 3, the three marks → «Two tests, Holm over 2, every contract the main sample, the fine step a row. **`spot first`** (known at the send, all lots): the index's move less the futures' move, the blow's way, over the 10 s before the first moving print, over the way of the blow; beside, 60 s. **`spot came`** (lots filled later than 1 s after the blow print): the part of the gap the index has closed by the last row known before the fill, without the own futures. Held beside each: the blow's size, the futures' own move of the minute before, and for `spot came` the time to the fill. Rows, no word: the premium in % before the blow (this is `alone`), `wall`.»
5. Step 4 → «**The open lot:** leave at the first row where the index without the own futures has covered three quarters of the way, so that no more than one stop is left to earn (4 ms later, own side's print). Beside: a half, the whole way. The gain is split into lots in minus and in plus at the live exit, only the first counts for it (В-363). Ceiling, known now: 59 lots a grid with -65 R are open 2 s after the blow. **The waiting order:** taken back at the first row where the index has covered a half; the lots it would have filled, their R.»
6. Step 5 → «This is point 0 of H-534, counted there once.»
7. Step 2, added → «The same for the blows whose order was filled and for the others apart; the median path stops at 60 s. Our own recording of 8 and 9 December, 75 blows: 0.17 / 0.41 / 0.58 of the way after 2 / 5 / 10 s. The vendor's rows must give these back on the same blows (gate).»
8. «Reading» → «Seen days. «Candidate» = a test of step 3 with Holm p under 0.05 on every contract and the same sign in both halves, or step 4 with the paired sum above zero, the band off zero **and** the gain on the side of the lots in minus. No correlation of 0.09 seen on all lots is «smaller ones are not excluded», not «the spot says nothing».»

## Development
- **Where the spot stops is where the price goes.** After 10 s the index stands at 0.58 of the way and stays: so the fade has on average 0.4 of the way to earn, less than two stops. A target at the index, moving once a second, is an exit with a reason and without a clock. It costs one more reading of the same rows.
- The late fills are the weak part of the live rule by themselves: 124 lots, 12 R. Whether the spot had come by then may be what divides them.
- One venue is faster than the index: Binance's own spot trades where they exist (8 % of the lots) or Gate and Bitget. If the index's rows help the late fills, the venues' trades could help the early ones.

## Not checked
- The vendor's file was not opened; the weights of October - December are unknown.
- The two days of 8 and 9 December stand in for all; the futures' own path after the blow was not laid beside the index.
- R of the lots by the state of the index: not looked at, on purpose.
- The table of § 3 is the fine step of one grid; the late fills on every contract are scaled by the same share.

## Reproduce
srv `/data/collect/binance/data/2026-12-0{8,9}/mark00-*.tsv.zst` (columns 5 mark, 8 index; time = receipt less lag), `stats-mark00.jsonl`, `stats-trade00.jsonl` (`lag_p50_ms`), `lev2/x1/p0/blow-orders.tsv` (cell 1504), `lev2/out/f1/lots.tsv`, `who-blow/marks25.tsv` (first moving print).
