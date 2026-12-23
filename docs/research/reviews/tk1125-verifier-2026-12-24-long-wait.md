# TK-1125 verifier: the hold, the network's delay, the pauses, the life of the order (H-528, H-530; PS-1531, PS-1536), 24.12.2026

Object: `t3/tk1125-long-wait` @ 58d60dbf04da4083f28403d2dee4430216a0bf32 (51 files, +5 041).
**Verdict: LAND.** Every number I recounted is right; four texts (section 7), the first corrects a wrong reason.
Scope vs owner words: «а попробуй повводить различные задержки от сигнала  до входа / посмотри все вообще сделки, сколько времени от сигнала до входа у всех» - holds, network delays, pauses, lives, and the time to the fill of every lot. In scope.
Speed first: stored engine files and own small readers, no engine run; parts side by side, each about a minute.
CI of the head SHA: GC success, Quality success (read at the end, not rerun).

## 1. Ten lives of the order (cells 3300 - 3309)
- The live cell of the turn equals the stored one on four grids (log, one binary). Own books from the engine's files: $, drawdown, $ at live's drawdown, trades, sides and bands of all ten lives and ten mixes **equal the note**, every contract too.
- Draws (own seed): 1 s has less drawdown in 97 % and beats live at an equal drawdown in 93 % (note 98 / 94); longs + 1 s shorts 89 - 90 % (90); longs + 100 ms shorts 96 - 97 % (97).
- **What the note does not print: the other lives.** At an equal drawdown 20 ms beats live in 77 %, 50 ms 83, 100 ms 76, 250 ms 39, 500 ms 94, 2 s 86, 3 s 71, 5 and 10 s 15. More $ than live: 14 % of the draws or fewer for every life up to 2 s (note, 1 s: 16).

## 2. One night of October
- Live's 52 $ is 9 lots, 23 October 19:55 - 24 October 01:30, all stopped: confirmed. The next falls of live are 41, 38 and 35 $.
- **Without the block of 22 - 24 October** live is 890 $ at 41 $, the 1 s life 809 $ at 35 $: 962 $ at live's drawdown, **x1.08 instead of x1.41**. 500 ms x1.26, 50 ms x1.20, 2 s x0.83, 3 s x0.96, longs + 1 s shorts x1.00. In the draws without that block 1 s still beats in 85 %.
- It is not all luck of the draw: throwing out as many live trades at random gives a factor of 1.41 or more in 0.7 % of trials.
- Sharpe, which does not hang on one fall: 10.9 against 10.4, difference [-0.9, +2.0].

## 3. What the count of 20 tries leaves
- «1 s: 187 % at a drawdown of 7 %, 284 % at the live one» is right as a row of seen days. Picking the best of the 20 on a random half of the blocks gives x1.52 there and **x1.16 [0.74, 1.65] on the other half**, over 1 in 76 %. So about a sixth more, zero not excluded, instead of two fifths.
- 1 s is picked in a quarter of the halves, 500 ms in a fifth: the clock is not located inside 50 ms - 1 s.
- At a fixed 500 $ the 1 s life earns 73 $ less [-208, +65]. It pays only if the size is raised with the smaller drawdown.

## 4. The lots a life of 1 s takes in place of the dropped ones
| | kept | dropped | new |
|---|---|---|---|
| fine step | 286 lots +0.65 R | 120.25 lots +0.12 R [-0.10, +0.38] | **none** |
| every contract | 735.75 lots +0.34 R | 406.25 lots +0.04 R [-0.07, +0.17] | 9.5 lots, +2.4 R in all |

- Up to 2 s no life takes a new lot on the fine step; 10 s takes 28.75 (+2.8 R). The whole effect is the dropping of late lots.
- Kept less dropped, a lot: +0.53 R [+0.18, +0.83]. The late lots pay little; that is the solid part. The split was seen before the page.
- Late longs +0.31 R [-0.16, +0.90], late shorts -0.01 [-0.31, +0.25].

## 5. The network's delay, and the news of a rejection
| ms | fine $ / dd | less 4 ms | without MAGMAUSDT and BTWUSDT | every contract $ |
|---|---|---|---|---|
| 4 | 1 009 / 52 | - | 683 | 1 334 |
| 8 | 575 / 50 | -434 [-735, -160] | 470, -213 [-486, +37] | 835, -500 [-833, -150] |
| 12 | 385 / 54 | -625 [-941, -333] | 245, -438 [-732, -186] | 316, -1 019 |
| 20 | 241 / 85 | -768 [-1 097, -472] | 158, -525 [-819, -276] | 186, -1 148 |

