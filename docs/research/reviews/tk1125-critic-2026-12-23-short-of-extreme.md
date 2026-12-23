# TK-1125 critic: the order short of the extreme (`short-of-extreme-draft.md` @ 7ce26f71a, H-508), 23.12.2026

**FIX, 8 texts; PASS once they are in word for word. The thesis stands: the recount gives +1.89 R a lost lot against your «about 1.9». The strongest objection is the size of the test: the mirror says about +20 R at 0.1 %, the test tells 34 R apart, so it would miss a true effect of that size in about seven cases of ten.**

Scope vs owner words: «500 одна лимитка» - one order, kept; «проверь еще с ебаным шагом цены монеты» - the word is on the fine step, kept; «меня че напрягает что ноябрь декабрь мелкий процент» - hardly touched: the mirror gives November +4 R, December +4 R of +20 R.
Speed first: stored lots of the map, stored orders, answers of the Rust book reader (291 359 moments, 48 s, 3 threads, network off); no engine, no lock, no tape, no $ of a new lot.
Drop basis: right as it stands; nothing is dropped beyond LYNUSDT (`В-356`).
False positive: the new lots look good by construction (they turned before the extreme), so their R a lot proves nothing; texts 5 and 6 keep the word on D alone.
False negative: «not told apart» is the likely answer even when the thesis is true; the draft reads it as «the offset is no lever». Text 4 takes that sentence away.

Object: cell 1504 = 1700 of the map; a grid = sum of four over 4; R = 5 $; own side's price; 27 blocks of 3 days, 4 000 draws. Fine step = step of the day before under 0.01 % of the price. «Measured» unless marked (model).

## 1. Your rough count: confirmed
| cell | lost lots: n · R sum · R a lot | new lots: n · R | kept lots gain | sum less base |
|---|---|---|---|---|
| 0.1 % beyond, fine (413 to 388) | 31.5 · +59.5 [34..88] · **+1.89 [1.43..2.47]** | 6.0 · +7.9 | +31.0 [16..49] | -18.8 |
| 0.1 %, every contract (1 318 to 1 230) | 95.2 · +173.5 [107..269] · +1.82 [1.51..2.09] | 8.0 · +8.0 | +75.4 [45..109] | -90.0 |
| 0.3 % beyond, fine (to 361) | 63.2 · +111.5 [64..170] · +1.76 [1.36..2.16] | 10.0 · +16.8 | +58.4 [32..84] | -34.5 |
| 0.3 %, every contract (to 1 122) | 208.8 · +329.9 [198..517] · +1.58 [1.31..1.77] | 13.0 · +19.3 | +180.3 [115..270] | -130.3 |

- «23 lots lost» is a net: 31.5 lost, 6 new. The R a lot comes out the same.
- Lost lots at 0.1 %, fine: 94 % won, 18 coins, the best coin 14 % of the sum; October +2.14, November +1.83, December +1.37 a lot.
- They are thicker near the extreme: 31.5 in the first 0.1 %, then about 16 per 0.1 %.

## 2. The ceiling without the engine: the book cannot settle it, the bill can be written
What a nearer limit costs the base's own lots, and how many new lots pay it back:

| X, fine step | price given up, R | lots stopped only by the nearer stop | change by them, R | new lots to pay even | mirror (lost lots beyond) | book: their bid / far price came within X |
|---|---|---|---|---|---|---|
| 0.1 % | 24 | 6 | +1 | **13** (10 at the upper band) | 31.5 | 6 / 21 |
| 0.3 % | 63 | 50 | -3 | **38** (31) | 63 | 31 / 48 |
| 0.5 % | 91 | 94 | -9 | about 57 | - | 54 / 74 |

- Every contract: 40 new lots at 0.1 %, 120 at 0.3 %; the mirror 95 and 209, the book 12 / 152 and 76 / 256.
- Book columns are scaled from the 46 % of the unfilled fine orders whose hours are stored (216 of 466 a grid).
- **The book is a poor witness.** Tried on 160 fine orders a grid that WERE filled later than 200 ms, it saw the price within 0.1 % in 6 / 25 % of them, within 0.3 % in 33 / 49 %. The numbers above are nearer to a floor than to a ceiling; only prints decide.
- On the fine step 466 of 880 live orders end unfilled, 5.3 of ten; «six of ten» is every contract.
- My own objection fell: none of the 385 base lots with a book at the sending stood within 0.1 or 0.3 % of the extreme (the nearest tenth is 1.4 % away), so post-only refuses none of them. At 1.0 % it would touch 14.
- Lots filled within 4 ms of the arrival are 184 of 413 and make 151 of 212 R; they only give up the price.

## 3. The fill rule
- «A print strictly beyond our price» is already a step or more beyond it. The drafted row «by a step or more» is the main word over again.
- A strict print clears the level, so the place in the queue does not matter. What is left is the amount: in the stored table (`all-fill.tsv`, old base, every contract) 21 % of the lots had less than their own $ printed beyond the price in the ms of the fill; cut to it the sum goes 2 004 to 1 938 $ by the last print, 1 334 to 1 339 $ by our own side's.
- Fine step: by the stored excursion 2 lots a grid never saw more than one step beyond our price; every contract 31 lots, +2.49 R each, 78 of 293 R. So the strict rule is enough for the fine word; the row of every contract needs the harder one beside it.

