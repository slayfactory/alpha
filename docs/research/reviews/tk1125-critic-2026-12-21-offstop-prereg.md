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
