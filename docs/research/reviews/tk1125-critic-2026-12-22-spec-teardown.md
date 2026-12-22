# TK-1125 wick strategy — critic: teardown of the spec in force (22.12.2026)

Object: what is in force today — the four live books (cells 0 / 1001 / 26 / 52, host H-J = run J `edge:36`, no LYN), the run E – M bars, the stop and MACD protocols (PS-1441, PS-1442, the offstop amendments on `t3/tk1125-offstop-lyn-run`), В-331 – В-356. `retune/SPEC.md` alone is not the spec: it has 0 mentions of MACD, LYN, slippage or funding.

Owner words: «развалить спеку потому что в ней наблюдался самосаботаж и глупые синтетические решения. Также странные приколы типа 2% стоп или 5% стоп - попытка хакнуть систему через очко» · «пока не надо делать форвард на другие месяцы. я еще почти не видел сделки мне надо провалидировать вообще то что у нас есть».

**Verdict: FIX.** **54 rules in force: 31 ours without a basis (N), 15 titrated on money only (T), 5 his word (H), 3 measured (M).** The three worst: (1) the «target» exit books 827 losses, −21 272 $, with no limit on the loss (R34, R12); (2) MACD books C2 / C4 run on re-entry he did not allow (28 % of lots, 29 – 31 % of net), on rule T he replaced, and at zero slip (R10, R42, R31); (3) the wide stop: the only «supports» of the combos grid went to X 5 %, whose worst position is 152 % of the 5× margin (R48, § 2).

Scope vs owner words: he asked to tear the spec down and to validate what exists; this is a read plus a one-page draft (`kb/task/TK-1125/spec-v5-draft.md`), no engine run, no new grid, no Feb – Jul data.
Speed first: counts on stored tables only, seconds per script; no run engine used.
False positive: the no-stop book has 47.5 % of its net in the best month, 21.8 % in the last quarter of lots, 5.8 % in the top-10 lots, 54.5 % in the top-5 coins; book 1001 has 42.6 / 23.0 / 8.9 / 45.3 %, C2 39.1 / 23.3 / 11.0 / 57.4 %, C4 50.3 / 20.8 / 11.7 / 63.5 %.
False negative: book 1001 keeps 64 % of the no-stop net (8 882 of 13 939 $) with 1 position worse than −10 % of its notional against 46, and drawdown 5.6 against 37.2 %; C2 keeps 40 % with drawdown 7.0 %.
Drop basis: 26 conditions, 2 checked as detectors, 8 only label (the other 16 remove trades or cells unchecked: R1 R4 R7 R8 R9 R16 R18 R19 R20 R21 R23 R24 R25 R26 R43 R44; R20 and R21 are his own words).

Counts: phase 0, Oct 1 – Dec 18 2026, the dump behind the live site (zero taker cost), unless another source is named. Everything is in-sample: the three months are also the tuning months, after at least 48 595 trials.

## 1. Every rule in force

Whose: **his** = a quote · **his, changed** = his notion, our reading or number · **ours**.
Basis: **H** his word · **M** measured as the thing it names, or a venue fact · **T** titrated on money on these three months only, never checked as a detector of its notion · **N** no basis found in the sources, or contrary to his word.

