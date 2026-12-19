# TK-1125 exit and coin audit (В-345): why a «лимит на цели» exit lands below the entry — counts over the stored one-position walks

Status: **descriptive, measured; no rule chosen, no engine run, no walk.** Revision 2 (19.12.2026) applies the critic's record `docs/research/reviews/tk1125-critic-2026-12-19-exit-coin-audit.md` (F1 – F6): relabels, the money gradient of Dk, the one-fill losers, and two cheap counts on the stored positions (§ 2a-bis: the T1 return count, the T2 / T3 lots removed). The numbers of items (a) – (d) did not change. The rules (bands, the coin-character rule) were committed before the run: `RULES-fixed-before-run.md`. The test spec built on these counts: `SPEC.md`. Decision card: `kb/decision/В-345.md`.

Owner words (verbatim): «написано "лимит на цели", то есть вышли по целям, дошли до тейков. а почему достижение тейков ниже входа любого? а тейк тут достижение калмана чтоли?» · «видишь в сделке конкретный провал. и не за час два, а за пару минут!» · «также отрыв от калмана значительный. ужно проверять» · «+характер монеты надо смотреть. на истории же видно что монета даёт не шпили а палки с выносом стопов без резкого возврата» · «вот тебе тейки на тесты».

## 1. The cause in the code (item 1)

**Yes: the «target» is the Kalman centre of the base, not a take from the entry.** The one exit order of a position sits at `tick_round(grid_at(w.gcx, (tk − lat − w.w0) div 1000))` and fills when a print goes through it by more than half a tick: `src/wickwalk/position.rs:284-287` (the exit, `g.exv = e` at `:290`, how 0 = «лимит на цели»). `w.gcx` of the `ctrl-live-onepos` cell (`tau` 0) is `w.c`, the 1-s centre of `grid_filter` (`src/wickwalk/kernel.rs:101-153`): `c += KG · clip(y − c, ±CL·σ)` with `KG` = 0.05 (`kernel.rs:32`, memory 20 s) and `CL` = 4 (`:33`, from second `SMIN` = 300, `:35`). **No take is computed from the entry: «no take from the average entry, an add does not move the take» (`position.rs:4`).** So when the price falls and stays down, the centre follows it down (the clip only slows it: at most 0.2 σ a second), and the first print that crosses the falling centre fills the order at the centre — under every entry.

The example: BULLAUSDT long, 3 fills 0.03914 / 0.03900 / 0.03886 (average 0.038999665), episode 758 of month A (`positions-A.tsv`): the centre at the first fill 0.039963 (the first fill sat 210 bps under it); the price fell to 0.03805 (−2.78 % from the first fill) 178 s after the first fill; the centre at the exit second 0.0386785, tick-rounded up to **0.038679 = the average exit 0.038679**; hold 199.98 s; −12.753 $. The centre fell 329 bps of the average entry in 200 s.

## 2. Counts (items a – d; per month, parts with counts, `$` = net after fees; all tables in `summary.md`, the long form in `bands.csv`, per coin in `by-coin.csv`, per position in `positions-A|B.tsv`)

Reconciliation (the run stops otherwise): month A 759 positions / 1 359 fills, month B 633 / 1 108; the first fill of every position is the episode's `t_open`; every fill found a cache window; Σ position `$` = **2 531.79 $ (A)** and **1 602.55 $ (B)**, equal to the stored layers `wk-pa` / `wk-pb` (card § «Trades tab from the engine's positions»). Every position of both months closes «на цели» (every fill `how` 0; 0 taker, 0 end of tape, 0 reduced by an opposite fill).

**(a) positions closed «на цели» below their average entry.**

| month | positions | exit below the average entry | above it but under the 2.8 bps of fees | clear of fees |
|---|---|---|---|---|
| A 14.10 – 13.11 | 759, 2 531.79 $ | **195, −3 738.10 $** | 3, −0.82 $ | 561, +6 270.71 $ |
| B 14.09 – 13.10 | 633, 1 602.55 $ | **179, −2 812.44 $** | 11, −0.91 $ | 443, +4 415.90 $ |

By coin (full list `by-coin.csv`): 38 coins in A and 40 in B have such a position; the five worst coins carry −2 413.53 $ of A's −3 738.10 $ (QUSDT 18 positions −788.15, IDOLUSDT 43 −523.16, LYNUSDT 7 −382.86, UAIUSDT 4 −371.84, PTBUSDT 6 −347.52) and −2 020.64 $ of B's −2 812.44 $ (AKEUSDT 20 −659.52, QUSDT 12 −524.83, SAGAUSDT 24 −346.45, AINUSDT 6 −336.60, LUMIAUSDT 6 −153.24).

