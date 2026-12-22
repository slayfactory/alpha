# TK-1125 verifier: `t3/tk1125-next-extreme` @ bcbec7aae, the key `wx` (PS-1493 - PS-1495, PS-1503)

RETURN for the merge and three places of the note. The engine, both gates and the money are clear: the re-check reads the merge and the words only.

Scope vs owner words: «в общем разберись с импульснымит перехаями. как будто мы их пособираем как нибудь» - the next extreme is an order of its own, replayed whole. «500 одна лимитка» - the largest order is 385 $; none of the 1 289 second lots is above its first one, and each enters after the first has left by the stop. «проверь еще с ебаным шагом цены монеты» - rows by price step are in the note for `wx=2`.
Speed first: own numba replay from raw ticks, 3 625 blows in 105 s on 3 cores; the money from stored files in 4 s; no engine lock, no build, no download.

## 1. To repair
1. **Merge of master 49f3e9776: conflicts in four Rust files** (`blow.rs`, `blow_tests.rs`, `book/flight.rs`, `retune/driver.rs`). Three points the text of the conflicts does not show:
   - the branch carries `priced(lots, price, &Charges)`; master still calls the old form in `border.rs:164, 228`, `joint.rs:298, 399, 436, 467`, `flight_lots.rs:69, 133`;
   - master writes every dropped send into `BlowOrder::drops`. At the pass (`flight_fill`, «nothing of the let-go order stays in the record of the second one») that list must be emptied too, else the second order shows the sends of the first;
   - the branch holds the code of `t3/tk1125-line-wait` up to 2ed868a71 (`bn`, `bi`, `book/wait.rs`), but not its later fix of the choice table (94ec3b1b6). Land line-wait first, then merge master here once.
   After the merge: the byte gate (`wx=1` = 401 / 421) and the `fills.tsv` of cells 1401 / 2401 unchanged.
2. **`tape_cap` is not «the walk capped at the tape»** (`next-extreme.md`, «Prices»; the comment of `Price::Tape` in `flight.rs`). The walk ran with `--cap-own`, so `tape_px` is the last print of our own side itself (40 of 40 exits looked up): one print, no size walked. On `wx=2` it stands 29 bps above the price the book gives. It is a ceiling, not a price of a 500 $ exit. The walk capped at the last print, the first of the three prices PS-1495 point 6 asks for, was **not** counted for these cells. The word does not hang on it: on 1 669 lots of cell 401 that have both, the capped walk is better than the own-side one on 230, equal on 1 435, worse on 4. Rename the column (`own print`), and say that the capped walk is missing. The rows 550, 778, 1 395, 1 530 and 495 $ must not be told as money.
3. **The order of the gate** (`next-extreme.md:3, 38`). PS-1503 has two halves: 470 of 471, and 30 orders replayed by the verifier, «one wrong = the gate is not passed». The money was read before the second half existed. Say so: «the second half was passed on 23.12 by the verifier's record, after the money was read». Line 46 («Open: …») is stale.
4. **Two sentences the protocol asks for are missing.** PS-1495 point 7: «The second try helps» only when the second lots alone are above zero by their band. They are not: +0.09 R (2.8 SE 0.31), shorts +0.27 (0.40), longs -0.09 (0.43). And `wx=12` less `wx=1` on one deposit is +32 $ [-559..528] with the drawdown 149 -> 277 $: no gain is seen, the drawdown nearly doubles.

CI: GC and Quality are a success on the head (read by me). Tests stand beside the code (`wx_*`, 9 tapes and the key). Without `wx` nothing new is allocated; the lists of `wx=12` live in the research pass, not in a live path. Files outside the task: none but the line-wait code named above.

