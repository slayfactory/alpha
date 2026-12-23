# TK-1125 critic: H-534, the order at the exchange's own wall (`bound-order-draft.md` @ fdd8a67eb), 24.12.2026, before registration

**FIX, 8 texts. The wall is real as far as it can be seen, but it walks: about 0 % in the first second after the blow, 0.7 % after two, 4.5 % after five. The minute mark draws it in the wrong place, an order that stands still is filled when the wall has left it, and the fills are too few to see less than about 1 R.**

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

**Is the minute mark good enough: no.** At the blow it is off by 0.11 % (median), by more than 0.25 % in 5 of 19, by 1.6 % at most, while the order stands 0.1 % before the wall. Inside the blow's own minute the mark goes 13 % the blow's way (median of 70), nearly all of it afterwards. I agree with the second-by-second stream of the vendor.

**The wall walks by a rule too.** The mark is the median of the index with funding, the index plus the mean basis of 30 s, and the contract's price ([Binance](https://www.binance.com/en/support/announcement/detail/c00588a7e8504b3eb28d02a2da00530b)). A stick of 15 % that stands adds about 0.5 % a second even if the spot does not move (model). Measured after the blow, medians of 19:

| seconds after | 1 | 2 | 5 | 10 |
|---|---|---|---|---|
| the mark went the blow's way, % | 0.01 | 0.67 | 4.45 | 8.5 |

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
4. «Wall» and «Order» → «**Wall** = mark x (1 +- bound), the mark = the last row of the vendor's one-second stream known by then (event time + 4 ms). **Order:** at the first print of 2.5 % in 1 s, one post-only limit 0.1 % before the wall, 4 ms flight, refused when the price is already there. **It follows the wall:** with every new row it is moved to 0.1 % before the new wall, 4 ms later. It lives by the MACD 6/52/21. Beside: the signal of 5 %; an order that stands still.»
5. «Stop, main» → «**1 % beyond the entry**, the smallest where 5 $ fit under 500 $, market 4 ms late. Beside: 0.5 %, 2 %, the live quarter of the way.»
6. Order of work, new point 0 → «**The wall by the second, before the engine.** For the 775 blows, full extreme: prints more than 0.1 % beyond the wall of the last row before them, expected none but old bids; the crowd of H-503 again; the share that goes 1 % on at the levels -3, -2, -1, 0, +1 %. If more than one in ten of the blows at the wall prints beyond it by over 0.1 %, the thesis is wrong and there is no engine.» Point 1, last sentence → «When 2.8 standard errors of R are over 1 R (about 50 fills) the page has rows and no word.»
7. Point 2 → «**Neighbours:** the same rule with the level 2 % and 3 % before the wall, following it the same way; the lots of the wall against theirs together, one band by 3-day blocks; ms from the signal to the fill beside each.»
8. «Word» and «Reading» → «One cell, one try. **«Stands on its own days»** = R a lot above zero with the wider band and above the neighbours with the band of the difference. That is a description: these days made the thesis. It is told to him as one, and nothing is traded on it before days not seen (В-358: his word opens them). Refuted: the band reaches no higher than +0.1 R, or the neighbours do as well.»

## Development
- **The wall for the live rule:** the distance from our order to the wall of that second is a mark for the lots we already take, 1 300 of them and not 50. Point `wall` of H-535 asks it; it has far more power than this page.
- The wall as the exit's friend: a stick that stands at the wall falls back or gets a new wall in the next second. If the second-by-second count shows which, the row after the fill decides whether to stay.
- Coins with a wall at 5 % (17) and 10 % (83) meet it more often; 13 blows are too few here, new days add.

## Not checked
- The vendor's stream was not opened; the check used our own recording of two days. IOTXUSDT and HEIUSDT are the only two blows beyond the minute's wall in it.
- «The two numbers are the same on 517 of 517» is taken from the page, the settings of October as well.
- The spread of R is that of the live lots cut at 1 %, not of lots at the wall.
- The size of slip at the wall, when buyers are cut off and the book is empty on their side.

## Reproduce
`exchange-bound/bound-blows.tsv`, `bound-limit.tsv`, `bound-lots.tsv` @ 981968a41; `who-blow/marks25.tsv` (full extreme, its ms); `lev2/x1/p0/blow-orders.tsv` (5 % signal); `lev2/out/f1/lots.tsv` (spread of R); srv `/data/collect/binance/data/2026-12-0{8,9}/mark00-*.tsv.zst` (column 5, time = receipt less lag).
