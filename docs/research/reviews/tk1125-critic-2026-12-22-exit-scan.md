# TK-1125 critic: exit scan (MACD variants, order flow, continuation value, «two sets by state») — FIX

Date 22.12.2026. Object: `kb/task/TK-1125/macd-exit/exit-scan/` at 713682568 and 04f7eab1a (section «After В-363»), cell 4034, 4 phases, 8 308 positions, Oct 1 - Dec 18 2026.
Everything here is measured on the same grid, dollars a phase, bps a lot after costs, bands 5 - 95 % by a day-block bootstrap (80 days, 34 of them in the test half). All of it was found after the look. No engine run, no other month. The check scripts are analysis only and are not kept in git; the definitions are in the text.

**Verdict: FIX.**
- The scan has no material look-ahead, but its 0.1 % stop is not the book's stop. Every row with a stop, and the «stop off +1 562 $» line, must be recounted.
- Three exits carry something beyond their hold: flow MACD 16/64, three weaker bars, wide 12/104/42 (October only in dollars). Burst energy and 20/170/70 are mostly a hidden timer.
- Of the gain over 6/52/21, 58 - 72 % (indicator exits) is earned on positions that were in minus at the 6/52/21 break. Under В-363 that part does not count.
- «Two sets by state» survives as an allowed device: +1 179 $ over 6/52/21 with everything corrected. With 12/104/42 about 78 % of its gain on positions in plus is what any extra hold of the same length gives. With flow MACD or three weaker bars a part above that is visible.

## Item 1. Look-ahead

| point | finding |
|---|---|
| decision and price | bar close, then the last trade at +100 ms: clean |
| arming | the scan arms on a colour that is already favourable; the engine waits for a new cross (`macd.rs:16`). 2 % of positions for the MACD, 10 % for flow. All-position nets move by 23 - 224 $ |
| **stop** | **wrong object.** `ex.py:6` puts it 0.1 % beyond the AVERAGE ENTRY, 10 s after the FIRST fill. Cell 4034 has `ihs=0.1; sg=10` with the default reference = the wick: 0.1 % beyond the extreme of the tape up to the end of the window (`engine.rs` `grace_level`), and the window restarts at each fill |
| last fill | the scan knows that no rung fills after the stored last fill. This is information from the stored 6/52/21 exit. It flatters exits that hold positions in minus (300 a phase make a new low after the 6/52/21 exit under 12/104/42), hardly the plus side |
| features of the learned exit | all from the past; the time split has no leak of size (labels reach 5 s) |
| learned exit, form | runs with NO stop (`out(a,False)`), signals exist only for the first 60 s, after that it holds to 179 s |
| four phases | not four samples: 8 308 positions are 3 282 distinct events (5-s gap), 2 694 (60-s gap). A day bootstrap handles it, a count of positions does not |

Check of the stop against the engine, 1 774 single-lot positions that exist in both (all four phases together; dollars a phase), rule 12/104/42 (cell 4005): engine stops 62, my wick stop 50, the scan's stop 273. Net: engine 1 276 $, scan logic with the wick stop and the engine's arming 1 278 $. So the grid is a good copy of the engine for single lots once the stop is right.

| exit | scan's stop | wick stop | no stop | Oct / Nov / Dec, wick stop |
|---|---|---|---|---|
| 6/52/21 P | 2 550 | 2 717 | 2 738 | 855 / 604 / 1 259 |
| 12/104/42 P | 4 968 | 6 341 | 6 530 | 3 195 / 1 386 / 1 760 |
| 20/170/70 P | 5 362 | 6 980 | 7 776 | 3 830 / 1 656 / 1 493 |
| 6/52/21, three weaker | 4 646 | 5 473 | 5 513 | 2 317 / 1 298 / 1 858 |
| flow MACD 16/64 P | 5 042 | 6 227 | 6 146 | 2 664 / 1 758 / 1 805 |
| burst energy | 4 906 | 7 090 | 8 634 | 3 764 / 1 981 / 1 344 |
| trail 6 sigma | 3 173 | 3 350 | 3 339 | 1 807 / 945 / 598 |

All tables below use the wick stop.

## Item 2. Each family against its own hold

Control: each position gets the holds of the OTHER events of its day x range tercile (`rng60`), the same stop on both sides. Mean of all of them, not one shuffle. Median group 32 positions.