## 2. The engine against my own replay (grid 0, source 5 %, all 538 coins)
| what | equal |
|---|---|
| first orders let go: send, arrival, rejections, old extreme | 1 527 of 1 527 |
| second orders of `wx=2` sent: send, arrival, rejections | 1 404 of 1 404; price on 1 402 |
| second orders filled | 684 of 684, none missing on either side; ms on 683 |
| blow and way of the stop | 684; 683 |
| their lots: exit ms, kind | 681, 683 of 684; the three others have the capped stop below, which my replay did not apply |
| second orders of `wx=12`: sent, arrival, filled | 714; 712; 321 of 321 |
| sent only after the stop's exit of the first lot | 714 of 714 |

The two prices that differ are prints finer than the coin's price step (BTWUSDT 1.44698 against 1.447, BULLAUSDT 0.010982 against 0.01098): the engine does not take less than a step for a new extreme. POWERUSDT 17.12: the fill's ms, 2 ms apart, same price. The stop is cut at 5 % of the price on 9 lots, as in the cell; PS-1495 point 3 does not name that cap.

**Byte gate, rerun by me:** `fills.tsv` and `blow-orders.tsv` of cells 401 / 421 equal `line-flight/run` row for row on four grids. **Gate 1:** the first lots of `wx=12` equal `wx=1` on four grids, both sources.

**Gate 2, second half: passed, 30 of 30 in every field** (send, arrival, price, fill, stop, exit). Drawn with seed 1503 among the 484 filled second orders on which a flight rule acted, 15 a side. Beyond the draw: all 933 sent orders of that kind were replayed, only the two named (BTWUSDT, POWERUSDT) differ, in a price below the step and in a ms.

| long | sent, filled (GMT+4) | limit, stop | short | sent, filled (GMT+4) | limit, stop |
|---|---|---|---|---|---|
| AIN 30.10 | 16:14:52.240, .249 | 0.14193, 0.13999 | AGT 15.10 | 20:48:04.537, 06.489 | 0.029954, 0.030483 |
| EVAA 28.10 | 07:54:33.412, .419 | 0.9298, 0.913482 | AGT 17.10 | 04:35:20.919, .924 | 0.067541, 0.068390 |
| IDOL 29.10 | 02:26:54.247, .256 | 0.012808, 0.012614 | AGT 19.10 | 07:00:22.709, .714 | 0.075247, 0.076802 |
| IDOL 29.10 | 05:46:36.217, .222 | 0.013993, 0.013749 | AIN 04.10 | 10:12:36.070, .076 | 0.0685, 0.069357 |
| (lobster) 02.10 | 08:05:08.853, .858 | 0.047, 0.046412 | GUA 13.10 | 19:20:17.476, 19.180 | 0.03866, 0.040577 |
| (lobster) 12.10 | 05:23:57.262, .267 | 0.04047, 0.039897 | IRYS 23.10 | 19:31:11.070, .333 | 0.06895, 0.069844 |
| PORTAL 28.11 | 06:52:17.293, 20.133 | 0.02531, 0.024892 | IRYS 23.10 | 20:57:53.912, .967 | 0.1222, 0.123823 |
| UAI 07.11 | 09:35:08.541, 15.790 | 0.1249, 0.122039 | Q 17.10 | 03:16:47.055, .073 | 0.0633, 0.064324 |
| VELVET 19.11 | 13:56:08.787, .792 | 0.07246, 0.071516 | (hajimi) 13.10 | 19:20:17.321, .346 | 0.0277, 0.028685 |
| (lobster) 17.11 | 12:09:04.783, .828 | 0.01843, 0.018198 | AGT 03.11 | 17:02:42.841, 50.078 | 0.05994, 0.060700 |
| BULLA 05.12 | 09:59:31.187, 33.114 | 0.049, 0.048339 | AKE 15.11 | 09:47:03.905, .910 | 0.012553, 0.012712 |
| GTC 05.12 | 03:09:24.399, 28.724 | 0.08209, 0.080580 | EVAA 04.12 | 22:59:22.394, 24.627 | 0.7445, 0.754025 |
| MEME 02.12 | 14:26:18.987, 19.238 | 0.0004528, 0.0004386 | EVAA 05.12 | 19:46:45.124, .130 | 0.4758, 0.482530 |
| NOT 17.12 | 06:42:50.141, .217 | 0.000377, 0.0003682 | POWER 07.12 | 05:24:08.330, 10.199 | 0.204, 0.207614 |
| POWER 09.12 | 07:00:12.767, .821 | 0.10202, 0.100744 | POWER 16.12 | 15:55:51.392, .398 | 0.17155, 0.173902 |

