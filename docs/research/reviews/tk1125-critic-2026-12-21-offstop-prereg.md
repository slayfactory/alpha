# TK-1125 critic: pre-registration PS-1448 (OFF + tight stop vs MACD C2 / C4 at equal drawdown), 21.12.2026

Object: `kb/task/TK-1125/macd-exit/offstop-prereg.md` and Chronicle PS-1448 on branch `t3/tk1125-macd-off-stop-prereg` @ 76415af70; launcher `tools/p42/tk1125/offstop_run.sh`, `offstop_srv.sh`, `offstop_cells.py`. Hint source: `docs/research/reviews/tk1125-turbo-critic-2026-12-21-macd-combos-result.md` (@ 18adca70f) § 2 a.

**Verdict: FIX (6 items below, all text / print additions; no re-design, no extra pass time except item 4, which is optional).** The design (paired draws, both-host conjunction, cost rows, c0 reproduction gate, S* named before the run, «partly» as the cap without X) is sound.

Scope vs owner words: «в процентах, просадке и перехаях речь тут» — percent and drawdown are in the label, new highs are only printed (item 1). «после каждой лимитки … очень короткий, без стопа» — met: the stop is disarmed during G, restarted by every fill of the side, G 5 / 10 s are in the grid, S* is G 10 s (В-353 item 1). «нахуя без макди» — the test is framed as a reference, but one decision branch spends a held-back month on the non-MACD line (item 5).

False positive: «tight stop above» could rest on S* being best of 15 on H-J (selected after grid 1) and on the 23 Oct day (66 % of draws); guarded by the H-H replicate, the X row and the defaults read first; X built after the run needs item 6.
False negative: c1 prices 2 ticks only and C2 / C4 Only exit 100 % taker vs about 53 % for S* (2 040 of 3 840 lots, H-J), so a low slip favours C and can hide a stop lead; item 4. New highs (`hi_days`) outside the label can hide an owner-axis difference; item 1.
Drop basis: 5 conditions (stop level, G, cost rows, equal-DD scale, row without 23 Oct), 0 checked as detectors, 5 only label (none removes a trade, § 7).

Speed first: 696 cell-phases, model 10 – 15 min (36 s + 0.48 – 0.91 s a row × 87, × 8 passes; arithmetic checked: 77.8 – 115.2 s a pass, stop rule 2 × 115.2 = 230 s). No objection.

## Counts checked

- Rows: 1 OFF + 24 tails + 2 best + 2 default = 29 a cost row; × 3 = 87; × 8 passes = 696. Views: 4 C × 3 costs + 3 OFF views = 15. E-labels: 24 tails × 4 C × 3 costs × 2 hosts = 576. Against OFF: 28 × 3 × 2 = 168. New strings: 174 − 2 − 38 (19 c0 repeats a host) = 134. All match the text.
- The tail string in `offstop_cells.py` is `ihs=X;sg=G` only; `sr=w;sp=1` are not written. If they are engine defaults the c0 gate (each grid-2 tail = its grid-2 `book_key`) proves it; if not, the gate fails before any table. Guarded, no fix.

## Findings

1. **New highs are not in the label (owner axis).** The label uses E (return at equal drawdown), M (month calmar) and X. `hi_days`, `gap_max_h` are printed only. Both are invariant under the linear lot scale (equity = D0 + k · pnl(t) makes its new highs at the same times), so they compare S and C directly at equal drawdown with no extra assumption. Fix: add to § 6 a printed, pre-stated direction per (host, C): `hi_days`(S*) vs `hi_days`(C) and `gap_max_h`, with the words «new highs agree / disagree with E»; when they disagree, the label carries that line. Not a label gate (that would add a fourth condition to an 8-comparison primary), but stated before the run.

2. **Two drawdown measures are mixed.** E scales by `dd_usd` (marked, $). The hint's «return / max DD 9.45 against 7.23» and the X / M conditions use `calmar` / `calmar_month`. They do not agree on the record's own numbers: the multiples at OFF's drawdown give S* / C2 best = 3.80 / 2.75 = 1.38, the R / DD ratio gives 9.45 / 7.23 = 1.31 (H-J); H-H 2.38 / 1.37 = 1.74 vs 10.01 / 5.71 = 1.75. So `calmar` is not `ret_pct / dd_usd`-equivalent (likely % of the running peak). Fix: name in § 5 which drawdown each of E, M, X uses, and use one ($ marked worst-print) for X; print both if the tables have both.

