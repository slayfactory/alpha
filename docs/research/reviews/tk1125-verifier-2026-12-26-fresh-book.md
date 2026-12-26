# TK-1125, verifier: H-591, the whole book from inside the stick

Head 31c51516b26cfe442b8211c118e1d8881aa89ffb, branch `t3/tk1125-fresh-book`. Page `kb/task/TK-1125/fresh-book.md`. GC and Quality are a success on this SHA. **Conflict with master in `kb/task/TK-1125.md`**: a merge is due before the landing. Days read: 31 October - 10 November 2026 (31 October only as the 24 h before); no day after 18 Dec, 24 Dec not opened.

**RETURN: texts and the merge, no rerun. The book is rebuilt exactly, every number is right, «neither mark passes» stands and holds under every other span, window and a book from the future.** What does not stand is around it:
1. **The gap 1.05 against 2.67 is not «whether the price comes back to us».** Of the limits not refused, 44.8 of 100 fill in the low third and 44.0 in the rest. The mark tells speed, not direction: more orders refused, faster fills, and after the fill no more on (27.7 / 25.6 within 1 s) but sooner back (54.3 / 41.5).
2. **The next second is told by the push, not by the book.** The takers' $ of the 100 ms with no book at all: 3.17 [2.67 .. 3.79], `reach` 2.67.
3. **The hint of the book alone divides by the $ of the whole day, the hours after the send included.** With the 24 h before the stick it is 1.08 [0.94 .. 1.22].

- Scope vs owner words: «возможно это работает алгос и нужно что то поискать в стакане» - the whole book was looked at, inside the stick where it had arrived; «с ебаным шагом цены монеты» - fine and coarse apart, both flat on A; «где палка ещё летит» - answered for the first second only, see item 3.
- Speed first: own pass over all 419 books and tapes 71 s on 4 threads, the 2 525 raw minutes under two minutes, the tables under 60 s; the page's own cut and marks were not run again.

## How
Own Rust, no crate of the project, in `kb/task/TK-1125/fresh-book-verify/`: `fb_v.rs` (book from the day files, book from the raw messages, marks, outcomes, the order sent again), `ft_v.rs` and `f2_v.rs` (tables). Outputs: `csv.txt`, `raw.txt`, `tab.txt`, `tab2.txt`. All measured on seen days, bands 95 % by coin-days. My moments are the page's 2 856; $ of the span, takers' $, $ before the stick, day $, extreme, age and the «inside» flag differ in 0 of them. A, B and live's lots come out the same.

## Item 1. The rebuilt book: exact
- **By the update id, not by the clock:** after each of 1 446 980 messages I compared the store's best with the last quote whose id is not above the message's. Equal in 1 446 977. Worst coin-day 99.8 %. So 0 % of the 13.5 % is a rebuild fault.
- **Where the 13.5 % comes from:** the stamp of Tardis's book is the time the message was made (E); the quotes move on meanwhile. On the exchange's own time of the last change (T) the same comparison by the ms gives 96.74 %; what is left there is the ms itself, by the id it is 3 messages.
- **Whole-day rebuild from the day files**, 11 coin-days, XPLUSDT of 1 November (the 62 %) among them: best and $ within 10 % equal at every message, crossed 0; the $ of the span equal at all 51 moments.
- **Levels the snapshot does not hold** (1 000 a side, 10 - 31 % deep): the span of every one of the 51 moments lies inside it, nothing is missing.
- Id chain: 14 breaks in 4.9 m messages. A dilution of the marks by the book is ruled out.

## Item 2. The clock: two leaks, neither turns the reading
- Book: last message arrived before the calling print; the arrival is the raw one in 2 856 of 2 856.
- **Takers' $**: `(ts - 100, ts]` by trade time also takes prints of the send's own ms that arrived after the calling print: 1 648 moments, 6.8 % of the $. Only what had arrived: A 1.11 [0.95 .. 1.30], B 2.45 [2.04 .. 2.99]. (Shared by price and side inside a ms.)
- **«Inside the stick»** by E: 803 and 573. By the time of the last change: 717 and 554. Age of the book by it at the third of the way: half 18 ms, 90 of 100 47 ms, not 14 and 29.
- **Day $** in «book alone» and «takers alone»: the whole day, see item 4.
- Freeze dc1e05c54 pushed 03:28, blind counts 04:27, first reading written 04:32 (UTC): in order.

## Item 3. Where the gap between A and B comes from
`reach`, of 100, low third / rest, then the ratio.

| outcome | third of the way | live's moments |
|---|---|---|
| refused at the arrival | 19.3 / 6.7, 2.88 [2.18 .. 3.87] | 21.2 / 1.6, 12.95 [7.01 .. 42.62] |
| **fills**, of those not refused | 44.8 / 44.0, **1.02 [0.89 .. 1.16]** | 58.5 / 27.3, **2.15 [1.79 .. 2.66]** |
| **goes on given a fill**, 60 s (A) | 44.5 / 42.3, **1.05 [0.89 .. 1.23]** | 33.6 / 37.4, 0.90 [0.62 .. 1.27] |
| a quarter on within 1 s of the send, given a fill | 50.4 / 24.4, 2.06 [1.71 .. 2.49] | 33.6 / 8.4, 4.00 [2.38 .. 8.54] |
| in flight within 1 s of the **fill** | 27.7 / 25.6, 1.08 [0.84 .. 1.36] | 17.7 / 14.5, 1.22 [0.67 .. 2.54] |
| back a quarter within 1 s of the fill | 54.3 / 41.5, 1.31 [1.14 .. 1.51] | 53.1 / 28.2, 1.88 [1.41 .. 2.64] |
| **goes on**, 1 s, all (B) | 39.1 / 14.6, **2.67 [2.23 .. 3.22]** | 30.6 / 2.7, 11.49 [6.83 .. 24.56] |
| goes on, 60 s, all | 55.1 / 47.9, **1.15 [1.03 .. 1.31]** | 53.1 / 33.2, 1.60 [1.37 .. 1.90] |

