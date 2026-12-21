# TK-1125 critic: the reading of the MACD 0.1-s + rule P run (PS-1455 + PS-1456 + PS-1457), 21.12.2026

Read: branch `t3/tk1125-macd-01s-exit-rule-p` @ 2a79709e3 (CI green: Quality 50839551436, GC 50839551437); `kb/task/TK-1125/bar100-fix.md` (run section); `kb/task/TK-1125/macd-exit/bar100-result/` (`readings.md`, `gate-*.txt`, `run.log`, `tables/main/c1-vs250/combos-cells-<host>.tsv`); the registered texts `bar100-prereg.md`, `bar100-prereg-amend1.md`, `bar100-prereg-amend2.md`; `src/wickentry/retune/combos_tables.rs` (`label_of`, `label_dd`, lines 1236 – 1259); Chronicle L-1071; the offstop record re-check 4 (`t3/tk1125-offstop-prereg-critic-4` @ 05f948327, R7 / R8) and amendment 7 text (`t3/tk1125-macd-offstop-amend7`, `offstop-amend-7.md` line 19).

Owner words: «Может попробуем макди 0.1с сделать?» · «да идея пика была такаова, что сначала из зоны выходим в ноль, потом в противоположной идет тренд, и когда в противоположной тренд нарушается - то выход» · «но еще неясно как это будет работать с 0.1 тк там тренд будет менее устойчивым».

**Verdict: FIX (text only, no engine, no new pass).** F1 (a hidden «D lower on both hosts» on C4 (a)) and F2 (Chronicle vessel) must be in the reading before it goes on; R1 – R3 are recommendations.

## Direction (moved by the counts below; моё рассуждение, not a verdict)

Best working variant: **(a), the owner's 2 / 39 / 15 on 0.1-s bars.** On c1 every one of the 8 drawdowns (4 combos × 2 hosts) is lower than at 0.25 s (C1 9.93 → 7.96 / 5.72 → 4.37, C2 13.99 → 10.55 / 5.82 → 4.79, C3 9.74 → 7.09 / 5.57 → 4.33, C4 12.07 → 8.39 / 5.68 → 4.67 %), return up on H-J for rule R (+3.2 points each) and flat on H-H; D is «lower» on both hosts for C4 (95.7 / 96.8 % of draws), on H-J only for C3 (95.6 / 91.0). The B1 band holds 0 on all 8, so it is a direction, not a gain. (b) (same span in time) is never above and is «250 ms above» for C1: the part that works is the shorter span, not the finer bar. One caveat that changes the decision: F1 below — under the dd-lower meaning written in PS-1455 § 5, rule P carries «0.1 s above» for (a) and the (a) label is «rule-specific (P)»; under the code's label it is «open». Next to try: F1's line, then (by the letter) the card's Next 2 at 0.25 s; the 0.1-s line is worth a pre-registered period axis on 0.1-s bars for (a) (the A4 «span» lever), and for P a confirmation bar (see «P against T»).

## Labels against the rule written in advance

