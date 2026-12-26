# TK-1125, verifier: H-590, the wait as an engine key, and the mends of H-588 / H-589

# Second reading: 6b5953236df2bc2822f62fb35f5206efaf9eb027 (the eight texts only)

**LAND. All eight texts are in, each figure equals mine, and the reading of the coarse step is now «not told apart from live, the sum leans to the wait».** Only the diff 88c15390f..6b5953236 was read; it holds texts and my own record, no code of the project and no new run. No conflict with master. GC and Quality were still running when I wrote this; the landing waits for them.

1 done (-145, 568 against 369, both bands) · 2 done (page and card) · 3 done (page and card) · 4 done (+653 against -483) · 5 done · 6 done (723 against 795) · 7 done · 8 done.

- Not blocking, one line: `tip-quotes.md` line 133 still says «1.24», now 1.22; no reading hangs on it.
- Scope vs owner words: «где купить в конце палки» - the page now says what the further extreme pays (+653 $) and what it costs (483 $); nothing beyond the list was added.
- Speed first: n/a - texts only, no run.

# First reading: 88c15390f902a095a2bb3727908652de66efc88a

Head 88c15390f902a095a2bb3727908652de66efc88a, branch `t3/tk1125-wait-engine`. Page `kb/task/TK-1125/wait-engine.md`. GC and Quality are a success on this SHA. No conflict with master. No day after 18 Dec read; 24 Dec not opened.

**RETURN: texts only, no rerun. Code, gates and every figure are right; «bar not met» stands. The reading of the coarse step does not: +49 $ is not «the wait gives nothing», it is about +190 $ less one evening's queue for the deposit.**
1. **4 December takes 145 $ of the difference.** That evening, mostly 22:40 - 23:10, the coarse step had 199 live lots a grid and room for 75.
2. **Without the deposit limit the wait is +184 $ [-97 .. +464] through the book** (the page's own table: 568 against 369, +199). Without that one day, with the deposit, it is +193 [-37 .. +424].
3. **All these bands cross zero.** The right word is «not told apart from live», on a sum that leans to the wait.

- Scope vs owner words: «либо не входили с лимитками там, где палка ещё летит» - answered as an engine key on both steps; «с ебаным шагом цены монеты» - fine and coarse apart; «где купить в конце палки» - the further extreme is counted. Twelve cells instead of ten, both added before the run.
- Speed first: own engine pass of three cells 98 - 101 s a grid on 4 threads; book walk of 13 963 lots 3 min 32 s; own reader 27 s.

## How
Own Rust `kb/task/TK-1125/wait-engine-verify/we_v.rs` (`we.txt`), `days_v.rs` (`days.txt`). The run's lots were gone, so I ran cells 1504, 6001 and 6007 again with the stored binary (`run_v.sh`) and walked every lot, granted or not (`walk_v.sh`). $ are a grid, bands 95 % by coin-days, all measured on seen days unless labelled. My walked sums with one deposit are 307 and 354 $ against the reader's 306 and 355. Without the limit live is 384 against its 369: I charge an unknown book one flat rate.

## Item 1. The mends of my RETURN: done
1 done (f89221bb6 is in) · 2 done · 3 done · 4 done · 5 done (card lines and «Next») · 6 done.
Left over: `tip-quotes.md` line 133 still says «1.24» (now 1.22), on master too.

## Item 2. The key: right
- **Off by default: yes.** With `bm` = 0 each changed condition falls back to the old one. In my own pass live's `fills` and `blow-orders` are byte-equal to the stored run on all four grids.
- **No later print is read.** I recomputed 13 114 sends of `bm=0.244` from the tape: the mark from prints up to 4 ms before the send, the price from the whole ms of the send. Of 6 789 held sends 6 765 leave at exactly the first ms the rule allows, at the running extreme (the first ms was checked for the sends without a refusal).
- **The other 24 are six sticks on four grids.** Two stand at exactly 2.000 % back, where the float falls under the bound. One could leave only in the blow's own print. Three differ in where the extreme starts to be counted. None reads the future.

## Item 3. Which is right: the replay's +302 or the engine's +49?
**The level: the engine. The difference: neither.** The replay's comparable row is the one sent only at a print, +243, not +302.

| coarse step, one 500 $ deposit | live | wait | difference |
|---|---|---|---|
| replay's lots, exit 10 s after the fill | 66 | 309 | +243 [-79 .. +564] |
| engine's lots (resends, refusals, wave's life), the same exit | 164 | 417 | +253 [-2 .. +507] |
| the same, room given by the engine's exits | 264 | 432 | +168 [-100 .. +436] |
| the same, stop and exit through the book | 307 | 354 | +47 [-222 .. +316] |

