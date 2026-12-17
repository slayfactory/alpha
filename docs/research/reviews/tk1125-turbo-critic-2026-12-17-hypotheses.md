# TK-1125 — turbo-critic: the last month's trades, coin by coin → hypotheses to develop the strategy per coin (17.12.2026)

Role: turbo-critic, `Type: read`. A reading of stored fills and of the tape around them; no engine run, nothing registered, no verdict. Every number is **measured on seen data** (14.10–13.11.2026, GMT+4) unless marked as a guess; every count is per coin. No pooled number is used anywhere.

Owner words: «параллельно пусть супер критик смотрит сделки за последний месяц и генерит гипотезы как развивать эту страту. очевидно бабки там есть только рисков тоже дохуя. страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений. у критика полная свобода, тк текущая страта больше зарисовка» · «он должен отталкиваться хотя бы от концепции. не прям ни от чего н еотталкиваемся» · «свобода выбора индикатора. калман или что угодно. натр или что угодно. лимитки виртуальные или реальные. реакция или без и как угодно» · «рисунок монеты не должен повторяться. если на монете были всплески они с какой то вероятностю да будут в будущем» · «нужно четкое обоснование для таймаута. он не может просто так быть».

**Scope vs owner words:** inside. Every hypothesis keeps the skeleton (coins in violent wick-heavy bursts → a centre with deviation levels → limits around it that follow the price → a fit in the moment, per coin); only the inside changes (which centre, real or virtual limit, which reaction, which exit). Per coin, no averages. One thing outside his words: the capacity check (§2 F7) — a model risk he did not ask about, reported because it changes one coin's sign.
**Speed first:** n/a for the task (a reading); four tape passes of about 5 min each on srv over 1 315 + 1 284 fills, light reads of the tape cache.

## 0. What was read and how

- Fills of the month: base layer (`levers/casebook-fills.csv`, 1 315 fills on 33 coins) and the wick-only runs v1, v2 (rules a / c2), v3 rungs from the burst, v3 exit on the return, v3 trigger (16–28 coins each). All fills sit in hours where the coin was in the top 20 by 3-h NATR (33 of 33 coins).
- Tape (`/data/tk1125/levers/tape-cache/`) around every base fill and around the fills of two other rows (v3 rungs V W10 g1 = «V10», v2 control A always armed = «ctlA»): the fall into the fill, the path after it from +4 ms, the notional before / after, the notional printed through our price.
- Simple what-if exits on the **same fills** (a target at a share of the fall, a stop, a wait for a stall). They only size a hypothesis: a freed rung is not re-filled, the fill set is the base's, nothing was declared in advance.
- Scripts and tables: srv `/data/tk1125/critic-hyp/` (`a1…a16.py`, `base-feats3.csv`, `other-feats.csv`, `a*.out`).
- Coins read closely: the 13 with ≥ 25 base fills — AIN, ARIA, Q, AGT, PTB, BULLA, EPIC, UAI, ICNT, IRYS, TRUTH, ESPORTS, BR. The other 20 have ≤ 13 fills each (BTR 13 / +87 $, XNY 10 / +62 $, ARC 8 / +102 $, ZEREBRO 6 / +75 $, …): too few to read a shape.

## 1. Coin by coin: where the money is, where the risk sits (base layer, 500 $ a fill)

