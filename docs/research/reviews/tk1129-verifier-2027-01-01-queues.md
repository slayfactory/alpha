# TK-1129 verifier: the queues that widen the round trip, 1 January 2027

**RETURN `t3/tk1129-queues` @ `0a758e455776dbe770be3bf862360f453367f7b7`: text only.** The code passes and every stored figure repeats. Three sentences that would go to the owner do not follow from the figures (F1 - F3). With the texts below in `queues.md` the branch lands; the code need not be read again.

- **Scope vs owner words:** «Надо просчитать риски роста бекпрешура и других метрик расширяющих ртт и как их либо избежать либо частично нивелировать хотяб»: a map, a price, cures: met. «мощности пока не наращиваем»: machines are listed, not planned: met.
- **Speed first:** one Rust reader, each pass under about a minute on srv cores 0 - 2; the year's rows by the old program about 4 min in the background.
- GC and Quality are green on exactly this head. Reader: `kb/task/TK-1129/queues-verify/recount.rs` (plain `rustc`, none of the executor's code), outputs beside it. Figures are measured unless marked.

## 1. Code
- `busy=` off changes nothing. The master's `alpha-rows` and the head's, 13 rows of the old keys with `--trades`, October - December: 888 515 bytes, the same. The whole year by the master's program: all 452 stored lines of the rows without `busy=` repeat byte for byte.
- `busy=` on is right: version 4's winners of the 5+ minutes taken out of the tables by my own filter, then read by the **master's** program: 12.74 / 2.06 / 6 535, the page's row.
- Tests, by reading (no mutation run): they can fail, each asserts a definite value (overtaking, standing, the coin's own later print, the 24 ms, the busy minute both ways). **Not covered:** `tapes::across`, which makes the 58 %, and the 40 ms cut in `lots::run`. My recount stands for both.

## 2. The numbers
| said | recount | may be told as it stands |
|---|---|---|
| 3 / 4 / 6 / 8 ms: 8 345 / 7 151 / 5 228 / 3 628 $ | the master's program on the same tables: the same bytes | yes |
| the measured tail, -126 $ | 7 025 repeats, **but it is a net**: a send under 4 ms takes the 3 ms lot. With those held at the 4 ms lot: version 4 7.69 / 1.95 / 6 532, **-619 $**; C 7.84 / 1.81 / 10 608, **-1 254 $** | **no, F2** |
| worst, 12.74 % / 6 535 $ | repeats (17 minutes, 255 lots) | only as the bound for a late **order**, F3 |
| 58 % of 50 ms+ on one line only | 2 644 of 4 573 repeats, **but the other two were mostly late too**: both under 8 ms in 555 | **no, F1** |
| 15 of 22 123 overtaken by other coins | repeats; all 15 late on all three lines | yes, for 29.12 only |
| 11 lots, +57 $ | repeats (+56.6). Version 4 has 2 of the 11. Six of the 11 fall in 10.5 s of 8 November. **Seven (+52 $) are 16 ms+: the live bot refuses them already** | with F3 |

## 3. Whose queue: what is shown
**F1. «On one connection alone» is a threshold, not a finding.** 29.12, 50 ms+:
- of the 2 644 coin-ms «on one line only», another line was 8 ms+ late in 2 089 (79 %). One line late with the others under 8 ms: 555 of 4 573, **12 %**, not 58;
- 2 489 of the 2 644 are line c, and 2 171 of all lie in 20 s from 08:07:00;
- the lines fall silent **together**: 85 silences of 15 ms+ that end with late prints stand on all three at once (within 2 ms at both ends), 73 - 75 % of lines c's and d's. At 08:07:06 41 ms on each. Three addresses, three processes: a common cause. Line b has 157 such silences of its own; not explained.

**A connection's own queue does exist**, in better cases than the 58 %: 08:07:07.0, middle lateness 4 / 95 / 4 ms; 07:32:02, the tape's largest burst, line b 160 then 531 ms late and **reset by the exchange**, back after 1.0 s, line d 75 and 69. That burst is not in the page's table (b's prints are missing) and the page does not name the reset.

| claim | state |
|---|---|
| after the exchange's event stamp | shown for 29.12 (`E - T` 1 ms at 99 %). Before the stamp nothing can be said of the engine itself: where `E` is set is not documented |
| not one coin's queue | shown for 29.12, a morning without a blow. At live's own sends the vendor's recorder says the opposite: 7 of 12 |
| on our connection | **not shown**: most of it is common to three connections. The exchange before its connections and our machine's entrance are not parted (one order request fell inside a common silence: too few) |
| not our program | 12:47 by the coordinator's stamps (not checked here). 29.12: not measured, each line was a process of its own with no zero-window count |
| 1 January 12:47 | both lines on one address: undecided, as the page says |

**What the trial day's log must add to the page's list:** each line's silences of 15 ms+ (start, end); a tick of our own every 10 ms and its longest gap a second (a stolen processor); an order-line request in flight during a silence (the network card works, the feed does not); each reset with the lateness before it. Steal and softnet by the second cannot see 15 - 60 ms.

**The order of cures** holds, for other reasons than the page's. Two addresses first: free, it covers a reset and one slow line, and without it 12:47 cannot be read; it does **not** cure the common silences. Splitting second, on the probe's word. The kernel's buffer: no gain is counted (0 / 0 / 0); harmless, not a cure.

## 4. Late orders: the lever exists
**F3. The live bot already refuses news over 16 ms late** (rule 16A.13): `bot/src/main_loop.rs:794-797`, `late_ms: 16` at line 65, taken by the live form at `bot/live/src/main.rs:413-418`, by the time the print was read (`bot/live/src/engine.rs:462`). The page calls it «not built» and «a separate question».
- «No threshold found» is stated as what it is: too few lots.
- A 65 ms minute is therefore not the worst row. Every version 4 order of the 5+ minutes gone: 7.17 / 2.00 / 6 943 (**-208 $**); of the 3+ minutes 7.17 / 2.00 / 6 791 (-360 $).

| risk | covered by |
|---|---|
| a stuck line, prints seconds old | entries: the 16 ms rule **only**. The silence rule does not fire: any arriving print resets it (`main_loop.rs:706`) |
| every line silent 1 s | cancel and sell all, `main_loop.rs:562-583`; reconnect after 5 s, `engine.rs:845` |
| one line dead | the other carries; replaced after 15 s, `engine.rs:839` |
| the clock gate, the guard | neither: the gate judges our clock (`bot/hands/src/lib.rs:1688`), the guard the bot's pulse (`bot/guard/src/lib.rs:372`) |
| **an open lot on old prints** | **its exits run late; only the resting stop at 10 % is left.** Priced nowhere; next to count |

## 5. Replacement texts for `queues.md`
1. Short answer, first bullet: «The long lateness on our stored tape (one quiet morning, 29.12) arises **after the exchange's event stamp** and is not one coin's queue there. It is mostly **common to all three connections**: of the 4 573 coin-ms 50 ms+ late, 555 (12 %) were late on one line with the other two under 8 ms. The exchange before its connections and our machine's entrance are not parted. At live's sends the vendor heard mostly the coin late (7 of 12).»
2. Short answer, second bullet: «1 ms at the middle is 1 200 $ (version 4) | 2 200 $ (C) a year; the tail alone 619 | 1 254 $ (model; sends under 4 ms held at the 4 ms lot). The harsh case, an order that is itself late in a crowded minute and misses the winners: fall 11 - 13 %, -600 … -1 000 $.»
3. Short answer, third bullet: «No lateness after which a lot loses was found (11 late lots, 6 of them in 10.5 s). The bot already refuses news over 16 ms late (16A.13, `bot/src/main_loop.rs:794`); nothing more is worth building as a price cure.»
4. § 1, row «one coin's own queue», ms: «not found on 29.12: 15 of 22 123 late coin-ms; at the vendor's late sends 7 of 12».
5. § 2, the paragraph «Late on one line only = …»: «Late on one line only is a matter of the threshold: of the 2 644 at 50 ms+ another line was 8 ms+ late in 2 089, and 2 489 are one line, mostly 20 s at 08:07. The three lines fall silent together (85 silences of 15 ms+). A connection's own queue is seen at 08:07:07 (4 / 95 / 4 ms) and at 07:32:02, where the exchange reset line b at 531 ms.»
6. § 2, the 12:47 table, and § 5, splitting: in place of «58 % of 50 ms+ on one line alone»: «on 29.12 one of three equal lines stood 95 ms late while the others were at 4 (08:07:07), and one was reset in the largest burst».
7. § 3, row «the measured tail»: add «a net: sends under 4 ms take the 3 ms lots; the tail alone 7.69 / 1.95 / 6 532 | 7.84 / 1.81 / 10 608».
8. § 3, «a 65 ms minute is priced by the worst row, not by it»: «a minute of news 16 ms+ late sends nothing: version 4 without the orders of the 5+ minutes 7.17 / 2.00 / 6 943, of the 3+ minutes 6 791. The exits of lots open then are not priced».
9. § 3, «19 a year»: «19 a year (17 by the waits version 4's row uses)».
10. § 4: «1 - 10 November» in place of «2 - 10 November»; the second bullet from «So **not sending**»: «**Not sending** is built: news over 16 ms late sends nothing. It would have refused 7 of these 11 lots, +52 $ (version 4: 1 lot, +17 $). Whether 16 is the right limit these lots cannot say. The gate's refusal (`recvWindow`) is not built: it drops the same orders, and our hands take a -1021 as a doubt of the clock.»
11. § 5: «≤ tail» = «619 | 1 254 $» in place of «126 | 287 $»; the last row: «built at 16 ms (16A.13); a tighter limit or the gate: not built»; the two addresses: add «covers a reset line; does not cure the common silences». § 6, item 4: «a tighter limit than 16 ms, the gate's refusal; anything that needs money».
12. § 6, the log: add the four items of § 3 above.

## Not checked
- The live figures of 12:47 (the coordinator's; Tokyo not entered), the prices of machines, the load shares and bytes of § 2, `E - T` at the vendor's sends.
- My first counts were in Python, against the owner's rule on passes over the tape; all were redone in Rust and only those are cited.