| # | rule · value | whose | basis | how it bends the result | do |
|---|---|---|---|---|---|
| R1 | approach share gate 0.275 (E3, B0) | his, changed: «резкого долёта» read as a volume-share ratio | T | unknown: never checked on episodes he calls a sharp approach | label until checked on his episodes |
| R2 | burst window 120 s (E1) | ours | T | unknown; interior after run J (90 – 360) | keep |
| R3 | share pair 20 / 120 s (E4) | ours | T | unknown; the top of the 3 pairs the spec had | keep, name the edge |
| R4 | floor 2.5 % of price (E2) | ours | T | unknown; interior; decides whether a cell keeps its money | keep |
| R5 | ladder scale 0.25 (E6) | ours | T | flatters the return: S 13 → 29 → 42 at 0.75 → 0.5 → 0.25 while peak open grows ×1.60 and net per 1 000 $ of mean open falls 122 090 → 72 700 | keep; print return per peak open beside it |
| R6 | 10 rungs a side (E7) | ours | T | unknown | keep |
| R7 | 2 inner rungs dropped (E8) | ours | T | unknown; overlaps R4 | keep |
| R8 | 1-s range gate 1.75 σ (E13) | ours | T | unknown; interior | keep |
| R9 | cap of 10 same-side lots (E14) | ours, against «лимиток может быть сколько угодно много» | N | small: reached on 3 coin-sides | a margin limit once the deposit is named |
| R10 | **re-entry ON** (E16): the rung re-arms after a centre or signal exit | ours, against В-336 «повторный вход - запрещен пока не придумана такая гипотеза обоснованная» | N | flatters MACD: C2 1 354 of 4 784 lots, +1 724 $ = 31 % of net; C4 1 338 lots, 29 %; book 1001 258 lots, 10 %; no-stop 462 lots, +34 $ | off by default; on = a separate column |
| R11 | filter gain 0.035 (K1) | his Kalman, our number | T | unknown; interior | keep |
| R12 | exit-centre factor 0.125 (K2), exit memory ≈ 229 s | ours | T | flatters: a slow centre drifts to the price and the loss is booked as a «target» (§ 3) | keep the level, split the exit label |
| R13 | clip 2 σ (K3) | ours | T | unknown; interior 1.5 – 2.5 | keep |
| R14 | σ window 1 800 s (K4) | ours | T | flat or interior | keep |
| R15 | σ floor 0.04 % (K5) | ours | T | flat | keep |
| R16 | netting of opposite lots (`np=1`) | ours | N | small: 184 lots, −534 $ | keep, ask (one-way or hedge account) |
| R17 | one order per price | his, В-335 | H | none seen | keep |
| R18 | top 25 coins by volatility | his, changed: «топ 20 монет по волатильности за которыми следим, и выбирать из них которые торгуются» | N | not counted: 25 against his 20 | 20, or ask |
| R19 | volatility = NATR over 3 h, re-ranked hourly | ours | N | not counted; no titration found | question |
| R20 | 24-h volume floor 1 M$ | his: «объём вообще любой мне кажется от ляма» | H | not counted | keep |
| R21 | LYN excluded | his, В-356: «лин не может быть в выборке. это неторгуемо» | H | removes money nobody could trade | keep |
| R22 | one configuration for all 99 coins | ours, against В-334 «страта должна развиваться на каждой монете … индивидуально» | N | unknown sign; 19 of 99 coins lose in the no-stop book, 32 in 1001 | shared start, then per coin; the earlier per-coin fit read «blind», not negative |
| R23 | what a wick is: ≥ 2 %, ≥ 5 typical ranges, ≥ 60 % of the range, ≥ 2 × body, NATR rank ≥ 90 % | ours; one of 48 definitions, chosen by event counts | N | unknown: it decides which hours exist at all | check on wicks he marks |
| R24 | ≥ 5 earlier known wicks on the coin | ours | N | hurts: 672 of 6 565 fills lie under 5 wicks, positive on 50 of 77 coin-class pairs | label |
| R25 | a wick is known 20 min later, a window lasts ≤ 2 h | ours | N | unknown; causal | question |
| R26 | 2 h warm-up | ours | N | unknown; technical | keep |
| R27 | 500 $ per rung | ours; his «$500 «полная» (вся лестница)» was said of another strategy | N | a scale, but it sets peak open and so R44 | question |
| R28 | **D0 = 10 000 $** | ours | N | circular: the peak open of our own 8 control parts (9 000 $) rounded up, then used as the deposit; every «% of deposit» and R44 rest on it | question; until then print $ and % of peak open |
| R29 | latency 4 ms | his | H | none seen | keep |
| R30 | fees 1.4 / 3.5 bps | venue schedule | M | none seen | keep |
| R31 | **taker exits cost only the fee in the live books** | ours | N | flatters: with 100 ms + 2 ticks (c1) 1001 goes 85.5 → 70.2 %, C2 55.9 → 47.4 %, C4 55.9 → 47.7 %, no-stop 122.8 → 122.6 % | c1 as the main row |
| R32 | funding not charged | ours | N | flatters or hurts, small: 93 of 3 893 lots cross an 8-h stamp; money not computed | charge it |
| R33 | fill cap 100 % of the traded second | ours | M | removes what was not on the tape; 93 – 97 % of net stays | keep |
| R34 | the «target» may fill below entry | his centre, our permission: «написано "лимит на цели" … а почему достижение тейков ниже входа любого?» | N | flatters by its label: 827 of 3 460 target exits are losses, −21 272 $ | split the label, bound the loss |
| R35 | no stop in cell 0 | ours: «что стопа нет это прикол конечно» | N | flatters: 46 positions worse than −10 % of notional, 1 worse than −50 % | reference only |
| R36 | stop level 0.1 % (cell 1001) | his: «0.1 - 0.3 - 0.5 - 0.7 - 1%» | H | cuts the tail (§ 2) | keep |
| R37 | stop anchor = the worst price in the seconds after the last fill | ours; his is «стоп за импульсный хай от которого лимитки» | N | the name flatters: «0.1 %» loses a median 1.04 % from entry | show the loss from entry; ask which extreme |
| R38 | no stop for 10 s after each fill | his grace; the number measured: 95 % of first adverse bursts end within 7.8 – 8.2 s | M | none seen | keep |
| R39 | the tape ends 600 s after the window, open lots are booked at the last print | ours: «нужно четкое обоснование для таймаута. он не может просто так быть» | N | 142 lots, −3 503 $ in the no-stop book; 21 lots, −91 $ in 1001 | run the tape on until the exit |
| R40 | MACD bar 0.25 s | ours; he asked «Может попробуем макди 0.1с сделать?» | T | hurts: 0.1 s at his periods has the lower drawdown in 8 of 8 rows | 0.1 s |
| R41 | MACD periods 6 / 52 / 21 and 6 / 39 / 21 | ours, against «с дефолтной настройкой 2 39 15» | T | flatters: picked in-sample at the lattice edge | his default is the row, ours beside it |
| R42 | **MACD rule T in the live C2 / C4** | ours, replaced by В-354 «выход должжен был быть как только тренд зеленых прервется» | N | flatters: at c1 rule P returns 26.2 / 26.9 % against 47.4 / 47.7 % (P on periods chosen for T) | rule P |
| R43 | (a) net ≥ 0 in every month **and every clock phase** | month his, phase ours | N | hurts: rejects 1 760 of 2 991 in run K (month and phase not separated) | month rejects, phase labels |
| R44 | **(e) peak open ≤ D0** | ours, credited to him as «без плеча»; that phrase is about other strategies, and he also said «плечи 2-5» | N | hurts: rejects 22 of 33 (J), 297 of 2 991 (K), 178 of 491 (L); 94 of 240 stay in M | label until the deposit is named |
| R45 | score S = worst month's % of D0 − ½ phase band | ours | N | unknown sign: picks on November alone (94 of 94 run-M candidates), no drawdown term, against «в процентах, просадке и перехаях речь тут» | return, drawdown, new highs side by side |
| R46 | the phase band as the noise bar | ours | N | flatters: it sees 250-ms jitter (2.45 points), lattice neighbours move 13 – 20 | neighbour spread |
| R47 | B1 calmar band for «better» | ours | N | hurts: 0 of 91 MACD books could be called better; the band is 9 – 10 calmar units wide | print the numbers |
| R48 | B5: liquidations «not more than the no-stop book» | ours | N | flatters wide stops: the reference is the book with the open tail | compare with zero |
| R49 | trial correction «≥ 8 of 15» (family-wise) | ours | N | flatters: corrects one stop family, not the 48 595+ trials nor the 8 lots of K / L | state the trial count, no bar |
| R50 | (b) ≥ 100 positions per 30 days | ours | N | a label since run E; before it failed 6 755 rows and decided «0 carried» | drop |
| R51 | (c) net ≥ 0 without the best 3 coins | ours | N | label; all four books stay positive even without the best 5 | keep as a label |
| R52 | (d) tape-end net ≤ 10 % of net | ours | N | the live no-stop book **fails** it (25 %); moved from reject to label in L-1045 | falls away with R39 |
| R53 | (h) return per open $ ≥ 0.9 × control | ours | N | the live host **fails** it; label | print the ratio |
| R54 | coin-ban P (2 000 $ a minute) | ours | N | label; as a filter it keeps 55 – 60 % of net | label |

