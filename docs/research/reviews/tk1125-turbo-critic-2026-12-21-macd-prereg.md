# TK-1125 MACD exit: second reading of the pre-registration draft, before it is registered (turbo-critic, 21.12.2026)

Owner words: «давай внедрять выход по макди … 0.25 … дефолт 2 39 15 … перебор … по виду гистограммы» · «попробовать разные варианты с новым приколом с макди» · «везде ли так. надо проверять».

Object: `kb/task/TK-1125/macd-exit/prereg-draft.md` on `t3/tk1125-macd-prereg` @ 98ae236e3; the code on `t3/tk1125-macd-exit` @ 56c1ec192 (`src/wickentry/macd.rs`, `run.rs`, `engine.rs`, read by `git show`); the card `kb/task/TK-1125/macd-exit.md` and `kb/decision/В-351.md` there; my first record `tk1125-turbo-critic-2026-12-21-macd-exit.md`. Nothing was run; every count below is read from those files or is arithmetic on them.

**Verdict: FIX — text only, six lines (P1 – P6 of § 8); no new run, no new code is required before registration.** The plan of my first record is in. What is missing is in the read rule: it has no word for a measured loss, and one of its words can be given to a book that keeps a fifth of the money.

Scope vs owner words: the draft is his order — the default 2 / 39 / 15 on 0.25-s bars, a joint grid of «разные варианты» (R / G / T, two modes, closed / intrabar, three periods), two books for «везде ли так», money and the look of the histogram as labels. Nothing outside it: no bar-length axis, no entry lever, no verdict. My fixes add no axis and no cell.
Speed first: base 37 s a pass of one cell (measured, smoke); the plan is 16 grouped passes ≈ 1.8 h (model) against ≈ 71 h ungrouped. The pilot of 13 rows separates the two cost models (46 s against 112 s), so the 2 × stop rule works. One lever is named in § 7, not required.
False positive: the draft's label can read slot turnover or the open tail as exit skill in two places (P2, P3); no number of the grid exists yet.
False negative: a cell that only selects WHICH lots to close early keeps that skill inside the re-deal null and fails X-b; the draft says so (§ 10.7) and X-f is its second witness. Accepted.
Drop basis: 0 positions, coins or cells removed; D-1 … D-3 are rows not built; D-3 alone moves a bar (§ 6).

## 1. Are the FIX items of the first record in? (9 of 9 addressed: 7 in, 1 in with a changed list, 1 named as not built)

| item | state | where |
|---|---|---|
| 1 bar-close action | in, and in the code: decision at `bar_end`, fill at the first print at or after `E + lat`, counted from the print that proves the bar over (`macd.rs` `act`); gate 19:56:02.000 met in the smoke | § 2, § 9.1 |
| 2 baselines before the grid | in: 12 timers, first lower close, 3 targets, each in both modes (32 cells). The timer list changed: k = 3 and 10 added, **k = 12 dropped** — on the one trade k = 12 was the losing timer (−0.45 %). A baseline is a competitor, so the change is not in the histogram's favour; it is a deviation to name (P6) | § 3 |
| 3 taker fill, cost rows | cost rows in; the order's side is not (D-3, § 6 here) | § 2, § 7 |
| 4 offsets 0 / 62 / 125 / 187 ms | in, paired with the phase, plus the 4 × 4 table for the 12 pre-named cells | § 2 |
| 5 stage A frozen / stage B live | in; stage A needs the unbuilt `mh` (§ 4 here) | § 6 |
| 6 re-deal, best of N | in: largest over 352 cells, 12 for the pre-named family | § 4 |
| 7 M1 – M4 labels only | in; G2 dropped (D-2), «R or G» in as the union RG | § 5, § 7 |
| 8 longs apart, fill depth, thin exit | in as L4, L5 | § 2, § 7 |
| 9 no look-ahead, warm-up, Rust | in: test `no_look_ahead_the_decision_reads_nothing_at_or_after_the_bar_end`; warm-up 40 × max(slow, signal) bars = 390 s at 2 / 39 / 15, longer than asked | § 2 |