## 4. The stop, the equal SD, the size
- Stop from OUR price is the right one change: risk 5 $ and the lot stay, and the nearer stop itself costs +1 / -3 R. Left at its old level it cuts the lot by 6 / 16 % and the base's lots keep 178 / 118 R of 214 instead of about 191 / 148.
- Equal SD: under a 500 $ order a cell cannot be scaled up; only down.
- The mirror cells in standard errors: fine -1.65 (0.1 %) and -1.75 (0.3 %); every contract -2.33 and -2.44. Two main cells ask 2.24 for the first, one asks 1.96: chance to see the mirror's size 28 % against 38 % (model, normal). Hence one MAIN cell.

## 5. Trials
33 cells on the same days: the 95 % bar over all of them is 3.2 SE, and the best of 33 empty cells stands near 2 SE by chance (model, as if independent). A mirror-sized effect is 1.65 SE. No answer of this pass can be more than a reason for one more row on the new days.

## Texts, word for word
1. **Thesis**, first sentence: «On the fine step 466 of 880 live orders a grid are never filled (every contract: 1 991 of 3 309); they are taken back by the MACD life.»
2. **What is known**, from «The better price» to «like those»: «At 0.1 % beyond, fine step, 31.5 lots a grid were lost at +1.89 R [1.43..2.47] each, 6 were new, the kept ones gained 31 R (critic's recount, stored lots). An order 0.1 % short gives up about 24 R and needs 13 new lots at that rate to pay even; at 0.3 % about 66 R and 38 lots. The mirror promises about +20 R and +36 R, no more.»
3. **Table**, roles: «1731, X = 0.1: MAIN, the only one. 1732, X = 0.3: row. 1733, 1734: rows.» «Holm over the two MAIN cells» goes; the sentence on the curve says «seven points, zero among them».
4. **What each answer leads to**, «Not told apart»: «Not told apart: the likely answer even if the thesis is true (the mirror's +20 R is 1.65 standard errors; the pass tells 34 R apart). It says nothing against the offset; the exact extreme stays because it is what stands.»
5. **Blind first**, added: «Before any $: new lots a grid less the base's lots lost, fine step, and the lots the 500 $ deposit has no room for. Under 10 at X = 0.1 (31 at 0.3) the $ of that cell are not opened: even at the upper band of R a lot they do not pay the price given up. The break-even counts, 13 and 38, are printed beside. Orders whose price does not move after rounding are counted (every contract 7.7 % at 0.1 %, fine none).»
6. **The word**, after the formula of D: «The R a lot of the new lots is no evidence: they are the ones that turned before the extreme, and in the base too the lots that never went 1 % against us make +1.6 to +2.4 R each. Only D over all lots is read. The equal-SD condition scales a cell down, never up (an order is at most 500 $). "A candidate" = D above zero at 95 % on the fine step AND D over every contract above zero as a sum AND not under the base's $ at the base's daily SD.»
7. **Rows**, the last one: «each lot cut to the $ printed beyond our price in the ms of its fill and in the next 100 ms (`all-fill`), and, on every contract, fills only by a print two steps and 0.02 % or more beyond our price». «By a step or more» goes: it is the main rule itself. **Self-deception 2** ends: «the cut row says how much hangs on it.»
8. **Self-deception 4**: «Trial 33 on the same days: over all of them the bar is 3.2 standard errors, and D in standard errors is printed beside it. A candidate under that bar is called "worth a row on the new days" and nothing else: no change of the frozen book, no $ promised to the owner, no second pass with another X on these days.»

Development: if 0.1 % brings 13 or more new lots, the same blind count by prints costs nothing for the owner's thin months: list how many of them fall in November and December before any $. If it brings under 10, the turns sit behind the extreme and not before it, and the queue at the extreme (Test 0) is the next question.

## Not checked
- The true number of new lots: only prints tell it (the blind stage).
- The new lots' later path: after the base's order is taken back the price may still pass the extreme and stop them; the mirror's 94 % won is the only hint.
- Whether the stored excursion counts the filling print itself: the counts of § 3 on one step hang on it.
- `all-fill.tsv` is the old base on every contract, not split by the fine step.
- The change of the engine (an offset under zero is refused today) and the length of the pass.

## Reproduce
srv `/data/tk1125/critic-recheck/`: `s0.py` (§ 1), `s1.py`, `s1b.py` (list), `s2.py`, `s3.py` (book, and its trial on filled orders), `s4.py` (price given up, arrival, excursion), `s5.py` (bands, stops, rounding); outputs `s0.txt` to `s5.txt`, each under a minute, one thread. Book: `alpha-wickentry book quotes --list s-list.tsv --streams 400` over my own overlay of the stop-hole store; 13 coin-hours failed and are absent.