Off or inert, not counted: depth gate (E5), known-wick arming (E11 k = 0, E12), trend filter, loss pauses, size cuts, per-coin fit.

**Sound, named on purpose:** R4, R8, R11, R13, R17, R20, R21, R29, R30, R33, R36, R38; bars and levels are causal; the MACD exit drops no lot; a tie goes against the MACD.

## 2. Stops ever run

| stop | per cent **of what** | who chose it | real risk or metric |
|---|---|---|---|
| 2 % of capital, `stk-stopcap2` | of the coin's peak open positions × 500 $ over **the same month** (hindsight): 500 / 2 000 / 5 000 $ (min / median / max), so for one lot a **2 / 8 / 20 % price move** | critic, run r5 | mostly metric: money kept at 0.5 / 1 / 2 / 3 / 5 / 8 % is 52 / 42 / **87** / 73 / 71 / 89 %, so 2 % is an isolated peak on one month; the ladder refills after the stop (25 fills); own label «not different» |
| 1 / 2 / 4 / 8 % of price, `stk-stoppx` | beyond the stack's average entry | ours; he on it: «4% зачем стоп тестировал» | neither: money 29 / 40 / 84 / 73 %, 0 of 8 cells below the money-matched null |
| `rgk` 0.25 / 0.5 | of the deepest rung's distance from the centre, beyond that rung | ours | metric: drawdown 20.1 → 17.8 / 17.6 %, while the ten worst episodes got **worse** (43.0 → 47.8 / 50.8 points; worst AGT trade −4.8 → −16.2 / −21.1 %) |
| `ihs` 0.1 / 0.2 %, no grace (run K) | beyond the impulse extreme: his stop | level his, gate ours | **not tested**: our gate «a rung at or beyond its own stop is not placed» left 1.0 and 14.8 of 4 057.5 lots per phase; 0 of 997 + 997 cells eligible |
| `ihs` 0.1 – 1 % + 10 s | beyond the worst price inside the grace window | level and grace his, anchor ours | **real**: positions worse than −10 % go 46 → 1, isolated 10× liquidations 187 → 6. The name misleads: loss from entry median 1.04, p90 3.47, max 13.68 %; **0 of 1 944 at ≤ 0.1 %**, 947 at ≤ 1 % |
| 5 % (+ 2 / 7.5 / 10 %) + 10 – 60 s | same anchor | turbo-critic and critic; he: «5% это не стоп это взлом систему с высокой вероятностью схватить ликвидацию или потерять очень много от депа» (В-353) | **metric**, see below |
| isolated liquidation 2× / 5× | 1 / L − 1 % of open notional | model line | label only: the liquidated positions (5 at 2×, 52 at 5×) **stay** in the no-stop return |