3. **X metric and tie are not named.** § 6 says «X: S* ≥ C» without the quantity. Fix: «X = return / `dd_usd` at the median phase, point value, on the 78-day path without 2026-10-23; equal counts for neither (both labels then fall to "partly")», consistent with the D rule's «ties neither». Same for M: «a tie counts for S» contradicts that rule; count ties separately and print them (with float month calmars a tie is improbable, so this costs nothing).

4. **Cost asymmetry is not printed.** C2 / C4 «Only» exit 100 % by taker MACD signal; OFF + S* exits about 53 % taker on H-J (2 040 of 3 840 lots, the record). c1 = 2 ticks, c2 changes only the delay, so slippage stress hits C harder than S and the label direction can depend on it. Ticks in bps differ by coin (fast low-price coins have coarse ticks). Fix (print, no new pass): per row the taker exit count and the median / p95 realized exit slip in bps. Optional (+1 cost row, ≈ +33 % pass time): a c3 `ml=100;mt=5` slip stress.

5. **Branch «tight stop above» spends a held-back month on the non-MACD line.** В-353 item 3: MACD first, old exits only baselines; owner «нахуя без макди». Fix: in § 2 the «tight stop above» branch routes to MACD + stop at G 5 s (the stop as an add-on, the one place it arms under a MACD hold) and the next MACD variants read against S*; the check month is spent on the frozen MACD line, with S* only as its reference. Recommended (not required): add C2 / C4 best + `ihs=0.1;sg=5` (and X 0.3 %) as 2 – 4 rows a cost row in this same run; it is the owner's combo «макди + стоп», costs about 4 – 8 % of pass time, and answers the add-on question without a second run.

6. **`--drop-day` is written after the data are seen.** Its spec is fixed (`risk::compose_without` from `risk-days.tsv`), so the reading is valid without it (capped at «partly», § 6 — correct). Code written after the run needs an acceptance check fixed now. Fix: in § 5 X, before the reading: (a) `--drop-day` on a day outside the window equals the full row bit for bit; (b) dropping 2026-10-23 reproduces the record's OFF R / DD 6.58 (H-J) / 6.41 (H-H) and C2 best 7.23 / 5.71 at c0 (in the record's DD measure, see item 2); (c) a verifier reads it before the X condition is used.

## Points checked, no fix

- Grace grid vs «очень короткий»: G 5 / 10 s are the owner's range; 30 / 60 s continue PS-1442. G 5 s is an unbracketed corner below; if S at G 5 s beats G 10 s, it is printed as a corner, which § 6 «surface» already covers (8 neighbours, ≥ 4 = surface). On H-H the hint tail G 60 s is the upper corner; printed beside S*, not primary. Fine.
- Equal-DD by lot scaling: linear, labelled as such; k per draw and per phase, paired days. A draw with small `dd_usd`(S) inflates k (ratio estimator, upper tail); the label reads the lower end `off_eq_lo`, which this bias touches least. Print the 5 / 50 / 95 % of k beside E (recommended).
- Noise: 23 Oct is in 66 % of draws and is OFF's whole max drawdown, not C2 best's (C2 best R / DD 7.23 with and without it), so vs C the day matters less than vs OFF; the X row covers the rest. The «band wider than the 2.2 gap → undecided, a result» line is right.
- Trials: primary 8 (4 C × 2 hosts at c1 on S*), S* best of 15 on H-J, C best selected on the same months; H-H is the out-of-host replicate for S* at G 10 s (selected on H-J only); defaults read first. Disclosed in § 7. Fine.
- Label partition (above / partly / undecided) is complete and exclusive; «hosts disagree» printed. Labels, no closure (В-282). Fine.
- Launcher: guard refuses a tree without `TakerFill`, the D axis, or with `share <= 1.0 - DD_SHARE`; one unit; passes under the engine lock; OFF gate before tables. `offstop_srv.sh` prints «TABLES FAILED» but exits 0 when a view fails — the reader must grep `run.log` (minor).

Status: FIX 1 – 6 in the pre-registration text (an amendment section if PS-1448 is already frozen: it was written «до счёта» and is immutable, so the fixes go in as `psec add --prereg` before the run).

