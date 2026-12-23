# TK-1125 verifier: t3/tk1125-quiet-state @ 95a771bf096ddeceb5ca62b97e3499ab502c9e39 (PS-1521, cell S1 = 1951, the state in place of the 60 s)

Counted by my own readers from `/data/tk1125/quiet/run`, `walk.tsv.gz` (md5 `3dee0dc4e58df6f49bf3c926061cfee8`, 13 593 rows) and the tick store. No engine run, nothing downloaded.

Verdict: RETURN for four texts (§ 7). The cell does what the page says, every number I recounted is equal and none of the three conditions of the page holds. But the note gives the owner +468 $ and leaves out what he asked for in so many words: **with the size cut to 1504's drawdown S1 gives 994 $ against 1 000, and without the one coin 578 against 926.**

## 1. The three numbers of the rule, fine step
| | note | mine |
|---|---|---|
| sum, 1504 / S1 | 1 000 / 1 469, +46.8 % | 1 000.45 / 1 468.75, +46.8 % |
| new lots' R (131 a grid, matched as the note does) | +54.8 [-0.4 .. +120.4] | +54.8 [-1.1 .. +122.6] |
| drawdown | 52.4 / 77.4, 1.48 | 52.41 / 77.43, 1.477 |

- The drawdown stands under my own first-come deposit, ordered by exit or by entry.
- **The lots without a known book are in the sums.** The rows charge them as in 1504's rule (model less the worst quarter's gap). "Not in the real sums" is a line of the walk's own printout, not of these tables. On the fine step they are 18 of the 2 139 deposit lots of S1 in four grids, the same 18 as in 1504, and none lies in the drawdown:

| fine step | 1504 $ | S1 $ | S1 over 1504 | drawdown |
|---|---|---|---|---|
| charged (the note's rows) | 1 000.4 | 1 468.7 | +46.8 % | 52.4 / 77.4 |
| left out | 997.3 | 1 465.6 | +47.0 % | 52.4 / 77.4 |
| at the model | 1 010.1 | 1 478.4 | +46.4 % | 52.4 / 77.4 |

- So the bar holds either way. It holds by 1.2 $, less than one lot, and it is a mean of four:
  - by grid 72.8 / 72.3 / 72.3 / **92.3** $ against 52.4 each: 1.39 / 1.38 / 1.38 / **1.76**;
  - at the worst of the three prices (`recheck-books.tsv`) 116.5 against 57.1: **2.04**;
  - over draws of the 3-day blocks the ratio is over 1.5 in 29 % of them.
- The drawdown is 6 or 10 to 11 December: POWERUSDT -43 to -55 $, FIGHTUSDT -23 $.

## 2. At an equal drawdown
| | 1504 $ / drawdown | S1 $ / drawdown | S1 cut to 1504's drawdown | less 1504 [band] |
|---|---|---|---|---|
| fine step | 1 000 / 52.4 | 1 469 / 77.4 | size x 0.677: **994** | **-6 [-320 .. +433]** |
| fine step without IRYSUSDT, both cells | 926 / 41.2 | 1 087 / 77.4 | size x 0.532: **578** | **-348 [-541 .. -170]** |
| every contract | 1 333 / 155.9 | 1 319 / 457.2 | size x 0.341: 450 | -883 [-1 346 .. -471] |
| every contract without IRYSUSDT | 1 212 / 155.9 | 917 / 457.2 | size x 0.341: 313 | -900 [-1 360 .. -494] |

- With the smaller lots sent through the 500 $ deposit again (more of them find room): 987 / 589 / 457 / 341. The same picture.
- The bands hold the cut fixed. With the cut made anew in each draw: fine step -531 .. +1 080, without the coin -595 .. +458. These days do not say that S1 is worse at equal risk on the fine step; they say that the +468 $ is the price of risk and one coin.
- IRYSUSDT gives S1 382 of its 1 469 $ (74 in 1504), nearly all on one day, 23 October.

## 3. The state, on the tape
All 5 043 orders of S1 on one grid, not only twenty:
- The reference by my own rule (the last print 1 s back, or the first at or after the end) is the log's in 5 043 of 5 043: time and price. The end is exit + 4 ms or the give-up in 5 043 of 5 043.
- After an end, 1 646 blows come within 60 s. In 1 642 the first move of 5 % after the end is the blow taken. In the other four, and in one move left without an order, the move is exactly 5 % by the prices (0.0104 to 0.00988) and the code's division gives 0.04999999999999993: not counted. The same comparison stands in 1504, so the two cells are alike; "5 % and more" is not kept to the letter in either (a slip, no return).
- The give-up: my own MACD 6/52/21 on 0.25 s bars gives the same bar end + 4 ms in 107 of 107 orders whose extreme I could place (110 drawn).
- Blows seen in both cells: 14 424, and the order is the same in every field; only the reference differs, in 15 (cut at the end, as rule 2 says).

By hand, grid 0 (time of day; "from the end" = the reference is the first print at or after the end):
| | coin, side | what ended before | blow, after the end | reference, before the blow | move % | its end |
|---|---|---|---|---|---|---|
| chain | IRYSUSDT long | stop 19:23:22.573 | 19:23:40.328, 17.8 s | 1 003 ms | -5.005 | MACD + 4 |
| chain | IRYSUSDT long | stop 19:24:10.937 | 19:24:11.084, 147 ms | 147 ms, from the end | -5.015 | stop + 4 |
| chain | IRYSUSDT long | stop 19:24:24.824 | 19:24:26.155, 1.3 s | 1 000 ms | -5.067 | stop + 4 |
| chain | IRYSUSDT long | stop 19:24:38.871 | 19:24:40.094, 1.2 s | 1 000 ms | -5.730 | stop + 4 |
| chain | IRYSUSDT long | given up 19:25:39.129 | 19:25:46.802, 7.7 s | 1 000 ms | -6.444 | stop + 4 |
| | DRIFTUSDT long | stop | 04.12 22:47:25.025, 1.6 s | 1 022 ms | -5.994 | given up |
| | DOSUSDT long | stop | 24.11 12:56:10.409, 450 ms | 450 ms, from the end | -5.070 | stop + 4 |
| | CTUSDT short | stop | 19.10 07:40:16.252, 10.2 s | 1 001 ms | +5.525 | stop + 4 |
| | LABUSDT short | MACD | 04.12 22:47:48.268, 1.6 s | 1 056 ms | +5.718 | given up |
| | AINUSDT short | MACD | 06.11 00:49:43.281, 20.1 s | 1 004 ms | +5.009 | given up |
| | AWEUSDT long | MACD | 04.12 23:07:48.272, 23.8 s | 1 667 ms | -5.048 | given up |
| | QUSDT long | given up | 04.12 22:47:46.289, 22.9 s | 1 002 ms | -7.754 | given up |
| | MITOUSDT long | given up | 23.10 08:43:03.097, 6.2 s | 1 813 ms | -9.631 | stop + 4 |
| | VELVETUSDT long | given up | 01.12 10:29:08.608, 16.2 s | 1 193 ms | -5.004 | given up |
| refusal inside | STARUSDT long | stop | 15.10 02:24:40.261, 18.3 s | 1 201 ms | -5.045 | crossed at the arrival, same blow sent again; given up |
| refusal inside | AIAUSDT short | stop | 13.10 15:20:17.757, 22 ms | 21 ms, from the end | +5.147 | the same; given up |
| refusal inside | BULLAUSDT short | MACD | 05.12 06:08:15.543, 7.4 s | 1 104 ms | +5.045 | the same; stop + 4 |

Of the 66 lots of 1504 without an S1 order:
| 1504's blow | S1 at that moment | right by the page |
|---|---|---|
| IRYSUSDT short 23.10 19:24:26.359 | its lot of 19:24:19.659 is open until 19:24:43.383 | held, yes |
| BULLAUSDT long 05.12 06:01:33.687 | its order waits until 06:01:44.379 | held, yes |
| POWERUSDT short 10.12 17:38:19.636 | 170 ms after an end; from the first print after it the move is only 2.4 % | not a new move, yes |

- The split of the note is right: 45 under a lot or an order that filled, 5 under one that did not, 16 within 1 s after an end (113 - 727 ms), 10 of them with an S1 order within 5 s.

## 4. The chains
| fine step, lots of the deposit | 1504 | S1 |
|---|---|---|
| chains / lots a grid | 10 / 20 | 58.25 / 191.25 |
| longest | 2 | 26 |
| worst sum R, grids 0 / 250 / 500 / 750 | -3.0 each | -4.5 / -4.5 / -4.6 / -4.5 |
| deepest point inside a chain | -3.0 | -4.6 |

- **"No chain under -5 R on the fine step" is true on each of the four grids**, for the sum and for the deepest point inside.
- Before the deposit it is not: one chain a grid, IRYSUSDT long from 23.10 19:13:29, 5 lots, -5.6 R on all four grids. The deposit refused a part of it.
- Every contract: 164.25 chains, 595 lots, longest 37, worst -45.6 / -44.6 / -45.5 / -43.1 R, under -5 R 8 / 9 / 8 / 9. The worst on each grid is BULLAUSDT long, 5 December, 276 s; the next DOSUSDT long, 12 October, 21 lots, -19 R. Before the deposit -51 R and 16.75 chains.
- The hand runs of the note are right: BULLAUSDT long 40 lots, 37 by the stop, 274 s; IRYSUSDT long 26 lots, 24 by the stop, 242 s, -1.9 R. The money of IRYSUSDT came from the short side of the same minutes.

## 5. Kept, new, lost
- The note pairs lots whose fills lie within 60 s of each other. So 7 "kept" lots a grid are lots of two different blows, +31.7 R in S1 against -4.7 in 1504. That is the whole gain of the "kept" row (238.9 against 202.5).
- **By the blow itself** the kept lots are equal to the cent: 207.2 R in both. All the change is new blows.

| by the blow | kept, R in both | new, R [band] | without IRYSUSDT | lost, R |
|---|---|---|---|---|
| fine step | 396.75, 207.2 | 138, **+86.5** [-3.1 .. +220.8] | 74.75, +30.4 [-13.6 .. +77.9] | 9.5, -7.1 |
| every contract | 1 090, 262.9 | 499.25, +1.0 [-168 .. +172] | 431, -49.9 [-192 .. +66] | 52, +3.7 |

- The condition of the page reads the same on both: the band is not wholly under nought.

## 6. The places where the code reads the page its own way
None moves a number.
- An unarmed blow leaves the side free: one new order on grid 0 has no S1 end in the minute before it, and it never filled. Within 60 s of an end the first move is always the one taken (§ 3).
- A fill refused by the fill rules: 0.
- A lot with no exit on the tape: 0; 8 310 filled orders, 8 310 lots.
- The month's border: no order or lot stands over it; the first blow after it comes 482 s and 996 s later.
- The four orders whose wave never ends are one GUAUSDT blow, 17.12 09:00:12. It ends with its window 11 s later, no blow of that side follows.

Gates: the four `fills.tsv` of 1504 and the twelve files of the switched-off state say equal in `run-gates.txt`. The 53 lots without a book and the 1504 rows are those of the delay run to the last digit. The blind counts were committed before the $.
CI on the head: GC and Quality success. No conflict with the present master. New code is Rust, the shell files carry their `# Glue:` line.

## 7. Replacements, word for word
1. The line under «Rows» "Lots without a known book are not in the real sums: …" becomes:
   "Lots without a known book are in these sums, charged as in 1504's rule (the model less the gap of the worst quarter): S1 146 lots, 1504 53, four grids together. On the fine step they are the same 18 lots in both cells; left out or at the model the sum is +47.0 % / +46.4 % and the drawdown does not move."
2. New, right after that line:

   "**At an equal drawdown there is no gain** (S1's size cut to 1504's drawdown; the verifier's count):"

| set | 1504 $ | S1 $ at 1504's drawdown | less 1504 [band] |
|---|---|---|---|
| fine step | 1 000 | 994 (size x 0.677) | -6 [-320 .. +433] |
| fine step, without IRYSUSDT | 926 | 578 (x 0.532) | -348 [-541 .. -170] |
| every contract | 1 333 | 450 (x 0.341) | -883 [-1 346 .. -471] |

3. Under «Lots kept, new, lost», add:
   "The pairs are fills within 60 s, so 7 kept lots a grid are lots of two different blows (+31.7 R in S1, -4.7 in 1504). By the blow itself the kept lots are equal to the cent; new 138 lots, +86.5 R [-3.1 .. +220.8], without IRYSUSDT +30.4 [-13.6 .. +77.9]; lost 9.5 lots, -7.1 R."
4. The third row of the rule table: "no, by 0.02" becomes
   "no, by 0.02 (1.2 $, less than one lot): the mean of 1.39 / 1.38 / 1.38 / 1.76 by grid; 2.04 at the worst of the three prices"
   and to the bold line on chains, after "(worst 4.6 R)": ", true on each of the four grids; before the deposit one chain a grid stands at -5.6 R (IRYSUSDT long, 23.10)".

With these in and nothing else changed the branch is a LAND from my side. "No verifier … read these numbers yet" can then go; no critic has.

Scope vs owner words: «таймер мне совсем не нравится» and «да если был новый импульс мы пока такое рассматриваем» - the cell is that rule and nothing more. «ты куда то не туда свернул. опять взлом системы за счет риска» - not met by the note as it stands: it shows the gain without the equal risk; text 2 mends it.
Speed first: thirteen readers of 3 - 120 s, no engine run.
Not checked: the three conditions on days not yet seen; the feed and the queue in a chain of many lots within seconds.

RETURN t3/tk1125-quiet-state 95a771bf096ddeceb5ca62b97e3499ab502c9e39

# Re-check: t3/tk1125-quiet-state @ 8e49968c4daef5c382ab3ebf39907334d5cf9e83

Verdict: LAND. One file changed against 95a771bf096ddeceb5ca62b97e3499ab502c9e39. The four texts of § 7 are in word for word, and the head line now says verified, no critic. The two old sentences ("not in the real sums", "no verifier") are gone. Nothing else changed. CI on the head: GC and Quality success; no conflict with the present master.

Scope vs owner words: «ты куда то не туда свернул. опять взлом системы за счет риска» - met now: the equal-drawdown rows stand right under the money, 994 against 1 000 $ and 578 against 926 without the one coin.
Speed first: a diff and a text comparison, no count.
Not checked: nothing new; the limits of the first record stand.

LAND t3/tk1125-quiet-state 8e49968c4daef5c382ab3ebf39907334d5cf9e83