| exit | net | own hold | over it, bps | Oct | Nov | Dec | test half |
|---|---|---|---|---|---|---|---|
| 6/52/21 P | 2 717 | 2 165 | +2.2 [-0.5 .. 5.1] | +2.4 | -0.2 | +6.0 | +4.5 [0.0 .. 9.2] |
| 12/104/42 P | 6 341 | 4 739 | +6.5 [2.9 .. 10.4] | +12.6 | -0.8 | +6.3 | +3.5 [0.0 .. 7.1] |
| 20/170/70 P | 6 980 | 6 265 | +2.9 [-0.5 .. 6.4] | +6.6 | -2.1 | +3.7 | +1.7 [-3.4 .. 6.5] |
| **three weaker bars** | 5 473 | 3 406 | **+8.4 [4.9 .. 12.0]** | +12.5 | +2.0 | +10.6 | +8.4 [3.4 .. 14.0] |
| **flow MACD 16/64** | 6 227 | 4 499 | **+7.0 [4.1 .. 10.0]** | +7.0 | +3.8 | +12.5 | **+9.9 [5.3 .. 14.5]** |
| burst energy | 7 090 | 6 066 | +4.2 [0.4 .. 7.9] | +8.6 | +1.8 | -1.0 | +4.2 [-0.8 .. 10.0] |
| trail 6 sigma | 3 350 | 4 093 | -3.0 [-7.3 .. 1.5] | +0.8 | -4.4 | -8.7 | -5.0 [-9.2 .. -0.6] |
| LightGBM > 0 (test only) | 2 220 | 1 081 | +12.5 [4.3 .. 21.3] | - | +14.0 | +11.3 | the same |
| ridge > 2 (test only) | 2 704 | 2 148 | +6.1 [-2.3 .. 15.4] | - | +10.1 | +3.0 | the same |

