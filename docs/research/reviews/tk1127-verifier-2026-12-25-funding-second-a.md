# TK-1127 / H-577 verifier: read A of PS-1573 and the sale account - RETURN for three texts, every number stands

Branch `t3/tk1127-funding-second` @ 62eb06f935cc5bb152d4cda36f2d68862dc0981c, result `kb/task/TK-1127/funding-second-result.md`. 25.12.2026. % of a position after fees. No run and no code change is asked for: three sentences, ready below.

**Verdict: RETURN.** A is read by the page and rebuilt fill by fill by my own code: it does not pay (- 0.032 %, 216 fills). The sale account is rebuilt too. Returned are: «2025 stays unread for the sale», which the page itself contradicts; «one row holds its size», where the count gives three rows; and a silent property of the sale's entry price, worth 0.04 - 0.09 % a time.

Scope vs owner words: «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «только если пробуешь не упарывайся жестко. сначала мвп собирай». The trade has the stop and was read once on the shut half; it does not bring money there, and the page says so in its title. The sale is outside the page's trade; it is held as an account and no order is counted. Inside the words.

Speed first: the shut half was cut in 2 min 17 s and counted in under a minute on 3 threads (measured). Nothing in the branch waits on speed. B not run saved its download.

## How it was checked
Own extractor and counter (`kb/task/TK-1127/funding-second-verify-a/ext.rs`, `ana3.rs`, no crate of the project), from the tick store, the 1-minute premium and the paid rates. Output `ana3.txt`, my fills `own-shut.tsv`. On the shut half only the registered trade and rows the result already prints were counted; no new cell of the trade. The one addition on the sale is a harsher price for the same entries (section 3).

## 1. Read A was made by the page
- Shut half: blocks 4, 7, 9, 13, 14, 15, 16, 18, 19, 20, 22, 24, 25, 39 days, 10 October - 14 December. 744 coin-stamps at PRED <= - 0.3 %, 27 on the cap, none off the paid rate by over a tenth. As told.
- Binary: 311474249 to a50322321 is one type alias in `looks/src/fundsec/cells.rs`; no behaviour in it.

| the trade, shut half | result | mine |
|---|---|---|
| fills / stamps | 216 / 194 | 216 / 194 |
| same ms, net and stop | | 216 of 216 |
| mean, % | - 0.032 | - 0.032 |
| band by day | - 0.138 .. + 0.074 | - 0.135 .. + 0.075 |
| won / stopped, % | 52 / 26 | 51.9 / 25.5 |
| mean win / loss | + 0.44 / - 0.54 | + 0.441 / - 0.542 |
| October / November / December | + 0.015 / + 0.066 / - 0.211 | + 0.015 (37) / + 0.066 (109) / - 0.211 (70) |
| sum; without the best day; coin | - 7.0; - 11.6; - 12.0 | - 7.0; - 11.61; - 12.01 |
| one 500 $ deposit | 194 fills, - 30 $, - 23 a month, fall 95, Sharpe - 1.7 | 194, - 30.1, - 23.2, 94.5, - 1.7 |

- All three bars fail (mean, band, without the best day). The open half by the same code: 208 of 208 fills equal, + 0.167 %, deposit + 135.2 $, fall 16.2.
- The minus is December's: October and November together + 0.053 % on 146 fills, by day [- 0.048; + 0.152], also no pay by the band. December is not one kind of month: + 0.208 on the open half's 70 fills, - 0.211 on the shut half's 70. By block: 27 November - 4.2, 3 December - 10.0, 9 December - 1.1, 12 December - 3.7; best 15 November + 7.9.

## 2. My nine texts of dbdfc221f
Taken in: the caps rule with a test over the cap; the candidate's last days; the texts of `funding-second.md`; tests of the deposit, the cancel with the stop, the bulk and the cut. My date was wrong and the executor is right: the 49 fills are 15 - 18 December. A line on it now stands at the top of my old record.
- Not taken: the bank row. `chron.py hyp show H-577` still says «the same ms on all coins», its next step is still the read on the shut half, and no outcome is entered. The coordinator's step in the Chronicle, not a file of the branch.
- No test of late coins and `open_day`. Optional.

## 3. The sale as an account
Every row of the four tables is mine to the last digit printed (never, always, won, months, sums, both halves, T + 4 and T + 100); the bulk to 6 ms on every quantile (rounding of the quantile). Zero at a charged share of 0.64 and 0.58: the same. The section head says «no trade, no verdict», and the numbers are kept under it.

**Does a price used lie before the order could be in the book? Yes, in part, and the result does not say so.** The rule takes the worst print from the last one before the arrival to 20 ms after it. Where nothing prints in those 20 ms, the entry is a print from before the order: 137 of 742 (18 of 100) on the open half and 88 of 772 (11 of 100) on the shut half at T + 4; 44 and 18 at T + 100. Age of the print before the arrival, over all entries: median 8 ms, p90 62 and 32 ms at T + 4.

I priced the same entries never better than the last print of their own side, that is, the side of the book they hit:

| 0.3 % and more, T + 4 | result: never / always | own side: never, won | by day | own side: always |
|---|---|---|---|---|
| open | + 0.469 / - 0.262 | + 0.382, 85 % | + 0.328 .. + 0.435 | - 0.349 |
| shut | + 0.408 / - 0.296 | + 0.354, 85 % | + 0.306 .. + 0.406 | - 0.350 |

