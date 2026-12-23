# TK-1125 verifier: `t3/tk1125-blow-money` @ e1f07cc9a (PS-1511 part A, H-505)

RETURN for three texts of the note; code, tables and every number are right. By the letter of PS-1511 the word stands: the band is above zero, p 0.003 two-sided, so it passes Holm beside part B (0.34). But the one attack that looks like a proof, «the real slope is above all 4 000», uses a shuffle that is half as wide as it must be. Done right, the slope is above 90 % of the shuffles, not all (two-sided p 0.20). And as a label F sorts the lots as D does. Both have to stand beside the word before F takes D's place.

Scope vs owner words: «возможно это работает алгос и нужно что то поискать в стакане» - F and D are measured as asked, on every contract; nothing here says who trades. «не забывай проверять себя в спеке на хуйню» - the shuffle below is such a place.
Speed first: stored tables and raw prints; 6 own scripts, the longest 49 s on 2 processes; no engine, no lock, nothing downloaded.

## 1. F, by my own path: all 1 344 blows, 670 rises and 674 falls
Own reader of the tick store, buyers' $ on a rise and sellers' $ on a fall, from the first print later than `t0 - 1 000 ms` to the first print at or beyond `E`.
- Own $ and other $ equal within half a cent, the count of prints, the first print and the time of `E` equal on 1 344 of 1 344.
- `E` is printed after the order on 0 of 5 271 lots, after the bounce on 0 (in the bounce's own ms on 2 167; the reading stops at the print of `E`, before the bounce).
- One blow crosses midnight (TAIKOUSDT, 17 December): 69 667.95 $ on both paths.

## 2. D and W
- Both from the row of `t0 - 1 000 ms` in the stored books; D equal within half a cent, W within 0.003 %, by my own interpolation from zero at the best.
- Unknown: 13 blows whose book is older than 2 s or absent (two CTUSDT without any), 12 more without W because `E` is not beyond the best of that book. By lots 0.87 % and 1.73 %, as told. Over 10 %: 162 of 1 331, as told.
- The blind table: medians, shares and correlations of the four columns equal to mine (one share 0.20 against 0.21).

## 3. MAIN A
R from the stored walk of cell 1504 by my own join, own-side price, 53 lots without a book charged by their volume band.

| slope | mine | the note |
|---|---|---|
| F beside D | +0.185 | +0.19 |
| D beside F | +0.061 | +0.06 |
| F alone / D alone | +0.239 / +0.221 | equal |
| model price, without TAKEUSDT, beside V, beside W | +0.093, +0.135, +0.172, +0.406 | equal |
| fine step, October, November - December, long, short | +0.169, +0.546, +0.078, +0.063, +0.257 | equal |

Lots 1 306.25 a grid. The four rows on the 500 $ deposit (334 / 318 / 15 / 478 lots, 973 / 293 / -41 / 136 $, drawdowns 48 / 78 / 41 / 136) are equal too.

**Which blocks carry it: none does; one presses it.** 27 blocks, one left out at a time:

| left out | lots a grid | slope of F beside D |
|---|---|---|
| nothing | 1 306 | +0.185 |
| 22 - 24 October (lifts most) | 87 | +0.156 |
| 15 - 17 November | 21 | +0.159 |
| the three that lift most | 167 | +0.102 |
| **3 - 5 December** | **263** | **+0.427** |

A fifth of all lots stands in 3 - 5 December (143 a grid in one hour of the 4th), and inside it F says nothing: -0.01. A draw that misses this block (36 % of draws) has a median of 0.43, a draw that takes it once 0.19. That is the whole skew of [0.04..0.61].

**How sure it is depends on how one asks.**

| way | band or p, two-sided |
|---|---|
| the protocol: percentile, 3-day blocks, 100 000 draws | [0.044..0.611], one-sided 0.0017, **p 0.003** |
| 1-day / 7-day blocks, percentile | p 0.009 / 0.011 |
| the same draws, corrected for the skew (BCa) | [-0.005..0.512] |
| blocks' signs flipped under a slope of zero (wild) | p 0.063 |
| slope over its block error (1.54) | p 0.135 |
| marks moved within the day, F's tie to the book kept | p 0.20 |

D beside F: p 0.34 by the protocol's way. F alone and D alone stay under 0.025 by the wild count (0.024 and 0.022).

Holm: A 0.003 against 0.025, B 0.34. **The word stands by the letter**, and it stands only by the letter.

## 4. Blind first
True. `dee5c288b` and the three commits before it hold no walk, no net, no $ of a lot: the reader takes `gone == filled` and the order's times. Blind table written on srv 03:17 UTC, pushed 03:25:52, the commit that joins R pushed 03:26:00, its binary built 03:38, the one run with R 03:42. `lots`, `blows` and `blind` of that run are byte-equal to the blind ones.

## 5. Words of the note: to repair (text only)
1. **«F shuffled within the day: -0.04 [-0.17..0.08]; the real slope is above all 4 000».** Moving F alone breaks its tie to D (0.87). Without that tie the slope's error is 0.063; with it 0.143 - 0.146, which is the note's own «2.8 SE 0.40». 10 000 shuffles of mine:

   | what is moved within the day | mean, SD | at or above +0.185 |
   |---|---|---|
   | F alone (the note) | -0.04, 0.063 | 0.03 % |
   | the part of F the book does not give | 0.00, 0.146 | 10.0 % |
   | the rest of R after D | 0.01, 0.143 | 10.5 % |

   Put instead: «The part of F the book does not give, moved within the day: 0.00 [-0.28..0.29]; the real slope is above 90 % of them. F moved alone is too narrow a test.»
2. **The head**, for «(Holm with part B not applied here)»: «p 0.003 by the protocol's band, holds after Holm (part B 0.34); by three stricter counts p 0.06 - 0.20. The skew is one block: without 3 - 5 December (263 lots a grid) +0.43, inside it -0.01.» The line «which 3-day blocks do it was not counted» goes.
3. **«Where it can go» 1, F in place of D.** The protocol's condition is met, but the note should say what the change gives: nothing seen so far. Upper half by F +0.392 R a lot, by D +0.378, difference +0.015 [-0.05..0.08]. Fine step, borders at the medians (F 5.62, D 4.99):

   | F / D | lots a grid | mean R | $ |
   |---|---|---|---|
   | over / over | 172 | 0.86 | 740 |
   | only F over | 33 | 0.30 | 49 |
   | only D over | 33 | 0.55 | 91 |
   | under / under | 171 | 0.21 | 179 |

   Both labels agree on 84 % of the lots; where they do not, D's lots are no worse. So F may be frozen by the rule, and D has to be frozen beside it as a row, else the new days cannot tell which was right.

Better than the note says: «F beside a straight D may only mend the bend of D» can go. With D's five classes held beside straight D the slope of F is +0.31 [0.18..0.62].

The other weak points (without TAKEUSDT, inside a coin, model price) are in the head and right.

One line of code, no blocker: `blow_money_check.py` removes **every** file in the directory it is given. Let it remove only what it fetched.

## 6. CI and merge
GC and Quality are a success on e1f07cc9a. Master moved to bfeda3f6c (open-interest landed). The tree of the merge check 8e67c3547 is the very tree that master and this branch give now (88832ce87), no conflict, so its CI speaks for the landing: GC and Quality success.

Not checked: the raw files of the exchange (the executor's 20 are), `one`, the book 5 s before, the bands of the labels but MAIN A, D beside F, the model price and TAKEUSDT.

RETURN t3/tk1125-blow-money e1f07cc9a66850884d8478cdad306e90e2f8a18d