- **Resends, refusals and the wave's life change nothing:** +10 $.
- **The room costs 85 $, the stop and exit in the book 121 $.** In the other order it is 104 and 102.
- **Both act mostly on one evening.** Without 4 December the four rows are +322, +305, +286, +192.

| coarse step through the book | live | wait | difference |
|---|---|---|---|
| room 500 $ | 307 | 354 | +47 [-222 .. +316] |
| room 1 000 $ | 355 | 352 | -3 [-333 .. +327] |
| room 2 000 $ | 328 | 450 | +122 [-204 .. +448] |
| no limit | 384 | 568 | +184 [-97 .. +464] |
| no limit, 4 December alone | 238 | 222 | -16 |
| room 500 $, 4 December alone | 132 | -13 | -145 [-284 .. -5] |

- **On 4 December the two rules earn the same if every lot is taken** (-16 $). With 500 $ live's first lots happened to be the good ones.
- **What drives it, no limit:** the further extreme turns 173.5 lots from -524 to +129 $ (+653); the 146 lost quick fills cost 483. So the new place pays about 170 $ more than the lost fills, not «about what they earned».
- **The run's tape money cannot be used for this.** It says -46 $ where the book says +184. It pays the stops of the first 0.1 s too well: live -345 $ by the tape, -775 through the book; the wait -325 and -598.
- **My own earlier words were too strong.** «The deposit eats the level, not the difference» holds in the replay only. My guess that depth leaves the level near zero was wrong: 354 $ stay.

## Item 4. Gate 2: explained
I get the same split by own code: 1 561 / 96 / 36 / 23 / 4.
- **The 4 are one stick on four grids:** BTWUSDT, day 20 748. The price stood at 1.421 against 1.45, exactly 2.000 % back. The replay lets it go there; the engine's float is a hair under and it goes 127 ms later. None of the four fills on either side.
- **The 96 at another price:** in 92 the engine's order left before live's stored send, because it holds from live's first send, before the refusal. All 96 meet the rule from the tape.

## Item 5. The «no» attacked
| named row against live on every contract | difference |
|---|---|
| as run | +43 [-223 .. +309] |
| without 4 December | +187 [-43 .. +416] |
| no limit | +184 [-97 .. +464] |
| 5 ms: as run / without 4 December | -26 / +94 [-128 .. +317] |
| 6 ms: as run / without 4 December | -28 / +81 [-194 .. +357] |

- **«At 5 and 6 ms the gain is gone» is the same evening** (-120 and -110 $). By the page's own tables the coarse step without the limit is +106 and +139 there.
- **«December is negative with the wait» is the deposit's.** Without the limit December is 182 $ for both rules. With it and without the 4th both are negative: the wait -34, live -51.
- **Months, no limit:** +126 / +58 / 0. **Side:** long +59, short +125 [-56 .. +306]. No band clears zero.
- **No single coin carries it.** With a random fifth of the coins out, the difference without the limit is above zero in 399 of 400 draws, with 500 $ in 348.
- **Against the hold without the mark, no limit:** wait 568, the same sends released by age 504, `hd=4` 453 (the page's tables). The order is as the thesis says; the gaps have no band.
- **Against this attack:** the 4th was cut after seeing it, and a crowd's first-come order may be a real trait, not luck. One evening cannot tell. The rows without the limit need no such cut.
- **Border 0.5** against live on the fine step alone: +455 [+39 .. +872]. It was picked after looking, out of 45 rows.

## To mend (texts)
1. Result, coarse bullet: 4 December (-145), the sum without the limit (568 against 369), and «not told apart» for the reading.
2. The 5 and 6 ms bullet, and the card: the gain is gone with the deposit; without the 4th +94 and +81, bands across zero.
3. December bullet, and the card: 182 against 182 without the limit; both negative outside the 4th.
4. «Why»: +653 against -483; the deposit's room takes the rest back.
5. The «by the tape» figures: say they pay the instant stops too well and are not for comparing rules.
6. Fine step, «the mark does matter»: the same held sends released by age make 723 $ against 795. What matters is which sends are held.
7. Gate 2: the 4 and the 96 as above.
8. `wait-return.md`, deposit lines: the +302 is the replay's; the engine's run gives +49, for the reasons of item 3.

## Development paths
- **The deposit in a crowd.** On such an evening 124 of 199 coarse lots find no room. Which lots take it is a rule of its own: smaller lots when many sticks come at once, or fine step first. Not counted; its own frozen page.
- **The wait on the coarse step beside live on new days,** judged by the sum without the limit as well as with it, both named beforehand.
- **Fine step:** a first part at the tip, a second at the further extreme, as the page says.
