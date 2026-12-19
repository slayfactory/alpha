# TK-1125 critic: exit and coin audit + SPEC T1 – T4 (В-345) — 19.12.2026

Read: branch `t3/tk1125-exit-target-coin-audit` @ 64e3f3932 (rules first at 1cf8a3c97): `kb/task/TK-1125/exit-and-coin/` (README, RULES-fixed-before-run, SPEC, summary, positions-A|B.tsv), `kb/decision/В-345.md`, `src/wickwalk/exitaudit.rs` (`adverse`, `returned`, `History::at`, `build_part`, `classify`). Nothing run except awk recounts over the committed `positions-*.tsv`.

**Verdict: FIX.** The audit counts stand (PASS on items 1a – 1d with two relabels); the SPEC needs F1 – F6 before registration.

Scope vs owner words: all five points are covered. «отрыв от калмана» is read on share only and misses the money gradient; «характер монеты» is read with a fills-only proxy, not his «на истории»; any concrete take levels in «вот тебе тейки на тесты» are not checked.
Speed first: the audit ran in 15.3 s (measured). Before any walker cell, run the T1 return count on the caches and the T2 / T3 arithmetic on the stored lot rows.
False positive: the T1 nulls are degenerate. The touched set is outcome-defined, and the floor never binds on the 1 004 clear positions. The forced close at the window end is a hidden time-out. The crossing and c_drop tables are identities.
False negative: on Dk, the net $ per position rises 0.66 → 11.06 $ (A). On the coin class, A shows 11 of 25 below entry against 26 % (z ≈ 2), B does not. T2 / T3 cannot reach the one-fill losers: A 94 / −667 $, B 95 / −530 $.

Owner words: «а почему достижение тейков ниже входа любого? а тейк тут достижение калмана чтоли?» · «видишь в сделке конкретный провал. и не за час два, а за пару минут!» · «также отрыв от калмана значительный. ужно проверять» · «+характер монеты надо смотреть. на истории же видно что монета даёт не шпили а палки с выносом стопов без резкого возврата» · «вот тебе тейки на тесты».

## 1. The counts

**Recount (awk over the committed tables):** below entry A 195 / −3 738.10 $, B 179 / −2 812.44 $; fall ≥ 4 % in 5 min A 66 of 101, B 53 of 77; stick A 25 (11 below), B 36 (8 below); below-entry positions without a centre crossing: 0 / 0. All equal to the README.

**1.1 Rule fixed before `$`?** Yes for the rules. `RULES-fixed-before-run.md` is identical at 1cf8a3c97 and 64e3f3932; the SPEC diff between the two commits touches only § 1 (counts), not the grids, controls or labels. Unverifiable: the code constants `HOLD_EDGES`, `CROSS_EDGES` exist only in the final commit (the code was never committed before the run) — descriptive only, no test uses them.
The two late tables (after `$` was read) are both **outcome-defined and must be relabelled**:
* centre crossing «195 of 195, none of 1 004 clear» is an identity: the exit fills at the centre, so an exit below the average entry means the centre was below it at the exit second. It is the mechanism restated, not evidence. SPEC § 1 (a) presents it as a finding: relabel «identity».
* «centre travel after the first fill» (`c_drop` = centre at the first fill − average EXIT) contains the outcome: c_drop ≥ Dk + (p0 − A) forces an exit below entry. «≥ 800 bps: 89 % / 75 %» is near-tautological; no test may use it (none does). Relabel «outcome measure, not a predictor» in README § 2c and SPEC § 1 (c).

**1.2 Look-ahead.** None found.
* Fall: `adverse` reads prints in [t_open, min(t_open + m, t_close)]. That is causal for the T2 trigger. For the table it is capped at the exit, so short (winning) holds get short windows. A below-entry exit needs a print ≤ avg_out < A ≤ p0. So the band ↔ loss link is partly mechanical. README § 3 states this.
* Coin character: `History::at` takes fills with t_in + 120 s < T0 (strict; test covers T0 − N); `returned` reads (t_in, t_in + N], all before T0; the target uses the stored `centre` (known at t_in); month A reads month B (earlier) — causal. Eligibility = the cache tape reaches t_in + N: a data fact, not an outcome.
* Note: `dk_fill` = `dk_dec` in 0-of-759 / 0-of-633 differences, so the stored «decision» centre IS the fill-second centre. SPEC T3 says «the audit prints Dk at the decision second beside it» as if it separated rung depth from drift: it does not. Dk = rung depth from the fill-second centre.

