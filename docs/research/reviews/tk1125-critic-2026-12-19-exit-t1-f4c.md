# TK-1125 critic: exit T1, the worst marks and F4 c (README § 6.9, Chronicle L-1038)

Branch `t3/tk1125-exit-t1-f4c` @ c7168241e. Read: README § 6.9, `t1/tape/worst/{worst-split.md,worst-split.tsv,worst-positions.tsv,exitmae.tsv}`, `t1/tape/f4c/{exitr1p-z.tsv,exitr1p-parts.tsv,exitr1p-check.txt}`, `t1/tape/exittape-rows.tsv`, `t1/exitt1-coins.tsv`, `t1/exitt1-forced.tsv`, glue `tools/p42/tk1125/exittape_worst.py`, L-1038, В-345, my record `tk1125-critic-2026-12-19-exit-t1-tape.md`. Owner words: «видишь в сделке конкретный провал… за пару минут!» · «вот тебе тейки на тесты» (В-345). Every count below is recomputed from the committed files (measured) unless it is marked model.

**Verdict: AMEND.** The F4 c pass is sound. It reproduces the stored R1′ mean, draws, `z` and bar to 0.0000. The label V0 stands, and it now stands further from V1 (×2.29 against ×1.64). Two readings in § 6.9 must change before the owner sees them: «in-window floor exits» (item 1, my own error carried over) and the position cut against the coin cut (item 2). Four smaller items follow (3 – 6).

## Answers

1. **Plain `$` per choice, gain over the base on the tape (mean of 8 choices; m = 0 / 5 / 10; positive choices of 8 in brackets).**
   - A, all: +1 911 / +2 003 / +2 079 (8 / 8 / 8); range over the choices at m = 0: +332 … +2 999.
   - A without the 14 positions beyond their notional: +933 / +1 024 / +727 (6 / 6 / 6).
   - A without the three coins of those shorts (AGTUSDT, IRYSUSDT, UAIUSDT): +2 177 / +2 263 / +2 333 (8 / 8 / 8).
   - A without QUSDT: +1 269 / +1 356 / +1 420 (8 / 8 / 8). A without the three coins and QUSDT: +1 535 / +1 617 / +1 674 (8 / 8 / 8; not in § 6.9).
   - B, all: +980 / +829 / +918 (7 / 7 / 7). B has no position beyond its notional. B without QUSDT: −90 / −109 / −29 (2 / 3 / 3); range at m = 0: −554 … +517.
2. **Depth and speed of the worst drawdown of each position of S (minutes after the base exit; `exitmae.tsv`).**
   - IRYSUSDT, 3 shorts: worst −867 … −888 % of the notional at minute 157. Beyond the notional from minute 2.6. The run-up to the peak is +477 … +487 % of the entry price in 5 minutes, at minutes 152 – 157. The largest 1-minute move is +382 … +390 %, at minute ≈ 158.
   - AGTUSDT, 7 shorts: −118 … −121 % at minute 1 552. The first spike is at minute ≈ 38 – 43: +60 % of the entry price in 5 minutes, +37 % in 1 minute. Beyond the notional only 3.2 – 3.4 minutes in all. The 8th AGTUSDT short (3 lots) reaches −188 % at minute 1 738 and stays beyond the notional for 2 000 minutes.
   - UAIUSDT, 3 shorts: −196 … −210 % at minute 2 271. The fast move is at hour ≈ 23: +41 … +43 % in 1 minute, +51 … +54 % in 2 minutes. Beyond the notional 11 – 12 hours in all.
   - **Does it show the owner's «провал за пару минут»?** For the speed, yes: every one of these coins moves 37 – 390 % of the entry price within 1 – 5 minutes. For the object, partly. The owner's case was a long falling in the base trade (BULLAUSDT, 3 minutes, −12.75 `$`). These are shorts squeezed upward 0.04 – 38 hours AFTER the base had closed, inside T1's carry. They are the cost of the floor, not the entry drop. The entry drop is T2's question, and § 6.9 does not read it.