T + 100: + 0.371 and + 0.366 never, - 0.361 and - 0.339 always. Over 1 %: + 0.923 and + 0.971 at T + 4. The sign of both columns holds in every band of 0.3 % and more. Under 0.3 % it is - 0.08 never charged. This too is prints, not a book.

**Where it stands beside the bulk:** all entries at T + 4 are before it, 95 - 96 % at T + 100. A charge that falls by time leaves nothing, as the result says.

## 4. Sentences wider than their count
1. **«2025 stays unread for the sale of section 2» is not so.** The page's own «Seen before» line says TK-976 read the way of the price after the same stamps in 2025, 4 ms - 16 s. The sale lives in the first half second after T, inside that window. The critic of TK-976 printed the 2025 way at + 50 / + 100 / + 250 ms for rates of 1 % and more: - 0.05 / - 0.34 / - 0.54 %. Not read in 2025: the sale's own fills and fees, and as far as I found, its way at 0.3 - 0.5 %. A next page that takes 2025 as unseen would rest on this sentence. The first half of the reason (no answer of B changes what is done) is right by the page.
2. **«One row holds its size on both halves» - by the same test it is three of 18.** «Band by stamp above zero» on both halves:

| exit, no stop of its own size | open | shut |
|---|---|---|
| take 0.75 rate, no stop | + 0.139 [+ 0.063; + 0.211] | + 0.126 [+ 0.053; + 0.193] |
| take 1 rate, no stop | + 0.073 [+ 0.017; + 0.120] | + 0.063 [+ 0.016; + 0.104] |
| stall 2 s | + 0.140 [+ 0.070; + 0.210] | + 0.078 [+ 0.013; + 0.139] |

   Take 0.75 by my code: by day + 0.057 .. + 0.201 and + 0.041 .. + 0.202. Its price: mean win + 0.32 against mean loss - 0.68, December + 0.016 on 70 fills, furthest against - 5.04 and - 4.96 %. The caveats that stand there (18 exits, picked after the read, no stop, - 0.036 with one) are right and stay.
3. «Their bands by stamp include zero» for 30 and 60 s: so (- 0.020 .. + 0.285; - 0.012 .. + 0.345). «Every k from 0.75 to 2 is below zero on A»: so.

## 5. Size: 82 files, 69 thousand lines
No text names these: `a/fills.tsv` (7 454 lines, 1.2 MB), `a/hours.tsv` (11 493), `a/months.tsv` (4 579), `a/rates-predicted.tsv` (2 997), `a/moment-coins.tsv` (2 629), and the grids at flights and sizes `cells-f20`, `cells-f50`, `cells-m30`, `cells-p30`, `cells-t-*`. `drops-a.tsv` is `a/drops.tsv` byte for byte. A's output was committed whole before the text was written, which is its worth as evidence. No return for it.

## 6. CI and the merge
GC and Quality are success on 62eb06f93 (the red ones are 298f0ac65). `looks/src/upbitpast/` equals master's; `fetch::e8`, which `fundsec` calls, is public there. Against master 27f6da234 the branch merges clean; `looks/src/main.rs` only gains `fundsec` and its two commands. `kb.py check`: 0 errors.

## Ready texts (three, no run)
1. Deviations, read B, in place of «2025 stays unread for the sale of section 2»: «The sale's own fills on 2025 are unread, but 2025 is not unseen for it: TK-976 read the mean way after these stamps there (4 ms - 16 s; for rates of 1 % and more - 0.34 % by + 100 ms, - 0.54 % by + 250 ms).»
2. «What turned», last line: «**Three of 18 exits keep a band by stamp above zero on both halves:** a take at 0.75 rate without a stop (+ 0.139 and + 0.126), a take at 1 rate without a stop (+ 0.073 and + 0.063), stall 2 s (+ 0.140 and + 0.078).» Then the caveats as they stand, and for take 0.75: «mean win + 0.32 against mean loss - 0.68; December + 0.016».
3. Section 2, under the first table: «The entry is the worst print from the last one before the arrival to 20 ms after it; at T + 4 in 18 (open) and 11 (shut) of 100 nothing prints in those 20 ms and the price is from before the order. Priced never better than the last print of the side it hits (verifier), T + 4: never + 0.382 / + 0.354, always - 0.349 / - 0.350.»

Optional: in place of «The verifier read (through a search …)» name TK-976, «Weak points» 2, where a critic quotes the exchange's page: «There is a 15-second deviation in the actual funding fee transaction time. For example, when you open a position at 08:00:05 (UTC), the funding fee could still apply». Drop `drops-a.tsv`.

## Where it can go
- **One probe, two questions.** TK-976 «Next» 1 waits for the same fact from the other side: is a holder who leaves at T + 5 / + 300 ms paid. A smallest position opened at T + 4 .. 100 ms and one closed there, on one stamp, read with the income record, would answer both H-364 and this sale. If the charge is taken by who holds at T, both could pay; if it is taken near the bulk (about T + 0.3 s), both may lose. Real orders: the owner's word.
- The take without a stop, stall 2 s: rows for days nobody has read, with the worst trade counted into the deposit.

## Not checked
The book and the place in the queue; whether a position opened after T is charged; coins and days the store lacks (328 rows of the shut half); the public-file reader on real files; the exchange's page itself (I read the quotation in TK-976, not the page).
