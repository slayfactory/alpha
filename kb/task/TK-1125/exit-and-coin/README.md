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

> **Read § 6.8 first (raw tape, same day): it replaces the cache's money for the open, centre-lifted and gap-exit positions. On the tape 0 of the 24 (choice, margin) rows are above the R1′ bar (the cache had 6); the BOB position of § 6.5 is +1.06 `$`, not +2 463.14 `$`. The numbers of §§ 6.1 – 6.7 below are the cache's.**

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

### 6.8 The raw tape read (В-345, critic F1 / F4 a – b): the open, centre-lifted and gap-exit positions on the tick store (run 19.12.2026 on srv, unit `tk1125-exit-tape2`, rc 0, 177.0 s wall; `t1/tape/`)

**Count, not a verdict (my reasoning, not a verdict; the critic's reading of it is not yet recorded).** Every carried position of the 16 parts × 3 margins (1 337 rows of `t1/exitt1-forced.tsv`, 747 of them in the three groups, 590 control rows) was walked again on the RAW tick store: the order rests at `max(live centre, floor)` (the live centre = the Kalman grid of the part's phase, run on the raw prints from 2 h before the first position of the coin and month), the fill is the first print more than half a tick through it, none before the month end = OPEN, marked at the last raw print (entry maker fee paid, no exit fee). Glue: `exittape_tables.py`, `exittape_coins.py`, `exittape_detail.py` (`tools/p42/tk1125/`); the full lists: `t1/tape/exittape-rows.tsv` (1 337 rows), `exittape-positions.tsv` (161 unique positions), `exittape-sums.tsv`, `exittape-z.tsv`, `exittape-coincut.tsv`, `exittape-detail.md`.