| coin | fills / episodes | $ | reached target n / $ | time-out n / $ | buys $ / sells $ | worst burst | what the coin does after our fill |
|---|---|---|---|---|---|---|---|
| AIN | 275 / 6 | +201 | 207 / +1 508 | 63 / −1 338 | −11 / +213 | −470 (06.11 08:52, 16 buys) | shallow rungs pay (rung 1–2 +279, rung 4–5 −96); V10 row +1 002 on 200 fills, worst burst −61 |
| ARIA | 278 / 2 | +466 | 162 / +880 | 116 / −414 | +296 / +170 | −51 | slow return (best price at a median 284 s); small moves, thin tape |
| Q | 131 / 2 | +132 | 104 / +784 | 23 / −662 | −241 / +374 | −431 (18.10 14:37, 5 buys) | the full-return coin: 41 % of fills retrace the whole fall inside 600 s |
| AGT | 109 / 5 | +181 | 62 / +1 152 | 40 / −1 066 | +51 / +131 | −294 (21.10 10:27, 4 buys) | fills mid-leg (270–460 bps more against us in 10 s), bounces, then goes on |
| PTB | 85 / 1 | +216 | 57 / +691 | 26 / −538 | +13 / +203 | −188 | not fillable, see F7 |
| BULLA | 71 / 7 | +67 | 37 / +305 | 31 / −242 | +24 / +43 | −71 | rung 1 −68 (45 fills), rungs 3–5 +131 (11 fills) |
| EPIC | 59 / 1 | +161 | 29 / +136 | 30 / +25 | +43 / +118 | −18 | slow return, time-outs end in plus; thin tape |
| UAI | 53 / 4 | −348 | 13 / +264 | 40 / −612 | −369 / +21 | −646 (08.11 05:20, 8 buys) | bounces first (median +91 bps at 5 s, +107 at 30 s), then is ridden down |
| ICNT | 39 / 1 | −17 | 20 / +274 | 19 / −290 | +120 / −136 | −301 (07.11 15:16, 10 sells) | wicks return, crawls do not |
| IRYS | 36 / 2 | +552 | 27 / +1 083 | 9 / −531 | +258 / +294 | −352 (23.10 23:10) | one evening: a +170 % pump in 15 min; rung 1 −213, rungs 2–5 +764 |
| TRUTH | 32 / 2 | +77 | 9 / +155 | 23 / −79 | −10 / +87 | −135 (14.10 10:57, 5 buys) | rung 1 −38, rungs 2–5 +115; price fully back in 60 min |
| ESPORTS | 30 / 3 | +86 | 6 / +45 | 24 / +41 | +49 / +37 | −30 | slow return, small |
| BR | 28 / 2 | +290 | 12 / +218 | 12 / −24 | +214 / +76 | −14 | the pin coin: median +110 bps one second after the fill |

Three things hold on every coin of the table:
1. **The return is the money, the time-out is the loss** — and on five coins the time-out loss sits on fills that had already bounced ≥ 100 bps: AGT 26 of 40 time-outs (−648 $), UAI 34 of 40 (−425 $), AIN 24 of 63 (−604 $), Q 12 of 23 (−392 $), IRYS 7 of 9 (−459 $). The profit was there and was given back while waiting for a far target.
2. **Each coin's month hangs on 1–7 episodes**, and the worst burst is one stack of same-side fills in one break: 9 of 13 worst bursts are buy stacks (AIN, Q, AGT, PTB, BULLA, EPIC, UAI, TRUTH, BR), 4 are sell stacks (ARIA, ICNT, IRYS, ESPORTS).
3. **The same event is the loss in every run.** UAI 08.11 05:20 is −646 $ in the base and −1 569 $ in V10; Q 18.10 14:37 is −431 / −258; AIN 06.11 08:52 is −470 / −61.

## 2. What the tape did around the trades (findings)

**F1. The loss events are breaks, not wicks.** UAI 08.11: −13 % in the first minute, −40 % twenty minutes later, never back in 6 h. AIN 06.11: −14 %, then −27 % (the price had already more than halved over the six hours before). Q 18.10: −19 %, then −25 %. AGT 21.10: +8 % in ten minutes, then −25 %. The first second looks like a wick (400–900 k$ in one second against a few k$ a second or less before), so the break cannot be told from a wick at the touch. What differs is the next minutes: the tape of a wick dies (UAI 08.11 16:58, a win: 2.7 M$ in the first minute, then 427 / 318 / 189 / 108 k$), the tape of a break does not (UAI 05:20: 1.8 / 1.2 / 0.4 / 1.9 / 1.0 / 1.2 M$).

**F2. Time to fade sorts the money on every coin.** Fade = the trailing 10-s notional back to ≤ 3× the coin's own rate of the 30 min before the burst. Fills whose burst faded within 30 s are in plus on **13 of 13 coins** (AGT +82, AIN +271, ARIA +490, BR +289, BULLA +41, EPIC +62, ESPORTS +17, ICNT +106, IRYS +366, PTB +320, Q +197, TRUTH +85, UAI +140). Fills whose burst still ran after 2 min: AGT 17 / −103, AIN 43 / −335, UAI 9 / −552, ICNT 5 / −192, IRYS 1 / −47, Q 20 / −21, BULLA 2 / −18; TRUTH 5 / +26; the other five coins have none.

**F3. Long holds carry the loss in the runs without a clock too.** v2 control A (live centre, no time-out), fills held 5–30 min: AGT 13 / −299, AIN 12 / −348, Q 12 / −292, UAI 4 / −500, ICNT 3 / −65, PTB 4 / −62; every bucket under 5 min is in plus on AGT, AIN, Q, UAI, ICNT. V10 row: UAI 14 / −1 599, Q 25 / −447, AGT 11 / −113.