One reading the draft does not state: the engine applies the exit **per lot, from that lot's own fill** (`gen_core` calls `macd_exit` for each fill; rule T's state is per lot). My first record said «after the position's first fill». The engine's reading is the one that runs; the text must say it (P6).

## 2. The confound and the prior look — is the read rule honest? Not yet: two holes

What the smoke already showed (measured, H-H, phase 0, live ledger): OFF 10 131 $ on 871 positions with 73 end-of-tape lots; R closed 1 933 $ (990; 0), T closed 1 380 $ (985; 0), T intrabar 1 723 $ (999; 0). So the exit removed the whole open tail AND took 114 – 128 more positions, and the net still fell to 14 – 19 %. The loss sits on the lots the take used to close.

- **Hole 1 — no word for a loss (P1).** Every word of § 5 needs Z > 0. A cell with Z < 0 in 4 of 4 phases and 3 of 3 months gets «not distinguishable at this step». After the look above that is the expected outcome for most macd-only cells, and the rule would print a measured 5-fold fall as «not distinguishable». A «no» must be as hard as a «yes».
- **Hole 2 — «cuts the tail» without the money (P2).** It is «the same with Z′» (month net / month drawdown). A book that earns 1 933 $ instead of 10 131 $ with a tenth of the drawdown has Z′ > 0. The draft's § 0.3 already names the tail, the drawdown and net per $ of notional as the places «a gain can show» — written after the money was seen. As labels they stay; but no word may leave the table without the money beside it.
- **Open the sum of Z (P3).** Stage-A Z mixes three kinds of lots: closed by the take in the base (`how` 0 / 1), end of tape (`how` 3), netted by an opposite fill (`how` 21). X-a can be passed by the tail alone (in run H the 64 end-of-tape lots were −1 325 $), which is a mark at the window's last print, not a traded exit. Z must be printed by the base's `how`, and «times the exit» must hold on the take-closed part.
- Known before the run (P4): for three of the 12 pre-named cells (R closed, T closed, T intrabar, mode 1) on H-H the X-f outcome at phase 0 is already seen: 1 188 against 4 860 $ in October alone. For them X-f is a disclosed look, not a prediction; the word «times the exit» is already out of reach on H-H.
- The split itself is sound: stage A freezes the lot set, stage B splits lots into common / new / lost; turnover is «never read as exit skill». That part holds.

## 3. Trial count and the null

- Arithmetic checked: 352 + 32 = 384 a host; 36 + ≤ 60 more = ≤ 480; ≤ 960 for two hosts. 324 + 12 + 16 = 352. Prior 48 133 = 45 145 + 2 988: not recounted by me, the draft re-counts before the first row.
- Stage A (`mh=1`) and stage B are **different books of one cell**: as base strings ≤ 1 728, as cells ≤ 960. X-f is a conjunction, not a second chance, so the selection count stays 352; the counter line must say which unit it counts (P6).
- The re-deal answers «does the signal beat a clock with the same holds», best of 352: right question, right family. Three things to write in: the three already-seen cells sit inside the family of 12 (P4); a cell with fewer than ~30 signal-closed lots in a month × side × phase has almost no permutations (mode 2 with slow settings) — print the count and mark X-b «not testable» below a floor fixed now (P5); if every cell has Z < 0 the bar is never reached and the table still prints each cell's own rank in its own re-deal (one-cell null), so that «worse than a clock» and «a clock» can be told apart.
- Honest limit, stays in the label: 3 tune months, both hosts picked on them, 18.12 looked at.

## 4. `mh`: before the run or after stage B?

- Every word needs X-a (stage A). So `mh` must exist **before any label**, not before the first engine pass.
- Stage B needs no new engine code (landed MACD branch + the cells generator). It may run while `mh` is built — the registration comes first either way, and the rule is fixed by then. Condition: no stage-B table is read into a sentence, and none goes to the owner, until stage A is in. The draft's order (step 3: baselines and pre-named first) then applies to reading, not to wall-clock.
- Gates as written (`mh=1` with `mx=0` = the OFF row; lot keys equal in every row). Add the rule for `how` 21 lots: in stage A a lot the base nets by an opposite fill keeps the base's netting when the signal exit is later than it; the count of such lots is printed (P3).

