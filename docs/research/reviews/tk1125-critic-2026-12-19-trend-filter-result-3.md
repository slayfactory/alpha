# TK-1125 critic, third reading: trend filter result (PS-1424 + A1 = PS-1425 + A3 = PS-1427, L-1029) — PASS

Read: branch `t3/tk1125-trend-filter-regime-checks-4` @ 19e15a061 (diff from my second record 628edfc61..19e15a061): `kb/task/TK-1125/trend-filter/README.md` (status, answers, §§ 2, 5, 7, 10, 11, 12), `run/a3/wall.txt`, `src/wickwalk/regimer4pair.rs`, `regimer4.rs::pooled_z`, `tools/p42/tk1125/run_trend_a3.sh`; Chronicle PS-1426, PS-1427, L-1029; srv mtimes of `/data/tk1125/trend-filter/a3/` and `bin/alpha-wick-a3`. Earlier records: `tk1125-critic-2026-12-19-trend-filter-result.md`, `-result-2.md`.

Owner words: «как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать».

**Scope vs owner words:** in scope. A3 re-reads the titrated grid on independent parts; no new concept, no walk, nothing outside his words.

**Speed first:** A3 wall 2.4 s pair reading + 0.1 s episodes (measured, `run/a3/wall.txt`) against the 495.4 s checks chain; my FIX asked for «seconds of cost», met. Stored draws only, one unit under the engine lock.

## Was A3 written before compute

Yes. PS-1427 stamped «до счёта 2026-12-19T15:06+04:00». The A3 binary `alpha-wick-a3` mtime 11:24:06 UTC (15:24 +04), outputs `a3/pair/` 11:24:33 UTC, `a3/episodes*` 11:24:30 UTC; one output directory, no earlier attempt. Code commit 0347372dd 15:49, L-1029 15:52. PS-1426 (A2, 15:00) has no output and is marked superseded by PS-1427. The code matches the text: choices = `A-<key>` + `B-<key>` pairs (`choices_of`), z of the pair = pooled num / den on the cell's own draws (`pooled_z` restricted to two parts), bar = `best_of_bar` with its own tag per (choice, control) (`bar_tag` 16 + 2k + ci, distinct from the 16-part tags 0 / 2), usable = present and non-empty in both months, `HOLD = NEED` = 6. The 16-part bars reproduce (R1 3.028, R4 3.346).

## My items: closed?

| item (second record) | state | where |
|---|---|---|
| FIX 1 amendment before compute; until read, «not decided» | closed | PS-1427 before the run; README § 12; status, answer 2, §§ 5, 7, 11 carry «not decided» |
| FIX 2 «`L4` T1, amendment reading, registered T0»; one setting, two nested thresholds; y80 A knife edge | closed | status, answer 2, § 2, § 11, L-1029 |
| FIX 3 episodes, not fills | closed | § 12: month B y90 7 episodes on 6 coins, QUSDT and B2USDT one each (1 s and 0 s wide); A y90 5 on 4, AINUSDT 2 within 5 s |
| FIX 4 chance count needs a dependence-keeping null; drop «draw-grids read with L4» | closed | § 7 and § 11 (d); A2 not computed |
| FP1 «8 of 11 above both» | closed | § 5: not stated; measured 0 of 11 hold |
| FP2 «≥ 6 of 8» ≈ «≥ 3 of 4» | closed | § 12: r3 4 of 4, r2 1 of 4 above both |

## Do the labels follow the rule

Yes. A3 item 7: «holds» `n_both` ≥ 6 supported, ≤ 3 not supported, between not decided. C4 y90 and y80 `n_both` = 5 → «not decided»; every other usable cell 0 → not supported. The registered label T0 stays; `L4` T1 is printed only as an amendment reading. The bars-table words «more than chance» are A3 item 5 applied literally. The p95 of an integer count with P(≥ 1) = 0.05 interpolates to 0.05, so one hit reads «more than chance». README § 12 states this and reads the observed 2 as the nested pair, one hit. That is the rule, disclosed, not a relabel.

## False positive

1. None that changes a label. The weak point is the bars-table column «reading» (11 of 16 rows «more than chance»). A skimming reader takes it as evidence. The prose under it withdraws it. Recommended, not blocking: name the column «registered word (A3 item 5); one hit = one cell above a 5 % bar».
2. «5 of 8» is not five passes. The four `r3` choices are the same two B episodes at four phases, and README says so. In counts: by base `r3` 4 of 4, `r2` 1 of 4 above both. Both are live entry bases (SPEC § 1). So on `r2` C4 fails 3 of 4 phases. Answer 2 lists the choices but not this split in words. Recommended: «r3 4 of 4, r2 1 of 4».

## False negative

1. The `r2` / `r3` gap is unexplained. B `m_p` is equal in both bases. The `r2` R4 bars (3.59 – 3.77) and the cell's own `r2` null sd are wider. The pair z on `r2` is lower (1.96 – 4.01). So the difference is the null's width on the larger `r2` fill set, not the cell's money. This direction matters for path (a). The earlier-months step should read both bases separately, not pooled.
2. Not read by me: the lint / test gate of 0347372dd (`regimer4pair_tests.rs`, `regimeepisodes_tests.rs`). The verifier reads the gate output.
3. «best-of-94» is computed over the 87 usable cells (README § 12 says 87). The name is inherited, the count is right.

## Verdict: PASS (ready for the verifier)

Optional text, no rerun: (a) the column name above; (b) «r3 4 of 4, r2 1 of 4» in answer 2; (c) README line 4 and § 12 last line «the critic has not read» → this record. A direction, not a closure: the best working variant is C4 W = 240 y90, «not decided», carried by two B episodes. The next step is the registered conditional step on 14.07 – 13.08 and 14.08 – 13.09, y90 only, per base, counting episodes and coins. The dependence-keeping null (§ 7 (d)) is still the one tool that would give the `L4` chance count.