- **At the third of the way the gap is the horizon and the refusals.** Same moments, 60 s instead of 1 s: 1.15. Half of the low third's fills come within 10 ms of the send, of the rest within 325 ms.
- **At live's moments the fill is a part of it** (2.15): there the mark does tell whether the price comes back to us.
- **A sentence that stands:** «the mark tells how fast the price runs in the next second and how often our order is refused; after a fill it does not tell whether the stick goes on».
- **The high third is not the end of the stick:** 3.4 of 100 go on within 1 s, 41.7 within 60 s (live's 0.0 and 27.3). H-593 («go in at once where the mark says it is over») rests on this.
- **With the refused order sent again** (known after 8 ms, new extreme, 5 s in all; model): fills 45.6 / 44.8, in flight 43.0 / 42.2, 1.02 [0.88 .. 1.19]. The refusals hide no money.
- **What works on B:** takers' $ alone 3.17, over the 24 h $ 1.32, over the day's $ 1.55 (the page's). Dividing by volume is what made the push look weak. Inside one coin-day `reach` orders 77.6 of 100 pairs, the push alone 74.0, the book alone 51.

## Item 4. The «no» attacked
- **16 forms at each kind of moment** (the named span over takers of 50, 100, 300, 1 000 ms, the whole stick, the arrived only; half and two stops, 0.5 %, 1 %, a quarter of the way over 100 ms and the whole stick): third of the way A 0.95 - 1.17, none at 1.3; best 1.17 [1.01 .. 1.35], 1 000 ms. Live's 0.86 - 1.43; best two stops over the whole stick, 1.43 [1.01 .. 2.12], p 0.047, one of many.
- **A faster feed would not help:** a book with no delay 1.05; a book of 30 ms **after** the send, not knowable, 1.18 [1.01 .. 1.36] for `reach` and the same for `pulled`.
- **No borders** (pairs, one flew and one did not): `reach` 51.8 of 100, p 0.38; `pulled` 48.1, p 0.38.
- **Fine step**: 1.07 [0.82 .. 1.37], coarse 1.05 [0.83 .. 1.28]. Live's moments fine 0.77 [0.46 .. 1.60]. A refused order counted by the arrival's own ms: 1.07.
- The band's upper end 1.23 is under the bar of 1.3: the data can say this «no».

**The book alone: neither the volume nor the coin; the thin book of the hour against the coin's own usual one.**

| span $ over | A, low / rest | known at the send |
|---|---|---|
| the whole day's $ (the page) | 1.19 [1.04 .. 1.38] | no |
| the 24 h $ before the stick | 1.08 [0.94 .. 1.22] | yes |
| nothing (the $ alone) | 1.13 [0.99 .. 1.29] | yes |
| the coin's own book within 10 % before the stick | 1.23 [1.07 .. 1.43] | yes |
| the half of the coin's own spans of the 24 h before (3 and more, 685 fills) | **1.29 [1.12 .. 1.51]** | yes |

- One over the day's $, no book: 0.93. So the volume alone gives nothing.
- Inside one coin-day (same coin, same volume) the one that flew has the smaller span $ in 57.5 [53.6 .. 61.8] of 100 pairs, p 0.002; the way 49.7, the depth before the stick 55.4 [51.1 .. 60.3]. Days 1 - 5 give 50.8, 6 - 10 give 59.8.
- The last row by parts: days 1 - 5 1.28, 6 - 10 1.30, coarse 1.40 [1.14 .. 1.69], fine 1.18 [0.91 .. 1.51], short 1.42, long 1.17, without AKEUSDT 1.30.
- It is my pick after some 70 looks at the same ten days: a lead for new days, not a result.

## The mends (texts; no rerun)
1. **Item 3**: the table above or its short form beside «`reach` tells the next second», page line 3 and card: speed and refusals, not direction; refused 19.3 against 6.7 are inside B and outside A.
2. **The push**: takers' $ alone 3.17 against `reach` 2.67. The line «the two as one ratio 2.67» as the thing that works does not stand.
3. **Book alone**: say that the day $ holds the hours after the send; knowable forms 1.08 (24 h) and 1.29 (own spans). Also in the card, which gives 1.19 as the hint.
4. **Gate**: the 13.5 % is the stamp and the quotes' own pace, 0 of it a rebuild fault (1 446 977 of 1 446 980 by id).
5. **The takers' $ not yet arrived**: 6.8 % of the $, arrived only 1.11 and 2.45.
6. **The high third**: 3.4 within 1 s, 41.7 within 60 s, before H-593 is built on «it is over».
7. **Merge of master** (conflict in the card).

Not blocking: «inside the stick» 803 is 717 by the time of the last change; the ages 14 / 29 ms are by the message's stamp; the parts of `reach` were pushed (04:29) before the first reading (04:32), so «after the reading» is stricter than it was.

## Live's lots
Low third 89.0 lots, +50.9 R [+21.1 .. +79.1], 42 coin-days, +36.0 without the best three; middle 28.8, +4.0 [-9.0 .. +19.7]; high 3.5, -1.4. The figures are the page's.

## Development
1. **The span $ against the coin's own spans of the last 24 h**, one named mark, border the half, on days not seen (11 - 30 November if the books are bought): the only knowable form near the bar, 1.29.
2. **The speed is worth something by itself**: the low third fills in 10 ms and is refused in 19 of 100. As a key for how to send (the further extreme at once, no resend), not whether to send.
3. **H-593** on the 60 s outcome, not the 1 s one: the high third still goes on in 41.7 of 100.