## Re-check after amendments PS-1450 / PS-1451 (21.12.2026)

Object: Chronicle PS-1450, PS-1451; branch `t3/tk1125-macd-off-stop-prereg` @ 526bc488f (`src/wickentry/retune/offstop_tables.rs`, its tests, `tools/p42/tk1125/offstop_cells.py`, `offstop_srv.sh`, `offstop_run.sh`).

**Verdict: FIX (2 new items, both from the added MACD + stop rows; fixes 1 – 4 and 6 landed as intended, fix 5 landed in text but rests on the 2 new items).**

Scope vs owner words: «в процентах, просадке и перехаях речь тут» — now all three are in the label (new highs lower an «above» label to «partly»). «нахуя без макди» — the check month goes to the frozen MACD line (A 5). «очень короткий, без стопа» — unchanged, met.
Speed first: 132 rows × 8 = 1 056 cell-phases, model 13 – 21 min, stop rule 2 × (36 + 0.91 × 132) = 312 s; arithmetic checked. No objection.

### Fixes 1 – 6

1. New highs — **landed.** `hi_side`, `gap_side` (shorter gap better, via `side(-a, -b)`), `nh_side` (one tie falls to the other measure, opposite = split), `new_highs_vs_e` against the sign of the point E. Invariance under the linear lot scale holds. Fine.
2. One drawdown — **landed.** E, M, X all on `dd_usd`; per phase then median. The aggregation explanation (median of ratios vs ratio of medians: OFF 2.598 vs 2.561, S* 9.450 vs 9.537, C2 7.233 vs 7.230) accounts for my 1.38 vs 1.31. `calmar_month` is the block's own worst-print $ drawdown (`risk.rs:17`), the same measure. Fine.
3. X / M named, ties neither — **landed.** `TIE = 1e-9`, `months_cell / ref / tie` separate, a month without drawdown → ±∞ by sign. (Edge: a phase median over +∞ and −∞ is NaN and the month is uncounted; harmless with the ≥ 2 of 3 rule.)
4. Taker share, slip, c3 — **landed.** `is_taker` = how 1 / 3 / 4 / 30 – 32; slip against the c0 twin of the same lot key, both taker; c3 = `ml=100;mt=5` in `COSTS`; «the cost moves the label» c1 vs c3. `slip_n` is printed, so the matched-lot subset is visible. Fine.
5. Routing MACD first — **landed in text** (A 5), but the step it routes to («C2 or C4 … plus its best stop add-on») depends on new items 1 – 2 below.
6. `--drop-day` checks — **landed.** (a) unit test + run-time `--drop-day 2026-12-31` in `offstop_srv.sh`; (c) reconciliation in `offstop.md`; (d) verifier. (b) is not yet run: the card's Next (2) runs it on the combos grid before the run — it must be done before the launch, as the text says.

False positive / false negative lines (C): present. The 8-of-15 rule is a breadth rule, not a multiplicity correction (the 15 tails share books and move together); it still guards against an isolated selected peak. See recommendation R1.

### New findings

N1. **The MACD + stop rows are not compared as B 2 promises.** B 2: «read against their no-stop twin, against OFF + the same stop and against S*. The E-label is printed for each.» In the code: `view_rows` puts into a `<cost>-<C>-<setting>` view only role `stop` rows, so a `combo` row never gets the paired band E-label against its no-stop twin; `offstop-tables` takes as references only role `off` and `combo0`, so the pairs file has the combo row against its twin as a point E only (no band), and nothing against OFF + the same stop or against S*. Fix: either add the 4 `combo` rows to their twin's view under a distinct role (so the 24-tail surface counts are not inflated) and add OFF + same stop / S* as references in `offstop-tables`, or amend B 2 to what is produced (point E vs twin, band only vs OFF in the `-off` view).

N2. **«Its best stop add-on» has no selection rule, and the trial count misses these comparisons.** A 5 sends the check month to «C2 or C4 … plus its best stop add-on» — a choice among 4 rows (2 stops × 2 C) made after the run, with no rule. Fix: name it before the run, e.g. at c1, the add-on whose E-label against its no-stop twin is «stop above» on both hosts, the larger point E if both; none qualifies → the frozen line has no stop; disclose it as best of 4. Count: `offstop-pairs` writes 5 references × 32 cells × 4 costs × 2 hosts = 1 280 comparisons; D states 768 + 256 = 1 024 — add the 256 (combo0 and combo rows against the C references) or say they are printed and not read.

