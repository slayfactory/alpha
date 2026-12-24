# TK-1125 critic: H-540, what stands behind the extreme on the 3 - 5 % quick lots (`behind-draft.md` @ 6dd1022c4), 24.12.2026

**FIX, 7 texts. The page chooses its lots by the future. «Without a 5 % lot of the same coin and side within 60 s» throws out 135 of 498 lots a grid at -0.76 R, and in 134 of them the 5 % order was sent after ours: these are the sticks that still flew, the very thing the owner asks about. What is left earns +0.70 R a lot, and on it «a reason to refuse» cannot come out: 0 of 400 draws at the size once found, 2 of 400 even if the mark were worth a whole R. With all 498 lots and a straighter question first (did the blow go on to 5 % after our send: 250 of 498) the page can be answered.**

Scope vs owner words: «если она еще летит» - the page removes these lots, text 1 brings them back; «поискать в стакане» - the stored book is from before the stick in nine lots of ten (section 3), so it answers «what stood there», not «what the algorithm does now»; «ближе к концу» - section 6.
Speed first: two passes of 5 and 12 s on one core over the stored tables; no book fetched, no engine, no lock.
Drop basis: 6 conditions, 5 checked as detectors (the 60 s rule: selects by the future; the blow 3 - 5 % with 20 ms; the border; the book before the send; the stop past 10 % of the best), 0 only label, 1 reject (LYNUSDT); table in text 7.
False positive: 363 of the page's lots, 340 on coins and 208 on coin-days of the lots where +0.48 was found; the mark lies 0.57 between coins, so the same coins are ranked again.
False negative: at the size found (+0.48) reading 1 holds in 66 of 100 on the page's lots and 62 on all; reading 2 in 0 and 2.

Blind: `behind` was never joined to R. The mark was read from PS-1529's blind file (cell 1700, 5 271 rows, all matched to their orders); R met placebo marks only. The R of groups without a mark was allowed by the page and is used. Lots: cell 1701 cut to 24 ms from the first 3 % print, stored exits, before the deposit; the engine cell of H-539 was not opened. Every contract, a grid.

## 1. Are the lots unseen
| | lots | R | a lot |
|---|---|---|---|
| all quick lots with a blow of 3 - 5 % | 498 | +151 | +0.30 |
| out by the page: a lot of 1504 or of 5 % / 20 ms within 60 s | 135 | -102 | -0.76 |
| - of these the 5 % order was sent after ours | 134 | -101 | -0.76 |
| **the page's object** | **363** | **+253** | **+0.70** |
| - fine / rough step | 167.5 / 196 | +172 / +81 | +1.03 / +0.42 |

- The page says about 510 lots at +0.29; its own rule leaves 363 at +0.70.
- Of the 363: 67 share a coin-hour with a live lot, 208 a coin-day, 340 a coin. Without the shared hours 296 are left; reading 1 would then hold in 64 of 100 at +0.48 (66 with them). Whether the answer itself survives is R beside the mark: not read here, a row in text 2.
- **No filter makes them unseen.** The 134 are the same bursts as the lots where the idea was found, and taking them out takes out the losers. So 27 % of the sample is seen, the coins and days nearly all: a yes repeats the find on the same market, it does not confirm it.

## 2. What the mark is a name for
Rank correlation on the live lots (every contract / fine step):

| | `behind`, $ | $ per 1 % of the way to the stop | `behind` over the depth |
|---|---|---|---|
| depth within 2 % | **+0.74** / +0.53 | +0.75 / +0.56 | -0.29 / -0.53 |
| price step, % | -0.52 / -0.24 | -0.54 / -0.26 | -0.07 / -0.08 |
| day volume | +0.54 / +0.31 | +0.57 / +0.34 | +0.06 / +0.05 |
| stop width = a quarter of the blow | +0.07 / +0.09 | -0.09 / -0.12 | +0.29 / +0.27 |

- It is first of all the thickness of the book. The page's own bar of 0.7 is already passed with the depth: the depth is always held.
- **The stop width hardly matters for the order of the lots:** $ and $ per 1 % rank them alike (0.98). On 3 - 5 % lots it is the same mark. With the depth held, `behind` grows as the 0.7th power of the width (0.45 on the fine step), less than in proportion.
- It does matter for a border in $: the stop is 0.92 % away here against 1.56 % (section 4).