- Checked by hand against `readings.md` and the raw tsv of `main/c1-vs250`: all 12 main c1 rows follow PS-1455 § 5 as the script states it (250 ms above = B1 worse on both hosts, or D higher on both with X's return not above (c)'s; 0.1 s above = `supports` / `dd-lower`); the decision table follows A4 + PS-1457: (a) R open, (a) P open, (b) R «250 ms above» (C1 «250 ms above», C3 band, neither «0.1 s above»), (b) P open; X-level: neither X «0.1 s above» → A4 «Neither» → the 0.25-s bar stays the default. Trend labels: +1.65 / +3.09 and +2.17 / +3.53 points ≤ 10 → «holds the trend» for (a); +11.80 … +12.30 ≥ 10 on both hosts → «breaks early» for (b); the A2 lever (own-break silent share 1.8 – 2.0 %, ≤ 50 on both) → confirmation bar. Correct.
- **F1 (FIX, text). C4 (a) on c1 has D «lower» on both hosts with a positive return, yet is labelled `partly`.** `label_dd` (combos_tables.rs:1255) grants `dd-lower` only to a row whose base label is «not»; C4 (a) is `partly` on both hosts (B2 – B5 ≥ 3 of 4 without B1), so the D reading is dropped. PS-1455 § 5 glosses the label as «B1 better on both hosts, or D lower on both hosts with a positive return» — no «not» precondition. By the gloss C4 (a) is «0.1 s above», C2 (a) `partly`, neither «250 ms above» on c1, the guard does not veto (main c2: C2 band, C4 partly; coin-out c1: both partly) → rule P carries «0.1 s above» for (a) → X = (a) is «rule-specific (P)». The ladder is non-monotone: a row with better B2 – B5 loses a carry that a worse row would get. The letter (the named twin label) governs and must not be changed after the data: the label stays «open», but the reading, the notes and L-1071 must print the line «C4 (a) c1: D lower on both hosts (95.7 / 96.8 %), return > 0; `partly` only because `dd-lower` needs a «not» row; under the § 5 gloss rule P (a) would be «rule-specific (P)»». The margin is thin (95.7 and 96.8 against the 95 % bar), and the same pattern sits in coin-out c1 (C3 and C4 (a)) and main c0 (C2, C4 (a)) — printed rows, not counted. For the next pre-registration: either state the gloss as the rule (D lower on both + return > 0 → «above» whatever B2 – B5 say) or state the «not» precondition in the text.
- **R1. The guard column prints VETO where nothing is vetoed.** (b) R: c1 carry is «250 ms above»; PS-1457 vetoes only a «0.1 s above» carry, yet the column says VETO (coin-out c1 C1 is «250 ms above»). The final carry is right; print «— (carry not 0.1 s above)» so the reader does not count a veto. The guard reads main c2 and coin-out c1; PS-1457's «on c2 or in the coin-out row» also admits coin-out c2, where (b) C2 and C4 are «250 ms above» — moot here (P (b) carries nothing), name the reading in the notes.
- **R2. «The label moves» lines (PS-1455 § 5, PS-1457 bullet 3) are not written in that form.** The notes summarise the sensitivities, but e.g. «(a) C1, C2: the label moves on c2 (partly → band)», «(b) C2, C4: the label moves without LYN, AKE on c2 (band → 250 ms above)», «(b) C2T coin-out c0: supports» are not listed as such. Text only.

## The host-disagreement convention

The script maps two different host labels to «band» («the weaker host»). Checked: in this result no row has `supports` / `dd-lower` on one host only (the only `supports` pair, coin-out c0 C2T (b), is on both), and no row has «250 ms above» split (that label is read on both hosts by definition). So the convention moves only `partly` ↔ `band`, and neither carries under A4: **it moves no carry here, as stated.** It would bite only through `months_ok` or the B2 – B5 count differing by host on a row that is `supports` on one host; conservative (it can deny, never grant, a carry). Write it into the next pre-registration instead of the reading script.

## A4 when no rule carries «0.1 s above»

Applied right: A4's X-level label is defined only for «0.1 s above» / «rule-specific»; «250 ms above» counts per rule (4 counted money labels = 2 rules × 2 X), and the routing has one branch for the rest («Neither»). The (b) R «250 ms above» carry routes nothing extra (PS-1455's «250 ms above in 2 of 4» branch was replaced by A4; its outcome, 0.25 s stays, is the same). Counted labels 6 as registered; chance under no effect не посчитано, as registered.

## Is «P below T» the owner's rule fairly tested?

Partly. Measured: at 0.25 s c1 P is below T on both hosts (C2 4.61 / 13.47 against C2T 17.92 / 17.38 %; C4 3.87 / 15.73 against 18.12 / 21.14), also at c0 (12.85 / 16.67 against 28.63 / 21.56), so it is not the exit delay. What the bar does not see:
- **The setting is fair:** 2 / 39 / 15 is the owner's default (В-351), selected for neither rule; (6, 52, 21), the ATUSDT setting, is stage B's best under rule T on these months, so P there would carry T's selection — leaving it out favours neither.
- **The trend-break reading is ours and it is the weak spot.** «тренд нарушается» is read as one lower bar; 22 – 24 % of P exits fire on the 2nd bar, and after **51 %** of P exits at 0.25 s (50.4 – 51.8) the trend makes a new high before the run ends — the one-bar break is a coin flip relative to the peak. So the book tests «P with a one-bar break», not the owner's idea of a broken trend. The confirmation bar (A2's lever) applies at 0.25 s too, not only to (b).
- **No paired band P against T** (printed, not a label): «below» is a median over 4 near-copy phases; the H-J gap is large (calmar 0.33 against 1.64), the H-H gap small (1.67 against 2.31).
- **Giveback not measured:** the thesis «P gives back less of the peak» is about the price given back; `mx_capture` / `mx_giveback_bps` medians (my prereg recommendation 3) are still not in a table. The executor's sentence «the book does not show the thesis» is fair; «P is worse than T» or «rule P fails» would not be.
- At (a) the pair converges because T falls (C2T 17.92 → 4.04 on H-J), not because P rises — right as written.

