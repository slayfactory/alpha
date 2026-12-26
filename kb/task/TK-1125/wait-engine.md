# TK-1125 / H-590: the wait as a key of the engine, on one 500 $ deposit (26.12.2026)

Owner: «либо не входили с лимитками там, где палка ещё летит» · «проверь еще с ебаным шагом цены монеты» · «ищем взлом для вот этой стратегии где купить в конце палки так чтобы ебало себе не сломать если что» · «у нас все быстро делается?»

**Frozen before any outcome of these cells** (this page's first commit). Seen days 1 October - 18 December 2026: a candidate, never a proof. Known before the freeze: `wait-return.md` (H-589, a replay: fine step 720 $ against 911 $, coarse step 925 against 618), `long-wait.md` (`hd`), `line-wait.md` (`bn`).

## Result (read once, 26.12; seen days, engine run, one 500 $ deposit, walked book)
**The named row (live's plain rule on the fine step, the wait on the coarse one) makes 1 306 $ a grid, 261 % of the deposit, against live on every contract 1 264 $ (253 %): +43 $ [-220 .. +315], fall 177 against 143. Bar not met.** Against live on the fine step alone (955 $, 191 %) it is +352 $ [-48 .. +767], fall 177 against 52: the band crosses zero, and most of that is trading the coarse step at all (with the plain rule there the same sum is +309 $).

| flight 4 ms, $ a grid (% of 500) | every contract | fine step | coarse step (its own deposit) |
|---|---|---|---|
| live, plain | 1 264 (253) | 955 (191) | 306 (61) |
| wait 0.244 | 1 143 (229) | 795 (159) | 355 (71) |
| no mark: `hd=4` | 715 (143) | 434 (87) | 288 (58) |
| no mark: `bn=4` | 701 (140) | 459 (92) | 243 (49) |
| **named row** | **1 306 (261)** | - | - |

- **Coarse step: not told apart from live, the sum leans to the wait.** With one deposit +49 $ [-220 .. +318]; 4 December alone takes 145 $ of the difference (-145 [-284 .. -5]: that evening 199 live lots a grid and room for 75). Without the deposit limit the wait is 568 $ against 369 (+199, this page's tables; the verifier's own walk +184 [-97 .. +464]); without that day, with the deposit, +193 [-37 .. +424]. All these bands cross zero. Nor is it told apart from the holds without the mark (with the deposit +67 over `hd=4`, +112 over `bn=4`). The level: without the 3 best coins 56 against 65 $.
- **The coarse part inside the named row:** 343 $ (69 R) on 628 lots walked through the book; live's coarse part inside live 305 $ on 744 lots. By months 228 / 172 / -58 $ against plain 123 / 108 / 74. December's minus is the deposit's: without the limit December is 182 $ for both rules, and with the deposit but without the 4th both are negative (wait -34, live -51). The book takes 0.54 $ a coarse lot. The tape's money (680 $ for this part) pays the stops of the first 0.1 s too well (live -345 $ by the tape, -775 through the book; the wait -325 and -598) and is not for comparing rules.
- **Fine step:** the wait loses: -160 $ [-387 .. +62], as in the replay. What matters is which sends are held: the same held sends released by age (`bn=4`) make 723 $ against W's 795; holding every send makes 434 - 459 $.
- **Flights 5 and 6 ms:** with the deposit the gain is gone (named row 1 031 against live 1 057 and 837 against 865; coarse step 238 against 258 and 205 against 236), and that is the same evening: without 4 December the named row is +94 [-128 .. +317] and +81 [-194 .. +357] against live; without the limit the coarse step is +106 and +139. Bands across zero.
- **Borders 0.1 / 0.366 / 0.5,** named row: 1 308 / 1 320 / 1 410 $, all above 1 264, none with the band above zero against live on every contract. 0.5 is the best and was picked by nobody beforehand.
- **What works:** fewer stops in the first 0.1 s (named row 159 against 198 a grid; fine step 55 against 77), and on the fine step a smaller fall (41 against 52 $).

**Why:** without the deposit limit the further extreme turns 173.5 lots from -524 $ into +129 (+653) and the 146 lost quick fills cost 483, so the new place pays about 170 $ more than the lost fills; the deposit's room takes that back, mostly on one evening.

**To try next** (the verifier's paths; nothing here is a rule to switch on): (a) the deposit in a crowd - on such an evening 124 of 199 coarse lots find no room, and which lots take it is a rule of its own (smaller lots when many sticks come at once, or the fine step first): its own frozen page; (b) the wait on the coarse step beside live on new days, judged by the sum without the limit as well as with it, both named beforehand; (c) on the fine step a first part at the tip, a second at the further extreme.

**Attack.** Coins behind the named row's +43 $: BULLA +57, VELVET +37, AGT +34, against JCT -46, 牛来 -35, ICNT -26; the largest coin-hours BULLA (day 20772, 01h) +37 and JCT (day 20791, 22h) -46. Without the evening of 23.10 the difference is +64 [-205 .. +324]; without each book's 3 best coins +34 [-217 .. +267]. No room on the deposit: 154 of 1 182 lots of the named row (they would have made +277 $), 179 of 1 321 of live (+120 $). **Trials:** 12 cells, 45 rows looked at; no band is corrected for that.

**Against the prediction.** Wait on the fine step 159 % (guessed 155): right. Coarse alone 71 % (guessed 165): wrong. Every contract 229 (guessed 290): wrong. Named row 261 (guessed 310), band across zero: right in sign; fall no larger: wrong. The `bn=4` rows under half of the wait's gain: right. Borders of one sign: right. Above plain at 5 and 6 ms: wrong.

## Thesis
On coins with a coarse price step a first return is one sale into a hollow book more often than on the fine step, so the held order gets the later extreme; on the fine step the quick fills it gives up are worth more. **False if on one deposit the coarse coins with the wait are no better than with the plain rule or with a plain 4 ms.**

## The key
`bm=B` in `flight_fill` (`src/wickentry/blow.rs`), off by default, needs `bx=2` and `br=w`.
- **The mark at a send** (at the time `at` of the send): the return as of `at - 4 ms` (the last print by then, from the farthest print reached by then, prints from 1 s before the blow's print) over the return of the send's print (the last print by `at` from the running extreme). No mark (no print that old, or the price at the extreme) = not held.
- A send of the bounce with a mark **under B** is not made; the order is held. It goes at the first later ms that has a print in which the price is `bb` back from the running extreme (the whole ms read, `br=w`) and the mark is B or more; at the running extreme of that ms.
- Refused on arrival: a held order stays held by the same rule; a send that was not held and is sent again on the news is marked like any send.
- The life by the wave, the stop from the largest 1-s move up to the send, the refusals (`bx=2`): the engine's own. No 60 s give-up.
- With `bn=N` beside `bm`: the same sends are held, and released when the extreme is N ms old instead of by the mark (the control «a plain 4 ms»; `bn` alone does not go with `br=w`, so there is no all-sends `bn` cell).
- The 4 ms of the mark are fixed at every flight.

## Cells (ten; 1504 = live's plain rule)
| id | cell |
|---|---|
| 1504 | live: the gate, equal to the stored run |
| 6001 | **wait, B = 0.244** (named) |
| 6002 / 6003 / 6004 | B = 0.1 / 0.366 / 0.5 |
| 6005 | the sends B = 0.244 holds, released by `bn=4` |
| 6105 / 6106 | flight 5 ms: plain / wait 0.244 |
| 6205 / 6206 | flight 6 ms: plain / wait 0.244 |

## Read
Book walk and deposit reader as H-582 (`book stop-news` = stop 8 ms after the fill at flight 4; at flight 5 / 6 the flight and the news are that number; `book walk --beyond-after`; `book hold`, one 500 $ a grid). Sets: fine step (price step under 0.01 % of the order's price), coarse step, every contract. **Named row: one deposit holding live's plain rule on the fine step and the wait 0.244 on the coarse step**, against live on every contract (253 % of the deposit, as stored) and live on the fine step (190 %). Columns: $ and % of 500 $, fall, Sharpe, trades, won, plus / minus, worst, stopped within 0.1 / 1 s, months, long / short / all, without the 3 best coins, without the evening 23.10 19:55 - 24.10 01:30.

## Prediction (before the run)
% of the deposit: live every contract 253, live fine 190.
- Wait 0.244 on the fine step: 155 (below live). On the coarse step alone: live 70, the wait 165. Every contract with the wait on all: 290.
- **Named row: 310** against 253; the 95 % band of the difference by coin-days does not clear 0 (guess +57 [-15 .. +130]); fall no larger than live's.
- The `bn=4` control on the coarse step: under half of the wait's gain over plain.
- Borders 0.1 / 0.366 / 0.5: same sign as 0.244 on the coarse step. Flights 5 and 6: the wait above plain on the coarse step.

## Bar
The named row beats live on every contract by coin-days (the 95 % band of the paired difference above 0) with a fall no larger. Otherwise a direction: what part works and what to try next.

## Gates
1. Key off: `fills` and `blow-orders` of cell 1504 equal to the stored run on all four grids.
2. The held sends of the replay (H-589, the row sent only at a print) against the engine's on the fine step: how many at the same ms and price, the rest by cause.

## Trials
Ten cells x three sets plus the named row: every row looked at is printed; no band is corrected for that.

## Amendment 1 (26.12, 03:30 UTC; before any engine run, no outcome read)
From the verifier of 7f74103a6 (`docs/research/reviews/tk1125-verifier-2026-12-26-split-wait.md`). Known to me from that record before the run (its replay, one 500 $ deposit): coarse step live 66 $, W 368 $; the hold without the mark gives +192 of W's +307 $ (+120 of 302 with the deposit); the engine's coarse lots lose about 0.5 $ a lot in the book walk. The prediction above stays as written.

**a. Two more cells: the hold without the mark.** `bn=4` with `bx=2` is not the verifier's row and does not go with `br=w`, so both are run:
| id | cell |
|---|---|
| 6007 | `hd=4`: every send waits until its bounce has stood 4 ms with no new extreme, then goes at the extreme (the verifier's row) |
| 6008 | `bn=4` with `br=w` removed: every send waits until its extreme is 4 ms old (the bounce seen since it, no look at the price then) |

W has to beat them to be about the mark. Twelve cells in all.

**b. Second comparison, the choice for real money:** the named row against live on the fine step alone (190 %), each on its own deposit, with its band; and the level of the coarse part inside the named row (its $ and R by the walked book beside the tape's), not only the difference.

**c. The coarse part by months** (December the weakest in the replay).

## Gates, as run
1. Cell 1504 of this binary (`alpha-wickentry` 3e01198f) equals the stored run: `fills` and `blow-orders`, all four grids. The reader repeats live's 253 % (every contract) and 191 % (fine step).
2. The replay's held sends (fine step, low marks, sent only at a print; 1 720, four grids added) against the engine's `bm=0.244`: 1 561 at the same ms and price (91 of 100). The rest: 132 where live itself was refused before the stored send, so the engine holds from an earlier send (96 at another price, 36 at another ms); 23 where the wave closed the engine's order first (the replay gives 60 s); 4 are one stick on four grids (BTWUSDT, day 20 748, exactly 2.000 % back: the replay lets it go there, the engine's float is a hair under and it goes 127 ms later; none of the four fills on either side). Of the 96, in 92 the engine's order left before live's stored send, because it holds from live's first send, before the refusal; all 96 meet the rule from the tape (`wait-engine/engine-gate.md`, the verifier's record of 88c15390f). The first pass of this gate counted 104 sends with no mark as held (`alpha-look` cf35ca01); the pass shown is 6263bf9b.

## How
Engine key `bm` (`src/wickentry/blow.rs`), reader `book hold --by-step` (`hold_step.rs`). Launchers `tools/p42/tk1125/wait-engine/` (`run.sh`, `read.sh`, `table.py`). All rows and the cuts: `wait-engine/tables.md`, `wait-engine/f4|f5|f6/`. The engine pass took 81 - 85 s a grid for the 12 cells.