**F4. A wick pays, a crawl does not.** Per coin, own thirds of the move in the last second before the fill: the fast third is in plus on 12 of 13 coins (AGT +346, AIN +420, ARIA +347, IRYS +677, Q +223, TRUTH +173, ICNT +167, BULLA +139, EPIC +119, PTB +106, BR +54, ESPORTS +42; UAI −251). The slow third is in minus on AIN −195, ICNT −288, PTB −106, TRUTH −58, BULLA −11. ICNT 07.11 is the clean case: +20 % in 25 min with no wick at all, the lagging centre let 10 sells fill, −301 $.

**F5. The sell side is the money, the buy side is where the breaks live.** Base sells are in plus on 12 of 13 coins (ICNT −136); buys are in minus on UAI −369, Q −241, AIN −11, TRUTH −10. V10 row: sells AIN +789, Q +321, UAI +141, TRUTH +91; buys UAI −1 567, Q −237, PTB −245. Sells on a coin that is 10–50 % up over 6 h are in plus in all three rows on Q (+316 / +340 / +137), AGT (+84 / +60 / +158), TRUTH (+101 / +39 / +35). Counter-cases, all sells into a pump still running: IRYS 23.10 (−402, one fill), AIN 27.10 (−270), ICNT 07.11 (−301).

**F6. Each coin has its own return profile**, read on the same fills with a target at a share x of the fall and a stop at y falls:
- quarter-bounce coins — UAI −348 → +139…+200 at x 0.25 (worst fill −153 → −63 at x 0.5, y 1), AGT +181 → +115…+417 at x 0.25–0.5 (x 1.0 is −996…−1 969), ICNT −17 → +11…+179 at x 0.25–0.5, AIN +201 → +238…+325 at x 0.25 with a tight stop only;
- full-return coin — Q +132 → +284…+390 at x 1.0 with a wide stop;
- slow-return coins, where a near target loses — ARIA +466 → +118…+410, IRYS +552 → +135…+403 at x ≤ 0.5 (−230…−847 at x 1.0), EPIC +161 → −5…+36, BR +290 → +124…+250.
No single (x, y) is good on all 13 coins.

**F7. PTB's profit is not fillable; EPIC and ARIA are thin.** Notional printed at or through our limit within 1 s of the fill, against our 500 $: PTB under 500 $ on 51 of 85 fills, and those 51 fills carry +401 $ of the coin's +216 $ (the rest is −185 $; its best burst, +300 $ on 23.10 12:30, came in minutes that traded 0–8 k$). EPIC 20 of 59 fills (+61 of +161 $), ARIA 26 of 278 (+61 of +466 $; under 2 500 $ on 70 fills, +145 $), ESPORTS 6 of 30 (+38 $), XNY 4 of 10 (+29 $). AGT, Q, IRYS, BR, ICNT, UAI, TRUTH: 0–4 fills.

**F8. Depth is per coin.** Rung 1 loses and the deep rungs pay on AGT (−61; rungs 4–5 +249), BULLA (−68; 3–5 +131), IRYS (−213; 2–5 +764), TRUTH (−38; 2–5 +115). The opposite on AIN (rungs 1–2 +279; 4–5 −96), UAI (rung 1 +56; rungs 2–5 −402), ICNT (rung 1 +55; 3–5 −77), BR (all on rungs 1–2, +290).

Two ideas of my own that the data did **not** support:
- **N1. The bounce of the earlier fills of the same episode does not tell the next bounce.** Rank correlation per coin: AGT −0.39, TRUTH −0.49, IRYS −0.34, BULLA −0.25, about zero on AIN, ARIA, BR, PTB; positive only on Q (+0.21). A target set from the episode's own earlier bounces is above both fixed targets on 2 of 13 coins (AIN, BR). The owner's «рисунок монеты не должен повторяться» holds inside one episode too: adapt on the state of the tape, not on the last outcome.
- **N2. A taker stop on a second leg under live tape costs money on 12 of 13 coins** (AGT −1 040, AIN −1 507, IRYS −935, Q −795, ARIA −711, PTB −314, …), helps only UAI (+351); it does shrink the worst fill on 11 of 13 (IRYS −402 → −78, UAI −153 → −41). A stop here is a price paid for the tail, never a source of money.

## 3. Hypotheses (each starts from the owner's concept)