- **The drop from 4 to 8 ms is right and it is the entry**: entry alone at 100 ms 250 $, exit alone 1 010 $. It shows in both halves (725 to 379 $, 284 to 195 $) and in 20 of 27 blocks. Two coins carry half of it; without them the band at 8 ms touches zero, at 12 ms it does not.
- 183 of live's 406 lots fill in the four ms right behind the arrival and carry 748 $; 123 of them, 523 $, in the first. 8 ms loses 530 $ of lots and takes 172 $ of new ones. The delay is fixed in the model: a jitter of a few ms is not in these rows.

**The news of a rejection: no number of the branch moves, but the live rule carries the assumption, the held cells do not.**
- The live cell is byte-equal to the stored one, so 1 009 $ stands as printed. Hold 16 has no lot after a rejection on the fine step and 3.5 in every contract.
- In the live rule 50 of 406 lots, 194 $ of the 1 009, come after a rejection. Dropped altogether they leave 828 $ (8 ms: 500, 12 ms: 359).
- **No look-ahead.** By the code a resend reads the prints up to the news and arrives a full d after it, as the first send does. The engine's form is late, not early: with the reply r after the arrival and prints f old the news should stand at r - f, near 0 - 2 ms, not at 4.
- Own replay of the 274 fine orders with a rejection: at 4 ms all 274 as the engine. With the news at 2 ms 25 of the 50 lots stay at their ms, the others fill elsewhere, and 24 more orders fill; at 0 ms 22 stay and 60 more fill (9 coins, 11 days).
- In $: not counted, it needs the engine's exits. A proxy: the price 10 s after those 60 fills stands 4.0 % our way, after live's 50 lots 1.4 %. So live is more likely understated than overstated. One engine row with the news at 0 and 2 ms would settle it, for the 8 - 20 ms cells as well.

## 6. Rows 8 and 9
- Own books of all 29 cells: $, drawdown, $ at live's drawdown, trades and sides equal the note. None above live in $ or at its drawdown; the highest is off 1 %, N = 1: 860 $ at 88 $, 513 $. Its band alone reaches zero (mine [-422, +92]). 13 + 14 + 15 = 42 tries, right.
- «Rows, no word» is kept. The 13 cells of row 7 were read, not recounted.

## 7. Texts (none moves a number)
1. `long-wait.md`, the bullet on the rejection. Replace its second half, from «and the resend reads every print» on, by: «The resend reads every print up to that moment and arrives d after it, as the first send does: no look-ahead. Live the reply comes r after the arrival and the prints are f old, so the resend would leave at about r - f, not d: the engine's is late. Not mended. The live rule carries it as well (d = 4): 50 of its 406 fine lots, 194 $, come after a rejection; its $ with earlier news is not counted.»
2. `long-wait.md`, under the network table, add: «4 to 8 ms: -434 $ [-735 .. -160]; without MAGMAUSDT and BTWUSDT -213 [-486 .. 37]; 4 to 12 ms: -625 [-941 .. -333], without them -438 [-732 .. -186].»
3. `order-life.md`, after the shares of the draws, add: «Without the block of 22 - 24 October live is 890 $ at 41 $ and the 1 s life 962 $ at that drawdown (x1.08, not x1.41). The best of the 20 rows picked on one half of the blocks gives x1.16 [0.74 .. 1.65] on the other.»
4. `order-life.md`, «a taken-back order frees the coin for the next blow», add: «on the fine step no life up to 2 s takes a new lot; the difference is the dropped late lots alone.»

## 8. The question where the two pages meet
**Is a short life better than the live MACD life at an equal drawdown, or is it one night of October?** Partly. That late lots pay little is not the night: without it the late lots pay +0.18 R (the kept ones on all days +0.65). The size of the gain at an equal drawdown is mostly the night: x1.41 falls to x1.08. `alive` does not sharpen it; the clock carries what both see.

An honest next test (my proposal, not counted):
- One life named now, 1 s from the first print 5 % away, on days nobody opened. No grid, no mix.
- Measured: R a lot of the lots live fills later than that against the earlier ones, with the band by 3-day blocks. Not the realised drawdown of one path: a single fall decides that.
- Size: the gap is 0.53 R, its error 0.17 on 79 days. To see the same gap with a power of 80 % takes about 60 days of the same rate (model).
- Written before: the late lots' mean at which the order is cut, and the size the smaller drawdown would buy. Without a larger size the answer in $ is about -73 $, whatever the drawdown.

## 9. The code and the landing
- `blow.rs`: the key `hd` holds the send; at 0 no branch of the old path changes (four gates equal). A new extreme voids a held order; two tests of the hold.
- Conflict with master: `src/wickentry/book/recheck.rs`, two module lines, keep both. With `t3/tk1125-volume-burst`: `recheck.rs` and `tests.rs`. The merged head needs its own green CI.
- No line in `kb/task/TK-1125.md` comes with the branch: the coordinator adds it.
