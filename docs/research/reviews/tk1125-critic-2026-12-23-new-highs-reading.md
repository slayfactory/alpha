# TK-1125 critic: the reading of the impulse new highs (23.12.2026)

Object: `kb/task/TK-1125/new-highs.md` on `t3/tk1125-new-highs` @ dfb6066ab, protocol PS-1493 with PS-1494, PS-1495, PS-1503. My counts: the stored tables `/data/tk1125/new-highs/run/`, the tape, and the engine's lots at our own side's price (`/data/tk1125/next-extreme/walk5.tsv`, `walk4.tsv`, plain cells 401 and 421, all contracts, four grids). Reader: `/data/tk1125/critic-high/src/nh.rs`, outputs `nh.txt`, `nhe.txt`, `nho.txt`, `nhp.txt`, `nhq.txt`, `nhr.txt` beside it. 1 Oct - 18 Dec 2026, seen days, LYNUSDT out, bands by coin-day, 3 000 draws.

**Verdict: FIX, 8 edits (§ 7). The word of MAIN 2 stands and is stronger than written: entering with the new high loses. The rows on the classes and on «why 5» answer less than they seem to.**

Scope vs owner words: «отделить / падение / рост с обычным импульсным подходом / рост со зверским импульсным подходом» - § 2; «почему там именно 5%» - § 3; «по разному работает в лонг и в шорт» - § 4, a new row.
Speed first: 1 526 new extremes on the tape in 45 s on 3 cores, the rest from stored tables in seconds; no engine run, no lock, no download.
Drop basis: 7 conditions, 7 checked as detectors, 0 only label (class, side, size, round price, earlier bounce, armed window, stop width).
False positive: about 10 cuts were looked at here; by chance alone one of them passes 2 SE in 40 % of such looks (model), so the row of § 4 is a candidate, not a fact.
False negative: a gap of 0.3 R between the ordinary class and the rest would be missed: 2.8 SE is 0.35 - 0.37 R at the real price, 0.44 - 0.51 R in the bracket.

## 1. E3 at -0.55 R: the moment or our price
Both, about half and half. MAIN 2, R a lot:

| price | mean R |
|---|---|
| as run: 4 ms late, worst print, slip, fees | -0.55 [-0.76..-0.34] |
| arrival price, no slip, no fees | -0.41 [-0.64..-0.21] |
| **at the extreme itself, stop paid exactly, no costs (nobody gets this)** | **-0.27 [-0.43..-0.11]** |
| the same, stop and take twice as wide (in that wider R) | -0.21 [-0.37..-0.04] |
| the same, stop under the low of the bounce, take 3 to 1 | -0.16 [-0.35..+0.02] |

- **The price goes back.** After the new extreme of a rise it stands at -0.43 R after 1 s and -0.53 R after 10 s [-0.72..-0.34]; of a fall at -0.30 and -0.46. After an hour nothing can be said (2.8 SE 2.7 R).
- **The stop is inside the bounce:** the bounce is 2.5 R deep, the stop 1 R. A wider stop makes the loss smaller in R, never a gain.
- **Where the loss sits:** in the first second. Rises: 252 of 748 lots end within 100 ms and carry -320 of -399 R; within 1 s 435 lots carry -424 R. The lots that live longer make +25 R.
- By class (net): rises ordinary / strong / wild / both -0.57 / -0.39 / -0.51 / -0.48, falls -0.58 / -0.20 / -0.50 / -0.52. No class and no side is above zero.
- **E0 is not its mirror.** On 740 same moments of rises both entries are stopped in 376: the price runs 1 R both ways. In 233 E0 takes its 3 R while E3 is stopped.

## 2. The four classes in the money of E0
Not told apart. The borders were fixed before these sums, but «chosen on these trades» (PS-1493): 1 276 lots of the site book, the same days. Without the site's entries the picture is the same.