**H1. The life of the burst decides the exit and the re-arming** (AIN, UAI, AGT, ICNT; check on all 13).
Mechanism: a wick is a hole in liquidity — the tape dies right after it and the price comes back; a repricing keeps trading heavily. So the measured, in-the-moment basis for a time bound is the burst's own fade, not a clock (this answers «нужно четкое обоснование для таймаута»).
Rule to test: (a) while the tape has not faded, the same-side rungs are not re-armed; (b) a position whose burst is still alive after the coin's own fade time of this episode gets its resting target pulled from the centre to the nearest bounce (a maker order, not a stop — N2).
Measure: F2, F3; fills added while an earlier same-side burst was alive: AIN 70 / −293, ICNT 10 / −253, AGT 13 / −119, UAI 2 / −172 (against it: IRYS 14 / +422, BULLA 14 / +141, EPIC 9 / +109).
Kill test: per coin against v2 rule a on the same fills, a null that pulls the target at a random time of the hold; it dies if it is above rule a on fewer coins than that null's p95, as the v3 return exits were (best rule 14 above / 23 below). It differs from those: v3 rule p cut when the tape faded (91 of its 136 cuts fell on winners) — here the fade means hold.
Risk addressed: the 5–30 min holds and the stack of fills inside one break.

**H2. Sell side first; the buy side behind a phase guard** (Q, UAI, AIN, TRUTH; AGT).
Mechanism: these are pumped small coins. An upward wick is sold with the unwind behind it; a downward break is the unwind itself.
Rule to test: the «крокодил» as a phase reading — three centres of different speed; buy rungs armed only while the slow centre is not falling (or moved one band deeper), sell rungs always; sells also wait while a pump is still accelerating (the three counter-cases of F5).
Measure: F5. Caveat (measured): a 6-h / 24-h label is too slow — in V10 the UAI break fills are still «flat» by the 6-h change (23 buys, −1 330 $); the guard has to turn in minutes.
Kill test: the side split per coin on the unopened window 14.11–13.12.2026; it dies if buys are not below sells on at least 9 of 13 coins there, or if the guard removes as much profit as loss per coin (shuffle of the guard label inside the coin, same count).
Risk addressed: the break tail (9 of 13 worst bursts).

**H3. The exit by the coin's return profile, chosen in the moment by the weight of the tape** (UAI, AGT, ICNT — quarter bounce; Q — full return; ARIA, EPIC, IRYS, BR — keep the far target).
Mechanism: under a heavy tape only a part of the fall comes back before the next leg; under a light tape the price walks back to the centre.
Measure: F6. Own thirds of the tape weight at the fill: the heavy third is AGT −251, UAI −629, AIN −136, IRYS −63, PTB −112 (against it: ARIA +334, TRUTH +109). Exit switched at 8× the pre-burst rate: UAI −348 → +272, AGT +181 → +329, Q +132 → +302, TRUTH +77 → +104; worse on AIN (+201 → −66), IRYS (+552 → +352), BR (+290 → +163).
Kill test: one switch rule per coin fixed before the run, against both pure exits on the same fills; it dies if it is not above both on more coins than a shuffle of the tape label. Trials so far: 9 (x, y) pairs and 3 thresholds, uncorrected.
Risk addressed: profit given back (item 1 of §1).

**H4. A virtual limit that waits for a stall — on the coins whose legs overshoot** (AGT; Q at 10 s).
Mechanism: on AGT the rung sits mid-leg, the price goes 270–460 bps further in the next 10 s.
Measure: enter 4 ms after the first 1 / 3 s without a new extreme, as a taker: AGT entry price better by +891 / +1 016 $ over 109 fills (56 / 63 % of fills improve); Q +440 $ at 10 s. It loses where the first touch is the tip: BR −203, IRYS −380, UAI −231, ARIA −105, BULLA −92.
Kill test: the same touches per coin, real against virtual, with a random-wait null; second month. It does not replace the exit (AGT 600 s after the virtual entry is still −652 $).
Risk addressed: entry depth.

**H5. Only a wick may fill: rungs hang off a fast centre** (ICNT, AIN, PTB, TRUTH).
Mechanism: a crawl reaches a rung only because the centre lags; with the bands built on a fast centre a crawl carries the rungs away and only a jump reaches them. Variant: a virtual limit that fires only when the last second moved more than the coin's own running quantile.
Measure: F4; ICNT pins 15 / +121 against crawl fills 24 / −138.
Kill test: the kernel with the fast centre, per coin against the always-armed control on the same episodes. Chance is lowered by the v3 trigger, which armed on a 1-s jump and was below the control on 22 of 35 coins; the difference is that here the condition is checked at the touch, not for a stretch of time.
Risk addressed: sells into a grind, buys into a slide.