**Where a wide stop hides its loss from a bar.** The only «supports» of the 2 016-row combos grid went to X 5 %, 60 s, host H-H (calmar 9.20). That row has a median stopped loss of 7.08 %, a maximum of 33.3 %, a worst position of 152 % of the 5× margin and 5 isolated-5× liquidations. It passes because calmar sees the drawdown of a 10 000 $ book where one lot is 5 %, and R48 compares liquidations with a book that has no stop. No bar contains the loss of one position. The registered rule was followed; the rule lacks the axis he judges by.

**Fills.** 448 of 1 944 stop exits exceed the whole second's volume (−3 688 $, booked at the trigger print); none exceeds the minute's. 1 bp on book 1001's taker exits costs 107 $; break-even is 83 bps. The stop survives the cost rows c1 / c2 / c3 (70.2 / 73.7 / 64.4 %); the live page still shows the zero-cost 85.5.

## 3. Takes, time limits, tape end, MACD

- **Take.** «Limit on target» is a limit at a drifting centre with ≈ 229 s of memory. 24 % of its fills (827 of 3 460) are losses: median 2.62, p90 11.8, max 68.4 %. By size: < 1 % 204 lots, −474 $; 1 – 5 % 365, −4 761 $; 5 – 10 % 154, −5 600 $; > 10 % **104, −10 436 $**. The centre is his; the defect is calling these «target» and leaving the loss unbounded.
- **Time.** No limit is declared, but holding time splits the no-stop book: ≤ 600 s 2 229 lots, +31 403 $; > 600 s 1 664 lots, −17 464 $. This is hindsight (a loser waits longer for a slow centre), **not** a case for a time-out. It supports his «скорее всего без реакций на возврат это будет чудовищно плохо».
- **Tape end.** 142 lots, −3 503 $: 3.6 % of lots, 25 % of net; 111 end below entry; median hold 995 s. Attack on the obvious claim: with the tape kept 3 600 and 21 600 s, run H's best book (64 such lots) moved only −28 / −85 $. So it is a hidden exit rule, not shown to be a hidden tail. I found no such check on the live host.
- **MACD exits.** C2: 4 776 exits, 1 899 below entry (−14 166 $), median hold 11.9 s. C4: 4 353 exits, 1 748 below entry (−13 089 $). Slippage charged on the live page: 0. 1 bp = 239 / 227 $, break-even **23.1 / 23.6 bps**, against 83 for book 1001. 2 583 of C2's 2 711 oversize exits are priced at the other side's print. At c3 (100 ms, 5 ticks) C2 falls 55.9 → 34.4 %; rule P gives 13.3 %.
- **The stop above MACD is mostly idle:** 165 of 216 (H-J) and 180 of 216 (H-H) rows equal the no-stop twin byte for byte; at a grace ≥ 30 s 0 of 288 rows contain a stop exit. «MACD + stop» with a wide stop is MACD alone.