**1.3 «No gradient» / «does not separate» — enough positions? Per band (count, net $, per position):**

| Dk band | A n, $ (all / pos) | A below: n, $ (/ pos) | B n, $ (all / pos) | B below: n, $ (/ pos) |
|---|---|---|---|---|
| < 100 | 181, +119 (0.66) | 52, −373 (−7.2) | 251, −28 (−0.11) | 81, −491 (−6.1) |
| 100 – 200 | 227, +301 (1.33) | 54, −850 (−15.7) | 156, +346 (2.22) | 39, −616 (−15.8) |
| 200 – 400 | 213, +979 (4.60) | 50, −1 373 (−27.5) | 153, +508 (3.32) | 42, −1 036 (−24.7) |
| 400 – 800 | 110, +822 (7.47) | 30, −861 (−28.7) | 57, +707 (12.41) | 12, −362 (−30.2) |
| ≥ 800 | 28, +310 (11.06) | 9, −280 (−31.2) | 16, +69 (4.30) | 5, −307 (−61.4) |

* The SHARE below entry is flat (A 23 – 32 %, B 21 – 32 %). At n ≈ 150 – 250 the binomial SE is ≈ 3 pp, at n = 28 / 16 it is 9 – 11 pp. «No gradient» means «none larger than ≈ 10 pp between the end bands», not «none».
* **The money has a gradient, both ways (false negative of the README).** The loss per below-entry position grows 4 – 10× from < 100 to ≥ 800 bps. Wins grow as fast, so the net per position rises with distance (A monotone 0.66 → 11.06 $; B −0.11 → 12.41, then 4.30 on 16). The owner leans «far = bad». The counts lean the other way on net, and agree with him on the depth of each loss. Dk works as a size / volatility scale, not as a marker of the losers. README § 2c and SPEC § 1 must say this instead of «no gradient».
* Coin class: stick A 25 positions −189 $ (11 below, 44 %), B 36 +56 $ (8, 22 %); spike A 644 +2 385 $ (26 %), B 445 +789 $ (28 %). A alone: 11 of 25 against 26 % is z ≈ 2.0. B does not repeat it. So the honest wording is «A separates on 25 positions, B does not on 36: not replicated, too few», not «does not separate». The terciles (n 130 – 254) are flat on share, and their net $ per position has no common order: A 3.87 / 3.78 / 2.21, B 1.63 / −0.18 / 3.46.
* Not seen by any guard: about half of the below-entry positions have ONE fill. A: 94 positions −667 $; B: 95 positions −530 $. A1 «no more adds» (T2, T3) cannot touch them; only T1 and T4 can. The ≥ 2-fill losers carry A −3 072 $ (101), B −2 282 $ (84).

## 2. SPEC T1 – T4

**F1 (T1 — hold time and the positions that never come back).** The floor holds every touched position (A 198, B 190) until the tape reaches A + 2.8 + m bps. Otherwise the position stays to the WINDOW's tape end: `position.rs:10, :316`, «two windows of a coin do not join». It then leaves as a taker at the last print. That is a time-out at the window length plus a taker exit, which § 3 and § 6 say are outside the spec. It is also an artefact: the live robot has no window end. In the meantime the rest of the window's rungs keep filling into the fall, so the size grows. Today the longest below-entry hold is 677 s (A) and 767 s (B); under T1 it is bounded only by the window. Fix: (a) say it in T1 as a property of the walker; (b) report per cell the forced closes, their $, their units at the close, the adds made after the base exit time, and the hold beyond the base exit; (c) label T1 also WITHOUT the forced closes, and say that a sign that flips between the two is «not decided».
**Speed first:** before any walker code, the audit binary can count on the same caches (≈ 15 s, measured base 15.3 s) when each of the 195 / 179 positions first gets back to A + 2.8 + m after its base exit, or never inside its window. For the ones that never do it can count the mark-to-market at the window end. That one count bounds T1. If most never return, T1 does not need a registration.

**F2 (T1 controls are degenerate).** The touched set of T1 is defined by the outcome: the exit below the floor. The floor never binds on a position whose centre never crossed A, which is 0 of the 1 004 clear positions (the identity in 1.1).
* R4 (touched flags rotated) puts the floor on positions where it does nothing, plus some truly touched ones. Its null is a shrunk copy of the real effect with the same sign.
* R1 draws a floor offset from the gap distribution: the same defect.
* Either way «above both bars» is close to automatic.
Fix: T1 is an exit-rule change for the whole population, not a trigger. Its null must answer «is the gain more than just holding longer?». Proposal: R1' = the centre exit delayed by a hold extension drawn from T1's own extensions, on the same positions. Plus the per-coin sign count, both months. Drop R4 for T1.