### Recommendations (no fix)

R1. The printed «1.2 expected of 24 under no effect (5 % one-sided)» assumes independent tails; print «independence assumed, tails share books» beside it.
R2. Check (b) compares with the record's 6.58 / 6.41 / 7.23 / 5.71, numbers from the record's own script, whose aggregation (A 2) may differ from `x_calmar`'s median of ratios. If (b) misses by more than 0.01, print both aggregations before calling it a code fault.

State (not a protocol item): the branch does not contain 45167a829 (it merged 464a911f7); `offstop_run.sh` refuses it until that lands — correct. The gate (227 tests, lint budget 51 > 8 red) was run on the 464a911f7 merge and must be re-run after 45167a829 is in.

Status: FIX N1 – N2 (a further amendment `psec add --prereg` before the run, plus the view / reference change for N1 if the comparisons are kept).

## Re-check 2 after amendment 3 PS-1452 (21.12.2026)

Object: Chronicle PS-1452; branch `t3/tk1125-macd-off-stop-prereg` @ 8200cece0 (`offstop_tables.rs` `pair_plan` / `RefKind`, its tests, `offstop_cells.py` `<cost>-sstar` views, `combos_tables.rs:975-990` read for the `twin_*` / `stop_*` references).

**Verdict: FIX (1 item, the S-part sensitivity row only; N1 and N2 closed, the trial count is right).**

Scope vs owner words: «в процентах, просадке и перехаях речь тут» — the main label is unchanged and keeps all three. «по лин … нет такого объёма», «ake такая же хуйня» — answered by two sensitivity rows; S-coin is fully fixed, S-part is not (N3).
Speed first: 4 new views are table steps on stored passes; the sensitivity set is one more set of 8 passes (model 13 – 21 min), both filters in one set. No objection.

False positive: the add-on pick at c1 needs `twin_eq_lo` > 0 on both hosts, best of 4, disclosed; under no effect about 0.05² ≈ 0.0025 a row if hosts were independent (model; hosts share days, so higher); S-part with an exit window would also produce a false «stop above» (N3).
False negative: n/a — the sensitivity rows cannot move the main label; the add-on needs a 5 % band end on both hosts, so a small real add-on is missed (no number, no run yet).
Drop basis: 2 conditions (S-part participation > 100 %, S-coin LYN + AKE), 0 checked as detectors, 2 only label (sensitivity rows, printed beside the main label).

### N1 — closed
`combos-tables` (`combos_tables.rs:975-990`) gives a `combo` row `stop_ref` = the `stop` row of the same tail and `twin` = the `combo0` row of the same combo and setting, so the `<cost>-off` view already yields the twin and OFF + same-stop bands; the `<cost>-sstar` view (S* as role `off`, the 4 `combo` rows, nothing else; there `twin` / `stop_ref` find nothing, so `off_*` is the only band) adds S*. `offstop_cells.py` asserts the references exist in each view and that S* and the MACD stops are tails of the grid. `pair_plan` pairs exactly these.

### N2 — closed
The rule is fixed before the run: qualify on `twin_eq_lo` > 0 on both hosts at c1 and not «same», then the larger weaker-host point E, tie → X 0.1 %, none → no stop; disclosed as best of 2 per C, best of 4. The check month reads the frozen line against S* out of sample, so the in-sample pick is tested there.

### Trial count 1 120 — right
Per host and cost row: 24 stop rows × (OFF + 4 MACD) = 120, 4 `combo0` × OFF = 4, 4 `combo` × (OFF, twin, OFF + same stop, S*) = 16; 140 × 4 costs × 2 hosts = 1 120; per host 128 off / 384 macd / 16 twin / 16 off_stop / 16 s_star = 560, as the test asserts. It is a count of printed comparisons, not of selections: the selections stay the primary 8 and the add-on best of 4, both disclosed. The 2 sensitivity rows are re-readings, not trials — agreed.

Check (b): `x_calmar` without 2026-10-23 OFF 6.5822 / 6.4083, C2 best 7.2303 / 5.7076 vs the record's 6.58 / 6.41 / 7.23 / 5.71, all within 0.01 (card line 1403). R2 not triggered.