**Checks (measured, `t1/tape/exittape-check.txt`).** The raw tape reproduces the cache: in 482 of 482 open rows the raw print at the cache's last-print ms has the cache's price; 0 cached exits without a raw floor print at or before the cache's exit time; 0 rows with a missing day file inside their read span; the 590 control rows (in no group) give the cache's `$` again (differ by more than 0.5 `$`: 0, Σ difference +0.00 `$`). Unique positions by (month, coin, side, `t_close`, average entry, lots): 161 (the card's «resume list» of 160 was a count written before the run, not a file: it said open A 59 against the 60 of the run, everything else equal, so the extra position is one open position of A that the count cannot name; the 161 are the lines of `exittape-positions.tsv`; one position is in the open group in one part and centre-lifted in another, listed as `centre+open`). The tape walker filled at the floor in every filled row: `real_at_centre` is false in 1 337 of 1 337 rows (1 111 fills, 226 open), so on the tape T1 is «exit at the entry plus the two maker fees plus m, or hold»; the live centre never bound (critic 6 b); open A 60 / B 42, centre-lifted A 26 / B 23, gap exits A 17 / B 19; at `r0-ph0`, m = 0: open 9 in A and 7 in B, as § 6.1.

**First. The three groups on the tape, per class of the cache group (m = 0, the 16 parts; rows, not unique positions; a position can be a row in several parts).**

| month | class (cache group) | rows (16 parts) | read: filled before the month end | read: open at the month end | Σ cache `$` | Σ tape `$` | Σ correction `$` | of it: rows with a correction over 100 `$` |
|---|---|---|---|---|---|---|---|---|
| A | open | 84 | 43 | 41 | -19347.67 | -15691.72 | +3655.95 | 24 |
| A | centre | 22 | 22 | 0 | +3654.01 | +1.12 | -3652.89 | 10 |
| A | centre+gap | 12 | 12 | 0 | +2652.14 | +5.01 | -2647.13 | 8 |
| A | gap | 7 | 7 | 0 | +0.59 | +0.59 | +0.00 | 0 |
| B | open | 62 | 33 | 29 | -19615.58 | -17580.67 | +2034.91 | 12 |
| B | centre | 12 | 12 | 0 | +387.94 | +0.57 | -387.36 | 0 |
| B | centre+gap | 21 | 21 | 0 | +6566.10 | +3.19 | -6562.90 | 6 |
| B | gap | 9 | 9 | 0 | +0.07 | +0.07 | +0.00 | 0 |

* **Centre-lifted exits (`centre`, `centre+gap`) are the flatterer, and they are gone.** The cache booked +6 306.15 `$` in A (34 rows) and +6 954.04 `$` in B (33 rows); the order at the floor fills on the tape in all 67 rows for +6.13 `$` (A) and +3.76 `$` (B): the floor is the entry plus the two maker fees plus the margin, so a fill AT the floor is worth about 0. The cache's gain was the move across the gap, booked at the next window's price. Correction −6 300.02 (A) and −6 950.26 (B).
* **Gap exits that are not centre-lifted (`gap`) were already at the floor**: 7 rows in A, 9 in B, cache = tape (+0.59 / +0.07 `$`), correction 0.00.
* **The open positions go UP, not down (the open bound of A5 becomes a measured sum).** In A 43 of 84 open rows fill at the floor inside a gap before the month end and 41 stay open (marked at the last raw print); in B 33 of 62 fill and 29 stay open. The cache marks −19 347.67 → tape −15 691.72 `$` (+3 655.95, A) and −19 615.58 → −17 580.67 (+2 034.91, B). 70 of the 146 open rows (m = 0) stay open at the month end.
* **Net at m = 0: A −2 644.08 `$`, B −4 915.35 `$`** (sums of 8 choices: they repeat the shared positions up to 8 times and are not a strategy's money; per choice, against the base and against the R1′ mean: § 6.9) (centre-lifted −6 300.02 + open +3 655.95 in A; −6 950.26 + 2 034.91 in B). At m = 10 in A the open positions give +15 455.6 and the centre-lifted −10 729.4; one open position carries three quarters of it: AINUSDT short, 6 lots, floor 0.03619 (the two `ph500` parts, m = 10), cache mark −5 861.53 → tape exit +3.24 `$` (worst mark on the tape −184.67 `$`), +5 864.77 `$` in each of the two parts, 11 729.54 of the 15 455.6. The m-pattern of A is two single positions, not a margin effect (critic 5): the cache falls from m = 5 to m = 10 because of that AINUSDT open mark (−5 861.53 `$` on the cache, +3.24 on the tape); the tape rises from m = 0 to m = 10 (+1 342 for the sum of 8, the carried rows alone +3 454) because of the IRYSUSDT short of 4 lots, touched only at m = 10 (`r0-ph0`, `W10s10-ph0`): base −1 479.47, tape exit +2.08, +1 481.55 per part, +2 967 of the +3 454; its worst mark on the tape is −17 346 `$` on a notional of 2 000 `$`; the sum of A with the listed positions removed on both sides falls by −2 113 (11 426 → 9 313; not an «in-window» part: § 6.9).

**Second. The open positions of `r0-ph0`, m = 0 (A 9, B 7; the first raw print through the floor is in a gap in every filled row).**

| month | coin | side | lots | floor | the cache's last print: mark `$` | raw first print through the floor (UTC; all inside a gap) | tape: exit price / `$` at the live-centre walk, or mark at the month end `$` | outcome | correction `$` | worst mark on the tape `$` |
|---|---|---|---|---|---|---|---|---|---|---|
| A | AINUSDT | long | 1 | 0.28380000 | -311.4333 | - | 0.11240000 / -301.9874 | open at the month end | +9.45 | -364.0032 |
| A | AINUSDT | short | 3 | 0.10342000 | -52.1587 | 11-13 16:04 at 0.10341000 | 0.10342000 / 0.1169 | filled 11-13 16:04 | +52.28 | -203.6058 |
| A | AKEUSDT | long | 1 | 0.01249600 | -393.7219 | 11-13 16:41 at 0.01249700 | 0.01249600 / 0.0201 | filled 11-13 16:41 | +393.74 | -424.8719 |
| A | BTRUSDT | long | 1 | 0.06157000 | -121.7597 | 10-23 18:12 at 0.06158000 | 0.06157000 / 0.0225 | filled 10-23 18:12 | +121.78 | -32.2502 |
| A | CYBERUSDT | long | 1 | 0.27160000 | -3.7532 | 11-11 04:26 at 0.27170000 | 0.27160000 / 0.0442 | filled 11-11 04:26 | +3.80 | -4.6041 |
| A | ICNTUSDT | short | 4 | 0.30210000 | -130.3264 | 11-07 11:57 at 0.30200000 | 0.30210000 / 0.4123 | filled 11-07 11:57 | +130.74 | -402.0094 |
| A | KOMAUSDT | short | 2 | 0.01768400 | -165.0458 | 11-08 11:04 at 0.01768300 | 0.01768400 / 0.0017 | filled 11-08 11:04 | +165.05 | -299.3963 |
| A | LYNUSDT | short | 4 | 0.01879000 | -103.0677 | - | 0.02033000 / -162.6307 | open at the month end | -59.56 | -284.6677 |
| A | PARTIUSDT | long | 1 | 0.03666000 | -26.2709 | 11-12 09:24 at 0.03667000 | 0.03666000 / 0.1329 | filled 11-12 09:24 | +26.40 | -45.4421 |
| B | 1000000BOBUSDT | long | 1 | 0.02119000 | -274.1092 | - | 0.00957170 / -274.1092 | open at the month end | +0.00 | -274.0392 |
| B | AKEUSDT | long | 2 | 0.12578800 | -772.7647 | - | 0.02513500 / -800.2632 | open at the month end | -27.50 | -822.5482 |
| B | CYBERUSDT | short | 2 | 0.34280000 | -8.0141 | 10-09 15:47 at 0.34270000 | 0.34280000 / 0.0115 | filled 10-09 15:47 | +8.03 | -8.4574 |
| B | KERNELUSDT | long | 1 | 0.06873000 | -84.4827 | - | 0.04713000 / -157.1068 | open at the month end | -72.62 | -168.1706 |
| B | ONEUSDT | long | 1 | 0.00250980 | -17.0688 | 09-24 14:32 at 0.00250990 | 0.00250980 / 0.0194 | filled 09-24 14:32 | +17.09 | -30.6297 |
| B | SAGAUSDT | long | 3 | 0.06511000 | -877.4832 | - | 0.02074000 / -1022.2176 | open at the month end | -144.73 | -1048.9725 |
| B | USELESSUSDT | long | 2 | 0.26479000 | -25.8438 | 09-22 04:17 at 0.26480000 | 0.26479000 / 0.0065 | filled 09-22 04:17 | +25.85 | -27.0259 |

**Third. The centre-lifted and gap-exit positions of the phase-750 pair, m = 0** (the pair that was «above the bar» on the cache; sorted by the size of the correction; the BOB positions are the first rows of the two B parts).

**A-r0-ph750, m = 0** (positions in the groups `centre` / `gap`)

| coin | side | lots | floor | cache: price, `$`, silent hours | raw first print through the floor (UTC) | tape: filled / `$` | correction `$` | worst mark `$` |
|---|---|---|---|---|---|---|---|---|
| IRYSUSDT | short | 3 | 0.05098000 | 0.02408000 / 791.3270 / 122.74 h | 10-24 15:31 at 0.05097000 | 10-24 15:31 at 0.05098000 / 0.1307 | -791.20 | -13325.6648 |
| AGTUSDT | short | 4 | 0.05210200 | 0.04193800 / 390.0490 / 416.43 h | 10-21 06:28 at 0.05210000 | 10-21 06:28 at 0.05210200 / 0.0006 | -390.05 | -2417.0180 |
| PTBUSDT | long | 2 | 0.00051480 | 0.00060020 / 166.0841 / 9.85 h | 10-21 16:57 at 0.00051500 | 10-21 16:57 at 0.00051480 / 0.1269 | -165.96 | -27.7708 |
| UAIUSDT | short | 3 | 0.08330000 | 0.07840000 / 89.8091 / 80.84 h | 11-08 01:30 at 0.08320000 | 11-08 01:30 at 0.08330000 / 1.6984 | -88.11 | -2995.4429 |
| QUSDT | short | 2 | 0.10158100 | 0.09489700 / 65.7836 / 4.13 h | 10-24 00:55 at 0.10157100 | 10-24 00:55 at 0.10158100 / 0.0025 | -65.78 | -203.6941 |
| IDOLUSDT | short | 2 | 0.03206100 | 0.03165000 / 12.8312 / 13.49 h | 11-10 15:44 at 0.03205900 | 11-10 15:44 at 0.03206100 / 0.0157 | -12.82 | -15.1079 |

**B-r0-ph750, m = 0** (positions in the groups `centre` / `gap`)

| coin | side | lots | floor | cache: price, `$`, silent hours | raw first print through the floor (UTC) | tape: filled / `$` | correction `$` | worst mark `$` |
|---|---|---|---|---|---|---|---|---|
| 1000000BOBUSDT | long | 8 | 0.01541000 | 0.02489000 / 2463.1447 / 86.05 h | 10-05 04:14 at 0.01543000 | 10-05 04:14 at 0.01541000 / 1.0624 | -2462.08 | -1169.1247 |
| AKEUSDT | long | 2 | 0.02692210 | 0.02829060 / 50.8498 / 30.57 h | 09-18 16:38 at 0.02692300 | 09-18 16:38 at 0.02692210 / 0.0035 | -50.85 | -309.4049 |
| SAGAUSDT | short | 3 | 0.03137000 | 0.03085000 / 25.0710 / 6.31 h | 09-26 21:15 at 0.03136000 | 09-26 21:15 at 0.03137000 / 0.2170 | -24.85 | -5.0985 |
| AINUSDT | short | 1 | 0.05535000 | 0.05338000 / 17.8300 / 1.83 h | 10-04 06:39 at 0.05534000 | 10-04 06:39 at 0.05535000 / 0.0406 | -17.79 | -14.9901 |
| AKEUSDT | short | 2 | 0.02729570 | 0.02729570 / 0.0004 / 2.97 h | 09-16 12:50 at 0.02729500 | 09-16 12:50 at 0.02729570 / 0.0004 | +0.00 | -74.5931 |

**A-W10s10-ph750, m = 0** (positions in the groups `centre` / `gap`)

| coin | side | lots | floor | cache: price, `$`, silent hours | raw first print through the floor (UTC) | tape: filled / `$` | correction `$` | worst mark `$` |
|---|---|---|---|---|---|---|---|---|
| IRYSUSDT | short | 3 | 0.05098000 | 0.02408000 / 791.3270 / 122.74 h | 10-24 15:31 at 0.05097000 | 10-24 15:31 at 0.05098000 / 0.1307 | -791.20 | -13325.6648 |
| PTBUSDT | long | 2 | 0.00051480 | 0.00060020 / 166.0841 / 9.85 h | 10-21 16:57 at 0.00051500 | 10-21 16:57 at 0.00051480 / 0.1269 | -165.96 | -27.7708 |
| INITUSDT | short | 1 | 0.19283000 | 0.13239000 / 156.6851 / 140.12 h | 10-28 15:30 at 0.19282000 | 10-28 15:30 at 0.19283000 / 0.0155 | -156.67 | -168.1788 |
| QUSDT | short | 2 | 0.10158100 | 0.09489700 / 65.7836 / 4.13 h | 10-24 00:55 at 0.10157100 | 10-24 00:55 at 0.10158100 / 0.0025 | -65.78 | -203.6941 |
| IDOLUSDT | short | 2 | 0.03206100 | 0.03165000 / 12.8312 / 12.72 h | 11-10 15:44 at 0.03205900 | 11-10 15:44 at 0.03206100 / 0.0157 | -12.82 | -15.1079 |
| AKEUSDT | long | 4 | 0.01163200 | 0.01163200 / 0.1619 / 10.29 h | 10-31 11:25 at 0.01163300 | 10-31 11:25 at 0.01163200 / 0.1619 | +0.00 | -427.0460 |
| LYNUSDT | long | 1 | 0.02611000 | 0.02611000 / 0.0516 / 1.04 h | 11-08 06:09 at 0.02612000 | 11-08 06:09 at 0.02611000 / 0.0516 | +0.00 | -34.6743 |

**B-W10s10-ph750, m = 0** (positions in the groups `centre` / `gap`)

| coin | side | lots | floor | cache: price, `$`, silent hours | raw first print through the floor (UTC) | tape: filled / `$` | correction `$` | worst mark `$` |
|---|---|---|---|---|---|---|---|---|
| 1000000BOBUSDT | long | 10 | 0.01530000 | 0.02489000 / 3136.7804 / 86.05 h | 10-05 04:14 at 0.01531000 | 10-05 04:14 at 0.01530000 / 1.1777 | -3135.60 | -1436.0721 |
| AINUSDT | short | 2 | 0.05518000 | 0.05338000 / 32.6818 / 1.83 h | 10-04 06:39 at 0.05516000 | 10-04 06:39 at 0.05518000 / 0.0728 | -32.61 | -33.1620 |
| SAGAUSDT | short | 3 | 0.03137000 | 0.03085000 / 25.0710 / 6.31 h | 09-26 21:15 at 0.03136000 | 09-26 21:15 at 0.03137000 / 0.2170 | -24.85 | -5.0985 |
| AKEUSDT | short | 2 | 0.02729570 | 0.02729570 / 0.0004 / 2.97 h | 09-16 12:50 at 0.02729500 | 09-16 12:50 at 0.02729570 / 0.0004 | +0.00 | -74.5931 |
| MOVRUSDT | short | 1 | 1.84240000 | 1.84240000 / 0.0228 / 0.22 h | 10-04 08:11 at 1.84230000 | 10-04 08:11 at 1.84240000 / 0.0228 | +0.00 | -3.4183 |

**The BOB position of § 6.5 (thesis of this task): the cache's +2 463.14 `$` (8 lots, `r0-ph750`, B) / +3 136.78 `$` (10 lots, `W10s10-ph750`) is +1.06 / +1.18 `$` on the tape.** The raw print through the floor is 10-05 04:14 UTC inside the 86-h gap; the cache's exit print is 10-05 07:18 at 0.02489, three hours later and 62 % above the floor. The first (superseded) version of the reader gave the same +1.06 `$`.

The ten largest single corrections at m = 0 (unique positions, first part by label):

| part | coin | groups | cache `$` | tape `$` | correction `$` | cache silent hours | raw first floor print → cache exit (UTC) |
|---|---|---|---|---|---|---|---|
| B-W10s10-ph750 | 1000000BOBUSDT | centre+gap | 3136.7804 | +1.18 | -3135.60 | 86.05 | 10-05 04:14 → 10-05 07:18 |
| B-r0-ph750 | 1000000BOBUSDT | centre+gap | 2463.1447 | +1.06 | -2462.08 | 86.05 | 10-05 04:14 → 10-05 07:18 |
| A-W10s10-ph750 | IRYSUSDT | centre | 791.3270 | +0.13 | -791.20 | 122.74 | 10-24 15:31 → 10-29 01:12 |
| A-W10s10-ph500 | IDOLUSDT | centre+gap | 539.3103 | +0.06 | -539.25 | 42.03 | 11-01 03:28 → 11-02 10:38 |
| A-r0-ph0 | AGTUSDT | centre+gap | 500.6067 | +0.04 | -500.57 | 417.83 | 10-21 06:28 → 11-04 01:39 |
| A-r0-ph750 | AGTUSDT | centre+gap | 390.0490 | +0.00 | -390.05 | 416.43 | 10-21 06:28 → 11-04 01:39 |
| A-r0-ph500 | IDOLUSDT | centre+gap | 360.4724 | +0.04 | -360.44 | 42.03 | 11-01 03:28 → 11-02 10:38 |
| A-W10s10-ph750 | EVAAUSDT | open | -96.6672 | -368.87 | -272.20 | 0.00 | - → 11-07 14:59 |
| A-W10s10-ph500 | EVAAUSDT | open | -98.3279 | -370.20 | -271.88 | 0.00 | - → 11-07 14:59 |
| A-r0-ph500 | IRYSUSDT | centre | 266.2614 | +0.05 | -266.21 | 124.03 | 10-24 15:25 → 10-29 01:12 |

Positions where the tape is BETTER than the cache by more than 0.5 `$` (m = 0, unique): 55, Σ +7489.54 `$`; worse by more than 0.5 `$`: 74, Σ -13704.91 `$`.

**Fourth. The corrected T1 sums per month (the 8 choices summed per month and margin; `$` after fees; «tape» = the positions of the three groups read on the tape, the control rows unchanged; «without» = the money change with those positions removed from both sides, as the cache's own «change without the windows»).**

| month | m | change as cached `$` | change, the listed positions read on the tape `$` | change without the listed positions `$` |
|---|---|---|---|---|
| A | 0 | +17932.69 | +15288.61 | +11426.04 |
| A | 5 | +20829.42 | +16022.78 | +11788.41 |
| A | 10 | +11903.98 | +16630.21 | +9313.33 |
| B | 0 | +12758.43 | +7843.08 | +5037.53 |
| B | 5 | +11035.26 | +6631.15 | +4924.87 |
| B | 10 | +10653.28 | +7344.72 | +5441.06 |

Reading: A is lower on the tape by 2 644 `$` at m = 0 and 4 807 `$` at m = 5 and HIGHER by 4 726 `$` at m = 10 (the AINUSDT position above); B is lower by 4 915 / 4 404 / 3 309 `$`. Both months stay positive on the tape in every margin: positive parts per month (of 8, cached / tape / tape without BOB and QUSDT): A 7 / 8 / 8, 8 / 8 / 8, 6 / 8 / 8 and B 6 / 7 / 3, 5 / 7 / 2, 6 / 7 / 4 (m = 0 / 5 / 10).

**Fifth. With and without BOB and QUSDT (the two coins the critic named; T1 side only, tape reading).**

| month | m | cached | tape | tape without BOB | tape without QUSDT | tape without both | cached without both | BOB cached → tape | QUSDT cached → tape |
|---|---|---|---|---|---|---|---|---|---|
| A | 0 | +17932.69 | +15288.61 | +15288.61 | +10154.70 | +10154.70 | +12470.58 | +0.00 → +0.00 | +5462.11 → +5133.91 |
| A | 5 | +20829.42 | +16022.78 | +16022.78 | +10850.98 | +10850.98 | +13045.66 | +0.00 → +0.00 | +7783.76 → +5171.79 |
| A | 10 | +11903.98 | +16630.21 | +16630.21 | +11358.05 | +11358.05 | +4025.31 | +0.00 → +0.00 | +7878.67 → +5272.16 |
| B | 0 | +12758.43 | +7843.08 | +8012.47 | -723.04 | -553.65 | +843.14 | +3348.00 → -169.39 | +8567.28 → +8566.12 |
| B | 5 | +11035.26 | +6631.15 | +6791.75 | -874.71 | -714.12 | +124.02 | +3348.00 → -160.60 | +7563.23 → +7505.87 |
| B | 10 | +10653.28 | +7344.72 | +7496.18 | -233.60 | -82.14 | -330.16 | +3348.00 → -151.46 | +7635.44 → +7578.32 |

* **BOB (B only):** +3 348.00 `$` on the cache at m = 0 (8 choices) → −169.39 `$` on the tape; removing BOB from the tape reading moves B by +169.39 `$`. BOB was the whole gap flatterer of B.
* **QUSDT is not a gap artefact and it is B's whole tape result:** A +5 462.11 → +5 133.91, B +8 567.28 → +8 566.12 at m = 0. Without it the tape B is **−723.04 / −874.71 / −233.60 `$`** (m = 0 / 5 / 10) and positive (without both coins) in only 3 / 2 / 4 of 8 parts; A without QUSDT stays +10 154.70 … +11 358.05 `$`, positive in 8 of 8 parts at every margin.

| month | m | parts with a positive change: cached / tape / tape without both (of 8) |
|---|---|---|
| A | 0 | 7 / 8 / 8 |
| A | 5 | 8 / 8 / 8 |
| A | 10 | 6 / 8 / 8 |
| B | 0 | 6 / 7 / 3 |
| B | 5 | 5 / 7 / 2 |
| B | 10 | 6 / 7 / 4 |

**Sixth. The bar.** Model z (the critic's method: T1's pooled change over A + B per choice and margin, the R1′ draws as stored, sd recovered from the stored z; not a re-run):

| choice | m | z cached (bar) | z tape | z tape without both | above the bar: cached / tape / tape without both | both months positive: tape / tape without both |
|---|---|---|---|---|---|---|
| W10s10-ph0 | 0 | 1.18 (1.86) | 1.22 | 0.47 | False / False / False | True / False |
| W10s10-ph0 | 5 | 1.33 (1.86) | 1.03 | 0.44 | False / False / False | True / False |
| W10s10-ph0 | 10 | 1.75 (1.86) | 1.08 | 0.48 | False / False / False | True / False |
| W10s10-ph250 | 0 | 1.47 (2.12) | 1.29 | 0.38 | False / False / False | True / True |
| W10s10-ph250 | 5 | 1.40 (2.12) | 1.27 | 0.47 | False / False / False | True / False |
| W10s10-ph250 | 10 | 1.22 (2.12) | 1.29 | 0.55 | False / False / False | True / True |
| W10s10-ph500 | 0 | 0.48 (1.51) | 0.81 | 0.60 | False / False / False | True / False |
| W10s10-ph500 | 5 | 0.42 (1.51) | 0.86 | 0.58 | False / False / False | True / False |
| W10s10-ph500 | 10 | -0.91 (1.51) | 0.92 | 0.66 | False / False / False | True / False |
| W10s10-ph750 | 0 | 3.10 (2.03) | 1.51 | 0.72 | True / False / False | True / True |
| W10s10-ph750 | 5 | 3.02 (2.03) | 1.53 | 0.78 | True / False / False | True / True |
| W10s10-ph750 | 10 | 3.12 (2.03) | 1.55 | 0.75 | True / False / False | True / True |
| r0-ph0 | 0 | 1.32 (2.02) | 1.19 | 0.77 | False / False / False | False / False |
| r0-ph0 | 5 | 1.53 (2.02) | 1.01 | 0.73 | False / False / False | False / False |
| r0-ph0 | 10 | 1.67 (2.02) | 0.79 | 0.52 | False / False / False | False / False |
| r0-ph250 | 0 | 1.67 (2.21) | 1.33 | 0.76 | False / False / False | True / False |
| r0-ph250 | 5 | 1.40 (2.21) | 1.18 | 0.75 | False / False / False | True / False |
| r0-ph250 | 10 | 1.46 (2.21) | 1.45 | 1.02 | False / False / False | True / True |
| r0-ph500 | 0 | 0.88 (1.43) | 1.09 | 0.75 | False / False / False | True / False |
| r0-ph500 | 5 | 0.83 (1.43) | 1.10 | 0.74 | False / False / False | True / False |
| r0-ph500 | 10 | -0.55 (1.43) | 1.33 | 0.93 | False / False / False | True / False |
| r0-ph750 | 0 | 2.96 (1.90) | 1.47 | 0.86 | True / False / False | True / True |
| r0-ph750 | 5 | 3.20 (1.90) | 1.60 | 0.94 | True / False / False | True / True |
| r0-ph750 | 10 | 3.05 (1.90) | 1.61 | 1.01 | True / False / False | True / True |

choices above the bar (of 24 choice × margin rows): cached 6, tape 0, tape without BOB and QUSDT 0.

* **0 of 24 (choice, margin) rows are above the bar on the tape** (cache 6 of 24: the phase-750 pair, z 2.96 – 3.20 against 1.90 and 3.02 – 3.12 against 2.03). The pair's tape z is 1.47 / 1.60 / 1.61 (bar 1.90) and 1.51 / 1.53 / 1.55 (bar 2.03); the critic's model of the gap exits at the floor gave 1.40 – 1.53 and 1.63 – 1.65. All 24 tape z lie between 0.79 and 1.61 against bars 1.43 – 2.21. **None of the 8 choices clears the bar after the correction.**
* **Label by the registered rule (PS-1430 unchanged): not V1** (V1 needs ≥ 75 % of k ≥ 4 choices above the bar: 0 of 8 at each margin); VC (below the low bar in ≥ 75 % of the choices) is **impossible: the low bar is below 0** (`r1p_p5` < `r1p_mean` in 48 of 48 parts of `exitt1.csv`, (mean − p5) / (p95 − p5) between 0.43 and 0.62, and the worst `z` of 3 margins is lower still), and all 24 tape `z` are above 0 (critic's AMEND, § 6.9 measures the low bar: −2.09 … −4.05); so **V0**. Both months positive in the same choice on the tape: 21 of 24 rows (not in the three `r0-ph0` rows). This is a direction, not a closure (В-282).

**What the tape read does not say (not counted unless marked).**

* **F4 (c) is not read in this section: the R1′ carried legs stay on the cache here.** The comparison above is T1 on the tape against R1′ draws on the cache. § 6.9 reads them on the tape (R1′ tape table entries, the same 500 draws): 0 of 24 rows above the bar still, V0; the size of the move was ×1.64 for V1 in the critic's model, and is ×2.29 with the R1′ on the tape.
* The «without BOB and QUSDT» z is a bound against T1: the R1′ mean still contains the two coins (the R1′ draws are not stored per coin).
* The 8 choices share coins and days: the 24 rows are not independent; the month split is the only near-independent replication, and A and B are 1 month each. 70 open rows are still open at the month end on the tape; their marks are part of the sums above and can change by the day after.
* A fill at the first print more than half a tick through the order is the walker's own rule: the queue position, the size of the print and the fill of a partly filled order are not modelled; fills of the cache and the tape follow the same rule.
* The capital the % column does not count (§ 6.6) is untouched by this read.

### 6.9 The worst marks of the carried legs and the R1′ on the tape (В-345, critic AMEND of § 6.8 and F4 c; no-run split from `t1/tape/exittape-rows.tsv`; reader pass on srv, units `tk1125-exit-f4c`, rc 0, `exitmae` 39.6 s + `exitr1p` 197.0 s wall; `t1/tape/worst/`, `t1/tape/f4c/`)

**Count, not a verdict (my reasoning; the critic's reading of § 6.9 is not yet recorded).** Label by the registered rule, PS-1430 unchanged: **V0**; a direction, not a closure (В-282). Owner words that decide the reading: «видишь в сделке конкретный провал… за пару минут!» · «вот тебе тейки на тесты» (В-345).

**Critic record on § 6.9** (`docs/research/reviews/tk1125-critic-2026-12-19-exit-t1-f4c.md`, AMEND, V0 stands, ×1.34 is right): applied below — the coin cut as the fuller account, no «in-window» part, the timing of the drawdowns and what they are (squeezes after the base close, not the entry drop), the sd note, the sign of the R1′ move, the depth-stop grid as the next test.

**What the critic's AMEND changed in § 6.8** (text only; the numbers of § 6.8 stand): the VC line (low bar below 0, V0); the F4 c bullet (read here, ×1.64 → ×2.29); the m-pattern (two single positions); the 161 against 160 and the fills at the floor in 1 337 of 1 337 rows; the plain `$` per choice and the worst marks below.

**First. Plain `$` per choice (the unit of the money: one part = one month × one choice; mean of the 8 choices; tape reading of T1; «gain» = T1 − base on the touched coins' windows, after fees).** The 8-choice sums of § 6.8 repeat the shared positions up to 8 times; a strategy runs one choice.

| month | m | gain as cached | gain on the tape | − R1′ cache mean | − R1′ tape mean | R1′ sd (cache → tape, model of the draws) | choices with a positive gain, of 8 |
|---|---|---|---|---|---|---|---|
| A | 0 | +2 242 | +1 911 | +2 985 | +2 706 | 2 537 → 2 749 | 8 |
| A | 5 | +2 604 | +2 003 | +2 936 | +2 659 | 2 460 → 2 613 | 8 |
| A | 10 | +1 488 | +2 079 | +3 007 | +2 805 | 2 448 → 2 580 | 8 |
| B | 0 | +1 595 | +980 | +817 | +582 | 1 447 → 1 492 | 7 |
| B | 5 | +1 379 | +829 | +714 | +494 | 1 625 → 1 722 | 7 |
| B | 10 | +1 332 | +918 | +890 | +651 | 1 553 → 1 663 | 7 |

R1′ mean per choice, cache → tape: A −1 074 → −795 / −933 → −656 / −928 → −726; B +164 → +398 / +115 → +335 / +28 → +267 (m = 0 / 5 / 10). The base alone makes +2 299 … +2 344 in A and +640 … +795 in B per choice. (The sd column is the model (p95 − p5) / 3.29, but the draws are heavy-tailed and `z` uses their own sd: A-r0-ph500 m = 10 on the tape has sd 3 624 against the model 2 689, about 1.35×; the column understates it, critic 4.) The gain against the R1′ mean is 1.18 / 1.19 / 1.23 sd of one choice's R1′ draws in A (0.98 / 1.02 / 1.09 against the R1′ tape) and 0.56 / 0.44 / 0.57 sd in B (0.39 / 0.29 / 0.39): in neither month is it separable from the delayed-exit control at the bar.

**Second. The split by worst mark (no run; `t1/tape/worst/worst-split.md`, `worst-split.tsv`, `worst-positions.tsv`; Rust `alpha-wick exitworst`, `src/wickwalk/exitworst.rs`; output equals the first Python pass in 4 of 4 files, 0 differing lines; run `run_exitworst.sh`, 0.3 s).** The set S = every row whose worst mark on the tape is below −(lots × 500 `$`), group rows and control rows. In A it is 14 unique positions, all shorts: AGTUSDT 8 (3 – 6 lots), IRYSUSDT 3 (1 – 4 lots), UAIUSDT 3 (2 – 4 lots); 17 / 17 / 19 rows at m = 0 / 5 / 10 (11 / 11 / 13 group rows, the critic's count, and 6 AGTUSDT control rows). In B: none (the worst mark of B on the tape is −1 686 `$`, below its notional). The gain of a position over the base = its tape `$` − the base's own close of the same lots; the coin cut = the coin's cached change + the tape corrections of its group rows (as § 6.8 «fifth»).

| month | m | gain on the tape | without the positions of S | without the coins of S (AGTUSDT, IRYSUSDT, UAIUSDT) | without QUSDT | choices with a positive gain: tape / without S / without their coins / without QUSDT |
|---|---|---|---|---|---|---|
| A | 0 | +1 911 | +933 | +2 177 | +1 269 | 8 / 6 / 8 / 8 |
| A | 5 | +2 003 | +1 024 | +2 263 | +1 356 | 8 / 6 / 8 / 8 |
| A | 10 | +2 079 | +727 | +2 333 | +1 420 | 8 / 6 / 8 / 8 |
| B | 0 | +980 | +980 | +980 | −90 | 7 / 7 / 7 / 2 |
| B | 5 | +829 | +829 | +829 | −109 | 7 / 7 / 7 / 3 |
| B | 10 | +918 | +918 | +918 | −29 | 7 / 7 / 7 / 3 |

* **A, position cut: the gain halves** (+1 911 → +933, +2 003 → +1 024, +2 079 → +727 per choice) and stays positive in 6 of 8 choices; the 8-choice sums: +15 289 / +16 023 / +16 630 → +7 467 / +8 189 / +5 819. The critic's group-only carried leg reproduces: +3 863 / +4 234 / +7 317 `$` against the base (8 choices), of which +5 668 / +5 672 / +8 642 `$` sits in the group rows beyond their notional and −1 805 / −1 438 / −1 325 `$` in the rest.
* **A, coin cut: the gain does not fall, it rises** (+2 177 / +2 263 / +2 333 per choice, 8 of 8): the whole change of those three coins over the base is −266 / −260 / −254 `$` per choice (−2 126 / −2 081 / −2 032 for the 8). The three squeezed coins net −266 / −260 / −254 `$` per choice for T1: the carried squeezes win back +978 `$` per choice (the band beyond the notional, m = 0, below) and lose the base's later trades on the same coins, because removing a coin removes its T1 − base difference on both sides. Traced in one part only (the critic's record: A-W10s10-ph0 m = 0, AGTUSDT): the two held shorts give +742.6 over the base, the base's other AGTUSDT trades make +2 410.2 and T1's make +756.8 (the held positions take 6 and 15 joins), so the coin as a whole is −910.8 on the tape; the other parts are not traced. A's gain sits on the other coins: +2 177 … +2 333 per choice without the three coins and +1 535 … +1 674 without QUSDT too (critic, 8 of 8), the position cut halves it only because it leaves the base's forgone trades in.
* **B, QUSDT: the gain is QUSDT** (−90 / −109 / −29 `$` per choice without it, positive in 2 / 3 / 3 of 8 choices; with it +980 / +829 / +918, 7 of 8). The tape moved QUSDT by about 0 in B (+8 567.28 → +8 566.12 at m = 0).
* **A without QUSDT** is +1 269 / +1 356 / +1 420 per choice (8 of 8), as the critic counted.

**Third. The worst drawdown of each position of S in time («конкретный провал… за пару минут»; `t1/tape/worst/exitmae.tsv`, reader `alpha-wick exitmae`: the raw prints from the base exit to the end of the tape walk; minutes after the base exit; prices in % of the average entry).**

| month | coin | side | lots | notional `$` | worst mark `$` (% of notional) | worst at, min | first beyond the notional, min | minutes beyond the notional: total / longest run (prints) | largest adverse move in 1 / 2 / 5 / 10 / 60 min, % of the entry price |
|---|---|---|---|---|---|---|---|---|---|
| A | AGTUSDT | short | 3 | 1 500 | −2 816 (−188 %) | 1 738.4 | 15.8 | 2 000.5 / 1 631.6 (2 825 757) | 62.8 / 66.5 / 67.0 / 74.7 / 94.8 |
| A | AGTUSDT | short | 4 – 6 (7 positions) | 2 000 – 3 000 | −2 366 … −3 595 (−118 … −121 %) | 1 551.7 | 1 537.4 or 42.8 | 3.2 – 3.4 / 2.0 – 3.2 (79 273 – 101 281) | 37.1 – 37.5 / 38.2 – 38.6 / 59.2 – 59.9 / 63.5 – 64.2 / 89.5 – 90.6 |
| A | IRYSUSDT | short | 1 / 3 / 4 | 500 / 1 500 / 2 000 | −4 392 / −13 326 / −17 346 (−878 / −888 / −867 %) | 156.9 | 2.6 | 236.8 / 240.3 / 230.5 (longest 185.2 / 185.3 / 184.3; 7.4 M prints) | 386.0 / 390.0 / 381.6 → 481.9 / 486.9 / 476.5 (5 min) → 755.2 / 762.9 / 746.6 (60 min) |
| A | UAIUSDT | short | 2 / 3 / 4 | 1 000 / 1 500 / 2 000 | −2 102 / −2 995 / −3 925 (−210 / −200 / −196 %) | 2 271.4 | 1 386 – 1 390 | 737.2 / 705.7 / 688.9 (longest 432.3 / 272.0 / 271.5; 0.33 M prints) | 43.3 / 41.8 / 41.4 (1 min) → 53.7 / 51.9 / 51.3 (2 min) → 99.6 / 96.3 / 95.2 (60 min) |

* **IRYSUSDT is the «провал»: +382 … +390 % of the entry price inside ONE minute**, +477 … +487 % in 5 minutes, the mark passes the whole notional 2.6 minutes after the base exit and stays beyond it 184 – 185 minutes in one run (7.4 M prints: a sustained squeeze, not one print), 230 – 240 minutes in all; worst −17 346 `$` on 2 000 `$` at minute 157. The 4-lot position is touched only at m = 10: T1 held it and filled at the floor for +2.08 `$` where the base closed it at −1 479.47 `$` (+1 481.55 per part; the critic's +2 967 of the A rise from m = 0 to m = 10 is this coin: +2 712.9 → +5 679.4 `$` of carried gain over the base, 8 choices).
* **AGTUSDT (7 of the 8 positions) is a three-minute spike**: +37 % inside one minute and +60 % in 5, beyond the notional 3.2 – 3.4 minutes in all (80 – 100 k prints), then back; the 8th AGTUSDT position (3 lots) stays beyond the notional 33 hours (2 000 minutes) and reaches −188 %.
* **UAIUSDT**: +41 – 54 % in 1 – 2 minutes, beyond the notional 11 – 12 hours in all (longest run 4.5 – 7.2 hours).
* **When the fast move happens (critic 3).** IRYSUSDT: a 5-minute run-up at minutes 152 – 157 after the base exit, the largest 1-minute move (+382 … +390 %) at minute ≈ 158. AGTUSDT: the first spike at minute ≈ 38 – 43 (+60 % in 5 minutes, +37 % in 1). UAIUSDT: at hour ≈ 23 (+41 … +43 % in 1 minute, +51 … +54 % in 2). The speed matches «за пару минут»; **the object does not: these are shorts squeezed upward 0.04 – 38 hours AFTER the base had closed, inside T1's carry — the cost of the floor, not the entry drop the owner pointed at (BULLAUSDT, 3 minutes, −12.75 `$` in the base trade; that is T2, not read here).**
* **There is no «in-window» part (critic 1, correcting § 6.9's first version and the critic's own earlier record).** All 1 337 rows are held past the base close: the 590 control rows too (median hold 103 min in A, 109 – 148 min in B, up to 6 138 min; AGTUSDT control rows reach −120 % of the notional). On the tape the control rows give +12 332 / +12 518 / +12 687 (A) and +10 415 / +10 495 / +10 540 (B, 8 choices); the group rows +3 863 / +4 234 / +7 317 and +2 806 / +1 706 / +1 904. So essentially all of T1's gain is carried past the base close, and a cap on the hold at the base exit returns T1 to about the base.
* **Where the gain sits (m = 0, per choice, gain over the base by the worst mark as a share of the row's notional; all 1 337 rows; counts, not a cut):** A ≤ 50 %: +1 475, 50 – 100 %: −428, beyond 100 %: +978; B ≤ 50 %: +1 693, 50 – 100 %: −40, beyond 100 %: 0. By the hold: A ≤ 4 h +679, 4 – 24 h +1 269, > 24 h +952, still open at the month end −876; B +536 / +965 / +533 / −382. The gain sits in every hold band (no cut point for a time limit, and В-333 has no exit time-out); in both months the rows that never fell past half their notional carry the gain and the 50 – 100 % band loses, a split a depth stop could use. The 50 % is read on these data: a stop would be pre-registered as a grid (25 / 50 / 100 % of the notional), the stop filling at the next raw print after the trigger (IRYSUSDT moves 380 % in one minute), the same stop on R1′; adopting a stop is the owner's risk decision.

**Fourth. F4 (c): the R1′ carried legs on the raw tape (`alpha-wick exitr1p`, 48 cells = 16 parts × 3 margins; `t1/tape/f4c/exitr1p-z.tsv`, `-parts.tsv`, `-carried.tsv`, `-check.txt`).** The R1′ table entries (every touched position × every delay of the part's pool) whose exit lies beyond the base window or never comes were walked on the continuous tape by the same rule as the cache (centre alone, first print more than half a tick through it, none before the month end = open at the last raw print), with the same 500 draws (same seed per part, margin and coin). 10 460 touched positions, 2 302 844 table entries, of them 322 743 carried (14.0 %); 235 135 of those differ from the cache by more than 0.5 `$`; the in-window entries are not read again (the 590 control rows of § 6.8 reproduced the cache to 0.00 `$`).

* **Checks (measured).** The table entries rebuilt here give the stored `r1p_mean` of `exitt1.csv` to 0.0000 `$` in all 48 cells, the draws equal the stock `r1p_draw` to 0.000000 `$`, and the cache `z` and `bar` reproduce to 0.0000 (max difference over the 24 rows). So the pass reads the same R1′ and changes only the carried entries.
* **The R1′ moves up on the tape** (mean per choice, cache → tape: A −1 074 → −795 / −933 → −656 / −928 → −726, B +164 → +398 / +115 → +335 / +28 → +267), and its sd grows (A 2 537 → 2 749 …). The cache booked the carried R1′ legs worse than the tape does, the same direction as for T1's open positions.
* **0 of 24 rows are above the bar** with T1 on the tape against the R1′ on the tape (the bar from the redrawn draws: 1.54 – 2.59); T1 on the tape against the R1′ cache gave 0 of 24 in § 6.8, so the count is the same; both months positive on the tape: 21 of 24 rows. Tape `z` against the tape R1′: 0.65 – 1.70 (against 0.79 – 1.61 before); the low bar −2.09 … −4.05, so no row is below it (VC impossible, measured). Label **V0** at each margin (above the bar 0 of 8, with both months positive 0 of 8).
* **What it takes for V1 now: `z` ×2.29** in the 6th choice (best margin of each choice; ×1.64 in the critic's model with the R1′ on the cache). The nearest rows: `r0-ph750` m = 10 (`z` 1.70 against 1.98, ×1.17), `W10s10-ph750` m = 10 (×1.28), `r0-ph500` m = 10 (×1.34); **`r0-ph500` is not the nearest any more**: its `z` fell from 1.33 to 1.14 and its bar rose from 1.43 to 1.54, so it needs ×1.34 at m = 10 (×1.73 at m = 5, ×1.78 at m = 0), not ×1.08 as the critic's model had it. The ranking of choices changed, the label did not. R1′ on the tape rises (`r0-ph500` m = 10: mean −1 588 → −1 060, sd 3 716 → 3 868), so the gap T1 − R1′ falls and `z` falls (1.33 → 1.14); the critic's model of § 6.8 had the sign wrong (it kept the R1′ on the cache, 1.428 / 1.333 = ×1.07).

| choice | m | z cached (bar) | z tape T1 against R1′ cache | z tape T1 against R1′ tape | bar on the R1′ tape | z needed for the bar | above |
|---|---|---|---|---|---|---|---|
| W10s10-ph0 | 0 | 1.18 (1.86) | 1.22 | 1.17 | 2.28 | ×1.95 | false |
| W10s10-ph0 | 5 | 1.33 (1.86) | 1.03 | 0.94 | 2.28 | ×2.44 | false |
| W10s10-ph0 | 10 | 1.75 (1.86) | 1.08 | 1.01 | 2.28 | ×2.25 | false |
| W10s10-ph250 | 0 | 1.47 (2.12) | 1.29 | 0.74 | 2.49 | ×3.37 | false |
| W10s10-ph250 | 5 | 1.40 (2.12) | 1.26 | 0.82 | 2.49 | ×3.05 | false |
| W10s10-ph250 | 10 | 1.22 (2.12) | 1.29 | 0.84 | 2.49 | ×2.97 | false |
| W10s10-ph500 | 0 | 0.48 (1.51) | 0.81 | 0.65 | 1.73 | ×2.66 | false |
| W10s10-ph500 | 5 | 0.42 (1.51) | 0.86 | 0.65 | 1.73 | ×2.66 | false |
| W10s10-ph500 | 10 | -0.91 (1.51) | 0.92 | 0.75 | 1.73 | ×2.29 | false |
| W10s10-ph750 | 0 | 3.10 (2.03) | 1.51 | 1.36 | 2.11 | ×1.55 | false |
| W10s10-ph750 | 5 | 3.02 (2.03) | 1.53 | 1.49 | 2.11 | ×1.41 | false |
| W10s10-ph750 | 10 | 3.12 (2.03) | 1.55 | 1.64 | 2.11 | ×1.28 | false |
| r0-ph0 | 0 | 1.32 (2.02) | 1.19 | 0.98 | 2.15 | ×2.19 | false |
| r0-ph0 | 5 | 1.53 (2.02) | 1.01 | 0.78 | 2.15 | ×2.75 | false |
| r0-ph0 | 10 | 1.67 (2.02) | 0.79 | 0.78 | 2.15 | ×2.74 | false |
| r0-ph250 | 0 | 1.67 (2.21) | 1.33 | 0.89 | 2.59 | ×2.90 | false |
| r0-ph250 | 5 | 1.40 (2.21) | 1.18 | 0.77 | 2.59 | ×3.37 | false |
| r0-ph250 | 10 | 1.46 (2.21) | 1.45 | 0.87 | 2.59 | ×2.97 | false |
| r0-ph500 | 0 | 0.88 (1.43) | 1.09 | 0.86 | 1.54 | ×1.78 | false |
| r0-ph500 | 5 | 0.83 (1.43) | 1.10 | 0.89 | 1.54 | ×1.73 | false |
| r0-ph500 | 10 | -0.55 (1.43) | 1.33 | 1.14 | 1.54 | ×1.34 | false |
| r0-ph750 | 0 | 2.96 (1.90) | 1.47 | 1.47 | 1.98 | ×1.34 | false |
| r0-ph750 | 5 | 3.20 (1.90) | 1.60 | 1.44 | 1.98 | ×1.38 | false |
| r0-ph750 | 10 | 3.05 (1.90) | 1.61 | 1.70 | 1.98 | ×1.17 | false |

**What § 6.9 does not say (not counted unless marked).**

* The cut «without the positions of S» takes the carried leg of a position out of the gain; it does not remove the days the position blocked or the fills after it (the coin cut does, and it moves the other way: the cause of the difference is not traced).
* The minutes of the drawdown are from the base exit of the position (the start of T1's carry), on the raw prints; the prints are the store's, not an order book: a mark is the last trade, and the fill of a short at the squeeze is not modelled. 4.8 × the entry price in one minute (IRYSUSDT) was kept for 7.4 M prints, so it is not one bad print; whether the market could be traded at that price is not counted.
* 313 of the 10 460 touched positions (9 422 of 322 743 carried entries, 2.9 %) have a missing day file inside their span: a hole could hide a print through the order.
* The 24 rows share coins and days and are not independent; A and B are one month each. The sd is a model of the 500 draws ((p95 − p5) / 3.29 of the stored table), the bar and `z` come from the redrawn draws.
* T1's own tape result is the one of § 6.8; this section changes only the R1′ arm and the way the gain is cut.