## 3. The age of the book
| live lots | lots | age ms, half / 75 / 90 % | first 5 % print to the send, half / 90 % | book from before the first 5 % print | stop past 10 % of the best |
|---|---|---|---|---|---|
| filled within 24 ms | 421 | 16 / 25 / 52 | 2 / 10 ms | **90 %** | 15 % |
| the others | 895 | 16 / 23 / 39 | 20 / 1 255 ms | 48 % | 10 % |

- For the page's lots the way from the first 3 % print to the send is 2 ms at the median, 7 at 90 %; with the same ages the book is from before that print in about 93 % (model: ages of the live quick lots; their own are not stored).
- So the last book shows the side **before it was eaten**. The $ between the extreme and the stop lie further out than anything printed, so they are not eaten by definition, but whether they were pulled or refilled in the burst is not seen. The page can be answered as «what stood there before the stick». It cannot say what an algorithm does inside it. One good side: such a mark is known well before the send.
- One quick live lot in seven has its stop past 10 % of the best and no mark. The page's drop basis does not name them.

## 4. Power, and what the border refuses
- 3-day blocks, placebo marks with a coin's part of 0.57, 400 draws: SE of the difference of thirds 0.20 R on the 363 and on the 498, 2.8 SE = 0.55; the page's 0.5 stands. At +0.48 reading 1 holds in 66 / 62 of 100, at +0.30 in 39 / 40, at nothing in 6 (without the step held and the placebo taken off: both lower it).
- **The border does not cut a third.** From the 5 % lots it is 32 500 $ (long) and 29 200 $ (short). Quick lots stand in thicker books: of the live quick ones 14 and 9 % lie under it. Carried to the nearer stop in proportion, 27 % of the longs and 14 % of the shorts would (an upper estimate, the growth is slower): about a fifth, 100 lots, not 166.

## 5. Can it say «a reason to refuse»
No. On the page's lots the lower third would have to earn under zero while all earn +0.70: the rest at +1.05 and more. Share of draws in which reading 2 comes out:

| true difference of thirds | 0.3 | 0.48 | 0.61 | 1.0 |
|---|---|---|---|---|
| the page's 363 lots | 0 | 0 | 0 | 0.005 |
| all 498 | 0.003 | 0.02 | 0.06 | 0.55 |

And reading 3 calls a miss «not decidable» when the band reaches +0.5: with no effect at all it does so in 32 of 100.

## 6. The straighter question
**Did the blow go on to 5 % within 1 s after our send?** It is the owner's «еще летит» itself, it needs no R, and the same books answer it. No mark of the book was asked it: H-532 asked the prints.

| quick lots 3 - 5 % | went on | did not | a refused group loses only if this share of it went on |
|---|---|---|---|
| every contract | **250 lots, -0.31 R** | 248 lots, +0.92 R | over 75 % |
| fine step | 104 lots, 0.00 R | 132 lots, +1.18 R | over 100 %: never |

- Half of the lots are hit in a stick that goes on. The gap is 1.2 R, so the mark has to move this share from 50 to 75 % in its worst third to be a reason to refuse. Placebo: 2.8 SE of the difference of thirds is 16 points (21 on the fine step). A mark that good would be seen; a mark that cannot do it is dismissed without reading R.
- On the fine step no mark of this kind can call a lot off: the lots that went on earn zero, not less. There it is a question of size at most.
- In 110 of the 250 the 5 % print stood before our fill, inside our 4 ms or while the order waited.
- Cost: 469 coin-hours, 166 in the store; the page's own lots need 351, 130 in the store.

## The seven texts
**1. «Object», from «every contract, only lots whose blow» to «as a row)» ->** «every contract, **all** lots whose blow at the send is 3 - 5 %: 498 a grid on the stored lots, +0.30 R. A lot of cell 1504 or of 5 % / 20 ms on the same coin and side within 60 s takes nothing out: in 134 of the 135 such lots that order was sent after ours, they earn -0.76 R, and leaving them out would choose the lots by the future (363 left at +0.70). They are printed apart, no word.» In «What is known»: «+0.30 for about 498 lots a grid».

**2. After «Object», new line:** «**Not a second sample.** The same days, nearly the same coins (340 of 363), and 135 lots of the very bursts where +0.48 was found. A yes repeats the find on smaller blows, it does not confirm it. Rows: without the lots of those bursts, without the coin-hours of a 5 % lot (296 left; both choose by the future, only the sign is read), and the slope with each coin's own mean taken off.»

