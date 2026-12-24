# TK-1125 critic: H-491, a wild blow without a forced liquidation, before registration (23.12.2026)

Object: `kb/task/TK-1125/no-liq-exit-draft.md` @ 1284d031a. Counted on the stored lots of 1504 and the liquidation hours, small scripts, lots a grid (four grids / 4).
**Blind:** the mark was joined to no result and to no price after D. The base's final R was read only as one pooled spread.

**Verdict: DROP as written, by its own gate.** The cell holds **22 lots a grid** (gate 40) and 2.8 SE is **1.10 R** (gate 0.6). The question itself can be asked in another form, without a clock and with the books already there: § 7, ten texts.

Scope vs owner words: «таймер мне совсем не нравится. лучше макди покрути» - the draft leaves every lot at one age (fill + 2.2 s), a timer; § 7 moves the leaving to a MACD break. His «откат, закол хая, и возврат обратно под палку» is not in the draft: added as a row.
Speed first: stored tables only, each script under 40 s on 2 cores; no engine run, no download, no lock.
Drop basis: 7 conditions, 0 checked as detectors, 1 only label (OLD); the draft says «none» (§ 6).
False positive: n/a - a protocol before a run, no result read.
False negative: n/a - a protocol before a run; the chance to miss the told effect is in § 3.