## The trend reading (the owner's doubt «тренд будет менее устойчивым»)

Right and worth saying in his words: per bar nothing changes (run 16 – 18 bars, 0.61 – 0.63 breaks a bar at (c) and (a)), because at (a) the MACD itself is 2.5 × faster; at the same span in time (b) the first lower bar comes earlier and the new-high share rises by 12 points — **the doubt holds when the MACD keeps its time span, not when the periods are kept in bars.** «Holds the trend» for (a) is per bar: the trend it holds is 1.6 s, not 4 s.

## Gates

OFF c0 = run J (24 blocks, 0 differ) and 250-ms c0 R / T = the stored grid (96, 0 differ): the key `mw` and rule P reproduce the stored books. Coin-out: «DIFFER» came only from the `ep` episode ordinal, which renumbers when two coins leave; with it dropped, line counts and fills are equal in order in 8 of 8 passes. Accepted (an ordinal, not a fill field); the script fix is after the run and changes no number. «Without 2026-10-23» not computed: allowed by PS-1455 § 5 («not computed», tables later on the stored passes).

## F2 (FIX). Chronicle L-1071 `--vessel none`

`none` means «outside П-42» (`chron.py add --help`); this is a П-42 result and PS-1455 § 1 names the vessel row «exit timing of the limit lots». An exit-timing lever moves the size of wins and of small minuses (no stop in the grid): re-file as a corrected entry with `--vessel wins,small-minuses` and add F1's line to its body.

## The `OFFSTOP-BAR-ORDER` entry

Write **`P-BAR: 250`**. By R7 (re-check 4): «rule P carries «0.1 s above» for (a) and for (b) after the PS-1457 guard → 100a; otherwise 250»: P carries «open» for (a) and «open» for (b) → 250. Robust to F1: under the § 5 gloss P carries for (a) only, and amendment 7 (`offstop-amend-7.md`:19) routes «one X only» to 250. The entry's reason line: «PS-1455/1456/1457 read (L-1071 and its correction): rule P open for (a) and (b) on c1 → 250; under the § 5 dd-lower gloss P (a) would be rule-specific (P), (b) still open → 250 either way». R8's disclosure («P bar picked on these months by PS-1456 A4») is void at 250 (the stored 0.25-s bar was not picked by this run); write one line saying so. Start the title with the tag (R8).

## Record lines

Scope vs owner words: the run answers his three sentences — the 0.1-s MACD (money labels (a) / (b)), his peak rule P (P rows, P against T), his doubt on the 0.1-s trend (trend labels); nothing outside them was run. The one gap is in his second sentence: «тренд нарушается» was tested as a one-bar break only.
Speed first: run 21 min 1 s against the 37-min model, passes 53 – 103 s against the 176-s stop (measured); the coordinator's «2 – 3 passes at once» lever was not applied (stage already at pass 13 of 16, fair); F1 / F2 / R1 – R2 are text on printed tables, no pass; the giveback columns and «without 23 Oct» are table runs on the stored passes, no engine.
False positive: F1 could push a reader to switch P to 0.1 s on a 95.7 / 96.8 % D margin over one book (4 near-copy phases): the label stays the letter's «open».
False negative: the non-monotone `dd-lower` ladder hides a drawdown gain on the owner's axis («в процентах, просадке и перехаях речь тут», В-353) — hence the printed line.
Drop basis: no condition dropped; F1 prints, it does not re-label.

Status: FIX (F1, F2 text). Next: executor adds F1's line to `readings.md` / notes, re-files L-1071 with the vessel and F1, R1 – R2 optional; then the verifier LAND; the `OFFSTOP-BAR-ORDER` entry `P-BAR: 250` as above.