3. **×1.34 or ×1.08?** ×1.34 is right for the registered comparison (T1 on the tape against R1′ on the tape, the bar redrawn). My figure was 1.428 / 1.333 = ×1.07, and I kept R1′ on the cache. I also had the direction wrong: on the tape, R1′'s mean of `r0-ph500` m10 rises from −1 588 to −1 060 (+528). The gap T1 − R1′ falls from 4 952 to 4 424, the sd rises from 3 716 to 3 868, `z` falls from 1.333 to 1.144, and the bar rises from 1.428 to 1.537: 1.537 / 1.144 = ×1.344. My «False negative» line («z rises») was wrong in sign.
4. **Does F4 c change the label?** No. 0 of 24 rows are above the bar (`z` 0.65 – 1.70 against bars 1.54 – 2.59). The low bar is −2.09 … −4.05, under every `z`, so VC is impossible. V1 now needs ×2.29 in the 6th choice. The sorted needs are 1.17 / 1.28 / 1.34 / 1.95 / 2.19 / **2.29** / 2.90 / 2.97, which I checked. F4 c moves the result away from V1, not toward it.
5. **The next step for «тейки»: a depth stop, not a time limit (model of what each keeps; a removal of rows is not a cap).** All 1 337 rows are held past the base close (item 1). Their gain over the base per choice, by hold and by worst mark (m = 0):
   - By hold, A: ≤ 4 h +679, 4 – 24 h +1 269, > 24 h +952, still open −876. B: +536 / +965 / +533 / −382. The gain sits in every hold band, so there is no cut point. A time limit has no measured reason (В-333) and would cut the gain.
   - By the worst mark as a share of the notional, A: ≤ 50 % +1 475, 50 – 100 % −428, > 100 % +978. B: +1 693 / −40 / 0. In both months the rows that never fell past half their notional carry the gain, and the 50 – 100 % band loses. That is a split a stop can use.
   - The 50 % is read on these data, so it must be pre-registered as a grid (e.g. 25 / 50 / 100 % of the notional). The stop fills at the next raw print after the trigger, and IRYSUSDT moves 380 % in one minute. R1′ gets the same stop.
   - Cost: one reader pass on the same rows (base 177 s + 197 s). Adopting a stop is the owner's risk decision.

## Items

**1 (major; my error in the previous record, repeated in § 6.9 «Third», last bullet, and in my item 4).** «In-window floor exits» is wrong: no row is in the window. The 590 «control» rows are forced positions too, held past the base close: median hold 103 min (A) / 109 – 148 min (B), up to 6 138 min (4.3 days), and AGTUSDT ctrl rows reach −120 % of their notional. On the tape they give +12 332 / +12 518 / +12 687 (A) and +10 415 / +10 495 / +10 540 (B, 8 choices). The group rows give +3 863 / +4 234 / +7 317 and +2 806 / +1 706 / +1 904. Rows plus the rest (joins, sequence) = the tape sum. So essentially all of T1's gain is carried past the base close. The sentence «a cap on the adverse mark or on the hold would keep the in-window floor exits (A +1 428 …, B +630 …)» is false: a hold cap at the base exit returns T1 to about the base. Replace it with answer 5's two band lines.

**2 (major for the reading of A).** «At the level of the three shorts alone it is half» reads the position cut as the cost. The coin cut is the fuller account. Removing a coin removes its T1 − base difference on both sides, including the base trades T1 forgoes while it holds. I traced one part (A-W10s10-ph0 m0, AGTUSDT; measured). The two held shorts give +742.6 over the base. The base's other AGTUSDT trades make +2 410.2 and T1's make +756.8 (the held positions take 6 and 15 joins), so the coin as a whole is −910.8 on the tape. The other parts are not traced. Write it as: «The three squeezed coins net −266 / −260 / −254 `$` per choice for T1. The carried squeezes win back +978 per choice and lose the base's later trades on the same coins (traced in one part). A's gain sits on the other coins: +2 177 … +2 333, and +1 535 … +1 674 without QUSDT, 8 of 8.» Apply the same change to L-1038 item 4 («cause not traced»).

**3 (timing in the drawdown table).** State when the fast move happens, not only its size. IRYSUSDT's 1-minute move is at minute ≈ 158, after a 5-minute run-up at minutes 152 – 157. AGTUSDT's is at minute ≈ 42, UAIUSDT's at hour ≈ 23. Add one line: these are shorts squeezed inside T1's carry after the base closed, not the owner's entry drop (T2, not read).

**4 (sd column).** The plain table and the «0.98 sd» sentences use (p95 − p5) / 3.29. The draws are heavy-tailed: A-r0-ph500 m10 tape sd 3 624 against the model 2 689. `z` uses the draws' own sd. Either use the same sd or say that the column understates it, about 1.35× in that part.

**5 (F4 c text).** Correct as written. Add one clause: R1′ on the tape rises, so `z` falls; the critic's model had the sign wrong.

**6 (next step, answer 5).** Record in the card «Next»: a pre-registered depth-stop grid on the 1 337 carried rows and the same stop on R1′. The fill is the next raw print after the trigger. The label rule is set before the run. Not a time limit (В-333; no cut point in the hold bands). Adoption is an owner decision on risk.

## Summary lines

* **Scope vs owner words:** «вот тебе тейки на тесты»: the take floor is tested on the raw tape against a tape control, as asked. «конкретный провал… за пару минут»: the speed is shown (37 – 390 % of the entry in 1 – 5 min), but on T1's carried shorts, not on the base trade's entry drop that the owner pointed at (T2, not read).
* **Speed first:** read only, no run. Items 1 – 4 are text edits from committed files. Item 6 is one reader pass at the base of 177 s + 197 s.
* **False positive:** reading the halving of A without the 14 shorts as «the squeezes make half of A». On the coin account those coins lose T1 money, and «in-window floor exits» as a safe part is false: almost all the gain is carried past the base close.
* **False negative:** V0 read as «the floor is useless». Rows whose mark stayed within 50 % of the notional give +1 475 (A) / +1 693 (B) per choice. That band works in both months and is not separated at the bar. A depth stop is untested.
