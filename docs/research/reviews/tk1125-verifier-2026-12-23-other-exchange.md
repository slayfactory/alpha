# TK-1125 verifier: t3/tk1125-other-exchange @ 45bcb6f9a6cb6be44c53563630db0b87dfcc4e11 (H-493, PS-1517 amending PS-1502)

Counted by my own scripts from `events/`, `marks/`, the stored Bybit tape of November and the Binance tick store. No engine run, nothing downloaded from an exchange or the vendor.

Verdict: RETURN, for four texts of the note. Every number I recounted is equal and the word «not told apart» follows the letter. But the mark does not measure what the headline says: on 12 November 2026 at about 08:20 UTC Bybit's distance to Binance fell from 33 ms to 1 ms, and the note reads that as clocks.

## 0. The finding: the two exchanges stood 33 ms apart until 12 November, and 1 ms after
- Lag of price ticks, Bybit less Binance, 376 contract-days of November: +33 ms on every day from 1 to 11 November, +1 ms on every day from 13 to 30. On the 12th by hour: 33 up to 07, 1 from 08; by ten minutes the change lies between 08:10 and 08:20 UTC.
- It is distance, not a clock. Before the change there are TWO humps, +33 ms (0.60 - 0.71 of the area) and its mirror near -35 ms (0.12 - 0.23), with nothing between: each exchange answers the other one flight later. A clock step would move both the same way; here both fell into one hump at 0 - 1 ms.
- Bybit announced its move from Singapore to Tokyo that day ([press release](https://www.bybit.com/en/press/post/bybit-upgrades-trading-infrastructure-to-support-deeper-liquidity-tighter-spreads-and-better-execution-bb7fe27ea6211c4c2b8), [reprint of 12 November](https://www.plataformamedia.com/en/2026/11/12/bybit-upgrades-trading-infrastructure-to-support-deeper-liquidity-tighter-spreads-and-better-execution/)); seen in a search result, the pages were not opened.
- **Correction of my own record** `tk1125-verifier-2026-12-23-bybit-vendor.md` § 3: "in 4 of 10 common blows Bybit follows by one flight, in 4 of 10 both move inside 12 ms" is a mix of the two periods, not two kinds of blow. Its counts (226 / 25 / 246 raw) and the LAND stand: the kinds use a window of 60 s.

## 1. The test
- Equal: 108.5 lots +0.9047 R, 193.25 lots +0.3093 R, difference +0.4031. My band -0.017 .. +0.787, 2.8 SE 0.58.
- The seed: with 4 000 draws the lower edge runs from -0.038 to +0.013 over 400 seeds, median -0.015; 4 % of the seeds put it above zero. With 4 million draws it is -0.016. A fair draw does not move the word.
- The word follows the letter: the band holds zero. All seven rows beside it are equal within the draw.
- **What the mark is.** Of the 108.5 lots with `both` under 0.5 Bybit made half of the blow within 1 s after our send in 99, within 35 ms in 86.75. It never did in 9.5 (+0.91 R, 9.5 being all such lots of the test, floor 100). So "whose blow Bybit did not repeat" is not true of the group.
- The groups are two periods: 100 of the 108.5 lots lie before the change, 132.5 of the 193.25 after. Before it the news needed 33 ms, so `both` under 0.5 means that Binance passed half of the blow less than 35 ms before the send (96.75 lots, 98 % under) - a short blow. After it such blows are 0 - 8 % under.
- With the period in the strata the difference is +0.43, band +0.02 .. +0.82; before the change alone +0.70, +0.26 .. +1.10; after it 8.5 lots, nothing to read. After the fact, no word.
- With the mark set right by the way (half made by T + 34 before, T + 1 after): 26.75 lots against 275, under the floor.
- The thesis itself (a hole in Binance's book) is not tested by these groups: nearly every blow of our fine lots is made on both exchanges.

## 2. The rule's row
- My own first-come deposit: fine 1 000.70 -> 857.01 $ (-143.7, band -344 .. +22), 70 ms 858.41; every contract 1 334.49 -> 1 110.34 and 1 154.40. Months and sides equal to 0.1 $. Orders 233.5 / 62.25 / 180.75, lots gone 145.25 with +34.8 R: equal.
- 147.5 lots filled before u + 44 are kept; no fill falls at u + 44 itself; no order "not sent" has a fill before its cancel; no fill comes before send + 4.
- Where the loss comes from: the lots taken away earn too (+0.28 R not sent, +0.18 taken back; kept +0.66). No new lot gets in on the fine step, 19.5 (+59 $) on every contract.
- **The 40 ms is right only up to 12 November.** With 2 ms after it: fine 1 000.7 -> 640.4 $ (-360, -599 .. -151), every contract 1 334.5 -> 861.8 $ (-473, -839 .. -138). The rule loses more, not less; the direction of the row stands.
- Limit: later blows the base refused because the coin was busy are not given back by this deposit.

## 3. The marks
- `both`, `own`, `silent`, `u`, both half-way times recomputed from the tapes for 587 of 604 November events with a file (17 have an hour the store does not hold): 587 of 587 equal. The Bybit price equals too (one contract by 1 000, its unit).
- `both` ends at the send, `both_known` and `known_px` at the send less 40 ms, the standing difference at `ref`, `u` is the first print past half: nothing later is read. For November by recount, for October and December by the code only.
- Lots without a file: 91.25 fine lots, 9 coins, 68.75 of them in October, +0.39 R (AGTUSDT 47.75 lots +0.23, AINUSDT 19.5 +0.81). They can bend the size: all under gives +0.21 (-0.08 .. +0.49), all over +0.45 (+0.04 .. +0.86), marks drawn at the share of their month and side +0.30 (0.19 .. 0.43). The sign stays, the band's edge does not.
- **`first` needs the same correction: yes.** Before 12 November the day's median is taken only over differences under 30 ms, so it drops the true 33 - 38 ms and rests on 0 - 5 odd events a day (-20 .. +29 ms). By the letter of PS-1502 item 11, but not a clock. Raw, line 30 ms, fine step: Binance 156.25 lots (+0.65 R), together 136.5 (+0.32), Bybit 9 (+1.35, 89 % won); line 20 ms: 161.25 / 128.5 / 12 (83 % won).
- After 12 November `both_known`, `gap_known`, `own` and the target take a Bybit price 40 ms old where 1 - 2 ms would do.

## 4. The 90 % row
All five rows equal (won, R, distance, reached, base, pays even). "A near target" is right by the letter in each: no band against the base is above zero (the low third -0.20 .. +0.004). 22 % against 30 % at the same distance: right.

## 5. Blind first
d9f6b52ea was pushed 09:08:17 UTC (its CI run), the first money table is of 09:37:54 UTC. The five blind tables are equal in both commits. After the push `read.rs` gained the thirds of `gap` and the rows of their own, all listed in PS-1502 / PS-1517; the test's code did not change.

## 6. What may be quoted
- `first` Bybit, 90 %: do not quote. 10 events on 8 coins, R band +0.13 .. +2.20, raw clocks 89 % of 9, every contract 42 % of 48.5.
- `both_known` at or over 0.5: 83 lots, 85 events, +0.25 R, band -0.02 .. +0.50; right, not told from the base (+0.51, +0.36 .. +0.68) by itself.
- Longs -166.9 $, shorts +23.2 $: right. The shorts' band holds zero; quote only "the rule loses".

## 7. Beside the brief, after the fact, no word
The short last half is seen on Binance alone, with no other exchange: of all 413 fine lots those with half of the blow under 35 ms before the send make +0.64 R (291 lots), the others +0.20 R (122); difference +0.47, band +0.19 .. +0.77. On every contract +0.04, -0.10 .. +0.18. The cut comes from this very look; it needs its own section and a check against the earlier studies of the blow's length.

## What to change (texts of `other-exchange.md`)
1. «a lot whose blow Bybit did not repeat (`both` under 0.5) made +0.90 R against +0.31 R where it did» -> "a lot whose blow Bybit had not made half of BY OUR SEND (`both` under 0.5) made +0.90 R against +0.31 R where it had". After the bold numbers add: "It is not 'Bybit did not repeat it': in 99 of the 108.5 lots Bybit made half within 1 s after the send, in 86.75 within 35 ms; in 9.5 it never did. 100 of the 108.5 lots lie before 12 November 08:20 UTC, when Bybit stood 33 ms from Binance; since then it is 1 ms. The mark is mostly a short blow and the period; the thesis is not tested by it."
2. «Clocks: the day median ... is about +20 ms up to about mid-November and +2…6 ms after; early days rest on 1–5 events» -> "Way between the exchanges: Bybit 33 - 38 ms later up to 12 November 08:20 UTC, 1 - 4 ms after (Bybit's move to Tokyo), no clock error. The day medians of about +20 ms before it are what the 30 ms cut leaves of 1 - 5 odd events."
3. The rows of `first`: add the raw values of § 3 and "the day's median must not be taken off before 12 November".
4. The rule's row and «Read it with care»: "40 ms holds up to 12 November; after it Bybit's price is 1 - 2 ms old at Binance, and the rule, `both_known`, `gap_known`, `own` and the target were not recounted with that".

## Code
Tests cover the end of `both` at the send, the age, silent, the median, `u`, the cancel against the fill, the deposit. No key, no url of its own; the vendor and candle readers are reused; no day after 18 December is opened. The python check has its `# Glue:` line. CI on the head: GC and Quality success. Merges cleanly into master 8629d71f8. The branch holds the vendor branch two commits before its head; merged in either order the vendor's files stay those of d6b120618ee70ad8b86df8268dbadaa8cdc8c462.

Scope vs owner words: «искать взлом рынка в другом месте» - answered for "Bybit as a sign for our lots": no rule from it; «огромный винрейт типа 90%+» - no row reaches it.
Speed first: every script under a minute and a half, in parallel parts, at most 6 niced processes for one minute; no engine lock.
Not checked: marks of October and December from the tapes (no stored tape), the vendor's 404 answers, the `holed` counts.

RETURN t3/tk1125-other-exchange 45bcb6f9a6cb6be44c53563630db0b87dfcc4e11

---

# Re-check: t3/tk1125-other-exchange @ 2730ff2e2f4a502dbe64224b42e0c2572dbfd40c (texts only)

One file moved since 45bcb6f9a6cb6be44c53563630db0b87dfcc4e11: `kb/task/TK-1125/other-exchange.md`, 6 lines in, 3 out; no code. The four texts stand as I asked, every number in them equals mine; my 2 ms count is named as mine. A slip, no RETURN: «Not checked» still says that the rule's $ has no second implementation; § 2 above is one.

## (a) The sentence for L-1101
"Corrected: the two humps are two periods, not two kinds of blow - until 12 November 2026 08:20 UTC Binance was ahead on all 26 coins (191 of 210 common blows by 28 - 50 ms, none at 0 - 12 ms), since Bybit's move to Tokyo 202 of 284 lie at 0 - 12 ms and neither exchange leads (17 against 24 by 20 ms and more), so 'the size is a few coins'' is withdrawn: UAIUSDT stood out only because 85 of its 88 blows fell before that day."

Counted on 494 common blows of November, both exchanges timed to 2.5 % from one common start.

## (b) The live rule before and after 12 November 08:20 UTC (Binance fills, cell 1504, four grids; a row, no word)
Before = 42.3 days, after = 36.7 days; 95 % bands by 3-day blocks.

| step, side | before: lots a grid, R a lot | after: lots a grid, R a lot | after less before | 2.8 SE |
|---|---|---|---|---|
| fine, both | 267.0, +0.56 (+0.35 .. +0.79) | 146.0, +0.42 (+0.26 .. +0.65) | -0.15 (-0.43 .. +0.16) | 0.42 |
| fine, longs | 118.5, +0.77 (+0.43 .. +1.06) | 41.5, +0.63 (+0.31 .. +0.87) | -0.14 (-0.57 .. +0.28) | 0.61 |
| fine, shorts | 148.5, +0.40 (+0.18 .. +0.68) | 104.5, +0.33 (+0.06 .. +0.71) | -0.07 (-0.46 .. +0.37) | 0.58 |
| every, longs | 340.25, +0.49 (+0.32 .. +0.65) | 322.75, +0.05 (-0.11 .. +0.20) | -0.44 (-0.67 .. -0.22) | 0.31 |
| every, shorts | 304.75, +0.14 (-0.08 .. +0.37) | 353.0, +0.19 (-0.04 .. +0.35) | +0.05 (-0.27 .. +0.32) | 0.42 |

- Fine step: no change to be seen; the share filled is 47 % before and after, the blow 6.1 % and 6.0 %. Lots a day fell from 6.3 to 4.0 (longs 2.8 to 1.1): fewer blows, the same fill.
- Every contract: the longs weaken, and it is the other step (+0.34 R before, -0.04 after). By weeks it is not a clean step at that day (weeks before: +0.35 .. +0.79 with one at +0.05; after: -0.59, +0.05, +0.43, +0.03, +0.19, -0.71). A date split carries the market of the date too, so Bybit's move is not shown as the cause.

Scope vs owner words: «пока продолжай покать перекапывать» - texts right, the finding split and put beside the live rule.
Speed first: two passes, 30 s the longest, at most 4 niced processes, no engine lock.
Not checked: nothing new in the code (none moved).
CI on the head: GC and Quality success. Merges cleanly into master 8629d71f8.

LAND t3/tk1125-other-exchange 2730ff2e2f4a502dbe64224b42e0c2572dbfd40c