**H6. Depth per coin from the live leg** (deep only: AGT, BULLA, IRYS, TRUTH; shallow: AIN, UAI, ICNT, BR).
Measure: F8; v2 ladder 40 / 55 / 80 σ in the month: IRYS +586 on 12 fills (worst −20), BULLA +114 on 9 (worst 0), TRUTH +123 on 9 (worst +2); V10 shallow rungs: AIN +1 002.
Kill test: whether the overshoot of the episode's earlier touches tells the next one (not measured; N1 says the bounce does not) — if not, depth must come from the speed of the current leg, the V family of v3.
Risk addressed: the first band of a mega-pump (IRYS −402 on one fill).

**H7. Size by what trades through the limit** (PTB, EPIC, ARIA, ESPORTS; upward on BR).
Rule: a fill counts, and the order is sized, only as a share of the notional printed through the level; every run is recounted with it. BR prints a median 82 k$ through the limit in a second, so its pins (16 / +191 $, median +110 bps in one second, worst burst −14) carry more size.
Kill test: the recount itself — a coin whose profit disappears under it leaves the list.
Risk addressed: money that exists only in the fill model.

## 4. Ranking per coin (measured month $ at stake × my guess of the chance; no cross-coin sum)

| coin | first | second | note |
|---|---|---|---|
| AIN | H1: −335 (burst alive > 2 min), −293 (adds) — chance medium | H2: sells +213 / +789; H6 shallow rungs (V10 +1 002, best working variant here) | 6 episodes, two break events |
| UAI | H3 quarter bounce: −348 → +139…+272 — medium | H1 / H2: −552, buys −369 | one event carries −646; every fix is fitted on it |
| AGT | H4 virtual stall: +891…+1 016 on entry — medium | H3: +181 → +115…+417; H1 −103 | 5 episodes |
| Q | H2: buys −241, sells +374, same sign in 3 rows — medium | H3 full return: +132 → +284…+390 | 2 episodes, one break |
| IRYS | H6 deep only: rung 1 −213, rungs 2–5 +764 — low (one evening) | keep the far target (H3) | 2 episodes |
| ICNT | H5 wick only: pins +121, crawl −138 — medium | H3: −17 → +11…+179; H1 −192 | 1 episode |
| BR | H7 size on pins — medium-high, small $ | — | do not wait for a stall (−203) |
| BULLA, TRUTH | H6 deep only: +131 / +115 on the deep rungs | H2 on TRUTH (sells +87) | 7 and 2 episodes |
| ARIA, EPIC, ESPORTS | keep the base exit; H7 first (ARIA +145 of +466 on thin prints) | — | a near target loses here |
| PTB | H7: +216 → −185 on fillable prints — high | — | leave the list until recounted |

## 5. What I attacked in my own reading, and what is not checked

- **Artefact found and removed:** the first pass took the best price from the fill's own millisecond (the sweep's earlier prints) and showed a false instant bounce on AGT; every path number above starts at +4 ms.
- **Seen data, one month, 1–7 episodes a coin.** UAI, Q, ICNT, IRYS, PTB each rest on one or two events. Any per-coin rule read here is fitted on those events; nothing is a result until the unopened window 14.11–13.12.2026 is run.
- **Many looks:** about a dozen splits on 13 coins, 9 target / stop pairs, 3 thresholds; no null was run for any of them. Counts of coins are given so that the reader sees how often a split fails.
- **The what-if exits use the base's fills**: no re-fill after an early exit, a target fills on a print through it (queue not modelled), fees 1.4 / 3.5 bps.
- **Capacity (F7) ignores our place in the queue** — it is the kind bound; the real one is tighter.
- **The fade threshold (3×, 10 s) and the wick classes are single choices**, not varied. The 24-h position is known for 688 of 1 226 fills only.
- Not read: the hours when the coin was in the top 20 and nothing filled; the Bybit tape; the tick store beyond the cache.

## 6. Next (for the coordinator)

1. H7 first, it is cheap and changes the list: recount all seven runs with the capacity rule, per coin.
2. H1 and H2 as one protocol on the unopened window 14.11–13.12.2026 (registered before the run, per-coin counts, the nulls named above).
3. H3 / H4 / H6 as per-coin rows of the same run for AGT, UAI, Q, IRYS only after 1–2, with the trial count carried.