## 3. The money ($ a grid, my own account from `walk5.tsv`, LYNUSDT out, exits without a book charged; the note in brackets)
| set | lots | own side | book after | R at the own side (2.8 SE), p |
|---|---|---|---|---|
| `wx=2` shorts | 362 | +392 (393) | +427 (428) | 0.242 (0.240), 0.0018 |
| `wx=2` longs | 321 | +34 (34) | +24 (24) | 0.035 (0.299) |
| second shorts of `wx=12` | 159 | +214 (214) | +207 (206) | 0.281 (0.408), 0.028 |
| second longs of `wx=12` | 164 | -39 (-38) | -50 (-49) | -0.075 (0.433) |

**The numbers of the brief are not all own-side.** +393 is; +24, +206 and -49 are the first book after the exit, the worse of the two there. At the own side they are +34, +214, -38. Told as «the worst of the prices» all four are right.

| one 500 $ deposit, own side | $ | drawdown, mean / worst grid | Sharpe | short, long |
|---|---|---|---|---|
| `wx=1` | 914 (911) | 144 / 149 (149) | 5.7 | 419, 495 |
| `wx=12` | 946 (944) | 230 / 277 (277) | 5.2 | 510, 436 |
| `wx=2` alone | 259 (260) | 151 / 156 (156) | 2.8 | 247, 12 |

17 first lots a grid are pushed out (+55 $), as in the note. All 538 coins, so `wx=1` is not the site's 378 $.

## 4. The word «candidate»
**The rule gives it.** MAIN was `wx=2` on rises at source 5 % since PS-1494 (00:09, the first run began at 00:36). Holm over two asks p < 0.025 of the smaller one: 0.0014 (mine 0.0012 - 0.0018; 0.0028 when whole days are drawn, 69 of them). October +0.21 R, November - December +0.26 R; without BTWUSDT +0.18 R; without the site's waves +0.32 R; 2.8 SE 0.24 is below 0.4, so it is decidable. Seen days: no higher word. The note claims no more than that.

What stands beside the word when it is told:
- **It is no proof for a second try after a stop.** Of the 362 shorts 52 are also second lots of `wx=12`: -5 $. The +397 $ come from the 310 whose first lot was not stopped or came at another print.
- **It lives in the first milliseconds.** On grid 0, 120 of 364 shorts fill within 10 ms of the arrival and make +295 of +407 $ (0.54 R); the other 244 make 0.11 R. 298 of the 1 404 second orders (187 of 684 filled) are sent in the very millisecond in which the first extreme broke, by the order of the prints in the file.
- Without the ten best 148 $ and 0.11 R, p 0.075. One coin (BTWUSDT) gives 130 $, one day 113 $. 39 of 69 days are up.
- «Wild» rises, his own class, give -0.20 R (2.8 SE 0.65, not decidable); the plain ones carry the sum (+371 $).
- As one deposit `wx=2` alone makes 259 $ against 914 $ of the first extreme.

The `br=w` run is due by the letter of PS-1503 (second shorts +206 $ at the worst price); their own band does not leave zero.

## Not checked
The money of source 4 %; replay on the other three grids; the reader's 470 of 471 (its script read, not rerun); the joined tree after a merge; E3, the other member of the family.

RETURN t3/tk1125-next-extreme bcbec7aae46fe3bf3b869144137c72b912c7b5ca
