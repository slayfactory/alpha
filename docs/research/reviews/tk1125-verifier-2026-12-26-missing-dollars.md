# Verifier: TK-1125 / H-595, the limit where the coin's usual dollars are met - `t3/tk1125-missing-dollars` @ ea7ecd1ad78a4053ab116fcfab753e6b916dd69a

**RETURN, for texts; no new run of the branch's code is needed.** The bar is not met: that holds, and every $ row comes out again from my own code. Three statements beside it do not hold: the dealt control on every contract, the «+108 $» of (f) as a stop at the depth, and the power.

Scope: only what is new after fe3b8cdfd (`depth.rs`, the flight and fill times in `sim.rs`, four `pub(super)` in `thin.rs`, the page, the card, the tables). GC and Quality are a success on the head; `kb.py check` 0 errors.

Own route: `kb/task/TK-1125/missing-dollars-verify/`. `dep.rs` + `body*.rs` play all 13 221 orders again on the tick store, no crate of the project; `lad.rs` builds the ladders again from the vendor's rows (only the download and the row decoder are the project's).

**Scope vs owner words:** «палки брались либо целиком, либо не брались» and «не одной лимиткой входить тремя пятью» are both played: one limit at the depth, three and five parts. Nothing outside his words was built. No row takes sticks whole: of 41 thin fine lots stopped in live 24 come back, 17 go on past the far stop.

**Speed first:** marks 425 s for 27.8 GB on 10 threads, reading 288 s on 6; my replay about 30 s to load, then the deals. The dealt control is the slow part of the reading (each deal plays every order again, thin or not); not worth a change now.

## 1. The rows: hold to the dollar

| row | mine: $ less live [95 % by days] | the page |
|---|---|---|
| (b), fine step (named) | +32 [-151 .. +165] | +32 [-154 .. +168] |
| (f), fine step | +35 [-42 .. +103] | +35 [-44 .. +104] |
| (f), every contract | +108 [-41 .. +262] | +108 [-40 .. +265] |

- Lots, $, fall and the sums without the deposit equal the table in all rows I played (19 sets, 7 variants). The gate: 404.8 lots, 911.1 $.
- The gate is the same replay against itself. Against the engine's own orders: fine 949 $ on 406 lots, near; **every contract 2 241 $ on 1 314 lots, the replay 1 529 $ on 1 331.** The replay's way out is a 10 s clock, not live's. On every contract its $ are not live's $.
- The four grids are one sample here: 496 of 507 thin moments stand in all four. «56 lots a grid» is 56 different sticks in all.

## 2. The clock, the cap, the ladder: hold

- The book is the one received by the send; the mark equals mine to 4 digits, the depth is mine rounded up by at most 0.005 %.
- **No ladder is too short to show the depth: 0 of 507.** The vendor's snapshot reaches the whole book; for 2 of 507 moments its end was nearer than live's stop.
- At the 5 % cap (6 fine, 66 coarse a grid) the usual $ are truly further away: met beyond 5 % in 68 of 72, nowhere in 4. On those coarse ones 5 % holds 0.58 of the usual $, on 33 levels.
- **The capped lots carry the every-contract rows**, see 6.

## 3. The far stop: the size does not hold the slip, live's does not either

| thin lots stopped | loss, $ (plan 5) | slip beyond the stop, % of price | most lost, $ |
|---|---|---|---|
| fine, live / (f) | 6.21 / 5.61 | 0.36 / 0.19 | 17.3 / 12.7 |
| coarse, live / (f) | 5.65 / 5.64 | 0.18 / 0.38 | 42.8 / 14.8 |

- On the coarse step the far stop slips twice as much in %, on a size of 142 $ against 326 $: in $ the same. On the fine step it slips less.
- With its class's mean slip put into the size, (f) less live is +35 $ on the fine step and +104 $ on every contract: the slip does not decide.
- The come-back count is mine too: 41 stopped, 24 back, 17 to the far stop; every contract 121 / 74 / 41 / 6.

## 4. The order of things: holds, with one step that rests on the local clock

GitHub, UTC: code 06:51:02, freeze 06:51:22, amendment 06:56:50, its code 06:57:15, the read 07:09:29. srv: marks 06:53:50 - 07:00:55, read 07:03:13 - 07:08:01. So the freeze and the amendment stand before any outcome. The commit of the blind tables has no GitHub time of its own: it was pushed with the read, its local time is 07:03:08, 5 s before the read began. The frozen text did not change after.

## 5. The dealt control: right on the fine step, wrong on every contract

**The branch deals the depth to each grid's copy of one order apart.** The copies are the same stick, so four independent deals are averaged and the spread of the chance row is about twice too narrow. Dealt by stick, 200 - 300 deals:

| row | own | reach it, the page | the copies apart, mine | **by stick** | by stick, inside the step class |
|---|---|---|---|---|---|
| every (c) | +42 | 4 of 100 | 8 | **26** | - |
| every (e) | +61 | 1 | 4 | **17** | 15 |
| every (f) | +108 | 8 | 6 | **27** | 33 |
| fine (b) | +32 | 73 | 82 | **64** | 61 |
| fine (f) | +35 | 98 | 98 | **88** | 75 |

- «On every contract the own depth is above most deals … by about +30 $» does not hold: a chance depth does as well in 15 - 37 of 100. The question left open («not checked inside one class») is answered: the edge is nobody's.
- The fine-step deals mix coarse coins too (363 of 507 thin sticks are coarse). Inside the class the reading is the same: no better than chance.
- **The thesis by a finer measure, not $:** how far the stick goes beyond our price in 60 s against the depth, live's stop distance held: rank correlation +0.24 [+0.11 .. +0.35] on thin sticks (317). But the way back is tied to the depth as much, +0.21. The depth tells how wide the coin swings, not where the stick ends: 26 of 100 end near their depth, 24 by chance (fine).

## 6. The «no», attacked

- **The power is stated too well.** By the measured spread of days, 80 of 100 needs +231 $ a grid for (b) on the fine step, not +140; (f) fine +105, (f) every contract +216. A true +100 $ of (b) would mostly have been missed. The «no» is «not told», and the page's Weak points should say so with this number.
- **(f)'s +108 $ is not a stop at the depth.** Every contract:

| | $ less live |
|---|---|
| (f) only where the ladder meets the usual $ within 5 % (157 lots) | +17 [-119 .. +138] |
| (f) only at the cap (30 lots, the stop is simply 5 %) | +100 [+10 .. +225] |
| (f), a deposit of 750 $ in place of 500 $ | +12 [-137 .. +158] |
| (f), no deposit limit | +36 [-104 .. +182] |

  One not-thin lot let in by the freed deposit (4 December, TAKEUSDT) makes 41 of the 108 $. Live with its thin lots only cut to 0.9 of their size gains +90 $ the same way.
- **The short side is not one evening, but it is not the depth.** (b) on short, fine: +108 [+24 .. +231]; without the evening +91 [+18 .. +193]; without the whole of 23 October +58 [+12 .. +110]. But skipping those lots gives +122, and (b) less the skip is -15 [-42 .. +11]. The 29 thin short lots lose 122 $ in live, spread over them. The 27 thin long ones earn 107 $, all of it three IRYSUSDT lots of 23 October. Short less long +184 [-51 .. +574]: the sides are not told apart.
- No variant stands above the skip with its band in any set I looked at; on short (f) stands under it, -61 [-107 .. -22].
- **Where a «yes» is left (after the reading, one of many cuts):** the thin mark does part who needs a further stop on the fine step. Live's stop times 1.8, no book: thin +0.22 R a lot, marked and not thin -0.19, difference +0.40 [+0.12 .. +0.85] by coin-days. In $: thin +60 [-10 .. +131], not thin -224 [-374 .. -84]. The page calls (f) «weakly tested» on the not-thin; this is the strong test. On the coarse step no difference (-0.06).

## Merge

With master (165c91f80) clean. With b4e7f9365 (`t3/tk1125-enter-at-once`) not clean: `kb/task/TK-1125.md`, `looks/src/tipquotes/mod.rs`, both sides add lines.

## To fix (texts of `missing-dollars.md`, the card line, the note of H-595)

1. Own-lot depth, every contract: strike «is above most deals … by about +30 $»; write «no better than chance either: dealt by stick 17 - 27 of 100 reach (c), (e), (f); the table deals the four grids' copies apart, which halves the spread».
2. (f): beside +108 write «+100 of it at the 5 % cap, +17 where the book shows the depth; +12 with a deposit of 750 $». In the card the same, or leave (f) out of the line.
3. Power, in Weak points: «measured: 80 of 100 at +231 $ for (b), +105 for (f) on the fine step; the +140 was a guess before».
4. Short / long: «skipping gives +122 on short; the long side's 107 $ are three IRYSUSDT lots of 23 October».
5. Development 1 and 3: the row for new days is the plain further stop on thin fine-step lots (live's times 1.5 - 1.8, or 2.625 %), with the not-thin beside it as the control; not (f) on every contract.
6. Weak points: «the way out is a 10 s clock; on every contract the replay makes 1 529 $ where the engine makes 2 241».

The dealt table in `depth-read.md` can stay with a line over it, or `controls` deals by stick and the reading runs again (5 min).

## Not checked

- Fills of our own size against the printed quantity at the far stop; sizes there are 142 - 207 $.
- The rows of 5 and 6 ms, of 5 and more earlier moments: read, not played again.
- My cuts in 5 and 6 were made after the reading: they describe, they are not a bar. No day after 18 December was read.