### Sensitivity rows built after the pre-registration — valid for S-coin, not yet for S-part
Building the lot filter after the pre-registration is valid if the rule leaves no free choice and the code is accepted before any sensitivity number is read: the rule cannot change the main label, and the acceptance check (empty filter = `risk.tsv` / `risk-days.tsv` bit for bit) guards non-interference. S-coin meets this (two coins, every lot, no rewalk).

N3. **S-part has two free choices left.** (a) The participation window is «taken as that task defines the window», and the fill-realism task (`kb/task/TK-1125/fill-realism/` does not exist yet) is running now: the bar's measure can still be chosen after this run's numbers are seen. (b) Participation is measured «per lot of each row's `fills.tsv`»; if the window includes the exit fill, the same lot key gets different participation in a stop row and in its no-stop reference, so the filter would drop a stop row's thin-moment stop exit (a loss) while keeping the lot in the reference — removal conditioned on the exit outcome, biased for the stop. Fix (an amendment before the run): name the window now (e.g. the entry fill window: entry time to the fill of our limit, traded $ of the coin) and decide out-status per lot key (coin, side, rung, entry time), the same for every row of a pair (out if out by the entry window; or, if exits are measured, out in all rows when out in any).

### Recommendations (no fix)
R3. Acceptance of the filter: besides the empty filter, a one-coin filter (LYNUSDT) must remove exactly the lots of that coin in `fills.tsv`, with the printed net $ equal to their `fills.tsv` sum.
R4. The add-on rule picks on E only; new highs and M enter only at the check month. Print «add-on picked on E; new highs not used in the pick» beside it, so the owner's «перехаях» is visibly not part of the pick.

Status: FIX N3 (an amendment `psec add --prereg` naming the participation window and the per-key out rule before the run). N1, N2 closed; 1 120 right; S-coin valid as fixed.

## Re-check 3 after amendment 6 PS-1458 (amends PS-1454; 21.12.2026)

Under review: `t3/tk1125-offstop-rule-p-amend6` @ 7d0f1b0c1 (`kb/task/TK-1125/macd-exit/offstop-amend-6.md`, `offstop_cells.py`, `offstop_run.sh`); rule P code `t3/tk1125-macd-01s-exit-rule-p` @ cb89a2a2b. Owner words: «нет неправильно. выход должжен был быть как только тренд зеленых прервется.» · «да идея пика была такаова, что сначала из зоны выходим в ноль, потом в противоположной идет тренд, и когда в противоположной тренд нарушается - то выход».

**Verdict: FIX (3 text items: F1 the MACD + stop rows to P, F2 the order with the 0.1-s decision, F3 S-part in the veto; no new pass time, no code change except one list in `offstop_cells.py` for F1).** The swap G → P is clean: counts, keys, look-ahead and guards check out.

Scope vs owner words: «как только тренд зеленых прервется» and «когда в противоположной тренд нарушается - то выход» are rule P (В-354), now the primary reference: met. The owner's «макди + стоп» (amendment 1) is not met: its only rows stay on T, which В-354 says is not his MACD, so the routed P line has no stop add-on (F1).
Speed first: 148 rows × 8 = 1 184 cell-phases, model 14 – 23 min, stop rule 341 s a pass; P's wall a row не посчитано, covered by the stop rule. F1 and F3 add 0 rows; F2 can cost a wait only if the 0.1-s run is not first in the srv queue. No objection.
False positive: the c1 routing under no effect не посчитано (as PS-1458 § 4); the guard and F3 lower it, not counted. False negative: each added veto (F3) raises the chance a real c1 label is routed «open»; accepted, since «open» spends the check month on both frozen lines, it drops neither.
Drop basis: PS-1458 drops 4 G cells a cost row (never run, 0 trades) and adds 1 condition (the routing guard); F1 drops the 4 T + stop rows a cost row (0 trades, never run) and adds 4 P + stop rows; F3 adds 1 veto condition.