- More than a timer: flow MACD (the only one positive in all three months with each month's lower end above 0), three weaker bars, 12/104/42 (November -0.8).
- Mostly a timer: 20/170/70 (90 % of its net is the hold), burst energy (86 %). The trail is worse than its hold.
- The learned exit has the largest number per lot, but see item 7: it is not made on the plus side.

## Item 3. «No stop» with 12/104/42

It is not a few October positions. It is the wrong stop.
- In the scan: 408 positions a phase change, 260 coin-days. October 188 positions, +1 575 $; November 142, -8; December 78, -4. Without the best coin-day 1 330, without three 1 027, without five 827 $. Largest: AINUSDT 04.10 +232, IRYSUSDT 23.10 +154, QUSDT 17.10 +150, AGTUSDT 12.11 +113.
- With the engine's stop: 67 positions a phase, **+189 $** (October +250, November +21, December -82), and IRYSUSDT 23.10 and QUSDT 17.10 alone are +201.
- So the line «the 0.1 % stop costs money with a wide MACD» is an artefact. В-363 closes the variant anyway; the correction matters because the wrong stop also cuts every other row.

## Item 4. Are the good exits told apart, and the search

Test half, difference in dollars a phase:

| minus | 12/104/42 | 20/170/70 | three weaker | flow MACD |
|---|---|---|---|---|
| 6/52/21 | +982 [298 .. 1 671] | +956 [-100 .. 2 122] | +1 069 [693 .. 1 456] | +1 317 [502 .. 2 168] |
| 12/104/42 | | -26 [-587 .. 609] | +87 [-473 .. 633] | +335 [-90 .. 776] |

- No two of the good exits can be told apart (burst and the learned ones included: all bands cross 0). All but 20/170/70 and LightGBM are above 6/52/21.
- Trials: `ex1 - ex3` print 83 rows (72 on all positions), `ex4 - ex6` 95 more. The README says «about 60»; it is 178 rows, plus my own rules below.
- Best of the 72 on the test half, scan columns: under no effect the best one reaches 2.9 SE in 5 % of cases, and 958 $ over 6/52/21 at the median by luck. Only flow MACD 16/64 passes (t 2.99, p 0.04 as best of all). The biggest one, 20/170/70 T without a stop, +1 342 $, has p 0.70. LightGBM > 0: 0.80. Ridge > 2: 0.81.

## Item 5. Refills, later rungs, overlaps

| exit | positions a phase still open when the next one starts | dollars of those next ones |
|---|---|---|
| 6/52/21 | 9 | 15 |
| three weaker | 34 | 76 |
| flow MACD | 82 | 274 |
| 12/104/42 | 95 | 572 |
| 20/170/70 | 139 | 287 |
| burst energy | 148 | 465 |

- The rows that still overlap lose 350 - 4 040 $ a phase in sum: a second impulse arrives while the first loses. There the engine would add rungs to a losing position, and the scan cannot say with what result.
- At stake are up to about 570 $ from entries that could not open, plus an unknown from added rungs. The differences between the good exits are 100 - 1 600 $. So the ranking among them is not settled by the scan; «above 6/52/21» is.
- The state candidate is the least exposed: positions in minus leave as today.

## Item 6. The proposed run

Drop:
- the zero exit (-355 $ [-2.7 .. -0.2 bps] with 12/104/42, below);
- «12/104/42 for all» as a proposal: 2 132 of its 3 624 $ are positions in minus held longer. Keep it as one reference cell;
- the 4 x 4 crossing of exits with entries. On calm + impulse entries the state gain is +340 $ [-0.6 .. 9.2 bps], not visible. Test exits on all entries; put on one entry filter after the other critic's record.

Add:
- state + three weaker bars of 6/52/21, and state + flow MACD 16/64;
- the right control: 6/52/21, and a position in plus gets a fixed extra hold (three lengths that bracket the median extra hold). Control only, never a proposal. «Each cell's own hold shuffled» does not answer the question for a state rule;
- MPU, MPP, the share taken and the minus / plus split per cell, from the engine's `mfe_bps` / `mae_bps`.

**Which microstructure exit first:** flow MACD 16/64. It has the best evidence here and needs only the aggressor side, which the trade tape has. Three weaker bars needs only a counter, so it can go in with the state key. Fix the signal period first: the table row uses 16/64/32 (`ex1.py`), the split uses 16/64/21 (`ex5.py`).

**Data we do not have, ranked (reasoning, not counted):**
1. Trades of the same coin on spot and on other exchanges. A wick on one venue is a gap to the others; the exit is «the gap has closed», a price that does not depend on our own tape. Historical trades are the easiest to get.
2. Liquidations. The wick is forced selling; the bounce ends when the opposite forced flow or none is left. It tells an exhausted wick from a repricing, the case where positions in minus never return.
3. Order book depth at 100 ms or finer: refill of the hit side is the direct sign of a bounce, and its thinning an exit. Coarse snapshots do not see a 5 - 10 s trade.
4. Open interest and funding: too slow for a 10-s exit; labels for the entry at most.

## Item 7. Sitting through a loss (В-363), MPP and MPU

MPP = «мпп», the largest run-up of the open position; MPU = «мпу», its largest drawdown.

Gain over 6/52/21 P by the state at that exit, dollars a phase:

| exit | gain | in minus, held longer | in minus, out earlier | in plus, held longer | in plus, out earlier |
|---|---|---|---|---|---|
| 12/104/42 | +3 624 | +2 132 | +442 | +1 132 | -82 |
| 20/170/70 | +4 263 | +2 483 | +502 | +1 363 | -85 |
| three weaker | +2 756 | +1 974 | 0 | +782 | 0 |
| flow MACD | +3 510 | +2 073 | +524 | +1 456 | -543 |
| burst energy | +4 373 | +2 884 | +2 | +1 490 | -3 |
| LightGBM > 0, test | +858 | +696 | +390 | +530 | -758 |
| ridge > 2, test | +1 341 | +674 | +12 | +650 | +6 |

- «Held longer in minus» is 50 - 81 % of every gain. Only 16 - 35 % of these positions come back to plus.
- **Learned exit «hold while > 0»:** on positions in plus it makes -228 $ (+530 - 758). Its gain is +696 from holding losers and +390 from cutting losers earlier. The last part is allowed and is its only useful one. It has no stop in the scan. As an exit it is not a proposal.
- Within the minus group the money comes from positions that made no new low after the 6/52/21 exit (12/104/42: +2 786 $ on 358; those that made one: -654 on 300).

| exit (all days) | MPP, bps | share taken | MPU mean | worst 5 % | worst 1 % | positions below -200 |
|---|---|---|---|---|---|---|
| 6/52/21 | 109 | 17.5 % | -113 | -302 | -727 | 235 |
| three weaker | 124 | 24.4 % | -120 | -314 | -739 | 261 |
| flow MACD | 136 | 24.6 % | -131 | -365 | -784 | 296 |
| 12/104/42 | 136 | 25.0 % | -136 | -391 | -784 | 334 |
| 20/170/70 | 156 | 23.4 % | -146 | -415 | -802 | 388 |
| burst energy | 157 | 23.6 % | -151 | -428 | -840 | 400 |
| trail 6 sigma | 149 | 14.6 % | -104 | -279 | -544 | 215 |
| LightGBM > 0, test | 124 | 26.6 % | -126 | -380 | -740 | 120 |

(Counted from the last fill to the exit, against the average entry.) Wider exits take more of a larger MPP and pay with a deeper MPU. Three weaker bars has almost the share of 12/104/42 with almost the MPU of 6/52/21.

## Item 8. «Two sets by state»

**Corrected size.** Wick stop, the engine's arming, the state read from the bar close: 3 834 $ against 2 654 for 6/52/21, **+1 179 $, +4.8 bps [2.6 .. 6.9]**, test half +4.4 [0.7 .. 8.4]. The coordinator's +1 283 is about right, although both of its levels were cut by the wrong stop.

**Is the state knowable live? Yes.** `y0` uses the +100 ms price, a formal look-ahead, but a small one:

| state at the 6/52/21 break | 12/104/42 | flow MACD | three weaker |
|---|---|---|---|
| `y0` (+100 ms) | 3 901 | 4 200 | 3 373 |
| bar close, net of fee and slippage | 3 834 | 4 176 | 3 349 |
| bar close, net of fee | 3 899 | 4 251 | 3 374 |
| bar close, gross above 0 | 3 938 | 4 314 | 3 364 |

Register «bar close, net of fee and 2 ticks»: known at the decision.

**Hidden hold?** Positions in plus get the extra holds of other positions in plus of their group:

| in plus at the break (1 378 a phase) | gain over 6/52/21 | any extra hold of that length | the rest = the signal |
|---|---|---|---|
| 12/104/42 | +1 094 | +858 | +237, +1.6 bps [-2.2 .. 5.3]; Oct / Nov / Dec +293 / -200 / +144; test -1.8 |
| flow MACD | +1 533 | +1 102 | **+432, +2.9 [0.1 .. 5.6]**; +179 / -41 / +294; test +5.6 [1.9 .. 9.2] |
| three weaker | +695 | +314 | **+381, +2.6 [0.8 .. 4.3]**; +237 / +11 / +132; test +2.8 [0.0 .. 5.7] |

- With 12/104/42: yes, 78 % is the hold, and the rest is not visible. What works is letting a position in plus run a few seconds longer, not the wide MACD. That is not sitting through a loss, so it is allowed; it must not be sold as a MACD effect.
- With flow MACD or three weaker bars part of the gain is the signal. Three pairs were tried; both leads are weak.

**Give-back of MPP** (positions in plus, handed over):

| | MPP at the break | held then | MPP at the exit | held at the exit | given back | turned to minus |
|---|---|---|---|---|---|---|
| 12/104/42 | 149 | 104 (69 %) | 179 | 111 (62 %) | 68 bps, 46 at the break | 12 %, -1 855 $ |
| flow MACD | 149 | 103 | 189 | 113 (60 %) | 75, 47 at the break | 16 %, -2 523 $ |
| three weaker | 151 | 103 | 166 | 108 (65 %) | 58, 47 at the break | 10 %, -878 $ |

The price of the handover: 30 bps of new MPP bring 7 bps held. 51 % of these positions end better than at the break.

**Zero exit:** fires on 229 positions a phase with 12/104/42, saves 98 of them (+871 $), cuts 128 that would have done better (-1 226): -355 $, -1.4 bps [-2.7 .. -0.2], down in all three months. It does not close at zero but at -18 bps on average (worst 5 % -75), 1 s after the break. With flow MACD -383, with three weaker -103. Drop it. A give-back limit as a share of MPP after the handover is the better question.

**Is a Rust key and a registered run justified? Yes, a small one.** The key is one condition (the state at the first set's break) on the existing second-set rule, with a count of weaker bars. It is justified by +1 179 $ over 6/52/21 with a band above 0 on all days and on the test half, by В-363, and because only the engine has the refills. It is not justified as a proof of the wide MACD: the smallest effect the comparison with a random extra hold can see is about 6 bps for 12/104/42 and 5 for flow (2.8 SE), and the readings are 1.6 and 2.9. Write this in the protocol before the run: the likely label against the control is «not visible».

Cells, on all entries, 4 phases: 6/52/21 · state to 12/104/42 · state to three weaker · 6/52/21 + fixed extra hold in plus, three lengths (control) · 12/104/42 for all (reference) = 7. State to flow MACD joins when the signed-volume key exists.

## Two axes

- «Stop off +1 562 $»: false+, made by a wrong stop.
- Wide sets and burst energy over 6/52/21: true+ in dollars, but over half of it is the forbidden part, and most of the rest is hold.
- «Two sets by state» with 12/104/42: near true+ as money, near false+ as «the wide MACD knows». Flow MACD: a lead toward true+, not proven.
- «No exit is told from another»: would be a false− if read as «the signal does not matter». Flow MACD and three weaker bars beat their holds.

False positive: gain of the state rule over 6/52/21 — with 12/104/42: last quarter of the days 12 %, best month (October) 49 %, top-10 events 41 %, top-10 positions 17 %, two best coins 38 %; with flow MACD 20 %, 46 %, 39 %, 20 %, 43 %. Above 6/52/21 in all four phases.
False negative: state to three weaker makes 485 $ less than state to 12/104/42 (3 349 against 3 834), but gives back less MPP (58 against 68 bps), turns 10 % against 12 % of them to minus, and has a visible signal part; it must stay. The 6-sigma trail makes 2 991 $ less than 12/104/42 and has the shallowest MPU of all (worst 1 % -544 against -784).

Drop basis: 3 conditions, 0 checked as detectors, 2 only label. Label: calm hour (<= 3 % toward the wick, ours) and last 5 s >= 1.87 % (ours), together 2 077 → 681 positions a phase, shown with and without. Rejecting: LYNUSDT (his). In the registered run both entry conditions would reject trades: they need a check as detectors first, which is the parallel critic's item.

Scope vs owner words: the scan answers «лучше макди покрути или еще какие такие идеи индикаторные, или какую нибудь синтетику» with MACD, flow and a learned value, and «микроструктурных» only with trade flow. Data beyond ours is not touched; item 6 ranks it. «A position in minus leaves at the 6/52/21 break» is our reading of «запрещено пользоваться пересидкой»; see the owner question.
Speed first: no engine run; checks on the stored grid took 3 - 16 s a pass, `nice 10`; one capture of all printed exits in the background.

## FIX list

1. `ex.py:6` → the wick stop: 0.1 % beyond the extreme from the last fill to +10 s, armed at last fill + 10 s; then recount every table, `ex6.py` included.
2. `ex.py` `armed` → a new cross after the fill's bar, as `macd.rs:16`.
3. README, «The 0.1 % stop after 10 s costs money …» and the «no stop» rows → «artefact of the scan's stop; with the book's stop +189 $».
4. README, «about 60 exits» → 178 printed rows; best-of-72 p 0.04 for flow MACD, 0.7 - 0.8 for the learned ones and 20/170/70 T.
5. README, candidate → «+1 179 $ over 6/52/21; with 12/104/42 78 % of the gain in plus is the extra hold».
6. README, flow MACD → one signal period (32 or 21) in all tables.
7. README, learned exit → «no stop, holds to 179 s if no signal in 60 s; on positions in plus -228 $».
8. `ex5.py` state → bar close net of fee and 2 ticks, not `y0`.
9. Proposed run → the 7 cells of item 8, without the zero exit, with the fixed-extra-hold control.

## Development

1. **State to three weaker bars and state to flow MACD** (item 8). What works: under 12/104/42 and flow MACD 54 - 60 % of the positions in plus reach a new MPP after the 6/52/21 break, and these two signals choose better than a clock.
2. **A give-back limit for positions in plus:** after the handover leave when a share of MPP is given back (for example 40 / 55 / 70 %) instead of at zero. It attacks the 68 bps given back and the 12 % that turn to minus (-1 855 $).
3. **Cut losers earlier.** The allowed half of the learned exit: +390 $ on the test half from leaving losers before 6/52/21 does; flow MACD +524 and 12/104/42 +442 on all days. A rule «whichever turns first, for positions in minus» needs no new data.
4. **Flow and price together:** exit in plus when price makes a new MPP and signed flow does not. Not counted.
5. **Owner question, not a proposal:** is a position in minus allowed to stay while it makes NO new low after the 6/52/21 break? Exact words: «позиция в минусе, но новой просадки нет — ждать можно или это тоже пересидка?» The rule «out at the first new low» makes 5 168 $ with 12/104/42 (+5.1 bps [1.5 .. 9.1] over its hold, worst 5 % MPU -318 against -302 today), but 1 732 $ of its gain is on positions in minus, so by В-363 item 2 it does not count now. The rest of the work does not wait for the answer.
6. **Outsiders kept:** burst energy (one of the two highest nets, a timer today; as a condition on flow it may say when the impulse is over), the 6-sigma trail (smallest MPU), the self-slowing MACD.
7. **New data:** spot and other-exchange trades first, liquidations second (item 6).

All of it is on the days that chose the entry. Proof needs days not yet read; they stay closed until the owner opens them.

1: done. 2: done. 3: done. 4: done. 5: done, the added rungs only bounded in count, not in dollars. 6: done. 7: done. 8: done.
