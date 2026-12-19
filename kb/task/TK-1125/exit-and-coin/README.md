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
