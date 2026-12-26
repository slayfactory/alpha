# Verifier: TK-1125 / H-594, a thin book against the coin's own usual one - `t3/tk1125-thin-book` @ fe3b8cdfdfc21777862a5171e463ca2776806ee4

**LAND.** Every number of the bar and of the money tables comes out again from my own code. Nothing on the page is wrong; five things it leaves out are below as ready texts. The label «bar met» is the rule's; the verdict on the claim is the critic's, not this record's.

Scope: only what is new after 31c51516b (`thin.rs`, `mod.rs` +35, the page, the card, the tables). GC and Quality are a success on the head; `kb.py check` 0 errors.

Own route: `kb/task/TK-1125/thin-book-verify/` - `out.rs` (outcomes of all 26 542 moments from the tick store), `count.rs` (mark, borders, ratios, bands), `lots.rs` (money), no crate of the project; outputs `count.txt`, `lots.txt`.

**Scope vs owner words:** «палки брались либо целиком, либо не брались … не входили с лимитками там, где палка ещё летит». The mark parts the filled moments by 48.5 against 39.4 of 100: on the thin side 51.5 of 100 still hold, and it tells 60 s, not the next second. The page says the second and leaves the first to be read from the table. It does not claim to carry out his order. Nothing outside his words was built.

**Speed first:** marks pass 1 459 s on 10 threads for 103 GB, reading 29 s; my outcomes 47 s on 4 threads. No lever missing.

## 1. The clock: holds

- By code: the received clock takes books up to ts + 3.3 ms by the vendor's received time, the exchange clock up to ts; the history is strictly before the send, inside 24 h; the day's $ are whole hours before.
- By data: the received book is 113 ms old at the least, half 142, 99 % 875; never younger than the exchange-clock one (least 1, half 18).
- The same stick twice in one kind: 0 cases, so no earlier moment of a stick stands in its own history.
- The history is fresh, though: the latest earlier moment is within 60 s for 18.7 of 100, within 10 min for 55.7. The mark does not live on that: without the last hour of history 1.26 [1.15 .. 1.37], without the last 6 h 1.31 [1.19 .. 1.42].
- But the time since the coin's previous stick matters: 1.24 [1.15 .. 1.35] when it was within 10 min, 1.11 [0.96 .. 1.27] when it was longer ago (n 376 / 1 450). Inside step class and six classes of that time 1.19.

## 2. The borders: hold

0.727 / 0.747 / 0.853 / 0.718 from my own mark on 1 - 10 November. Marks pass ended 06:15:30 UTC, freeze commit 06:16:28, tables of the other days 06:22:23. The frozen part of the page is unchanged since. After the freeze `thin.rs` got the attack and an outcome selector; the bar's calculation is the same. The reading left no journal unit, so «no outcome printed before the freeze» rests on git order.

## 3. The ratio and its band: hold

| clusters | low 48.5 (1 587) / rest 39.4 (3 034) |
|---|---|
| coin-days (881) | 1.23 [1.15 .. 1.32] |
| coins (233) | 1.23 [1.14 .. 1.33] |
| days (69) | 1.23 [1.16 .. 1.32] |
| coin-weeks (493) | 1.23 [1.15 .. 1.32] |

- **A coin's own level is not it:** between coins alone 1.03; inside one coin (Mantel-Haenszel) 1.22 [1.12 .. 1.32], inside one coin-day 1.22 [1.11 .. 1.34]. Outcomes shuffled inside each coin: 95 % under 1.085, largest of 2 000 1.146.
- The mark in fifths, flies: 50.3 / 46.5 / 43.0 / 37.8 / 34.9 - a slope, not one border.
- The bar «at least 1.2» is met by the point; 78 of 100 draws are at 1.2 or more, so a true ratio a little under 1.2 is not shut out.
- As a key for one stick it is weak: of 100 pairs the flying one has the smaller mark in 57.

## 4. Moments without a mark: no selection found

With a mark 42.5 of 100 fly after a fill, without 40.0; ratio 1.06 [0.99 .. 1.14]. By the number of earlier moments: none 33.7, 1 - 2 45.3, 3 and more 42.0 - 42.8. **Who carries the claim:** 3 - 4 earlier moments 1.01 [0.82 .. 1.24], 5 - 9 1.18 [1.01 .. 1.37], 10 - 19 1.15 [0.97 .. 1.35], 20 and more 1.36 [1.23 .. 1.51]. The last group is about half of the marked moments.

## 5. Refusals and fills: they add a little, they do not make it

- Touched alike (49.6 / 50.4 of 100). The thin side is refused less: 7.7 against 12.6. That is the whole of 42 against 38 filled.
- With the refused ones counted in: **1.19 [1.12 .. 1.26]**. So about 0.04 of the 1.23 is the refusals.
- Of all moments, filled or not: filled and flies 20.4 against 14.9, 1.37 [1.24 .. 1.50]; filled and holds 21.6 against 22.9, 0.94 [0.87 .. 1.02].

## 6. Money: to the dollar; the 95 $ are 1 - 10 November

- The engine's fine-step lots make 948.9 $ a grid in my sum. **91.6 $ of it (41.0 lots) lie on 1 - 10 November**, which this page does not read; 857.3 $ remain. The last ~6 $ to the 955 $ headline I did not trace.
- All skip / half rows are equal, with and without the 23.10 evening.
- Skipping the same number of coin-hours by chance (400 draws), against the page's rows:

| row | $ | chance: half / 95 % under | fall $ | chance: half / 5 % under |
|---|---|---|---|---|
| fine, low third | 863 | 767 / 853 | 45 | 48 / 37 |
| fine, under 1.0 | 890 | 711 / 811 | 37 | 46 / 34 |
| every contract, low third | 1 352 | 1 199 / 1 330 | 77 | 99 / 78 |
| every contract, under 1.0 | 1 376 | 1 101 / 1 280 | 64 | 100 / 76 |

So the $ side is beyond chance: the skipped lots are the ones that earn nothing. **The smaller fall on the fine step is within chance**; on every contract it is beyond it.

## 7. The lint commit: neutral

fe3b8cdfd changes only how four cells are taken in `r_difference` (names instead of indexes), same cells and same sums. My own R differences equal the table: -0.52 [-1.12 .. -0.15], -0.67 [-1.11 .. -0.31].

## Merge

- With master (165c91f80): clean.
- **With b4e7f9365 (`t3/tk1125-enter-at-once`): not clean, two files** - `kb/task/TK-1125.md` and `looks/src/tipquotes/mod.rs` (two places, both sides add their own command). The one that lands second takes both sides and needs CI and a LAND on its new SHA.

## Ready texts (not a condition of the landing)

1. Money: «The engine's 949 $ less 92 $ of 1 - 10 November, not read here, give the 857 $.»
2. Under the bar: «The thin side is refused less (7.7 against 12.6 of 100); with the refused counted in the ratio is 1.19 [1.12 .. 1.26].»
3. Under the bar: «Carried by coins with many sticks a day: 20 and more earlier moments 1.36; previous stick over 10 min ago 1.11 [0.96 .. 1.27].»
4. The fall: «On the fine step a chance skip of as many coin-hours gives the same fall (48 $ at the half, 5 % under 37).»
5. Algorithm: «The history mixes long and short sticks; the same direction only gives 1.20 [1.11 .. 1.30].»

## Not checked

- The vendor's raw book files were not fetched again: the span $ are taken from the branch's rows.
- My cuts in items 1, 4 and 5 were made after the reading: they describe, they are not a bar.
- No day after 18 December was read.