### Checked, no fix
- **Counts (measured, `DRY=1 offstop_run.sh` on 7d0f1b0c1):** 148 rows a pass per host, 1 184 cell-phases, 40 views of 37 rows; 16 `mr=P` rows a pass (4 a cost row: C2P / C4P × best, default), 0 `mw=` keys (the 0.25-s bar as written); the stop rows carry `mr=T`. Guard on the working tree: 3 missing, exactly the 3 rule-P lines.
- **Trial count 1 920 (arithmetic checked):** per host and cost row 36 + 24 × 8 + 4 × 3 = 240; × 8 = 1 920; pairs a host 144 + 768 + 16 + 16 + 16 = 960. Primary 8 on P; the 8 T lines printed «old reading». The reference rule changed T → G → P before any run, after the owner read one in-sample trade: disclosed (§ 6), no number of this run seen.
- **Look-ahead (code read, cb89a2a2b `src/wickentry/macd.rs` 368 – 395, 476 – 491):** P arms on a committed (closed) bar whose histogram crosses into favour (`sd·h > 0`, `sd·prev ≤ 0`), the forming bar never arms; it fires on a committed bar lower than the one before while armed; the entry colour is read from the last bar closed before the fill's bar. Arming and firing cannot fall on one bar (`sd·prev ≤ 0` vs `sd·prev > 0`). No future data. The exit is a taker after `ml` with `mt`, as the other MACD rows.
- **Launcher guard:** the 3 new strings (`'P' => RULE_P` in `run.rs`, `mx_brk_x_silent`, `p_brk_silent_pct`) each occur once on cb89a2a2b; 45167a829 is an ancestor of cb89a2a2b; the engine refuses `mr=P` on any binary without them, so a wrong `BIN=` fails loudly. The merged-head gate (PS-1458 § 5 (2)) is required because both branches touch `combos_tables.rs`: right.
- **(a) P's `best` = (6, 52, 21):** acceptable as written. It is named before any P cell (no selection on P), it is the setting of the lot the owner read (PS-1455 § 7: «the owner's ATUSDT lot was on stage B's best periods 6 / 52 / 21»), and the BEST table confirms T's stage-B best on 3 of 4 (host, mode). Its bias direction: untuned for P, so a «tight stop above» on P best is the weaker evidence of the two settings; a «MACD above» on it is not inflated by selection on P. See R5.
- **Reading rule written in advance:** § 3 (labels on P, T printed as old reading), § 4 (veto only, «moves on c2 / without LYN, AKE» still written), `p_fav_entry_pct` > 50 note: complete, except F1 – F3.

### Findings
F1. **(b) The MACD + stop rows must be on P.** PS-1452 N2: the check month at C best takes «its best stop add-on» chosen among C's 2 MACD + stop rows; PS-1458 § 3 routes to C2P / C4P, which have none (`STOP_COMBOS = [c for c in COMBOS if c[1] == "T"]`). The owner's «макди + стоп» then has no live path in this run: it is read only on T, the rule В-354 says is not his. Fix: `STOP_COMBOS` = the P combos (P + stop at best (6, 52, 21), G 5 s, X 0.1 / 0.3 %, twin = C2P / C4P best); N2 and the twin / OFF + stop / S* labels read them; T + stop is dropped (as G was: never run, not his rule). Rows, views and the 1 920 count are unchanged; recount the c0 repeats of the combos grid (the T + stop c0 cells may be among the 38) and print the new number before the run.
F2. **(c) The case «0.1-s decision read after this run launches» is not written.** PS-1458 § 5 covers only «read before launch»; read after, the routing would send the check month to a 0.25-s P line while the default bar for P had moved. Fix, either: (i) the launch waits for the 0.1-s reading of rule P (both runs need the same rule-P merge; srv runs one engine at a time), and if P carries «0.1 s above» for an X, a further amendment names `mw=100` and that X's periods for the P rows (and P + stop of F1) only, T rows stay 0.25 s, the c0 repeat count is recounted; or (ii) write now that a later «0.1 s above» leaves this reading on 0.25 s, printed «P on the 0.25-s bar; the bar decision came after», and routing waits for a P-only rerun at `mw=100` (16 + 16 rows a pass). Yes to the question as asked: the amendment must name `mw=100`.
F3. **(d) S-part should veto as S-coin does.** My N3 objection (an exit window biased for the stop) is closed by PS-1453 N3: the window is the entry fill's `[t, t + 1 s)`, the bar 100 %, the out-status per lot key and the same in every row. So S-part is now a symmetric filter, and it is the lot-level form of the owner's volume objection («там просто нет такого объёма»), the very exposure the guard exists for: a c1 label that reverses without thin lots rests on fills that may not happen. Fix: add S-part to the § 4 veto, valid only when the filter passed the PS-1453 checks (empty filter bit for bit, one-coin filter); if the participation list is not computed, print «S-part: не посчитано» and it vetoes nothing.