**F3 (A1 is ambiguous; T2 and T3 are almost arithmetic).**
* «The unfilled rungs of the coin's window are cancelled» does not say whether until the position closes or for the rest of the window. «Rest of the window» also removes later NEW positions of that window. State it.
* With «until close», the exit time does not change: the exit is the centre, whatever the entry, except for the lat-uncovered lot. The T2 / T3 money is then minus the $ of the lots filled after the trigger, and the stored lot rows already hold it.
* Count the touched cells this way from `fills-ctrl-live-onepos.tsv` first (seconds, no walker cell). Then build only what the arithmetic cannot give.

**F4 (T4 is not testable at Rc ≤ 0.5).**
* Touched positions per month: Rc 0.25 → 14 / 8 at n_min 5, 6 / 0 at n_min 10; Rc 0.5 → 25 / 36 and 11 / 11. Rc 0.75 → 305 / 270 and 275 / 223.
* At ≈ 25 positions a sum of ≈ −200 $ is ≈ 1 SE (from the band $ spread): no label can come out of it.
* The 4 low cells only add to the N of the best-of-N and raise the bar for every other cell. Drop Rc 0.25 (both n_min) and Rc 0.5 / n_min 10. Keep 0.5 / 5 as the fixed primary and 0.75.
* A new cell at the tercile edge 0.67 would be chosen after the tercile `$` were read (this audit printed them). If it is added, it must be marked «post-`$`».

**F5 (T4 measures a proxy narrower than the owner's object).** He looks at the coin's history («на истории же видно … палки с выносом стопов без резкого возврата»), meaning the whole tape. R is built from the engine's own fills only, at wick levels, and «half-way back in 120 s» is the usual case (the R terciles sit at 0.67 / 0.80, so the median coin returns on ≈ three fills of four): almost every coin is a «spike». A null here is a null of this proxy. Fix: add one second proxy from all prints of the coin before T0 (e.g. the share of k-σ minute moves that revert half-way within N), or state in SPEC § 3 T4 «cannot see» that the owner's object is not measured.

**F6 (trials and labels).**
* The 8 choices (r2 / r3 × 4 phases) cover the same coins and days. «k ≥ 4 choices» are not independent repeats. The month split (A and B, same sign) is the only near-independent replication. Say so beside the label (v7 heritage).
* Cell count after F4: T1 3 + T2 9 + T3 4 + T4 2 = 18 (not 22).

## 3. Scope vs owner words

* «а тейк тут достижение калмана чтоли?» — answered: yes, the exit is the live centre, with no take from the entry (`position.rs:4`, `:284-290`).
* «ниже входа любого» — counted.
* «за пару минут» — counted: 94 of 195 (A) and 112 of 179 (B) close within 120 s.
* «отрыв от калмана» — counted, but the README reads only the share and misses the money gradient (1.3).
* «характер монеты» — counted with one proxy narrower than his «на истории» (F5).
* «вот тебе тейки на тесты» is read as «candidates to titrate». If he sent concrete take levels (an attachment or numbers), they are not in the SPEC: the coordinator must check his message. Nothing beyond his five points is added.

## 4. Speed first

The audit ran in 15.3 s (measured). The cheapest next steps are not walker cells:
* the T1 return count on the caches (F1, the same binary class, ≈ the same seconds);
* T2 / T3 as arithmetic on the stored lot rows (F3).
Both come before any `position.rs` change. Order: F1 count → F3 arithmetic → walker cells only for what remains.

## 5. False positive

Where a «yes» could be wrong:
* the T1 gain inflated by a degenerate null (F2);
* the forced close at the window end counted as a recovery or a loss that the live robot would never see (F1);
* the c_drop / crossing tables read as the separating distance, when they are outcome-defined (1.1).

## 6. False negative

Where a «no» could be wrong:
* «no gradient» on Dk, when the net $ per position rises with Dk and the loss per losing position deepens 4 – 10× (1.3);
* «does not separate» on the coin, when A shows z ≈ 2 on 25 positions and the proxy is not the owner's object (F4, F5);
* T2 / T3 cannot reach the one-fill losers (A 94 / −667 $, B 95 / −530 $), so a T2 / T3 null says nothing about them.