| R a lot (lots) | ordinary | strong | wild | wild + strong |
|---|---|---|---|---|
| rises, bracket | +0.30 [0.12..0.50] (513) | -0.15 [-0.54..0.27] (113) | +0.18 [-0.31..0.67] (75) | +0.15 [-0.47..1.00] (39) |
| falls, bracket | +0.17 [-0.01..0.35] (430) | +0.08 [-0.41..0.66] (60) | +0.20 [-0.14..0.58] (134) | +0.64 [0.12..1.17] (72) |
| **rises, engine, real price** | **+0.16** | **+0.04** | **+0.16** | **+0.05** |
| **falls, engine, real price** | **+0.13** | **+0.10** | **+0.12** | **+0.19** |

- Shuffled class words give the same spread of means in 22 % (rises) and 35 % (falls) of the draws.
- The gap of ordinary less strong on rises: +0.45 [-0.02..+0.90]. At the engine's price it is +0.11.
- Falls wild + strong: 50 of 72 lots are of December.
- One trap: in the bracket an hour of 10 % and more hurts rises (-0.39) and helps falls (+0.45), difference -0.85 [-1.34..-0.35]. At the real price and with the real exit it is -0.15 [-0.52..+0.22]. It belongs to the bracket, not to the trade.

## 3. Why 5
- **No step.** Both sides, sizes 2.5 to 12 %: +0.04 R a doubling of the size [-0.09..+0.17]; step at 5 beside that line +0.01 [-0.27..+0.29].
- **No crowd at 5 %:** 432 extremes at it, 1 641 beside, ratio 1.05, p 0.18. **No round price:** E0 near / far on rises +0.23 / +0.21, on falls +0.19 / +0.22. Noise units sort the lots no better than percent.
- **What does change with size is our cost:** 0.15 - 0.17 R a lot at 2.5 - 3 %, 0.07 - 0.09 R at 5 - 6 %.
- **The curve does not show today's order.** The list of 2.5 % counts the first blow. It holds the same extreme for only 916 of 1 718 rises and 952 of 1 902 falls. On rises those lots make -0.07 R (326), and the 415 it does not hold make +0.45 R. So the curve is drawn without the part that earns.

## 4. What the rows did not show: a rise pays after a bounce
Split by what a smaller blow (2.5 % in 1 s, same side, the minute before) had done before our blow: the same run without a 2 % bounce, or a bounce first and then the new high. All of it is known at the time of the blow.

| R a lot | in one run | after a bounce of 2 % | difference |
|---|---|---|---|
| rises, bracket | -0.07 (326) | **+0.50** [0.26..0.77] (316) | |
| rises, engine, real price | +0.02 | **+0.24** [0.03..0.50] | +0.22 [-0.07..+0.52] |
| **rises of 4 - 5 %, engine: other blows, not used to find it** | **-0.20** | **+0.18** [-0.08..0.49] | **+0.39 [-0.02..+0.83]** |
| falls, bracket | +0.19 (265) | +0.37 (332) | |
| falls, engine, real price | +0.13 | +0.23 | +0.10 [-0.18..+0.36] |
| falls of 4 - 5 %, engine | +0.12 | -0.01 | -0.13 [-0.43..+0.16] |

- Rises of 4 - 5 %: the same sign in October, November and December (+0.59 / +0.33 / +0.20). In $ a grid, every lot taken: -217 in one run, +228 after a bounce. Both rows of rises together: +0.28 R [+0.03..+0.52] (model, taken as independent).
- Without the best coin the bracket row is +0.45, without five +0.32. November is zero in it.
- It is the owner's own picture (`wx=1` in PS-1495): a rise, a pullback, the high is taken again, the short stands there. The second extreme in the engine points the same way (`wx=2`, shorts +0.24 R at the worst price).
- **Candidate only:** found by looking; the check has other blows but the same days and coins, and its band touches zero.

## 5. The 56 fills and the 5 events
No word moves. MAIN 2 has no limit fill in it. 55 of the 56 have a closed lot: 30 rises at +0.15 R, 25 falls at +0.24; without them E0 stays +0.22 / +0.22. Five events can move a `wave` row by 0.09 R at most, and no word stands on `wave`.
**A larger thing hides beside them:** the engine's own 217 rises make +0.04 R [-0.27..+0.38]; 494 lots outside the armed windows make +0.30 [0.11..0.50], that is 147 of the 160 R. Falls: +0.19 (188) and +0.23 (484).