### Recommendations (no fix)
R5. Print beside every `C2P-best` / `C4P-best` label «best = the chart setting, T-selected, not tuned on P», since the string `best` stays in the tables.
R6. The 4 P default cells at c0 – c2 are the same cells as PS-1455 (c) P rows: print their run ids side by side, and if both runs are read, check the books are bit-equal (a free reproduction check).

Status: FIX F1 – F3 (an amendment `psec add --prereg` before the run; F1 changes one list in `offstop_cells.py`, `DRY=1` must still print 148 / 1 184 / 40). (a) acceptable with R5; counts, look-ahead, guard right.

## Re-check 4 after amendment 7 PS-1459 (amends PS-1458; 21.12.2026)

Under review: `t3/tk1125-macd-offstop-amend7` @ 1fa428790 (`kb/task/TK-1125/macd-exit/offstop-amend-7.md`, `kb/task/TK-1125/offstop-amend6.md`, `offstop_cells.py`, `offstop_run.sh`); the 0.1-s decision text PS-1456 A4 and PS-1457 R1 (Chronicle); `tools/chron.py` (find / show printers). Owner words: «да идея пика была такаова, что сначала из зоны выходим в ноль, потом в противоположной идет тренд, и когда в противоположной тренд нарушается - то выход» · «макди + стоп».

**Verdict: PASS.** F1 – F3 and R5 are closed as asked; the bar-order guard fails closed on every path I could build; the 38 repeats are right; no new look-ahead. Two text points (R7, R8) belong in the `OFFSTOP-BAR-ORDER` entry itself, which is written before the run anyway: no amendment 8 is needed for them.

Scope vs owner words: «когда в противоположной тренд нарушается - то выход» is rule P, now the reference of every MACD row that is read (8 a cost row, 4 of them with the stop); his «макди + стоп» now rides on P, not on T, which В-354 says is not his: met. T rows stay printed as the old reading only.
Speed first: 148 rows × 8 = 1 184 cell-phases as before; under `100a` 8 rows a cost row scan 2.5 × the bars, wall a row не посчитано, covered by the 341-s stop rule; the order rule costs a wait only if the 0.1-s run is not first in the srv queue. Amendment 7 adds 0 rows; my R7 / R8 add 0 rows and 0 code. No objection.
False positive: under `100a` the bar of P is picked on the same months by the 0.1-s run (R8), which leans the P labels up against OFF / S*; the routing under no effect stays не посчитано. False negative: the S-part veto (F3) raises the chance a real c1 label is routed «open»; accepted, «open» drops neither line.
Drop basis: 2 conditions, 2 checked as detectors (the bar-order guard by code read and a live `find`; the S-part veto by its PS-1452 / PS-1453 R3 acceptance checks), 0 only label. 4 T + stop cells a cost row dropped (never run, 0 trades), 4 P + stop cells added; 2 conditions added (the S-part veto, the bar-order entry). Nothing removes a trade from a book.