**The mechanism, counted — an IDENTITY, not a finding (added after the first run, not in the rules file): seconds from the first fill until the live centre sits under the average entry (a long; over it for a short).** The exit fills AT the centre, so an exit under the entry means the centre was under it: All 195 (A) and all 179 (B) below-entry positions crossed before the exit; **none of the 561 + 443 clear positions did** (of the fee-sized ones 2 of 3 in A and 2 of 11 in B crossed). Crossing within 60 s: A 62 of 195, B 100 of 179; within 120 s: A 141, B 149; at 300 s or later: A 3, B 3. The hold of the below-entry positions: A 22 in < 60 s, 72 in 60 – 120 s, 89 in 120 – 300 s, 12 in 300 – 900 s; B 40 / 72 / 58 / 9 (the owner's «за пару минут»: 94 of 195 (A) and 112 of 179 (B) were closed within 120 s of the first fill; the hold bands with a net loss are 120 – 900 s, A −1 466 / −1 403 $, B −1 243 / −769 $).

**(b) the fall from the first fill** (worst adverse move from the first fill's price within the first m minutes, capped at the exit; share = positions closed below entry in the band):

| band | A, first 1 min | A, 5 min | B, first 1 min | B, 5 min |
|---|---|---|---|---|
| < 0.25 % | 8 of 161 (5 %), −16 $ | 1 of 152, −0.3 $ | 7 of 159, −18 $ | 5 of 156, −1.7 $ |
| 0.25 – 0.5 % | 17 of 115, −57 $ | 12 of 108, −9 $ | 25 of 98, −38 $ | 19 of 93, −20 $ |
| 0.5 – 1 % | 32 of 146, −99 $ | 26 of 139, −40 $ | 37 of 136, −120 $ | 34 of 131, −73 $ |
| 1 – 2 % | 44 of 148, −356 $ | 47 of 149, −206 $ | 42 of 111, −396 $ | 39 of 109, −209 $ |
| 2 – 4 % | 44 of 108, −648 $ | 43 of 110, −431 $ | 29 of 67, −642 $ | 29 of 67, −362 $ |
| **≥ 4 %** | **50 of 81 (62 %), −2 563 $** | **66 of 101 (65 %), −3 052 $** | **39 of 62 (63 %), −1 599 $** | **53 of 77 (69 %), −2 148 $** |

The ≥ 4 % band is the only fall band whose positions net lose money (all positions: A −1 539 / −1 939 $, B −950 / −1 494 $ for 1 / 5 min); the 2-min tables are in `summary.md` (≥ 4 %: A 59 of 94, −2 845 $; B 50 of 74, −2 105 $).

**One-fill losers (critic § 1.3):** about half of the below-entry positions have ONE fill — A 94 positions −667 $ (−666.57), B 95 −530 $ (−530.11); the ≥ 2-fill losers carry A −3 072 $ (101 positions), B −2 282 $ (84). A guard on adds (T2, T3) cannot touch them.

**(c) the distance from the Kalman centre.** At the first fill (the live centre at the exit rule's reading second; the stored decision-second `centre` is the same number: 0 of 759 and 0 of 633 positions differ), share closed below entry by band: A < 100 bps 52 of 181 (29 %), 100 – 200 54 of 227 (24 %), 200 – 400 50 of 213 (23 %), 400 – 800 30 of 110 (27 %), ≥ 800 9 of 28 (32 %); B 81 of 251 (32 %), 39 of 156 (25 %), 42 of 153 (27 %), 12 of 57 (21 %), 5 of 16 (31 %): **the SHARE has no gradient (21 – 32 % in every band; binomial SE ≈ 3 pp at n ≈ 150 – 250 and 9 – 11 pp at n = 28 / 16: «none larger than about 10 pp between the end bands»); the MONEY has one:** net `$` per position rises with Dk, A 0.66 / 1.33 / 4.60 / 7.47 / 11.06 $ and B −0.11 / 2.22 / 3.32 / 12.41 / 4.30 $ (< 100 … ≥ 800 bps), while the loss per below-entry position deepens 4 – 10 × (A −7.18 → −31.15 $, B −6.06 → −61.39 $; `summary.md` has the columns). Dk works as a size / volatility scale, not as a marker of the losers. **Dk is the rung depth from the fill-second centre** (the stored decision-second centre is the same number). The centre travel after the first fill (centre at the first fill − average exit, bps) is an **outcome measure, not a predictor** (it contains the exit price; no test uses it): A 0 – 100 26 of 330 (8 %), 100 – 200 36 of 168 (21 %), 200 – 400 58 of 145 (40 %), 400 – 800 42 of 74 (57 %), **≥ 800 33 of 37 (89 %), −2 264 $**; B 52 of 345 (15 %), 33 of 124 (27 %), 46 of 93 (49 %), 27 of 41 (66 %), **21 of 28 (75 %), −1 484 $**. The 30-s centre of the old passes is not computed (the walker holds no such centre).

**(d) coin character** (rule `RULES-fixed-before-run.md`: `R` = the share of the coin's EARLIER fills whose tape returned half the way back to the decision centre within 120 s, outcome known strictly before the first fill, at least 5 earlier fills; «stick» `R` < 0.5; fixed and committed before any `$` was read):

| class | A positions | A below entry | B positions | B below entry |
|---|---|---|---|---|
| spike (R ≥ 0.5) | 644, +2 385 $ | 165 (26 %), −3 030 $ | 445, +789 $ | 125 (28 %), −2 089 $ |
| stick (R < 0.5) | 25, −189 $ | 11 (44 %), −411 $ | 36, +56 $ | 8 (22 %), −144 $ |
| unknown (< 5 earlier fills) | 90, +336 $ | 19 (21 %), −297 $ | 152, +757 $ | 46 (30 %), −580 $ |

Terciles of `R` (edges 0.671 / 0.797 from the counts): share below entry A 26 / 27 / 26 %, B 29 / 22 / 31 % (low / mid / high): **flat on the share**; their net `$` per position has no common order (A 3.87 / 3.78 / 2.21, B 1.63 / −0.18 / 3.46). **A separates on 25 positions (11 below entry, 44 %, against 26 %: z ≈ 2.0), B does not on 36 (8, 22 %, against 28 %): not replicated, too few** — not «does not separate». The proxy is narrower than the owner's object (the engine's own earlier fills at wick levels, not the coin's whole tape; the median coin returns on about three fills of four).

## 2a-bis. The two cheap counts the critic asked for (F1, F3; `t1-return.csv`, `t23-lots.csv`, `summary.md`)

**T1 return count** (floor = average entry + 2.8 + m bps from the average entry at the base exit; first-order, own lots; a position that never gets back inside the window would be a forced taker close at the window's last print = a hidden time-out of the window length, the owner's «no exit time-out» В-333): m = 0, A: of 198 touched 169 come back (93 within 60 s) and gain +2 519 $ against their base, 29 never do (the longest hold 7 672 s = 2.1 h; base 677 s) and lose 2 108 $ more than their base; all touched −3 739 → −3 328 $ (+411). B: 190 touched, 163 back (+1 454 $), 27 never (−2 161 $ more); −2 813 → −3 520 $ (**−707**). The sign with the forced closes flips between the months (and at m = 10 both are negative: A −1 043, B −752); without them it is positive. «Not decided» by the rule of `SPEC.md` § 5. The later same-window fills that would join the open position (A 8, B 17 at m = 0) are counted, their money is not in these totals.

**T2 / T3 lot arithmetic** (action «no more adds until the position closes»: the exit, the centre, does not change; the lots filled more than 4 ms after the trigger are removed; money change = − their stored `$`): in all 13 cells of both months (26 cell-months) the removed lots have a POSITIVE stored `$` (A +105 … +924 $, B +74 … +579 $), so the arithmetic money change is negative everywhere; the removed lots of the positions that closed below entry are the losers (A −135 … −925 $, B −152 … −625 $; the exception is A at 800 bps, +7 $), the removed lots of the positions that closed clear of the fees win more. Reading (counts, not a verdict): this action needs no walker cell to be read; what is left for a walker cell is another action («rest of the window», an exit rule) or the T1 / T4 families.

## 3. What these counts can and cannot say

* The fall bands and the centre-fall bands are partly mechanical: a position can only close below its entry after the centre fell, and the centre falls with the price, so a position that closes below entry has a large fall by construction. The counts show where the loss sits (A: 59 positions with a ≥ 4 % fall in 2 min carry −2 845 $ of the −3 738 $; B 50 carry −2 105 $ of −2 812 $), NOT that a guard on the fall would be earned: a guard acts at the trigger instant, the fall measured here is the one up to the exit. The test spec (`SPEC.md` T2) is written on the trigger instant.
* The fall from the first fill is partly produced by the ladder itself (an add is a deeper fill).
* The coin character is read from the engine's own earlier fills (a selection: fills at the wick levels), not from all wicks of the coin; month B reads only itself as history, month A reads B too. «Unknown» (< 5 earlier fills) is 90 positions in A and 152 in B.
* Shown part only (r0-ph0 = `r3`-ph0 of the 16 stored walks); the other 7 choices are not counted here.
* The code of the audit was committed AFTER the first run (only `RULES-fixed-before-run.md` was committed before it); the constants `HOLD_EDGES` and `CROSS_EDGES` and their tables were added with the run or after the first `$` was read: descriptive only, no test uses them.
* The first run showed two identical distance tables (the stored decision centre equals the live centre at the fill second); the second table was replaced by the difference count above, and the centre-crossing column and table were added in the second run. The numbers of items (a) – (d) did not change between the runs.

## 4. Run facts

Code: `src/wickwalk/exitaudit.rs`, `exitarith.rs` (`alpha-wick exitaudit`, 12 tests ok on srv, fmt / clippy `-D warnings` ok, lint 8 = budget 8: gap and category by side, bands, adverse excursion capped at the exit, the return of a fill, the causal history of a coin (the fill at exactly `T0 − N` is not counted), the class, a tiny join end to end, the reconciliation stops), `exitaudit_tests.rs`. Binary `/data/tk1125/exit-audit/bin/alpha-wick.e0a1c3d4` md5 e0a1c3d4e5423391bb5bb2da70c10eb5. Run on srv in `systemd-run` under `/data/p42-engine.lock`: **14.9 s wall** (`wall.txt`; measured; the brief's base is 121.5 s of the per-coin records pass, a different pass: 8.2 times less), memory peak 2.7 GB, inputs `/data/tk1125/equity/out/{A,B}-onepos/{episodes,fills}-ctrl-live-onepos.tsv`, caches `/data/tk1125/wickwalk/cache/r3-ph0.bin`, `/data/tk1125/r7-month-b/run/cache/r3-ph0.bin`, fills files `/data/tk1125/wickwalk/in/fills-r3-ph0.tsv`, `/data/tk1125/r7-month-b/run/entries/fills-r3-ph0.tsv`. Command: `alpha-wick exitaudit --part B=<fills>:<cache>:<equity dir> --part A=… --out <dir>`. The T1 / T2 / T3 counts of `SPEC.md` § 1 are computed by the binary (`t1-return.csv`, `t23-lots.csv`); the touched-set sizes of the T4 cells are filters over `positions-*.tsv` (one-off glue).

## 5. Revision 3 (critic's 2nd reading, N1 – N6; `SPEC.md` rev 3)

* **N1 (changes the compute).** T2 and T3 are NOT walker tests: the add-guards lose in 26 of 26 cell-months (A1-until-close, `t23-lots.csv`). «Rest of the window» and T4 are the same lot-removal arithmetic on the stored fills, now counted per WINDOW with R1 / R4 draws (`exitwin.rs`, `window-arith.csv`, `summary.md`, 14.9 s run, binary `alpha-wick.36aba42e`): no cell of the 15 clears both best-of-15 bars in either month (best `z` A 0.14, B 1.59 against bars 2.7 – 2.8); rest-of-window removes lots with positive stored `$` in 13 of 13 cells of A and 9 of 13 of B, the four B cells with the opposite sign have the opposite sign in A; T4's primary cell gains 189 $ in A (18 windows) and loses 165 $ in B (21 windows). The one-fill losers belong to the entry gate of the trend-filter grid (K2 / tick gate), noted in the spec, not built.
* **N2 (changes the compute).** T1 has no forced close at the window's end (В-333): `position_walk_with(.., Some(m))` is the T1 walker (cell mark `onepos-t1m<m>`; `None` is the base walk bit for bit); a position the walker closes at the tape's end is re-read by `exitcarry.rs` on the coin's later windows, first print through the floor, or OPEN at the last cached print (open `$`, worst mark-to-market, capital-hours locked, unobserved gap seconds). **Not run on real data** (the 3rd critic reading comes first); the R1′ draw (`r1p_draw`) is written, tested on a hand-made window.
* **N3 – N6 (text).** The «without» arm only flags «not decided»; N stays 18 with the 13 arithmetic cells counted; the T1 table of § 2a-bis carries the first-order caveat (order rests at `max(centre, floor)`, joins not in the `$`); §§ 3 and 7 say «arithmetic», not «walker cell».
* Code after the first run (disclosed): `exitwin.rs`, `exitcarry.rs`, the `Arith.trig` / `Pos.d` fields, the T1 floor in `position.rs`, the `onepos-t1m<m>` cell mark in `io.rs`; the rules of `RULES-fixed-before-run.md` are unchanged; 171 `wickwalk` tests ok on srv (fmt, clippy `-D warnings`), lint 8 = budget 8.

## 6. T1 result (run 2026-12-19 on srv; prereg PS-1430 registered BEFORE the run; `t1/exitt1.md`, `t1/exitt1.csv`, `t1/exitt1-coins.tsv`, `t1/exitt1-forced.tsv`)

**Count, not a verdict (my reasoning, not a verdict; the critic's reading of this result is FIX, `docs/research/reviews/tk1125-critic-2026-12-19-exit-t1-result.md`, applied below as text).** On the cache: label **V0** at all three margins (2 of 8 choices above the R1′ bar, both months positive in those 2, 0 below the low bar). The two choices are the phase-750 pair (`r0-ph750`, `W10s10-ph750`: z 2.96 – 3.20 against bars 1.90 – 2.03). A5 fires: with the open bound added T1 is over the R1′ bar in **24 of 24** (choice, margin) rows, so the raw tape is read before any reading (SPEC § 8 A5); this is nearly automatic (the bound is 1.0 – 3.7 R1′ standard deviations, critic) and is NOT support for T1 (F2, § 6.4). **The gap bias runs both ways (F1, § 6.5): against T1 on the open positions, FOR T1 on carried exits lifted above the floor by a later window's centre.** The phase-750 pair's lead rests on those exits: in the critic's model, with them at the floor 0 of 8 choices are above the bar (§ 6.5). The label V0 / «не ясно» is the registered outcome and stays; MAE / hold are bounds (≥).

Run: binary `alpha-wick.aca48fdf`, 8 choices (`r0` and `W10s10` × phases 0 / 250 / 500 / 750) × 2 months (A, B) × margins m = 0 / 5 / 10 bps, 183 `wickwalk` tests ok on srv; T1 stage 143.4 s wall (`t1/wall.txt`), 23.9 G peak. Base rows: 759 positions in A and 633 in B at `r0-ph0`; the base episodes and fills files are byte-identical (`cmp`) to the stored `/data/tk1125/equity/out/A-onepos` and `B-onepos` walks. R1′: 500 draws, seed `0x1125_0000_71E1`, delay drawn from T1's own extensions pooled over the part.

### 6.1 Per choice, per month (parts with counts and `$`; no averages; the 8 choices share coins and days, so they are NOT independent repeats; the month split is the only near-independent replication)

`$` = money change of the touched coins versus the base walk, after fees, with the carry (open positions marked at the last cached print, entry fee only); % = of the touched coins' capital (max open × 500 $). z and bar are pooled over A and B for the choice.

| choice | m | A: touched / forced / open | A: change `$` (% cap.) | B: touched / forced / open | B: change `$` (% cap.) | z (bar of the choice) | above | open bound A / B `$` |
|---|---|---|---|---|---|---|---|---|
| r0-ph0 | 0 | 198 / 24 / 9 | +2838.95 (+14.56 %) | 190 / 21 / 7 | +334.00 (+1.63 %) | 1.32 (2.02) | false | 1309.18 / 2060.07 |
| r0-ph0 | 5 | 208 / 26 / 10 | +4051.82 (+20.78 %) | 203 / 23 / 9 | -63.99 (-0.30 %) | 1.53 (2.02) | false | 1334.38 / 2528.58 |
| r0-ph0 | 10 | 236 / 27 / 10 | +5222.39 (+26.11 %) | 219 / 23 / 9 | +11.59 (+0.06 %) | 1.67 (2.02) | false | 1340.26 / 2532.39 |
| r0-ph250 | 0 | 212 / 29 / 7 | +3216.04 (+16.49 %) | 195 / 22 / 6 | +1277.28 (+6.23 %) | 1.67 (2.21) | false | 695.08 / 2353.21 |
| r0-ph250 | 5 | 228 / 31 / 8 | +3280.52 (+16.40 %) | 216 / 26 / 8 | +776.30 (+3.45 %) | 1.40 (2.21) | false | 717.23 / 2977.00 |
| r0-ph250 | 10 | 247 / 33 / 9 | +3300.46 (+16.50 %) | 228 / 27 / 9 | +384.04 (+1.71 %) | 1.46 (2.21) | false | 781.27 / 3460.99 |
| r0-ph500 | 0 | 198 / 35 / 15 | +2998.01 (+14.99 %) | 170 / 23 / 11 | -859.66 (-4.19 %) | 0.88 (1.43) | false | 1530.33 / 3388.55 |
| r0-ph500 | 5 | 221 / 35 / 15 | +3084.41 (+15.42 %) | 192 / 24 / 12 | -1004.64 (-4.47 %) | 0.83 (1.43) | false | 1537.23 / 3603.05 |
| r0-ph500 | 10 | 240 / 37 / 16 | -2680.74 (-13.08 %) | 211 / 25 / 13 | -953.49 (-4.24 %) | -0.55 (1.43) | false | 7408.07 / 3623.99 |
| r0-ph750 | 0 | 193 / 26 / 8 | +3540.07 (+17.70 %) | 177 / 16 / 6 | +3643.05 (+17.77 %) | 2.96 (1.90) | true | 1152.49 / 1508.64 |
| r0-ph750 | 5 | 205 / 28 / 9 | +3633.94 (+18.17 %) | 191 / 16 / 6 | +3701.66 (+17.63 %) | 3.20 (1.90) | true | 1177.88 / 1510.87 |
| r0-ph750 | 10 | 223 / 29 / 10 | +3719.82 (+18.15 %) | 214 / 17 / 6 | +3803.36 (+16.90 %) | 3.05 (1.90) | true | 1197.70 / 1513.23 |
| W10s10-ph0 | 0 | 216 / 27 / 9 | +1081.16 (+5.15 %) | 206 / 26 / 9 | +1318.54 (+6.28 %) | 1.18 (1.86) | false | 3230.72 / 2407.99 |
| W10s10-ph0 | 5 | 229 / 29 / 10 | +2306.51 (+10.98 %) | 220 / 28 / 11 | +931.77 (+4.24 %) | 1.33 (1.86) | false | 3255.88 / 2877.99 |
| W10s10-ph0 | 10 | 256 / 31 / 11 | +3479.70 (+16.18 %) | 237 / 28 / 11 | +1019.85 (+4.53 %) | 1.75 (1.86) | false | 3275.94 / 2883.29 |
| W10s10-ph250 | 0 | 230 / 31 / 9 | +1423.81 (+6.78 %) | 202 / 21 / 5 | +2348.10 (+12.04 %) | 1.47 (2.12) | false | 3088.47 / 2465.91 |
| W10s10-ph250 | 5 | 245 / 33 / 10 | +1429.64 (+6.65 %) | 222 / 26 / 8 | +1842.15 (+8.37 %) | 1.40 (2.12) | false | 3111.49 / 3129.31 |
| W10s10-ph250 | 10 | 267 / 35 / 11 | +1461.93 (+6.80 %) | 236 / 27 / 9 | +1456.12 (+6.62 %) | 1.22 (2.12) | false | 3178.16 / 3613.83 |
| W10s10-ph500 | 0 | 222 / 42 / 18 | -87.30 (-0.41 %) | 182 / 27 / 11 | -452.43 (-2.21 %) | 0.48 (1.51) | false | 5810.75 / 3573.19 |
| W10s10-ph500 | 5 | 245 / 42 / 18 | +12.83 (+0.06 %) | 205 / 28 / 11 | -379.13 (-1.65 %) | 0.42 (1.51) | false | 5821.85 / 3577.63 |
| W10s10-ph500 | 10 | 266 / 44 / 19 | -5734.14 (-26.06 %) | 224 / 30 / 13 | -413.40 (-1.80 %) | -0.91 (1.51) | false | 11696.33 / 3696.85 |
| W10s10-ph750 | 0 | 219 / 31 / 9 | +2921.95 (+13.91 %) | 192 / 20 / 7 | +5149.55 (+25.75 %) | 3.10 (2.03) | true | 2545.88 / 1865.41 |
| W10s10-ph750 | 5 | 233 / 33 / 10 | +3029.75 (+14.43 %) | 208 / 20 / 7 | +5231.14 (+24.91 %) | 3.02 (2.03) | true | 2571.86 / 1868.47 |
| W10s10-ph750 | 10 | 252 / 34 / 11 | +3134.56 (+14.58 %) | 231 / 21 / 7 | +5345.21 (+23.76 %) | 3.12 (2.03) | true | 2594.14 / 1871.82 |

Reading by parts: in B, `ph500` is negative at all three margins for both rules (−859.66 / −1004.64 / −953.49 for `r0`, −452.43 / −379.13 / −413.40 for `W10s10`) and A `ph500` m = 10 is −2680.74 (`r0`) and −5734.14 (`W10s10`), where the open `$` is also largest (A 16 – 19 open positions): the phase-500 windows hold the positions that never come back inside the cache. The phase-750 pair is positive in both months at every margin (A +2921.95 … +3719.82, B +3643.05 … +5345.21).

### 6.2 Per coin (`t1/exitt1-coins.tsv`; parts with counts)

* Coins up / down, per part at m = 0: A 29 – 34 of 37 – 38 touched coins up; B 31 – 36 of 38 – 41 up. The positive months are made by few coins.
* Top 3 coins' change versus the part total (m = 0): A `r0-ph0` +1862.1 of +2839.0; A `r0-ph750` +2279.8 of +3540.1; B `W10s10-ph750` +5186.4 of +5149.6; B `r0-ph750` +3487.1 of +3643.1; B `r0-ph0` +911.9 of +334.0. Bottom 3: −553.8 … −2598.8 in A, −621.2 … −1800.8 in B.
* **QUSDT** (m = 0, the 16 parts): +14029.4 `$`; it is up in 15 of 16 parts across 11 – 24 touched positions per part, a broad gain on one coin (5 parts keep 1 – 2 open at the end). The 16 part totals are +30691.1 `$`: 13 positive parts sum +32090.5 and 3 negative parts (A `W10s10-ph500`, B `r0-ph500`, B `W10s10-ph500`) sum −1399.4. Without QUSDT: A +17932.7 → +12470.6, B +12758.4 → +4191.1 (summed over the 8 choices); per choice A stays positive in 7 of 8, B in 4 of 8 (+318, +439, +3070, +3618; negative −191, −262, −1294, −1507). In the critic's model the phase-750 pair stays positive in both months without QUSDT (A +2660 / +2284, B +3070 / +3618) and its pooled z falls by about 0.56 / 0.73 to 2.40 / 2.37, still above the bars 1.90 / 2.03: **QUSDT does not decide the label (F3); one BOB position per B part does (§ 6.5).** The earlier «46 % of the part totals» is a share of a net sum with negative parts and is not used.
* Other coins (sum over the 16 parts at m = 0; up / down counts of the parts where touched): IDOLUSDT +3684.1 (16 / 0), PTBUSDT +3455.8 (8 / 0), 1000000BOBUSDT +3348.0 (2 / 6), AINUSDT +2519.1 (13 / 3), IRYSUSDT +2302.1 (8 / 0); down: SAGAUSDT −4349.9 (0 / 8), AKEUSDT −2489.5 (6 / 10), AGTUSDT −1732.0 (13 / 3), UAIUSDT −1104.2, CYBERUSDT −657.8. (Descriptive; not re-run against R1′ draws.)

### 6.3 The two flatterers and the gaps (critic 3; ranges over the 24 (choice, margin) rows of each month; the full table is in `t1/exitt1.md`)

| count | A | B |
|---|---|---|
| carried positions with no later window (old: marked at the entry; now from the base window's last print, C1) | 2 – 7 | 1 – 3 |
| their hidden loss at the old entry mark `$` | −77.92 … −363.63 | −20.63 … −307.62 |
| touched coins with an own pool of 1 / below 5 (R1′, C3b) | 7 – 13 / 22 – 28 | 13 – 19 / 26 – 35 |
| their share of the touched positions | 2.7 – 6.1 % / 15.4 – 29.3 % | 6.8 – 9.2 % / 21.6 – 34.7 % |
| touched positions with no centre exit inside their window under the delay (old R1′ forced close) | 13 – 21 | 7 – 17 |
| pool fallbacks (no forced position of the window) | 2 – 9 | 5 – 8 |
| exits crossed inside a gap (first print of a window) | 1 – 4 | 2 – 5 |
| exits lifted by the centre (above the floor) | 2 – 7 | 3 – 6 |
| open bound `$` (floor `$` − open `$`, an upper bound that assumes every open position reaches its floor) | 695 – 11696 | 1509 – 3697 |
| positions open at the end of the cache (per part) | 7 – 19 | 5 – 13 |
| gap hours (unobserved time between windows of carried positions) | 1000 – 2672 | 704 – 1633 |
| joins (later fills of the coin not merged into a carried position, n) | 95 – 306 | 135 – 229 |

A6: arrival-taker exits (`n / below the floor`): 0 / 0 in B, at most 1 / 0 in A; none below the floor, so «never below entry + fees» holds for the 1 taker exit seen. The money change with the C1 mark is positive in 38 of 48 (part, margin) rows of the main table (A 21 of 24, B 17 of 24). N3 «not decided» (the sign flips without the windows holding a forced position): 10 of 48 rows (`B-r0-ph0` m = 5; `A-r0-ph500` m = 10; the `ph500` rows of B at all margins and of `W10s10` A at m = 0 and 10).

### 6.4 What the counts say and do not say (critic's reading applied: F1 – F3, F6 – F8)

* On the cache: 38 of 48 (part, margin) money changes are positive (A 21 of 24, B 17 of 24); the R1′ control (same touched positions, exit at the live centre after a delay) has a mean of −2818.3 … +385.3 in A and −684.2 … +1053.4 in B, p5 −9432.7 … −3427.4 (A) and −3489.6 … −1368.4 (B), p95 +1705.0 … +4329.7 (A) and +1424.2 … +4528.3 (B). A +2000 – +5000 change in one month is inside that spread in all but the phase-750 pair, and the phase-750 pair is the part F1 questions.
* **A5 «24 of 24» is not support for T1 (F2).** The open marks are NEGATIVE in every part (−694.6 … −11670.0 `$`) and pull the result down, e.g. B `r0-ph0` m = 0: 7 open positions at −2059.77 `$` against a change of +334.00 `$`; if all 7 reached the floor the change would be +2394.07 `$` (+334.00 + bound 2060.07, an upper bound: every open position reaches its floor while the R1′ open marks and the F1 bonus stay as they are). So «over the bar with the bound» says only that the open positions decide; it is not evidence for T1, and the result is not cited as support.
* Does not say: the cache holds prints only inside windows (704 – 2672 gap hours unobserved), so the open bound is a hypothesis for the raw tape, not a result; the phase-500 negatives are consistent with positions that never come back inside the cache (hypothesis, not tested).
* Next (F4, written into the card, NOT run now): the raw-tape read per unique position (the 8 choices share positions: a few dozen, not 16 × 19): (a) the open T1 positions (`at_order = false`, 5 – 19 per part): first floor print before month end, time and `$` at the floor, replacing the bound by a measured sum; (b) the carried exits lifted by the centre (`at_centre = true`, 2 – 7 in A, 3 – 6 in B per part): the first floor crossing inside the gap and the live centre at that moment, which gives the real fill price; (c) the R1′ carried positions (13 – 21 in A, 7 – 17 in B) on the same tape, so both arms come from the same data. Then re-label by PS-1430 unchanged and send it to the critic.

### 6.5 The gap bias runs both ways (critic F1; counts recomputed from `t1/exitt1-forced.tsv`, measured)

A position is carried because it ended its window below the floor. A carried exit lifted above the floor by a later window's centre (`at_order = true`, `at_centre = true`) means the price crossed the floor while the cache saw nothing; a real resting order at `max(live centre, floor)` would most likely have filled at the floor (about 0 `$` above the floor), but the cache books the move across the whole gap at the new window's price. The bias is therefore AGAINST T1 on the open positions and FOR T1 on these exits.

| part (m = 0) | centre-lifted carried exits | their `$` | largest single exit |
|---|---|---|---|
| B `r0-ph750` | 4 | +2556.9 (of the part's +3643.05) | 1000000BOBUSDT long, 8 lots, 86-h gap: +2463.1 |
| B `W10s10-ph750` | 3 | +3194.5 (of +5149.55) | 1000000BOBUSDT, 10 lots: +3136.8 |
| A `r0-ph750` | 6 | +1515.9 (of +3540.07) | IRYSUSDT short, 123-h gap: +791.3; AGTUSDT +390.0 after a 416-h gap |
| A `W10s10-ph750` | 5 | +1192.7 (of +2921.95) | IRYSUSDT +791.3 |
| A `r0-ph0` | 5 | +810.8 (of +2838.95) | AGTUSDT +500.6 after a 418-h gap |

Per part and margin the count of such exits is 2 – 7 in A and 3 – 6 in B (all 48 rows; the column «exits lifted by the centre» of § 6.3). **Critic's model (T1 side changed, R1′ draws kept as stored; not a re-run):** with these exits put at the floor the pooled z is 1.40 / 1.52 / 1.53 (`r0-ph750`, m = 0 / 5 / 10) against the bar 1.90 and 1.63 / 1.63 / 1.65 (`W10s10-ph750`) against 2.03, i.e. **0 of 8 choices above the bar**; with only the first-print subset (`gap_exit = true`) at the floor 1.80 / 1.96 / 1.93 and 2.04 / 2.02 / 2.06, right at the bar (3 of 6 rows over). The pair's «above» rests on a handful of gap bookings, mainly one BOB position per B part. The per-part count and `$` of these exits with the z at the floor are not yet printed by `exitt1` (a code change, not made); the raw-tape read of F4 (b) measures them.

### 6.6 Capital the % column does not count (critic F8; model)

T1 holds positions far longer than the base walk (up to 402 – 418 h, § 6.5), so the capital locked is larger than the max-open × 500 `$` the % uses. Average locked capital = capital·hours locked / 720 h (30-day month): 1105 – 5653 `$` per part. Money change as % of the touched coins' capital plus this average locked capital (`t1/carried-capital.csv`, all 48 rows; the touched capital is estimated as change / % and left blank where |%| < 1):

| part (m = 0) | change `$` | % of touched capital (table above) | touched capital est. `$` | avg locked `$` (model) | % with the carried capital added (model) | joins (n) |
|---|---|---|---|---|---|---|
| A-r0-ph0 | +2838.95 | +14.56 % | 19498 | 3287 | +12.46 % | 207 |
| B-r0-ph0 | +334.00 | +1.63 % | 20491 | 1105 | +1.55 % | 163 |
| A-W10s10-ph0 | +1081.16 | +5.15 % | 20993 | 2306 | +4.64 % | 210 |
| B-W10s10-ph0 | +1318.54 | +6.28 % | 20996 | 2254 | +5.67 % | 213 |
| A-r0-ph250 | +3216.04 | +16.49 % | 19503 | 3207 | +14.16 % | 95 |
| B-r0-ph250 | +1277.28 | +6.23 % | 20502 | 1158 | +5.90 % | 160 |
| A-W10s10-ph250 | +1423.81 | +6.78 % | 21000 | 2249 | +6.12 % | 118 |
| B-W10s10-ph250 | +2348.10 | +12.04 % | 19502 | 2000 | +10.92 % | 162 |
| A-r0-ph500 | +2998.01 | +14.99 % | 20000 | 3655 | +12.67 % | 157 |
| B-r0-ph500 | -859.66 | -4.19 % | 20517 | 1765 | -3.86 % | 178 |
| A-W10s10-ph500 | -87.30 | -0.41 % | n/a (<1 %) | 3523 | n/a | 203 |
| B-W10s10-ph500 | -452.43 | -2.21 % | 20472 | 2079 | -2.01 % | 227 |
| A-r0-ph750 | +3540.07 | +17.70 % | 20000 | 2545 | +15.70 % | 148 |
| B-r0-ph750 | +3643.05 | +17.77 % | 20501 | 1418 | +16.62 % | 135 |
| A-W10s10-ph750 | +2921.95 | +13.91 % | 21006 | 2304 | +12.54 % | 180 |
| B-W10s10-ph750 | +5149.55 | +25.75 % | 19998 | 2450 | +22.94 % | 175 |

Joins (95 – 306 per part in A, 135 – 229 in B) are later fills of the coin while a carried position is open: two positions on one coin, outside the one-position rule; they are counted, not merged into the `$`.

### 6.7 Output fixes after the verifier and the critic (text and labels; no rerun)

* `t1/exitt1.csv`: the last two columns `z_with_bound` / `above_with_bound` held the bound `$` and an empty field; renamed to one column `part_bound_usd` (the A5 z with the bound stays in `t1/exitt1.md`, per choice); the writer in `exitt1.rs` has the same label (a two-string edit, `cargo fmt` ok).
* The sentence «money is biased against T1» in `exitt1.md` (header and label notes) now says both directions (F1); the registered text `PREREG-T1.md` is unchanged.
* § 6.1: all 24 z values are rounded (they were truncated; 11 of 24 strings changed).
* `t1/wall.txt`: the `cmp` lines of the base-rows check are appended (F7).
* Implementation note (F5): the swept R1′ table (`7c61e1922`) came AFTER the registration PS-1430; it computes the same first centre exit at or after `t_close + d`, the same open mark and the same random stream as the registered draw loop (read by the verifier and the critic in the code; its test compares the memo with a fresh single-delay search); no run compared the old loop with the new table on real data. It changes how the draws are computed, not what they are, and has no effect on the label.