## 5. Mode X — settled from the code: built, it is `mx=1`

`run.rs`: `"1" => MacdMode::Only`; `macd.rs`: «`Only` replaces the take … (no signal: the end of the tape, `how` 3)», `take = (mode == OrTake).then_some(x0.kx)`, so under `Only` the take is not in the race. That is my record's mode X («no take, the signal only»), and the smoke ran it (`;mx=1;mr=R`). The card line and В-351's «mode X … not built» are stale; the executor's reading is right. Fix the two lines when the branch is next touched (not a blocker of the registration).

## 6. D-1 … D-3

- **D-1 clock E — not decisive.** Its question (does the exit fire from decay with no print) is answered by the silent-exit share, «clock-driven look» and X-b. In the code a silent-bar signal fills at the next print anyway.
- **D-2 G2 — not decisive.** One row on the default; G and RG are in.
- **D-3 exit-print side — the only one that moves a bar.** On the one trade the spread was 3 – 5 ticks, so the bias is 1.5 – 2.5 ticks an exit, and X-g reads only `mt` = 1 tick. Timers and the re-deal carry the same bias, so X-b and X-c are fair; X-a (against a maker take) is not. Fix without new code (P5): X-g reads `mt` = 2, `mt` = 1 is printed. Better, if the executor has it cheaply: a tick-rule row (a buy-back fills only at a print above the last different price) — an offer, not a condition.

## 7. Wall

- The fit is right: 37 s at 1 row-phase and 135.1 s at 132 give 36.3 s + 0.749 s a row-phase. 8 × (36 + 0.75 × 481) = 3 174 s and 8 × (36 + 0.75 × 385) = 2 598 s: checked.
- Weak point: the 0.75 s comes from run J rows that differ on the entry side; here rows differ on the exit side and, in stage B, re-enter differently. The pilot settles it and its stop rule is sharp. Keep.
- Lever, not required: with frozen entries all 481 exits of a lot can be computed in one walk of that lot's tape from the OFF dump — the re-deal (code iv) needs that per-lot evaluator anyway. It would replace `mh` and the 3 174 s of stage A, with the gate «equal to the engine's exit on the lots common with stage B». Choose by build cost; 1.8 h is acceptable as is.

## 8. FIX list (text of the draft; then register)

- **P1** § 5 words: add «**lower than the stored exit**» = Z < 0 in each of the 4 phases and each month (stage A), printed with the $ and the share of the host's net; and split «a clock» from «worse than a clock» by the cell's own re-deal rank.
- **P2** § 5: every word, «cuts the tail» first, carries in the same line the stage-A Z in $ and the stage-B net as a share of the host's OFF net. «Cuts the tail» with the net below the host's reads «cuts the tail at N % of the money».
- **P3** § 5 – 6: Z by the base's `how` (take / end of tape / netted) in every row; «times the exit» needs X-a on the take-closed part; the stage-A rule and the count for netted lots.
- **P4** § 0, § 4: the three smoked cells are inside the family of 12; their X-f on H-H is a disclosed look.
- **P5** § 4 – 5: X-g reads `mt` = 2; a floor of signal-closed lots for X-b, fixed now, «not testable» below it.
- **P6** § 2 – 4, § 9: the signal clock is per lot; timer k = 12 dropped (named); the counter's unit (cells against base strings, stage A + B); stage B may run before `mh`, nothing read before stage A.

Not checked by me: the 48 133 recount; the L4 / L5 columns (they belong to the unbuilt `macd-tables`); the `mh` change itself (not written yet); the number of `how` 21 lots.

## 9. Development

- Best working variant by what is measured so far: the stored take; the MACD exit is a second exit to place beside it, not instead of it — mode 2 and the tail are where the grid can still add.
- Why: the smoke's loss is on take-closed lots; the tail it removed is small against that.
- Next after the tables, outsiders included: the signal only for lots below a level (protective exit); half by the signal, half by the take; the timer ladder alone if the word is «a clock».