## 6. E2
Not worth a pass of its own. 364 rises and 320 falls are filled at the first step, on 229 and 235 coin-days; 2.8 SE would be about 0.34 R (model: the spread of E0). An effect of 0.24 R would be seen in 51 % of the cases. The engine has the answer already, with the real exit and price: `wx=2` shorts +0.24 R (2.8 SE 0.24, p 0.0014), longs +0.03 (`next-extreme.md` @ bcbec7aae; not reviewed here).

## 7. Edits
1. MAIN 2, word → "Below zero, not merely «not seen»: entering with the new high loses 0.55 R. At the extreme's own price without any cost it still loses 0.27 R [-0.43..-0.11]; about half of the loss is our price. Of the loss of all rises 80 % falls in the first 100 ms."
2. After the row E3, all rises → "The price goes back after the new extreme: -0.53 R after 10 s on rises, -0.46 on falls. A stop twice as wide or under the bounce does not turn it into a gain."
3. MAIN 3 → "The four classes are not told apart, on rises or on falls: a shuffle gives the same spread in 22 % and 35 % of the draws. At the engine's real price all eight lie between +0.04 and +0.19 R. The borders were chosen on the site's trades of the same days."
4. E0 on / off the list → add "On rises 147 of 160 R come from 494 lots outside the engine's armed windows; the engine's own 217 make +0.04 R [-0.27..+0.38]."
5. Why 5, first sentence → "The curve is of first blows: it holds the same extreme for 916 of 1 718 rises and 952 of 1 902 falls of 5 %, so it does not describe today's order."
6. Why 5, end → "No step (+0.01 R [-0.27..+0.29] beside the line of size), no slope (+0.04 R a doubling [-0.09..+0.17]), no crowd at 5 %, no effect of a round price. The cost of a lot falls from 0.15 - 0.17 R at 2.5 - 3 % to 0.07 - 0.09 R at 5 - 6 %."
7. Gate a and `wave` → "Without the 56 extra fills E0 stays +0.22 R on both sides; the 5 events touch no word."
8. Not computed → "E2 in the bracket is not run: the first step has 364 and 320 fills, 2.8 SE about 0.34 R; the engine's `wx=2` answers it with the real exit."

**To the owner on the four classes, two sentences.** The four classes cannot be told apart by money: the limit against the blow makes +0.16 / +0.04 / +0.16 / +0.05 R on rises and +0.13 / +0.10 / +0.12 / +0.19 R on falls, and every gap is inside its error. Rises and falls seem to differ elsewhere: a rise pays when it has already bounced once and takes its high again (+0.24 R against +0.02 in one run), a fall pays both ways; this is a candidate.

**To the owner on «почему 5», two sentences.** Nothing in the market sits at 5 %: no step (+0.01 R), no crowd of extremes, no round price; the smaller the blow, the more of it our costs eat (0.16 R a lot at 2.5 %, 0.08 R at 5 %). On rises there is one candidate reason: blows of 4 - 5 % in one run lose 0.20 R, from 5 % they make about zero, and after a bounce both sizes earn (+0.18 and +0.24 R).

## Development
1. **Works best now:** the limit against the blow at the extreme, shorts after a bounce: +0.24 R at 5 %, +0.18 R at 4 - 5 %, real price, 387 and 228 $ a grid with every lot taken, before the limit of the deposit.
2. **Next, small:** the label «a bounce of 2 % in the minute before» on the stored lots of the site's cell (`whole`), shorts, source 4 %. MAIN: after a bounce less one run, R at our own side's price; beside it $ of one 500 $ deposit without the one-run shorts of 4 - 5 %. No engine run. These days are seen, so the word can only be «candidate»; the label goes into the site's book and is counted forward.
3. **Then one key in the engine,** if 2 holds: on rises of 4 - 5 % the short only after a bounce, from 5 % always; falls unchanged. It would open 4 - 5 % rises without their losing half.
4. **The second extreme (`wx=2`) and «after a bounce» may be one thing.** Count how many lots they share before adding both.
5. **Leave E3.** What remains of it is a fact for the limit order: the price comes back within 1 - 10 s after the new extreme.