**3. Before «One test», new step:** «**Step 1, no R: does the mark know that the stick still flies?** Outcome: the blow reaches 5 % within 1 s after our send (cell 1700's first 5 % print on the same coin and side); 250 of 498 did. Share in the lower third of `behind` less the upper third, thirds inside each side, the blow at the send (3 - 3.5, 3.5 - 4, 4 - 5 %) and the depth held; 3-day blocks and coin-days, the wider one; placebo as below. **Under 16 points or with a band that holds zero: the mark does not know it, step 2 is a row without a word.** The lots that went on earn -0.31 R, the others +0.92, so a refused group loses only if over 75 % of it went on.»

**4. «One test», first sentence, after «ranked inside each side» add:** «(step 2)»**, and at the end of «Blind first»:** «Known from the 5 % lots: +0.74 with the depth, -0.52 with the price step, +0.54 with the day volume, +0.07 with the stop width; $ and $ per 1 % of the way to the stop rank alike (0.98). The depth is therefore always held. **The book is from before the stick:** for quick 5 % lots its age is 16 ms at the median and the send comes 2 ms after the first 5 % print, so in 90 % it was stamped before that print. The mark says what stood beyond the extreme before the stick, not what was pulled or refilled in it. Printed for these lots: the same share, and the answer on the lots whose book is later than the first 3 % print.»

**5. «The border, set before R» ->** «**The border, set before R:** the lower third of `behind` inside each side **on these lots**, from the blind count. The border of the 5 % lots (32 500 $ long, 29 200 $ short) is a row: the stop is nearer here (0.92 against 1.56 %) and quick lots stand in thicker books, so it would cut about a fifth, not a third.»

**6. «Reading», points 1 - 3 ->** «1. «The mark knows the flight» = step 1. 2. «The mark holds in R» = the difference over the placebo above zero with the wider band, the same sign on both sides, above zero (no band asked) with the price step held. Power at +0.48: 62 of 100; at +0.30: 40. 3. «A reason to refuse» = 1 **and** 2 **and** over 75 % of the lots under the border went on **and** their mean R under zero. Every contract only: on the fine step the lots that went on earn 0.00 R, there it can be a size and no refusal. 4. 1 and 2 without the 75 %: a candidate for the size. 5. Neither 1 nor 2: «no»; 2 missed with a band that reaches +0.5: «not decidable in R», and the word is step 1's.» The upper edge of +0.10 goes: it comes out in 2 of 100 even if the find is true.

**7. «Tries» and «Drop basis»:** «Tries: 2 (step 1, step 2), the fourth reading of `behind` in R.» The table:

| condition | whose | formula | checked as a detector | removes |
|---|---|---|---|---|
| LYNUSDT | his (В-356) | by name | not needed | rejects |
| blow 3 - 5 %, filled within 20 ms | ours (H-539) | `be=3`, `bl=20`, blow at the send | critic: 498 lots, +0.30 R | defines the object |
| within 60 s of a 5 % lot | ours | same coin and side | critic: 134 of 135 known only after our send, -0.76 R | nothing; label |
| no book before the send | ours | the stored books | critic: from before the stick in 90 % | counted, their R beside |
| the stop past 10 % of the best | ours (PS-1529) | no mark | critic: 15 % of the quick live lots | counted, their share that went on and R beside |
| under the border | ours, blind on these lots | lower third inside each side | this page | a row of the book |

## Not checked
The mark on the lots themselves (their books are not stored for 303 of 469 hours); the books' ages there; the engine cell of H-539, whose lots will differ by a few; whether 5 % is the right place to call «went on» (a stop beyond the extreme is nearer).

## Development
- The 1.2 R between «went on» and «did not» is the largest gap seen beside a yes / no known within a second. Any mark, of the book or of the prints, can be asked this first and R only afterwards.
- With orders that did not fill the same question has 3 199 sends a grid in the first 24 ms, 419 of which went on within 1 s (13 %); 2 556 coin-hours, 630 in the store. Only if step 1 shows something.
- Books stamped inside the stick would be the owner's real question; that needs a feed closer than the stored one.

Material: srv `/data/tk1125/critic-small/` (`beh.rs`, `beh.txt`). Seen days, 1 October - 18 December 2026.
