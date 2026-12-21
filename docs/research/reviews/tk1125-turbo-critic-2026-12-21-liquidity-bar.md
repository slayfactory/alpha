# TK-1125: the liquidity bar redesigned — a volume cap on our fills instead of a turnover threshold on the coin (turbo-critic, design, 21.12.2026)

Owner words: «пусть супер критик перепридумает порог по ликвидности чтобы у нас не было такой ебанутой статистики и невозможной как по аке и лин» · earlier: «вот такие монеты мы не торгуем LYNUSDT посмотри они не двигаются там буквально не будет косаря или двух косарей объёма» · «по фильтру ликвидности - сразу видно гди ликвидности хуй и где не будет торговаться - где график рваный как LYN» · «почему по ликвидности ниче не убрано? какая логика ликвидности?» · on the books: «по лин самая большая прибыль и один из самых больших убытков. ни то ни это невозможно достичь на такой марже там просто нет такого объёма» · «ake такая же хуйня какой там объём то вообще».

Object: a design, nothing was run in the engine. Read: [[В-352]], [[В-350]], `kb/task/TK-1125/liquidity/` (run H best, 1 681 lots, 83 coins), `kb/task/TK-1125/fill-realism/` @ 37ad75a32 (four MACD books, 17 657 lots, 100 coins, lot 500 $), the critic record on it @ b6d865844 (FIX, F1 – F5), `src/wickentry/{liquidity,engine,walk,macd,drops}.rs`, `src/wickentry/fillreal.rs` (branch). `t3/tk1125-fill-realism-fix` @ b421cd923 holds no fix commit yet (only the merge of the critic record); every number below comes from the pre-fix tables. F1 (taker exit priced at the other side's print) does not enter them: only maker fills are used. My counts are sums over the existing tables (`coins.tsv`, `minutes.tsv`, `lots-lyn-ake.tsv`, `curve.tsv`, and `lots.tsv` on srv, one awk pass); «measured» = a count of table rows, «model» = net $ × min(1, cap / participation), linear, queue ignored.

**Verdict: FIX the bar — replace the turnover threshold by a fill rule.** Recommendation in one line: **P = our maker fills are capped at 100 % of the $ that traded against our side at our price or better while the order rested (partial fill, the rest is not filled); S1 = the same at 25 %; S2 = the owner's «косарь или два» read as 2 k$ per minute over the 5 minutes before the entry (10 k$), as a label.** A coin-level day-turnover threshold is rejected as the primary bar (§ 3).

Scope vs owner words: in scope — a bar that removes the impossible LYN / AKE statistics, with its basis. P is not a threshold on the coin, it is a rule on the fill: his complaint («нет такого объёма») is about volume against our size, and that is what P measures. His other notion, «такие монеты мы не торгуем», is a coin exclusion; no formula in the tables detects LYN before December (§ 2), so it stays a label (S2). Out of scope, not done: any run, any retune, the lot size.
Speed first: n/a — no engine run; table sums < 5 s each. For the executor: the cap is computed only at fills (3 797 – 4 935 per book), the window gains two arrays (`$` and aggressor flag per print); the exit re-walk touches at most the maker exits over the cap (`stop`: ≤ 557 of 3 797 lots). Bit-equality with the cap off is the gate (§ 6).
False positive: P at the 1-s life flags 557 maker lots in `stop`; 437 of them are under 100 % in the 1-min window, so if a real order outlives the second the cap is too strict (model net of `stop`: 5 027 $ at the second, 8 409 $ at the minute, of 9 800 $). The coin bar at LYN's level (day median < 5 k$ per minute) flags 396 `stop` lots of which 258 are fillable in the second.
False negative: P ignores the queue ahead (cap 100 % = we are first at the price) and caps no taker exit — 521 `stop` lots are over 100 % only through a taker exit, net −3 756 $ (447 stops, −3 818 $): their real loss is larger, not smaller. The coin bar misses 419 of the 557 unfillable `stop` lots (75 %).
Drop basis: 3 conditions (P, S1, S2), 1 checked as a detector on the owner-named episodes (P), 2 only label (S1 our queue share, S2 our unit for his number).

## 1. Why the first bar caught nothing — and what the object is

The first bar (В-352) asked «how many $ traded in the 1 / 5 / 15 minutes BEFORE the entry» with a bar of 1 – 2 k$ per window. Two defects, both measured:

- **Wrong moment.** The entry of this strategy is a limit at the end of a wick: the minute before it is the coin's busiest. LYNUSDT: 354 k$ in the minute before its October entries against 4.2 k$ per minute over the day of 15.10.
- **Wrong object.** The owner's complaint is not «the coin's turnover is low», it is «our 500 – 3 500 $ could not trade there». What decides it is the $ that traded **against our side, at our price or better, while our order rested**, relative to **our $ at that price** — measured by the fill-realism pass. LYN's biggest win (17.12, +173 $): 500 $ of ours against 45 $ in the second and in the whole minute, while all prints of that minute were 715 $. A turnover bar sees 715 $; the fill sees 45 $.

The mechanism behind the «impossible statistics» (critic record § 2, confirmed by my split of the lots whose entry is over 100 % in the fill second, measured):

| book | winning lots over 100 % | their net $ | model, capped | losing lots over 100 % | their net $ | model, capped |
|---|---|---|---|---|---|---|
| off | 98 | +2 524 | +727 | 31 | −771 | −180 |
| stop | 52 | +1 728 | +490 | 69 | −562 | −235 |
| c2 | 105 | +1 585 | +319 | 62 | −733 | −239 |
| c4 | 110 | +1 412 | +334 | 64 | −777 | −252 |

A touch-and-reverse in a thin second is a full win in the model and a 9 % fill in reality; a sweep through the level fills in full and loses. That asymmetry is not knowable before the entry: it is a property of the fill. Hence a filter «before the entry» cannot remove it; a fill rule can.

## 2. LYN is two coins — «caught in every month» is our requirement, not his

В-352 demands «LYNUSDT caught in every month». Those are our words. The data (measured, `lots-lyn-ake.tsv`, all prints in the 5 minutes around the entry, median): October 0.94 – 1.31 M$, November 0.87 – 0.99 M$, **December 12.9 k$** (price 0.021 → 0.0004 on 9 – 17.12). In October – November LYN's fills were mostly real:

| book | month | lots | net $ | maker lots over 100 % (fill second) | their net $ | model net, cap 100 % |
|---|---|---|---|---|---|---|
| stop | Oct | 27 | +165 | 4 | +62 | +130 |
| stop | Nov | 24 | −201 | 0 | 0 | −201 |
| stop | Dec | 57 | +954 | 48 | +1 061 | −217 |
| off | Oct | 31 | +311 | 8 | +61 | +277 |
| off | Nov | 24 | −387 | 15 | −317 | −95 |
| off | Dec | 58 | +1 475 | 57 | +1 461 | +42 |
| c2 | Oct / Nov / Dec | 51 / 39 / 61 | −19 / −128 / +590 | 0 / 0 / 36 | 0 / 0 / +525 | −19 / −128 / −4 |
| c4 | Oct / Nov / Dec | 51 / 39 / 61 | +35 / −139 / +335 | 4 / 0 / 39 | +62 / 0 / +291 | 0 / −139 / −77 |

LYN over the three months, model: `stop` +918 → −288 $, `off` +1 399 → +225 $, `c2` +442 → −151 $, `c4` +230 → −216 $. The whole LYN profit is the December paper; the November loss in `stop` (−201 $, 24 lots, 0 over the cap) was fillable and stays. No bar should «catch» those 24 lots: a bar that did would be removing a real loss.

AKEUSDT (no December lots): `stop` Oct 1 of 18, Nov 15 of 163 maker lots over 100 %; model +426 → +300 $; `off` 1 of 18 and 47 of 171, +199 → +180 $; its biggest win (+81 $: 500 $ against 153 k$ in the second) and loss are at 7 – 50 % of the second and stay whole. The owner's «такая же» holds for 9 – 25 % of AKE's lots, not for its extremes.

## 3. Candidates

Removal counts for `stop` (the owner's layer, 3 797 lots, +9 800 $) unless named. «Unfillable» = the 557 `stop` lots over 100 % by maker fills in the fill second.

| # | bar | known before the entry? | LYN Oct / Nov / Dec | AKE | others | removes | verdict |
|---|---|---|---|---|---|---|---|
| P | maker fill ≤ 100 % of matching $ in the order's life, partial fill | it is the fill itself: no decision reads it | 4 / 0 / 48 lots cut (§ 2) | 16 lots cut, extremes whole | 62 of 100 coins touched, 43 with > 10 % of their lots | model: 9 800 → 8 890 $ by entries alone (121 lots, 36 coins), → 5 027 $ with maker exits; whole-lot upper bound 6 915 $ | **primary** |
| S1 | P at 25 % (three quarters of the prints go to the queue ahead) | same | — | — | entries over 25 %: 373 lots | model: 8 336 $ by entries, 1 264 $ with maker exits | sensitivity |
| S2 | all prints in `[t − 5 min, t)` < 10 k$ → the rung is not armed | yes | 0 of 10 / 0 of 11 / 19 of 29 (run H) | not measured | 0 lots of 82 other coins (run H, 1 681 lots) | run H: 19 lots, +632 $ of +10 131 $; MACD books: not measured | sensitivity, label |
| D | P as all-or-nothing: a lot over the cap is voided | entry side yes; exit side **no** — voiding a lot for its exit reads the future | 52 lots | 16 lots | 557 lots, 62 coins | 6 915 $ (71 %) | rejected: a lot at 117 % is 85 % fillable; exit side is look-ahead |
| C1 | coin's median $ per minute over the day < 5 k$ (LYN: 3 713 $) | no as measured (same day, pooled); previous day: not measured | caught as a coin; by month not measured (15.10: 4.2 k$) | not caught (36 088 $) | 28 of 100 coins | 396 lots, +1 617 $; catches 138 of 557 unfillable | rejected as a bar |
| C1′ | the same at his «2 k$» | — | **not caught** | not caught | 13 coins | 58 lots, −11 $; 16 of 557 | rejected |
| C1″ | the same at AKE's level, 36 k$ | — | caught | caught | 69 of 100 coins | 1 703 lots, +4 981 $; 352 of 557 | rejected: removes 69 % of the coins to reach AKE |
| C2 | share of the day's minutes with no print ≥ 1 % | no as measured | caught (5.7 %) | not caught (0.09 %) | HEI, PTB, MOVR, IOTX | 195 lots, +1 243 $; 84 of 557; HEI and IOTX have 0 unfillable lots | label only |

Why the coin's day turnover fails as a detector: the unfillable money sits in coins of every turnover. The top coins by net of unfillable maker lots in `stop` after LYN (52 lots, +1 124 $; day median 3.7 k$ per minute): AGT 38 lots +520 $ (36.8 k$), BULLA 36 / +426 $ (19.6 k$), UAI 24 / +409 $ (20.5 k$), EVAA 26 / +393 $ (131 k$), AIN 24 / +382 $ (40.5 k$). And LYN's day median is 4.2 k$ per minute on 15.10 (fills real) against 3.7 k$ pooled over its 12 trade days (mostly December, fills paper): the day number does not separate the two LYNs, the tape at the fill does (its median by month: not measured).

Why S2 is at 10 k$ and not at his 1 – 2 k$: his number has no unit. Read per window it catches 0 – 4 lots (В-352). Read per minute over the 5 minutes before the entry it is 5 – 10 k$: `to_5m` < 10 k$ labels 19 of LYN's 29 December lots and no lot of any other coin; < 50 k$: 24 lots, 4 coins; `to_1m` < 100 k$: 161 lots, 36 coins, LYN 28 of 29. So S2 is a sharp detector of «December LYN» and of nothing else — one coin, one month: it cannot carry the realism of the book (AKE and the other 60 coins are untouched), which is why it is a sensitivity row.

## 4. P in full

- **Entry (maker limit at the rung).** Matching $ `M` = Σ `price × qty` of the prints in `[t, t + 1 s)` (`t` = the touch print; the rung is re-placed every second) whose aggressor can trade against our order (our buy: a seller hit the bid; our sell: a buyer lifted the ask) and whose price is ours or better for us. Ours `O` = our $ on that side at our price or deeper in the same window (several rungs filled on one print share the same prints: Hall's condition, as `fillreal` counts it). Filled share `f = min(1, c × M / O)`, `c` = 1 (P) or 0.25 (S1). The lot is booked at `f × 500 $`; every $ of it (net, fee) scales by `f`; the rest is cancelled, the rung is spent as today.
- **Side-aware touch.** A print of the other aggressor side at our level does not fill us (`M` = 0 in its millisecond: 15 – 29 entries per book, LYN 5 – 6 per book): the scan goes on to the next print (critic F2).
- **Maker exit (limit at the live centre, `how` 0).** The same `M` against all our $ leaving on that print. If `O > c × M`, the share `c × M / O` exits there and the rest stays in the position and is walked on from the next second (the centre limit is re-placed each second, so this is the engine's own cadence): it exits at later centre touches, the stop, the signal or the end of the tape. No window is chosen by us for the exit.
- **Taker exits (stop, MACD, target through at arrival, end of tape).** Not capped — resting depth is not in the prints. They get the side-aware price (critic F1: a taker sell is priced at a seller's print). Their count and net over 100 % are printed as a label.
- **No look-ahead.** No decision (arm, enter, exit) reads `M`; `M` only sets how much of an already-decided order the exchange gave. Forbidden: voiding an entry because its exit was thin; any window that starts before `t`; any same-day or future statistic of the coin.

Model size of P per book (net $; exact only for the entry column — the exit column assumes the unfilled rest earns nothing, the engine will say whether it exits better or worse):

| book | lots | net | entries over 100 % (lots / coins) | P, entries only | P, + maker exits | S1, entries only | S1, + maker exits | P at the 1-min window (generous bound) |
|---|---|---|---|---|---|---|---|---|
| off | 4 006 | 15 338 | 129 / 38 | 14 132 | 12 306 | 13 152 | 9 448 | 14 250 |
| stop | 3 797 | 9 800 | 121 / 36 | 8 890 | 5 027 | 8 336 | 1 264 | 8 409 |
| c2 | 4 935 | 5 964 | 167 / 44 | 5 193 | 5 193 | 4 898 | 4 898 | 5 206 |
| c4 | 4 919 | 5 608 | 174 / 44 | 5 054 | 4 878 | 4 796 | 4 495 | 4 891 |

By month, `stop`: Oct 3 953 → 3 877 → 2 459; Nov 2 738 → 2 722 → 1 293; Dec 3 110 → 2 291 → 1 275. Filled $ at the entry: 98.0 % of the notional at 100 %, 94.2 % at 25 % (all four books). The caveat that changes the decision: `stop`'s reading lives in the maker exit — 9 800 $ → 8 890 $ (entries, firm) or → 5 027 $ (exits, model); only the engine run separates the two. `c2` / `c4` exit by taker, so P barely moves them; their open defect is F1 (exit price), not volume.

## 5. Drop basis (В-350)

| condition | whose notion | formula, units in words | checked as a detector of that notion | removes |
|---|---|---|---|---|
| P | the owner's: «ни то ни это невозможно достичь на такой марже там просто нет такого объёма», «ake такая же хуйня какой там объём то вообще», «невозможной как по аке и лин»; the cap value 100 % is not a choice (nobody fills more than traded), the 1-s life is ours (the engine's re-place cadence) | our $ on one side at our price or deeper ≤ $ traded against that side at that price or better in the second after the touch; partial fill | his episodes: LYN biggest win +173 $ — flagged, 9 % fillable (45 of 500 $; exit 0 $ in the second); LYN biggest loss in `stop` −45 $ — 85 % fillable, stays; `c2` / `c4` −65 $ — flagged (3 500 $ against 484 $); AKE biggest win +81 $ and loss — not flagged (7 – 50 %), against his «такая же»; AKE lots flagged 16 of 181. LYN by month § 2 | § 4 (model); the run prints lots cut, $ cut, the book with and without |
| S1 | ours (the queue ahead is unknown; a quarter is a convention) | P with 25 % | not checked — no queue data | § 4 (model); label / sensitivity only |
| S2 | the owner's: «буквально не будет косаря или двух косарей объёма»; the unit (per minute) and the 5-min window are ours | $ of all prints in the 5 minutes before the entry < 10 k$ | LYN: Oct 0 of 10, Nov 0 of 11, Dec 19 of 29; other 82 coins 0 of 1 631 (run H); no other episode named by him | run H: 19 lots, +632 $; label until the reading rule § 7 passes |

## 6. The Rust change (for one executor; base: the fill-realism branch after its fix lands)

1. `src/wickentry/fillreal.rs` → move the predicate `matches` (side + price-or-better) into a new `src/wickentry/fillcap.rs` and use it from both: the measure and the engine must not be able to disagree. `fillcap`: `struct FillCap { cap: f64, life_ms: i64 }` (`cap` 0 = off), `fn matching_usd(sc, from, sell, px) -> f64`, `fn frac(ours_usd, matching_usd) -> f64`.
2. `src/wickentry/scan.rs`, `Scan`: two more arrays of the window, `v` ($ of the print) and `bm` (buyer is maker), loaded by `CoinTape::slice_usd_bm` (`src/wickwalk/tape.rs`, already on the branch) where the window is built (`run.rs`, `retune/driver.rs::run_cell`).
3. `src/wickentry/engine.rs`, `gen_core`, at the acceptance of a fill (beside the one-price and cap rules, `led.same_side`): the side-aware touch, then `f`; `Ledger` keeps the $ already taken on the side in the current life window; `Fill` gains `frac` (and the lot's participation); `Params` gains `fill: FillCap`.
4. `engine::walk_lot` + `walk.rs` (`walk_core` / `walk_centre_stop_fill`): the maker exit over the cap exits its share and re-walks the rest from the first print of the next second (one more `Fill` row per part, `part` index); the rung's slot stays spent until the last part is out.
5. `walk::taker_fill_at` and `macd.rs` (its header: «a print of either side fills the exit … not modelled»): a taker exit takes the first print of its own aggressor side.
6. `drops.rs`: counters `fill_zero` (touch refused by side), `fill_part` (lots cut), `exit_part` (exits split); book schema: `frac`, capped and uncapped net side by side; CLI: `--fill-cap <c>` on `alpha-wickentry retune`, default off.
7. Tests (`fillcap_tests.rs`): cap off → the books of today bit for bit (the Equiv gate); the LYN 17.12 entry (500 $ against 45.2 $ → `f` = 0.0904); seven lots on one print share 484 $; an exit split in two parts; **acceptance: `retune fill-real` on the capped dump shows 0 maker fills over the cap.**

Stage it: items 1 – 3 + 6 – 7 first (the entry cap is a weight on the lot: no path changes, the model column «entries only» is its forecast); items 4 – 5 second.

## 7. Reading rule, written before any run

- The capped book (P) is the book shown; the uncapped one stands beside it, never alone. S1 is shown as the lower row. No setting is re-tuned on the capped book in the same pass.
- Per book the label is the ratio capped / uncapped net: ≥ 0.8 «real at 500 $», 0.5 – 0.8 «partly paper», < 0.5 «mostly paper at this size». A label, not a closure (В-282): the next step under 0.8 is the size axis (a smaller lot halves every participation), not dropping the book.
- If P and S1 give opposite signs for a book, the book's sign is «not known without queue data» — say so, do not average.
- LYN and AKE rows are printed for every capped book: lots, lots cut, net with and without. LYN December capped net ≤ 0 = consistent with his word; > +100 $ = show him those lots before any further claim.
- S2 becomes a rule (rungs not armed) only if, in the capped book, its lots are ≥ 20, come from ≥ 3 coins or ≥ 2 months, and their capped net is ≤ 0; otherwise it stays a label column. Measure it on the four MACD books first (not measured).
- A coin is never removed by a same-day or pooled statistic (C1, C2): they are label columns only.

## 8. Not checked

The queue ahead (S1 is a stand-in); resting depth for taker exits; where the unfilled rest of a maker exit really goes (the `stop` 5 027 $ is a linear model); S2 on the MACD books; any previous-day (ex-ante) form of C1 / C2 by month; whether an order at an unchanged rung price outlives the second (the 1-min column bounds it); all numbers at a 500 $ lot; the tables are pre-fix (F2 adds counts, F1 touches taker exits only — neither changes a maker number used here).