### Checked, closed
- **F1 (measured, generator run by me on 1fa428790 with run J's `cells-j.tsv`, `P_BAR` 250 and 100a, both hosts):** 148 rows a pass, 40 views, a cost row 37 rows = 8 on `mr=P` (4 of them MACD + stop), 4 on `mr=T`, 0 `mr=G`; `combo` rows are only C2P / C4P best (6, 52, 21) + `ihs=0.1|0.3;sg=5`. View `c1-sstar` = S* + the 4 P + stop rows (5); `c1-C2P-best` holds the C2P stop rows against C2P best; the T view has none. `100b` is refused by the usage line.
- **The 38 repeats (measured):** the combos grid `combos-cells-H-J.tsv` holds stop rows at G 10 / 30 / 60 s only (0 rows at `sg=5`), so the T + stop rows (G 5 s) were never repeats and dropping them changes nothing. Per host the generator prints `{'stop': 15, 'combo0': 4}`: 15 = X {0.1, 0.3, 0.5, 0.7, 1} × G {10, 30, 60}, the overlap of the two stop grids; 4 = C2 / C4 T × best / default. 19 × 2 = 38, + the 2 OFF c0 rows apart; 296 − 40 = 256 new. Same under `100a` (P rows were never in the grid; T stays 0.25 s).
- **F2, the bar keys (code read):** under `100a` the 8 P rows a cost row carry `mo` 25 / 50 / 75 at phases 250 / 500 / 750 and `;mw=100` after `mo`, before the cost keys: the same order and offsets as `macd_bar_cells.py` of the 0.1-s run (cb89a2a2b, `MO[100]`), and the engine parses `mw` (`run.rs` 367). 32 `mw=100` rows a pass; T, OFF and the stop tails carry none.
- **F2, the value mapping against PS-1456 A4:** A4 names «the MACD references of the offstop reading» among the runs that move to 0.1 s with (a)'s periods when both X are «0.1 s above»; «only (a)», «only (b)», opposite labels and «neither» switch nothing. So `100a` / `250` copies A4, and `100b` has no A4 route: right. `best` (6, 52, 21) on 0.1-s bars keeps the bar counts, which is what (a) is (same counts, shorter span): consistent, untested, disclosed.
- **F2, the guard (code read of `offstop_run.sh` and `chron.py`; live `find`):** `find` lists newest first (`ORDER BY ts DESC`), one line `L-<id> … title[:110]` with ` → исправлена L-N` when corrected, so the awk takes the newest uncorrected entry whose shown title holds the tag; `chron.py find OFFSTOP-BAR-ORDER --kind result` runs on the real DB (0 of 0 now; a hyphenated query `run-j` returns its entry, so the FTS phrase works); `result` is a valid kind. The value must be the only line `^P-BAR: (250|100a)\s*$` of `show`; zero, two or another value leave `PBAR` empty and the launch refused. `P_BAR` is honoured only with `DRY=1`; a real launch reads the Chronicle. Every failure (ssh, FTS, a truncated or translated title, a translated body) empties `PBAR`: it fails closed, never open.
- **F3:** S-part joins the veto with its validity condition (PS-1452 / PS-1453 R3 acceptance, the participation list on this run's `fills.tsv`), else «S-part: не посчитано» and no veto; 0 counted labels changed. As asked.
- **R5:** the note is a constant in the generator and printed with the counts; the reading prints it beside every C2P / C4P best label and P + stop row (text of § 4; `offstop_tables.rs` is not changed, so the reading's writer adds it by hand).
- **R6 left out:** acceptable, it was a recommendation. It gains weight under `100a` (R8): the P default rows at c0 – c2 at 0.1 s are then PS-1455's (a) P rows, at 0.25 s its (c) rows.
- **No new look-ahead:** rule P's code is unchanged since re-check 3 (cb89a2a2b, arm on a closed bar's cross, fire on a lower closed bar); `mw` / `mo` change the bar grid only; the bar-order value comes from a run that ends before this one launches and reads no number of this run.

### Recommendations (no fix; write them into the `OFFSTOP-BAR-ORDER` entry)
R7. **State the carry per rule, not per label.** § 2's ««0.1 s above» for both X, or «rule-specific (P)»» leaves one case to the writer: X = (a) «0.1 s above» and X = (b) «rule-specific (P)» (or the reverse). Under A4 rule P then carries «0.1 s above» for both X, so it is `100a`. Write the entry's reason as «rule P carries «0.1 s above» for (a) and for (b) after the PS-1457 guard → 100a; otherwise 250», which covers every mix with one test.
R8. **Disclose the bar selection.** Under `100a` the P bar was chosen by P's c1 money labels on the same months (max of two bars), so P against OFF / S* on c1 leans to P; the routing's check month is the guard against it. The entry (and the reading under `100a`) prints «P bar picked on these months by PS-1456 A4» and, free, P default at 0.25 s against OFF from PS-1455's (c) rows beside the 0.1-s P default label (R6's ids). Also start the entry title with the tag, so `find`'s 110-character title cut never hides it.

Status: PASS (F1 – F3, R5 closed; R6 out, accepted; R7, R8 text for the bar-order entry). Next: the 0.1-s run reads, the `OFFSTOP-BAR-ORDER` entry with R7 / R8, the rule-P LAND and merge, CI on the merged head, `DRY=1` guard 0 missing, then the run.
