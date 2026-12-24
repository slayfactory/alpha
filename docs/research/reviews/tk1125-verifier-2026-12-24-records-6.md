# TK-1125, records-6: the amended spec v8 and the four frozen rows - verifier, 24.12.2026

`t3/tk1125-records-6` @ 7a86ecfda34432122abcb0422d96b199c5314b44, texts only. My records of H-536, H-537 and H-539 are among the sources, so for those numbers this is the source checking its copy, not a second pair of eyes.

**Verdict: RETURN, for six texts (section 5).** Three numbers are right in their digits and wrong in their label (575 $, 38 %, 1 009 $), and none of the four frozen rows can be run by somebody who has read nothing else. The rest is right.

Scope vs owner words: «не забывай проверять себя в спеке на хуйню», «перепроверяй спеку» - every number of the 12 lines against its source, and the rows read as a stranger would.
Speed first: texts only, no srv, no run.
CI of the head: GC and Quality still in progress when I read them; the next head needs its own.

## 1. The numbers

Equal to the source: the whole headline (954 $, 191 %, 52 $, 9.9, 406, 56 %, 1.53, -3.5 %, months, sides, 1 262 $, 252 %, 143 $), 40 - 46 $ [-106 .. 13], the five tape prices, 226 %, 0.88, 38 %, all of the wall row, both borders of rule E, +0.62 and +0.30 with their bands, 937 $ at 35 $.

| where | written | the source |
|---|---|---|
| spec, «The network» | «the same rule at 8 ms everywhere: 575 $», under the one-clock headline | H-536, H-539: 575 $ is the engine as it is, **the stop knows of the fill at once**. Its like is 1 009 $, not 954. One clock at 8 ms was never read at the book |
| spec, the same line | 1 321 $ at 4 ms, beside 954 | one grid, tape prices, one clock: 1 321 there stands for 954 at the book. Not said |
| spec, «Asked beside it» | 38 % at 8 ms beside 226 % at 4 | 226 % is one clock, 38 % the old one; like for like 216 -> 38 % (1 081 -> 192 $) |
| freeze, «One clock» | «the 1 009 of the gate» | § 2 of the same page: the gate is **1 000.70 $**. The 1 009 $ are the same 406 lots after the exits were mended; the 9 $ are December's (108 -> 117) |

## 2. Can a stranger run the rows

- **One clock:** no. «4 / 4» is not explained, there is no command and nothing says what it is compared with.
- **The wall:** no. Missing: what arms it (1 % within 1 s), the stop (0.5 % behind the wall), the size, when the order is taken back, whose bound, and which book. «+221 $ at the book's drawdown» is beside the one-clock book of 954 $, while «the book» on this page is § 2's.
- **Rule E:** nearly. Missing: which lots, that the money at the extreme's own price counts, and that a stop past 10 % of the best price has no mark.
- **Life of 1 s:** no. Missing: where the second starts, that the taking back flies 4 ms, and what is read.

Chosen after the numbers and not said in the row: the wall's fine step (the cut was made after the whole set read -3 .. -47 $ beside live); rule E is one of five size rules, and its border is the lower third of lots of a 3 - 5 % blow on the same days; 1 s is one of ten lives and has the most $ at live's drawdown of them. «Each was chosen on the seen days» does not tell a reader how many were tried.

## 3. The ten records

All ten are byte for byte the last version on their authors' branches: `tk1125-behind-critic` (2), `tk1125-behind-verify` (1), `tk1125-bybit-quotes-verify` (4), `tk1125-call-off-critic` (1), `tk1125-quick-small-critic` (1), `f348f62c` (1).

## 4. Checks

`python tools/kb.py check`: 0 errors, 5 warnings (stale items of the plan, not of this branch). No conflict with `t3/tk1125-wall-stand` 743db2a84, `t3/tk1125-behind-run` b0b67c8bb and master aacab7e0e.

## 5. Texts

