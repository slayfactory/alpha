# TK-1125 critic: the draft on the money of the blow (`blow-money-draft.md` @ 314519e4b), 23.12.2026

**Verdict: FIX, 5 texts, then PASS. Worth its two minutes for one decision: does F, read from the prints alone, add to or replace the book as the label for new days. It cannot test «a large forced order»: over a way of fixed length F is a second measure of the same depth. That half of the guess has a direct mark, open interest, and blind it already points the guess's way.**

Scope vs owner words: «возможно это работает алгос и нужно что то поискать в стакане» - F against D is about the book; who had to trade is seen in the open interest, the draft does not look there.
Speed first: F is one more sum in `whoblow.rs` (three lists of blows took 221 s); D and V are stored; no engine, no download.
Drop basis: 13 blows of 1 344 have no book (1 %); a border on F drops nothing, it is a label.
False positive: F alone comes above zero in 43 - 84 % of the draws when only the book pays (model, § 1).
False negative: with real spread F beside D is seen in 51 - 94 % of the draws when the money is all there is (model); «not told apart» refutes nothing.

**R was not joined to F.** Proxy of F: stored feature 3 ($ of both sides from `ref` to the blow print over the mean minute, `meta/features.tsv`) times the day before's $; 1 130 of 1 344 base blows with F, D and V. It leans on V by its making. Models: R shuffled between blows inside the day, then a truth planted that gives D its seen +0.22.

## 1. Can it refute the guess
| planted truth (F / D: share of the mark that is true) | F alone above zero | draft: «money explains» | draft: «book keeps half» | D keeps, 10 - 90 % | F beside D above zero, real spread |
|---|---|---|---|---|---|
| money, F 1, D 0.8 | 100 % | 97 % | 3 % | -0.72..0.33 | 94 % |
| money, F 0.7, D 0.8 | 100 % | 76 % | 24 % | 0.03..0.63 | 78 % |
| money, F 0.7, D 1 | 98 % | 64 % | 36 % | 0.02..0.68 | 51 % |
| money, F 0.5, D 0.8 | 99 % | **29 %** | **71 %** | 0.28..0.79 | 52 % |
| book, D 1 | 43 % | 4 % | 96 % | 0.72..1.38 | 3 % |
| book, D 0.8 | 62 % | 6 % | 94 % | 0.64..1.15 | 5 % |
| book, D 0.6 | 84 % | 8 % | 92 % | 0.55..0.92 | 20 % |
| both alike, D 0.9 | 96 % | 38 % | 62 % | 0.26..0.86 | 24 % |

- **«Half» is decided by the noise in F.** With the money as the whole truth and half of F foreign to it, the draft would say «the book has its own part» in 71 % of the draws. The other way it is safe: «under half» comes in 3 - 8 % when only the book pays.
- **What survives an error in either mark is a band, not a share:** F beside D above zero is false in 3 - 5 % while D catches 80 % of the true depth, 20 % at 60 %. The books 1 s and 5 s before agree at 0.90 (inside a coin 0.85), so 80 % is fair against a stale book; hidden offers are not seen by either.
- **The spread of the shuffle is too small:** SE of D alone 0.071 against 0.112 in the real reading. The last column is widened by 1.6; 2.8 SE of F beside D is about 0.36 R a tenfold.
- **«Refuted» by F at or under zero as a point** comes in 26 - 53 % of the draws when the book pays (3 % if D catches only 60 %) and in none when the money is all: fair as a hint, not a word. A band wholly under what the money would give (+0.17) comes in about one draw of four.
- **The concept, not the noise, is the limit.** All blows go 5 % and more, so the $ needed is the depth of that way. F with the size taken out is F again (correlation 0.98). F beating D says the prints measure the depth better than a snapshot of 2 %, not that somebody was forced.
- **Already read, against «one large order»:** the median blow has 29 milliseconds with prints, the largest makes 31 % of the way; the more one millisecond makes, the less a rise pays (-0.28 R [-0.58..0.01]; on the deposit -0.37 [-0.66..-0.09]).

## 2. The quantity
- **Own side, `ref` to `E`, cut at the print that reaches `E`: right.** The other side's takers hit the other half of the book; net of them is not what was eaten. $ per 1 %: the same mark (0.98). Only beyond 2 %: throws away the part D describes.
- **F against D compares two ways.** By the proxy the $ of the second are 1.7 of the 2 % book at the median, under it in 29 %, over three times in 23 %, only because the way is longer; against 5 % of the book 0.65, the same on deep and thin. So «F < D = pulled» and «F > 3 D = refilled» are not readable. Needed: the $ that stood from the best price to `E`.
- **F holds the day's volume** (correlation with V 0.74 by the proxy, with D 0.65), and V pays nothing.