## 1. Is D honest
- **Causal: yes, with two repairs.** The feed holds a row for one second: median lag 1.129 s, 90 % point 1.139 s, so L = 1.2 s. No lot of the object loses its row at that L. But L is taken from the object's own days; 20 - 30 September gives 1.146 s, the same 1.2.
- The whole feed was silent for over 60 s at D in 1 lot a grid (once for 2 h): the draft reads that as `none`.
- **A timer: yes.** All lots of the cell leave at the same age, whatever the price does.
- **The «+ 1.0 s» after the fill is wrong, and it came from my own edit 9 to PS-1496.** Withdrawn. 19.5 of the 96.5 `has` lots have only a row after the fill: the price went on against us and forced somebody out. That is the path of the trade, not the maker of the blow.
- **A causal form without a clock:** the quicker MACD the rule already has (6/52/21, the order's life) closes a lot without a row, the slow one (12/104/42) closes the rest. It is stored: cells 1715 and 1700 of `/data/tk1125/recheck/run`, the same entries, 1700 = 1504 in every stored lot (1 322 / 1 320 / 1 314 / 1 315).

## 2. Is NEW clean
- Of 793 NEW lots: 2 lie at one of the 71 site events without a feed, 3 at an OLD event of the other side, 43.5 in the same coin within an hour, 59.5 in the same minute as any OLD event. Of the 22 `none` lots none lies at a site event and 1 within an hour of one. No leak that matters.
- **NEW is not unseen.** `macd-exit/new-highs-liq.tsv` (in master since 23.12, 02:04) prints the mean R of the same blows split by «a liquidation inside the blow», by class. 348 of the 497 NEW lots open at D (87 of 118.5 wild) are the very same fills. I read its header and counts, not its R.
- **The draft's mark is not the mark of the hint.** Of the 26.75 OLD wild lots «without» by the told window, 17.75 are `has` by the draft's. A null here says little about the hint, a plus does not confirm it.
- Missing hours: 170 of 1 700 (10.0 %) with 12.3 % of the lots; wild 20 % there against 25 %, size 6.0 against 6.2 %, longs 49 against 52 %. A small lean to busy hours, no side seen.
- «1 173.5 lots whose hours have a file» is the count before the files are asked: with files it is **1 028.5**.

## 3. Power (spread of the base's real R, 1.8 R a lot, by coin-day)
| object, mark | none / has open | 2.8 SE none | 2.8 SE none less has |
|---|---|---|---|
| **draft:** wild, `ref_price` to fill + 1.0 s | **22 / 96.5** | **1.10** | **1.22** |
| wild, to the fill | 44 / 80 | 0.79 | 0.98 |
| every class, to the fill | 353 / 183 | 0.27 | 0.46 |
| § 7: every class, quick MACD break before the slow exit | **275.5 / 145** | **0.30** | **0.51** |
| § 7, wild only | 34 / 62.5 | 0.85 | 1.06 |

- The § 7 rows take the larger of the coin-day and 3-day errors. The spread of the difference of two exits is not read; the base's own stands in for it.
- The hint is -2.4 $ = -0.48 R held. Even if leaving saved all of it, the draft would see it in about 23 % of draws, 15 % after Holm (model). **The gate of 0.6 R is wider than the effect it looks for**, and it does not ask about test 2 at all.
- 22 `none` lots are 22 blows on 20 coin-days in 10 blocks; the four grids add nothing.

## 4. Does test 2 separate the mark from leaving early
Not at 1.22 R. `has` and `none` also differ in what is known at D (rank: 0.50 = no difference):

| | wild has / none | rank | every class has / none | rank |
|---|---|---|---|---|
| move of the minute before, % | 5.5 / 4.1 | 0.54 | 1.9 / -0.2 | **0.81** |
| noise of the hour, % | 0.18 / 0.31 | **0.29** | 0.16 / 0.18 | 0.45 |
| size of the blow, % | 5.9 / 6.9 | 0.40 | 6.1 / 6.2 | 0.47 |
| $ of the blow | 176 k / 63 k | 0.59 | 319 k / 160 k | 0.63 |
| median second, $ | 84 / 688 | 0.47 | 620 / 50 | 0.60 |
| move of the day, % | 22 / -6 | 0.61 | 17 / -10 | 0.63 |
| price step, bps | 2.5 / 2.4 | 0.50 | 1.8 / 2.1 | 0.47 |
| longs, % | 73 / 55 | | 61 / 41 | |

Side and class must be held equal; noise, $ of the blow and the median second stand beside. Where the lot stands in R at the moment of leaving: not counted (needs the tape).

## 5. The price at D
- **3 of the 22 lots have a stored book at D** (NEW open lots: 120.5 of 497). The base's own hours lay in a memory overlay that was removed.
- The charge for a lot without a book served 53 of 5 283 lots. Here it would price 19 of 22 at the model against a held side priced by the real book: not fair, and the page promises no download.
- § 7 needs none: 1 680 of 1 682 quick exits (four grids) are already walked through the book (`recheck/walk.tsv`).

## 6. What would mislead, and the drops not listed
- **Test 1 passes, test 2 does not:** the page would say «the liquidation does not matter». With 1.22 R it cannot know that.
- **Neither passes:** H-491 «не работает» by a band that misses the told effect in four draws of five.
- **Both pass:** partly because `has` holds lots marked by their own bad first second (§ 1).
- Drops: no file 145 lots; after the feed's end 147; OLD 235 (label); not wild 602, by a border of 3 % that is ours; closed before D 73 of 191.5 wild; LYNUSDT not counted; the gate itself.

## 7. Replacement texts
1. **Stop line, into the card** → "The draft of 23.12 stopped at its own gate before registration: 22 lots a grid (40 asked), 2.8 SE 1.10 R (0.6 asked). No money read. H-491 stays «new»."
2. **Mark** → "`has` = a liquidation row of the lot's coin and of the blow's side, trade time from the print of `ref_price` to the fill, received by the moment of the decision. `none` = no such row, while some row of any coin came in the 60 s before; else «feed silent», counted. L = 1.2 s, the feed's own delay, fixed on 20 - 30 September 2026 (90 % point 1.146 s)."
3. **Cell** → "A `none` lot of any class leaves at the first colour break of the MACD 6/52/21, if that break comes at fill + L or later and before its own exit. All other lots stay with 1504. Read from cells 1715 and 1700 of `/data/tk1125/recheck/run` and their walk; no engine run, no download. The periods are the ones the rule has for the order's life, ours, not moved."
4. **Object** → "1 028.5 lots a grid with liquidation hours (145 without, 147 after the feed's end), NEW 793; the quick break comes first and after L in 420.5: none 275.5, has 145, wild 34 / 62.5 (the critic's blind count)."
5. **What is known, add** → "The quick exit on ALL lots of the book loses 45 R [-76..-20] (recheck map, P15): the cell must win on `none` what the whole loses. `macd-exit/new-highs-liq.tsv` has printed R by a liquidation inside the blow on the same blows with another exit; 348 of 497 NEW lots are the same fills. The hint's window was another one."
6. **Tests** → "Holm, NEW only. (1) `none`: mean of (R quick - R slow) above 0, 2.8 SE about 0.30 R. (2) The same mean, `none` less `has`, inside side × wild / other, weighted by the `none` lots, above 0, 2.8 SE about 0.51 R. «Seen» = both, (1) above 0 in October and in November - December, without the best coin and without the best 3-day block. Wild alone is a row: 0.85 and 1.06 R, not decidable."
7. **Gate** → "Before money: 2.8 SE from the spread of (R quick - R slow) pooled over `none` and `has`. Over 0.5 R for test 1 or 0.6 R for test 2 → no word for that test."
8. **Words** → "Test 1 alone: «leaving early pays on lots without a row; that the row is the reason is not shown, under <2.8 SE of test 2> not excluded». Test 2 alone: «the row tells the two apart, leaving early does not pay». Neither: «not seen, under <2.8 SE> not excluded»; never «не работает» while the band reaches 0.3 R."
9. **Rows, add** → "His split: at fill + L the price is back inside the extreme («возврат обратно под палку») or beyond it («импульсный перехай»), beside `none` / `has`, two by two. МПП, МПУ and seconds held under both exits, `none` and `has` apart. Noise of the hour, $ of the blow and median second by halves. The mark with the window to fill + 1.0 s."
10. **Drop basis** → the seven lines of § 6 with their counts, instead of «none»; every row they take away is printed beside with its lots.

## Development
- **What works:** the feed is steady (1.13 s) and the mark is no background: ten minutes earlier only 1.5 of 118.5 wild lots have a row. As a mark known 1.2 s after the fill it is sound.
- **Next, in this order:** § 7 on the stored pair (minutes); then the same `none` / `has` with the other stored exits as rows; then blows of 4 % for more wild lots; new days for wild alone.
- **An outsider worth keeping:** `has` as the mark to HOLD longer. 62.5 of the 96 wild lots the quick exit would cut early have a row, so the thesis can be read from that side too.
- **His own question** (a poke and back under the extreme against a run through it) needs no liquidations at all and has every lot: a page of its own.