1. `spec-v8-draft.md`, replace the bullet «The network» by: «- **The network.** The engine as it is, the stop knowing of the fill at once: 1 009 $ at 4 ms, 575 $ (115 %) at 8 ms, drawdown 50 $. One clock at 8 ms is not read at the book. By tape prices, one clock, one grid: 1 477 / 1 321 / 1 029 / 924 / 714 $ at 3 / 4 / 5 / 6 / 8 ms, about 150 $ a millisecond; the 1 321 there stand for the 954 of the headline (verifier of H-539).»
2. The same, replace «226 % at 4 ms, better in 0.88 of the draws where 0.9 was asked, 38 % at 8 ms.» by: «226 % at 4 ms on one clock, better in 0.88 of the draws where 0.9 was asked. On the old clock 216 % at 4 ms and 38 % at 8.»
3. `new-days-freeze.md`, replace the opening bold sentence and the one after it by: «**Rows added on 24.12.2026, before any new day is opened; none is a word, none moves § 2 or § 3.** Each was chosen after its numbers on the seen days were read; how many were tried stands in the row. Common to all: fine step of § 2, four grids / 4, one 500 $ deposit at 1x, 5 $ at the stop, at most 500 $, fees of § 2, exits at the mended book price (`book walk --beyond-after`), 3-day blocks. Each is read once, as written. Before registration the commit and the hash of the binary are copied here, and the row must first give its seen number.»
4. The same, replace the row «One clock» by: «- **One clock** (H-536, `reject-news.md`, cell 3404 there; the lowest of the clocks read, the headline by its page's rule). Cell 1504, but the robot learns of a fill 4 ms after it. Only then may the stop be sent, and it flies 4 ms more. At that news the robot leaves if any print since the fill stood beyond the stop, also when the price is back inside. The news of a refusal takes 4 ms too. Command: `book stop-news --cell 3404:1504:4:4` (`tools/p42/tk1125/reject/read.sh`). Read: the set of § 4 and the paired $ against cell 1504 at the same exit prices. Seen: 954 $ at a drawdown of 52 $ against 1 009 $ (§ 2's gate of 1 000.70 $ is the same 406 lots before the exits were mended).»
5. The same, replace the row «The wall on the fine step beside the book» by: «- **The wall on the fine step beside the book** (H-537, `before-wall.md`, `wall-stand.md`; the fine step was cut out after the whole set had added nothing to live). Wall = mark price x (1 - bound) for a fall (we buy), x (1 + bound) for a rise (we sell); bound = the contract's price bound in that day's `exchangeInfo`. Armed by a print 1 % or more from the last print at least 1 s old, toward the wall and within 8 % of it. One post-only limit 1.5 % before the wall, moved with every mark row; a row is known 250 ms after its stamp, every message flies 4 ms. Taken back at the end of the MACD 6/52/21 wave of the arming print. Filled by a print beyond it. Stop 0.5 % behind the wall of the moment of the fill, exit MACD 12/104/42, both on one clock. Size 5 $ over the stop and fees, cut to what the other side's takers trade at our price or beyond in the second after the fill. At most 2 500 $ resting and open, nearest to its wall first, fine-step contracts only. No lot after Binance has shut new positions before a delisting (its notice; none found: 48 hours). Commands: `tools/p42/tk1125/beforewall/run.sh held | walk | held-read`, then the lots with `fine` = 1. Read: R a lot, and the $ of one deposit shared with the row «One clock» at that row's drawdown; in one ms the live lot goes first. Seen: 127 lots, +0.76 R; together 1 235 $ at 55 $, +221 $ over 954, +3 $ without the wall's 3 best coin-days.»
6. The same, replace the rows «Size by the money behind the extreme» and «The order's life of 1 s by the clock» by: «- **Size by the money behind the extreme** (H-540, `behind.md`, the critic's rule E; one of five size rules, the fourth reading of this mark in R; the border is the lower third, inside each side, of the lots of a 3 - 5 % blow on the same seen days). Lots of cell 1504. Mark = the $ resting from the blow's extreme, its own price included, to our stop, in the last book stamped before the send. Size x min(1, mark / border), border 50 067 $ for a short, 35 425 $ for a long. A lot without a book, or with a stop past 10 % of the best price, keeps its size. Read: R a lot over the border less R under it, on the fine step and, beside it, on every contract. Seen: +0.62 [+0.22, +1.01] and +0.30 [+0.09, +0.67].
- **The order's life of 1 s by the clock** (H-530, `order-life.md`; one of ten lives from 20 ms to 10 s, the one with the most $ at live's drawdown). Cell 1504 with `bl=1000` in place of `bl=w`: the second starts at the first print 5 % away, a new extreme inside it is followed as before, the taking back flies 4 ms. The stop knows of the fill at once, as in cell 1504. Read: $ at the drawdown of cell 1504 and the paired $ against it. Seen: 937 $ at 35 $, 286 trades, against 1 009 $ at 52 $.»

## 6. Not checked

- The Chronicle ids L-1125 - L-1127: the database is on srv and this task has no srv.
- The commands of texts 4 and 5 were read in the scripts, not run on another stretch of days: day limits may be fixed in them.
- Whether the four rows are the right ones to freeze: that is the coordinator's and the critic's choice.