## 3. Where the word sits
- **On F beside D** (F - D beside D is the same number). F alone is expected above zero under either truth and changes nothing. For the choice of a label the noise in D does no harm: the robot sees the same noisy D.
- **What it changes:** if F carries and D beside it does not, the label for new days is read from prints and 1 000 coin-hours of books a quarter need no fetch. Else D stays.

## 4. The direct mark of «forced», blind (open interest every 5 minutes, stored for 603 of 1 344 base blows; R not read)
| | blows | open interest falls over the blow's 5 minutes | the 5 minutes before | median change |
|---|---|---|---|---|
| deep, 100 k$ and more | 188 | **79 % [70..86]** | 46 % | -1.55 % |
| thin | 414 | 57 % [49..67] | 55 % | -0.35 % |
| rises, deep / thin | 118 / 212 | 76 % / 48 % | 43 % / 50 % | -1.00 / +0.15 % |
| falls, deep / thin | 70 / 202 | 83 % / 67 % | 50 % / 59 % | -2.52 / -0.83 % |

- Deep less thin +21 points [12..31]: a deep book is moved by positions being closed, a thin one on a rise as often by new ones. On the fine step 83 against 71 %, not told apart.
- Limits: closed is not yet forced (a taken profit closes too); the 5 minutes run past our entry, so a price that came back may itself close positions; the stored days were picked for listed coins. It is known minutes after the send: a mark of the reason, never a label for the robot.

## 5. Texts
- **Text 1, MAIN, replace:** "The slope of R on F beside D, lots of the base. «The money adds to the book» = above zero by its band; «the other way» = under zero; else «not told apart», with 2.8 SE printed. F alone and D alone stand beside it without a word: F alone is expected above zero either way."
- **Text 2, The guess, replace:** "Not read here: over a way of 5 % and more F is the depth of that way, it does not say who was forced. The share D keeps is printed with its band and carries no sentence: with a noisy F the book «keeps half» though the money is all. The guess gets its own count: open interest over the blow's 5 minutes, first blind on every base blow (the days of about 740 more blows, the exchange's small public files), then R of the lots where it fell less the rest, beside D. Refuted = the band's upper edge under 0.15 R (about 3 draws in 10 if there is nothing); it sees about 0.45 R on the stored days, 0.3 on all (model)."
- **Text 3, Blind counts, replace the shares by F and D:** "W = log10 of the $ that stood from the best price to `E` on the eaten side, same last book, between the stored bands by a straight line; blows over 10 % (13 %) take the 10 % band and are counted apart. Shares with F under W and over 3 W, deep and thin. F is taken to the extreme of the order that was filled."
- **Text 4, What it changes, replace:** "F beside D above zero and D beside F not: F replaces D as the one frozen label, border = the median of F on the fine step, fixed before the new days. Both above zero: D stays, F is a row. F not above zero: D stays, F is closed as a label. No live rule changes."
- **Text 5, Self-deception, add:** "4. F over the day's volume was read before (feature 3, `meta-thirds.tsv`, blows of 4 %, $ a trade by thirds: rises -0.07 / +0.65 / +0.13, falls -0.47 / +0.86 / +0.14): no line. 5. R steps up near 100 k$ of D, it is no line; F beside a straight D may only mend the bend, so F is also read beside D in five classes."
- **Labels, keep:** V beside F (first), fine step only, long / short, October / Nov - Dec, inside a coin, `one` beside F (the guess wants plus, seen minus), model price, without the coin that adds most. **Add:** F over / under its median by deep / thin with lots, R, $ and drawdown on 500 $; F beside W. **Drop:** size beside F (correlation -0.11), thirds of F - D (two ways mixed), the 3 - 4 % blows (a tenth without a book), first / repeated.

Not counted: F itself on the raw prints (the proxy takes both sides and stops at the blow print), W, liquidation rows. Scripts: srv `/data/tk1125/critic-recheck/k1 - k3`, small Python over stored tables.

Development: works = the depth mark on the base; next = Text 1 in one pass, and the open interest on every base blow, which speaks to the reason; outsider to keep = rises on a thin book with new positions opened (48 % closed), perhaps the «beastly» kind that does not come back (guess).
