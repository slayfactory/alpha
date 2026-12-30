# TK-1125 critic: the send decided print by print, rule W

Reviewed: `kb/task/TK-1125/print-by-print.md` @ 6f01a7255, the part 1 October - 18 December and rule W. February - July of rule P was not finished and is not read.

**Verdict: FIX, one rule and texts. Our 4 ms tables are true for a robot that waits, but not for W as written: W cuts the ms short in 9 | 7 of 100 of our sends (version 4 | sticks). With the clock restarted at each print of the ms the send equals the engine's in 98.6 | 98.8 of 100, at the same bound of 1 ms.**

Owner: «нужна максимальная правдоподобность движка» · «слушай а нет тут нигде никакого заглядывания в будущее?» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии»

Scope vs owner words: «заглядывания» - the look-ahead is real (rule P: 62 | 47 % of the $) and is closed by a rule a robot can follow; «правдоподобность» - the rule is tested on prints in the order they were heard, not on stamps. Nothing wider was opened.
Speed first: no engine run. 8 s for the feed record, 47 s for our sends' raw minutes (Rust, srv, nice); 64 + 32 mixed stored tables dealt, about 8 minutes on a busy machine.
Drop basis: 1 condition (a stick heard 12 ms late or later does not fill, `alpha-rows`' own rule), 0 checked as a detector here, 0 only label, 1 rejects: 3 - 4 of 100 stick sends, against us.
False positive: October holds 57 | 55 % of the $ of October - 18 December (version 4 | C), so every October - December row below leans on one month. The 98.6 | 98.8 is nine days of November.
False negative: rule P is the lower-$ row (853 | 791 $) and is steadier on nothing: its fall is higher too (11.22 | 8.61 against 7.14 | 5.88 %). W with a 2 ms wait makes fewer wrong sends than W' (99.0 | 99.5 right against 98.6 | 98.8) and is 24 | 42 $ behind it.
Axes: "the present figures lean on the last prints of the ms" = true plus. "W is the present rule at one more ms" = false plus in a crowd. "W is inside 4 ms only up to a road of 3 ms" = false minus: it is up to 4. "The post-only refusal is a hole" = false minus on these days.

Figures: version 4 | C or version 4 | sticks, as named; backtest, seen days.

## What I counted (analysis only, code in `/dev/shm/tk1125-critic-w` on srv, gone at a reboot)

**A. Our own sends on raw prints.** All first sends of cells 8504 / 8704 of 2 - 10 November: 293 of version 4, 949 of the sticks. The raw `@trade` messages are replayed in the order a recorder in Tokyo heard them. Gate: the engine's rule on the same raw prints gives the engine's ms and extreme in 293 of 296 and 949 of 968; the rest are left out.

| the ms is judged | same send as the engine, of 100 | less deep extreme | an earlier ms |
|---|---|---|---|
| at each print (rule P) | 36.9 \| 47.4 | 15.7 \| 9.6 | 47.4 \| 43.0 |
| **W as written: a later print, or 1 ms after the first print** | **90.8 \| 93.0** | 3.1 \| 0.8 | 6.1 \| 6.1 |
| W, 2 ms after the first | 99.0 \| 99.5 | 0.7 \| 0.2 | 0.3 \| 0.3 |
| W, 3 ms after the first | 99.7 \| 99.8 | 0.3 \| 0.1 | 0 \| 0.1 |
| **a later print, or 1 ms after the last print heard of that ms (W')** | **98.6 \| 98.8** | 1.0 \| 0.4 | 0.3 \| 0.7 |
| W', or a quote with a later stamp | 94.9 \| 96.2 | 1.4 \| 0.6 | 3.8 \| 3.2 |

**B. The feed beside the exchange** (29.12, three lines, 3.76 million coin-ms; crowd = raw prints of the coin in 24 ms). Share of ms still arriving when the rule judges, of 100:

| crowd | W, 1 ms | W, 2 ms | W' |
|---|---|---|---|
| under 100 | 0.7 | 0.04 | 0.3 |
| 100 - 299 | 9.7 | 1.0 | 2.1 |
| 300 - 999 | 17.2 | 3.9 | 6.3 |
| 1 000 and more (31 bursts) | 39.0 | 18.0 | 15.7 |

**C. The mixture.** Each second of sending draws the lateness one of our November sends had (A) plus 0.6 ms for the order, and takes the lot from the stored 3 / 4 / 6 / 8 ms table that covers that arrival; one deposit, launch brake, `alpha-rows`, judged at the send. A cut ms is paid at rule P's stored lot (October - December only). Mean of 8 draws; fall % / risk-reward / $:

| 1 October - 18 December | version 4 | C |
|---|---|---|
| the stored 4 ms row | 7.14 / 2.15 / 1 370 | 5.88 / 2.04 / 1 701 |
| *beside the exchange* (the recorder's lateness less 1.1 ms) | | |
| a robot that knows the ms is over | 6.03 / 2.22 / 1 509 | 5.87 / 2.11 / 2 021 |
| **W'** | **6.06 / 2.22 / 1 486** | **6.01 / 2.09 / 1 948** |
| W, 2 ms | 6.04 / 2.20 / 1 462 | 6.07 / 2.08 / 1 906 |
| W as written | 6.44 / 2.18 / 1 369 | 6.05 / 2.06 / 1 822 |
| *as the recorder heard it* (also: beside the exchange with 1.1 ms of the robot's own work) | | |
| a robot that knows the ms is over | 6.64 / 2.16 / 1 361 | 6.67 / 2.02 / 1 729 |
| **W'** | **6.56 / 2.12 / 1 328** | **6.80 / 2.01 / 1 608** |
| W, 2 ms | 6.80 / 2.13 / 1 285 | 6.88 / 1.99 / 1 560 |
| W as written | 6.99 / 2.13 / 1 261 | 6.98 / 1.99 / 1 540 |

February - July, 4 draws, **the road alone** (rule P's lots there were not ready, so a cut ms is not charged): W' 6.86 / 1.95 / 4 598 | 7.19 / 1.87 / 8 555 beside the exchange, 7.45 / 1.94 / 4 271 | 7.37 / 1.83 / 7 835 as the recorder heard it, against 7.11 / 1.98 / 4 387 | 7.17 / - / 8 170 in the 4 ms row. The lateness is November's; February - July heard its news 0.3 ms later at the middle.

Model. Kind to us: the lateness falls on random seconds, while in life it falls where the price runs (`tk1125-critic-2026-12-29-delay-tail.md`, count 3); version 4 later than 12 ms (2 of 100) is paid at 8 ms; the order's 0.6 ms was timed in quiet minutes. Harsh: an arrival under 3 ms is paid at 3 ms.

**D. The exchange's own best quote** (raw `bookTicker` with the exchange's stamp, the same nine days; age 0 ms in 1 138 of 1 264 sends, never over 5), filled orders:

| last print at the arrival | n | our order crosses at the end of the arrival's ms | at any quote inside that ms |
|---|---|---|---|
| beyond our price, version 4 | 20 | 0 | 4 |
| beyond our price, sticks | 36 | 2 | 9 |
| not beyond, version 4 | 102 | 0 | 1 |
| not beyond, sticks | 250 | 1 | 3 |

My mark "beyond" equals the page's on 356 of 356 lots found in both (four grids counted apart).

## 1. Is W the engine's rule at a road at most 1 ms longer?

The clocks: a trade matches inside ms t and is stamped t. Its print is heard at t + news; the news is measured from the stamp, so the lost part of the ms is already in it. W judges ms t, the order reaches the exchange at t + news + wait + 0.6. The engine puts every print of ms t + 4 ahead of the order, so its 4 ms row covers any arrival before **t + 5.0**.

**Never later than the page says:** the judgement comes at most 1 ms after the last print of the ms. That holds for W and for W'.

**Another price or another ms:**
1. **The prints of the ms reach the robot over more than 1 ms.** The real gap. 84 of 293 | 231 of 949 of our sends have such a ms; W sends wrongly in 9.2 | 7.0 of 100. The page names it as "not covered and not measured". It is now measured, and W' closes most of it.
2. **A later ms heard before the rest of this one: does not happen** on one connection: 0 of 3.76 million coin-ms, and no stamp runs back in our raw minutes. So a later print always closes the ms. With several connections it holds if each is read in its own order (trade ids); after a reconnect it does not.
3. **The closing print is itself a new extreme:** 0 of 1 242 sends; past our price: 5 of 293 | 17 of 949. The engine sends there too, at the old price (5.3), and pays for it by a refusal or a fast fill. The rule must say so, or a builder will skip the send.
4. **The re-send after a refusal is another rule, and small.** The engine sends at arrival + 4 ms having read every print stamped up to then. A robot hears the refusal about 0.6 ms after it and has heard prints only up to about 1.7 ms before. To equal the table it must hold the re-send until ms arrival + 4 is judged. All lots after a refusal: 10 a grid, -14 $ in February - July; 6, 0 $ in October - December (raw).
5. **`X` other than `MARKET`** (insurance fund, ADL) is in the raw stream and not in the archive. The robot must drop such messages before it judges a ms; my replay did.

## 2. «W stands inside the 4 ms at a road up to 3 ms»

**Too harsh by one ms: up to a road under 4.0 ms.** Road + 1 must stay under 5.0, not at 4. `alpha-rows` cuts the same way (`looks/lots/src/roads.rs:88`). So the quiet road (2.2 -> 3.2) and the middle of a crowd (2.7 -> 3.7) stand inside the **3 ms** row, with 1.3 ms left in the crowd for the robot's own work, which is not timed. The crowd's 75th (5.2 -> 6.2) is the 6 ms row; its 90th (16.6) is beyond every stored row.

- Arrivals before 5.0 under W', of 100: 85.6 | 88.5 beside the exchange, 66.9 | 69.3 as the recorder heard it. At 8 ms and later: 4.1 | 5.3 and 5.5 | 5.9.
- **No single stored row is honest for the crowd; the mixture is (table C).** W' makes 108 | 115 % of the 4 ms row beside the exchange and 97 | 95 % with one more ms of lateness. So the 4 ms row stays the main row for a robot that waits.
- The gain over 4 ms is the 3 ms table on the 69 | 72 of 100 sends that arrive earlier. It is not a promise: the robot's own work can eat it.
- **A slip under the plan row of `launch.md` (1 165 $).** It weighs the crowd classes by our sends counted in the store's joined prints (1 000 and more: 22 of 100 in October - December) and applies them to classes counted in raw trades. By raw trades 53 of 100 of version 4's November sends are in that class. The recorder did not hear those sends late (9 of 100 at 8 ms and later, the order included), the 31 bursts of 29.12 say 48. The two still do not agree; the plan row should name it.

## 3. The post-only caveat (29.6 % of the lots)

**Not a hole on the nine days that can show it.** 114 of 497 | 204 of 567 lots a grid are such lots; they hold 296 | 227 $ raw, **18 % of the $**.
- A seller's print under our buy hits a bid; it says nothing about the offer. In all 56 cases the last print was such a one, never a trade against the side we would cross. The page's words "rests on the vendor's quote alone" are right, and that quote is confirmed by the exchange's own stamped one.
- Refused for certain: 2 of 56 (all sticks). At worst, if the order lands on the worst quote inside its ms: 13 of 56.
- At stake (arithmetic, $ taken as even over these lots): 2 of 56 = about 19 $, 13 of 56 = about 120 $ of 2 942 raw, **0.6 - 4 %**. A refused order is sent again, so less.
- The count that decides it is this one (stamped best quote at the arrival) on more days: the free first days of the months hold the same stream. The stored pictures cannot: they are what is being questioned.
- What is left on these lots is the known first-ms question: 298 of the 318 fill within 4 ms of the arrival (`launch.md`, row 2a).

## 4. Better variants, by what they pay

1. **W', the clock restarted at each print of the ms.** Take it. A ms that is still arriving keeps the clock from running out; a silent one costs the same 1 ms. +117 | +126 $ over W beside the exchange, no later than W's own bound.
2. **Race of two or three connections, first heard wins, each read in its own order.** It shortens the tail (4.57 -> 3.34 ms at the 75th in a crowd) and the silence W' waits for. It pays where the money is: 3 -> 4 ms costs 308 | 542 $ in October - December.
3. **A wait of 2 ms from the first print:** 0.4 | 0.7 of 100 fewer wrong sends than W', and 24 | 42 $ less. Keep as the fallback if the robot's log shows more cut ms than here.
4. **Repair after a wrong send:** if a late print of the judged ms shows a deeper extreme, cancel and send again at once. Worth at most the 1.4 | 1.2 of 100 sends W' still misses. Later.
5. **Send at the print, then cancel and replace:** does not pay as a main rule. 63 | 53 of 100 sends would need the cancel, and it meets the order in the very ms the price runs through it: nine in ten such lots fill within 4 ms (`post-only.md`).
6. **A deeper extreme by a fixed step:** the wrong sends are 0.3 - 0.9 % short of the true extreme, the right ones 0. A step deep enough for the first loses the fills of the second. Only as a second small order, never as the first.
7. **A quote with a later stamp as the end of the ms:** do not. It comes ahead of the last prints and brings the wrong sends back (94.9 | 96.2).

**The live count that settles it, free at step (a):** for each send write the ms judged, the first and the last arrival of its prints, what closed it (print or silence), and the prints of that ms heard after the send.

## 5. Sentences

**`spec-v10.md`, 4.2, after the present text:**
> A robot learns that a ms is over from a later print or from silence. **Its rule: ms t is judged on the prints in hand at the first print of a later ms, or when 1 ms has passed since the last print heard of ms t, whichever comes first.** The closing print only closes: the order goes at the extreme of ms t even if that print is already past it (5.3). Messages with `X` other than `MARKET` are dropped first; with several connections each is read in its own order. On our sends of 2 - 10 November this gives the engine's ms and extreme in 98.6 of 100 (sticks 98.8); a clock from the first print of the ms gives 90.8 (93.0), a send at each print 36.9 (47.4).

**`spec-v10.md`, 6.1, one line:**
> The 4 ms row holds for an order that reaches the exchange before 5.0 ms from the start of ms t, the wait of 4.2 included: a road under 4.0 ms without the wait.

**`spec-v10.md`, 6.5, one line:**
> To equal this the robot holds the re-send until ms (arrival + 4) is judged by 4.2; all lots after a refusal are 10 | 6 a grid, -14 | 0 $ raw.

**`spec-v10.md`, both "Known only afterwards" tables, the row "the whole ms of the bounce":** "not counted" ->
> closed by the rule of 4.2. Its cost against a robot that knows the ms is over: 23 - 33 $ for version 4, 73 - 121 $ for C, October - 18 December (a mixture of stored roads, model). A robot that sends at each print makes 853 | 791 $ against 1 370 | 1 701.

**`launch.md`, section 1, step 3:** "bounce >= 2 %, the whole ms" ->
> bounce >= 2 % in a ms closed by a later print or by 1 ms of silence after its last print (spec 4.2)

**`launch.md`, section 4, row 9:**
> | 9 | «the whole ms» of the bounce: the robot judges it at a later print or after 1 ms of silence (spec 4.2) | October - 18 December, version 4 \| C: 1 486 \| 1 948 beside the exchange, 1 328 \| 1 608 with 1.1 ms more, against 1 370 \| 1 701 in the 4 ms row (model) | the ms judged, first and last arrival of its prints, what closed it, its prints heard after the send |

**`launch.md`, under the table of the road:**
> The 4 ms row is the row of a robot that waits: 2.2 ms of road (2.7 in a crowd) and at most 1 ms of waiting, under 5.0. That leaves 1.3 ms in a crowd for the robot's own work, not timed. A robot that sends at the first print 2 % back is another robot: 853 $ against 1 370.

**`double-2025/prereg.md`, after the sentence on the road** (an amendment if the body is already in the Chronicle; before any print of 2025 is read; it moves no mark):
> The engine judges a bounce by its whole ms. The robot these rows stand for judges ms t at the first print of a later ms or after 1 ms without a print of ms t, and sends at the extreme of ms t. This wait is part of the road: the road is counted from the stamp of ms t to the stamp of our order, in whole ms, so "4 ms" means an arrival before 5.0 ms and holds the wait. No row for a robot that sends at each print is read here; on 1 October - 18 December 2026 it makes 853 $ (version 4) and 791 $ (C) against 1 370 and 1 701.

**`print-by-print.md`:**
- "or 1 ms after the first message of the bounce's ms" -> "or 1 ms after the last message heard of the bounce's ms"; the old wording and its 90.8 | 93.0 stay beside it as the first form.
- "at a measured road of up to 3 ms" -> "at a measured road under 4 ms (an arrival before 5.0)"; "the crowd's 75th of 100 (about 5 ms), where W is a 6 ms road" stands.
- "a 2.7 ms road under W is 3.7 ms at most and stands inside 4" -> "... and stands inside the 3 ms row".
- The caveat of 29.6 %: add "on 2 - 10 November the exchange's own quote refuses 2 of 56 such lots, at worst 13".

## Development

- **Works:** the wait. The money of the last prints of the ms can be had honestly: what they give is the true extreme, and it is known 0.4 ms after the last print at the middle.
- **Why:** a sweep prints its whole ms in one burst; the next ms follows within 1 ms in 72 of 100 sends and closes it for free.
- **Next, in order:** (1) W' into the robot core and its log at step (a); (2) the same replay of raw prints on the free first days of February - July, where the news was 0.3 ms later; (3) race of connections; (4) table D on those same days; (5) the repair after a wrong send, if the log shows more than 2 of 100.
- **Outsiders kept:** W with 2 ms (fewer wrong sends), rule P in a quiet tape (under 100 raw prints in 24 ms it equals the engine in 68 - 75 of 100).

## Not checked

February - July of rule P and of the raw prints; months of the mixture; an order's own way in a rush; the robot's own work; the first message of a ms against the news of BTC or other coins; days outside 2 - 10 November for tables A and D. Nothing of 2025 was read.