## 4. Earlier findings: what is still open

- **The 14 «same defect» rows.** Closed by runs F / H / I / J: E1, E11, E12, K2, K3, K4, K5. Open: E3 (no detector check), X1 (exit below entry), X5 (his exit list: one slice, an old base, our 90 % money bar), S3, C3 (same 90 % bar, against «а нужно чтобы он не денег добавил а идиотизма сократил»), C4 (blind), C5 (proxies).
- **F1 – F9.** F1, F2 fixed. F3 printed; what «перехаи» means is a question. F4 partly: a 5-s grace was run, 1 – 4 s not. F5 open: a stop anchored at the fill has 0 rows. F6 open: 344 of 352 cells never read on drawdown. F7 open: the ladder was not retuned under MACD. F8 answered by В-354, **not applied to the live books**. F9 has its cost rows, **not applied to the live books**.
- **F10 – F15.** F10, F13 as F9. F11 open (deposit). F12 counted. F14 open, now sized: 28 % of C2 / C4 lots. F15 stated.

## 5. Attack on my own claims

1. «Self-sabotage» is half the story: of the no-basis rules with a readable sign, more **flatter** the book (R10, R31, R34, R35, R42, R46, R48, R49) than hurt it (R24, R43, R44, R47). The larger defect is a book that looks better than it is.
2. R10 is a subtraction, not a run: without re-entry other fills may appear. In the no-stop book it is worth 34 $.
3. Costs do not change the order no-stop > 1001 > MACD on c1, c2 or c3.
4. The 0.1 % / 10 s stop is not a trick: its tail cut is real, and it costs 36 % of the net.
5. Earlier finding F5 is partly wrong: «X beyond an impulse extreme» **is** his reading. Ours is only which extreme.
6. R44: the rejected books hold more open money. Without a named deposit nobody can say whether the bar is too tight or right.
7. T is not «bad»: several of those values are interior optima. It says money on three months, no more.
8. The wide-stop «hack» was a gap in the bar. I found no evidence about intent, and claim none.

## 6. FIX list

1. `src/wickentry/engine.rs:1524` and `:1557` (field `reentry`), set by the live cell string → 0 in the default books, 1 as a separate column.
2. Live books 1001 / 26 / 52 → cost row c1 as the main number; C2 / C4 on rule P, 0.1-s bar, his 2 / 39 / 15 with our periods beside.
3. Site label of exit `how` = 0 → «centre, profit» / «centre, loss», with the loss in % of entry.
4. `kb/task/TK-1125/retune/SPEC.md:300` → (e), (b), (h) and the phase half of (a) are labels; `:301` S → return, drawdown, new highs.
5. The combos label rule → add the loss of one position (median, max, % of margin); compare liquidations with zero.
6. `src/wickentry/run.rs:35` → the tape runs until the lot exits; no exit by tape end.
7. `kb/task/TK-1125/retune/SPEC.md:12` → D0 is our number. Question to the owner (our wording): «Какой депозит и какое плечо на эту стратегию?»

## Development

- **What works:** the entry and the return to the centre. Lots closed within 600 s earn 31 403 $; the weakness is the slow remainder. The lever is a loss exit by signal, not a wider stop.
- **Closest to his words and not yet tried:** the impulse-extreme stop without our placement gate (placed, filled, stopped); the stop anchored at the fill; rule P on its own periods at 0.1 s (0 stage-B cells today, so its weakness is unread).
- **Outsiders:** host H-H (`edge:32`) is steadier than the live host and off the page: S on its own open money 58.0 against 52.3, marked October drawdown 27.6 against 55.1 % of D0 in the worst phase (run J tables, before LYN was removed). The 32 coins that lose in 1001 are the first material for per-coin work (R22).
- **First step, no run:** he looks at trades. Show the 104 «target» exits worse than −10 %, the 142 tape-end lots and the 20 largest stop losses.

## Not checked

Tick size in bps per coin; funding in $; the fills of a no-re-entry run; the longer tape on the live host; the sharp-approach and wick definitions on his own episodes; 25 against 20 coins. «No basis found» means none in the sources the brief names.
