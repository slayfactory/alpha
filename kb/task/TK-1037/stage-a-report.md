# TK-1037 stage A: do the event sensors separate held from failed retests? (367 retests, no engine, no money)

Run strictly by the prereg PS-1379 (`kb/task/TK-1037/protocol-draft.md` §16, written into the Chronicle before any sensor was joined to a label). Script `tools/p42/tk1037/stage_a.py` (sha256 `fa4b02b2…0d64`), output `kb/task/TK-1037/stage_a.json` (sha256 `f7fc487c…1744`, seed 1037, 10 000 shuffles within the 16 month strata, 2 000 label permutations for the null-expected counts). Label: **измерено** (counts on the TK-1029 retest rows, window 01.08.2025 … 13.11.2026 (the first retest)); no money, no fee, no leverage in this stage.

## Gate 0 (asserted by the script before any cell)

- Classes 334 held / 33 failed (2025: 124 + 16, 2026: 210 + 17); every flag count and label marginal equals the frozen §16.1 (T7 on 366 of 367: the 3 hours 24.04.2026 05–07 UTC have no vendor rows).
- Tick check on all 367 rows: the print at `t_in` equals `p_in` and `p_in` ≥ L × 0,997. K / K′ decision time = the true rt trigger read from the engine order log (the `ext − 4 ms` proxy was wrong on 315 of 441 rows; sensors and labels were recomputed, last-print age 0 on every row).
- **Full re-scan of the TK-1029 classification (Gate 0 a, run after the critic record; `tools/p42/tk1037/rescan_1029.py`, sha256 `8fc5c1d1…0ed6`, `rescan_1029.json`):** all 615 base rows re-derived with a different tick reader (`ev_tape`, not the TK-1026 `collect`) and a one-pass integer-arithmetic scan from `(period, sym, ent, ext, level_e8)` only. **0 of 615 rows differ on class, `t_break`, `t_in`, `p_in`, `t_peak`, `p_peak`, `t_leave`, `p_leave`: 176 nobreak / 72 noreturn / 334 held / 33 failed reproduced exactly; `t_in` is the first band print on every one of the 367; no leave happens after 25 h (so the 25 h-vs-30 h path end changes nothing).** The first pass of my scan differed on one row (LIGHTUSDT_1759976536032): its first band print is already above L × 1,005 (a gap through the band), so TK-1029 counts it failed at `t_in` (the path is scanned from `t_in` inclusive, as the definition says) and my pass had skipped that print; fixed to the definition, then 0 differences. This row is one of the 33 failed, flagged by T4 and T7. **Sensitivity (`sens_gap_row.json`, same seed and 10 000 shuffles): counted as held (32 failed), T7 × FAILED reads 11 of 87 vs 7,6 expected, p_up 0,179 (still ≤ 0,20 but at the edge of «partial», was 0,109); T6 × FAILED 13 of 88, p_up 0,015 (reversed sign holds); T4 4 of 70 vs 6,1 (p_dn 0,245).** The base itself (the 615 trades of the TK-1024 cell) is the engine output and is not re-derived here.

## Answer first

**No cell reaches «lead». Observed partial-or-better cells: 1 of 16; null-expected 1,79 (5–95 %: 0–4, 2 000 draws): the group is not above the noise.** One cell reads «reversed sign» (T6 on FAILED), not counted in the partial group.

| reading | cells | what it is |
|---|---|---|
| lead | 0 of 16 | – |
| partial | 1: **T7 liquidation × FAILED** | 12 failed of 87 flagged vs 7,8 expected (lift 1,55, p 0,109, both years above their base, beyond the twin 9); the bar sees ≥ 2,15 at 80 % power, so this is below what the bar can resolve; the strict neighbour (≥ 2 prints, 34 flagged) has 1 failed vs 3,1 expected (p_up 0,968, both years below base): the dose does not repeat |
| reversed sign | 1: **T6 BTC down × FAILED** | 13 failed of 88 flagged vs 7,9 expected (p_up 0,027 against the frozen ↓ side); T5 BTC up (the same BTC variable, the mirror cell) has 2 of 55 vs 4,9 (p_dn 0,094, not a reversed sign by the rule): two views of one observation, not two |
| not distinguishable | 14 of 16 | T1–T5 on FAILED, all 8 on FP4; every FP4 cell is within lift 0,87–1,16 of its expected count while the bar sees lift ≥ 1,4–1,65 (cut ≥ 38–55 %): **no frozen sensor marks a richer long-profit path (FP4) by the amounts the bar can see** |

Cells counted: 16 (stage A) + 1 neighbour (T7 strict) = **17 of the maximum 60**; the other 43 are unspent (stage B and in-the-moment not run, see below).

## FAILED (base 33 / 367 = 9,0 %; 2025 16 / 140, 2026 17 / 227), frozen sides

| flag | side | n flagged | failed in flagged | expected | shuffle 5/50/95 | p_up / p_dn | twin (count-matched) | year side, flagged share (2025 / 2026) | held lost : failed caught | label (bar: effect seen at 80 % power) |
|---|---|---|---|---|---|---|---|---|---|---|
| T1 volume spike | up | 66 | 5 | 5,9 | 3/6/9 | 0,728 / 0,461 | 7 | up 0,125 / dn 0,048 | 61 : 5 | not distinguishable (lift 2,25) |
| T1 volume spike | down | 66 | 5 | 5,9 | 3/6/9 | 0,728 / 0,461 | 7 | up 0,125 / dn 0,048 | 61 : 5 | not distinguishable (cut 0,875) |
| T2 wave fade | down | 93 | 12 | 8,4 | 5/9/13 | 0,124 / 0,939 | 6 | up 0,194 / up 0,088 | 81 : 12 | not distinguishable (cut 0,65); the data lie on the up side |
| T3 buy burst | up | 83 | 6 | 7,5 | 4/7/11 | 0,755 / 0,410 | 8 | dn 0,065 / up 0,077 | 77 : 6 | not distinguishable (lift 1,95) |
| T4 sell fade | down | 70 | 5 | 6,3 | 3/6/10 | 0,774 / 0,406 | 4 | up 0,150 / dn 0,040 | 65 : 5 | not distinguishable (cut 0,775) |
| T5 BTC up | up | 55 | 2 | 4,9 | 2/5/8 | 0,976 / 0,094 | 6 | dn 0,043 / dn 0,031 | 53 : 2 | not distinguishable (lift 2,25); data on the down side |
| T6 BTC down | down | 88 | 13 | 7,9 | 4/8/12 | 0,027 / 0,990 | 8 | up 0,206 / up 0,111 | 75 : 13 | **reversed sign** (cut 0,725) |
| T7 short-liquidation print | up | 87 (of 366) | 12 | 7,8 | 5/9/13 | 0,109 / 0,949 | 9 | up 0,136 / up 0,140 | 75 : 12 | **partial** (lift 2,15) |

Yardstick for «held lost : failed caught» (the TK-1029 time-in-band cutoff): 21 : 9 at 60 s, 59 : 14 at 30 s. Every flagged set here loses 5,8–26,5 held per failed caught; none is closer to the time-cutoff's own ratio, so as an exit trigger alone no frozen sensor beats the time-cutoff count ratio (money not computed).

## FP4 (price from the decision point reaches −5 % before +2,5 % within 4 h; base 112 / 367 = 30,5 %; 2025 42 / 140, 2026 70 / 227), two-sided at 0,025 a side

| flag | n flagged | FP4 in flagged | expected | shuffle 5/50/95 | p_up / p_dn | twins (momentum / volatility) | year side, flagged share | label (bar) |
|---|---|---|---|---|---|---|---|---|
| T1 up / down | 66 | 19 | 20,1 | 14/19/25 | 0,566 / 0,562 | 26 / – | up 0,417 / dn 0,214 | not distinguishable (lift 1,5; cut 0,5) |
| T2 | 93 | 33 | 28,4 | 23/29/35 | 0,200 / 0,864 | 35 / 32 | up 0,472 / dn 0,281 | not distinguishable (lift 1,5) |
| T3 | 83 | 26 | 25,3 | 19/25/31 | 0,427 / 0,680 | 26 / 31 | up 0,323 / dn 0,308 | not distinguishable (lift 1,45) |
| T4 | 70 | 23 | 21,4 | 14/19/25 | 0,170 / 0,894 | 28 / 27 | eq 0,300 / up 0,340 | not distinguishable (lift 1,45) |
| T5 | 55 | 17 | 16,8 | 13/18/23 | 0,697 / 0,424 | 20 / 22 | dn 0,261 / up 0,344 | not distinguishable (lift 1,65) |
| T6 | 88 | 30 | 26,9 | 23/28/35 | 0,392 / 0,701 | 36 / 32 | dn 0,294 / up 0,370 | not distinguishable (lift 1,55) |
| T7 | 87 | 23 | 26,6 | 19/25/31 | 0,775 / 0,318 | 29 / 32 | dn 0,295 / dn 0,233 | not distinguishable (lift 1,4) |

## Window means after `t_in` (held vs failed inside the flagged set; % from the entry, mean (n); the sum without the top 3 is in `stage_a.json`)

Held retests sit at 4-h minimum −5,3 … −7,0 % in the flagged sets, failed at −3,0 … −8,5 % (the T6 flagged failed rows reach the deepest 4-h minimum, −8,5 %: the same set that reads «reversed sign»). The counts of failed are 2–13, so the means are descriptive only.

## Critic read (record `docs/research/reviews/tk1037-critic-result-2026-12-13.md`, SHA 58d9eb97b): PASS on the reading, 3 wording fixes (applied)

- Re-derived by the critic: T6 88 flagged / 13 failed, T7 87 / 12, no day or coin cluster, `sensors_retest.csv` changed only in the liquidation columns (T7 70 / 304 → 87 / 366, as the prereg orders).
- **FP4 (8 cells): true minus at this definition and size, powered:** no frozen sensor marks the −5 %-before-the-stop path by a lift ≥ 1,4 (the bar sees 1,4–1,65); false-minus risk for anything smaller and for money. **FAILED (T1–T5): unclear, blind** (33 failures, lift < 2,0–2,25 invisible). Stored as «not distinguishable», never «не работает».
- **T7 × FAILED partial: false-plus risk** (group at noise, the dose ≥ 2 prints goes the wrong way, lift 1,55 below the 2,15 the bar sees).
- **T6 × FAILED reversed sign (13 of 88): unconfirmed candidate**, not a finding: 6 cells can carry a reversed sign, ≈ 0,3 expected by chance, P(≥ 1) ≈ 0,26 (модель); the T5 mirror leans the same way (2 vs 4,9); both years above base, no day or coin cluster, the momentum twin (8) does not explain it. It needs its own prereg.

## What this says (direction, not a closure; В-282)

- **Which sensors separate held from failed: none at the size this bar can see.** The 33 failures resolve a lift ≥ 2,0–2,25 only; 15 of the 16 cells lie inside the shuffle 5–95 % (only T6 on FAILED is above it). The nearest-to-working cell is T7 (liquidation print before the retest: more failed, both years, beyond its momentum twin), but its dose check (≥ 2 prints) went the other way, so this is a lead to re-test with more failures, not a result.
- **The BTC move is the one place the data lean against the frozen sign** (T6 more failed on a BTC drop, T5 fewer on a BTC rise): a mechanism guess (догадка) is that a BTC drop before the retest is a washout that the coin reclaims; one variable; 6 cells can carry a reversed sign, ≈ 0,3 expected by chance, P(≥ 1) ≈ 0,26 (модель), so a hypothesis for the next protocol, not a rule.
- **For the vessel row (long profit up, small minuses down):** the FP4 cells say no sensor concentrates the long-profit path (−5 % first) by ≥ 1,4–1,65; whatever money a gate on K′ or A brings must come from effects below that size, which only stage B can measure.
- **Stage B and the 4 in-the-moment readings are not run:** they need the arm P&L vectors (A, K, K′) that come from TK-1036's engine cells, no engine cell with the return exit off exists in `/data/tk1024/run`, and a second engine run is not allowed on srv now (prereg §16.3). The vessel effect, the money ceiling in pp a month, «safe to adopt» and the 24 stage-B cells are **не посчитано**; the action-set sizes (counting only, `action_set_sizes` in `stage_a.json`) are done: arm A is 295 rows (110 in 2025, 185 in 2026), arm K 27 rows (8 / 19: «мало сделок» in every cell), K′ 441 (165 / 276); the smallest A set per year is T4 flagged 13 in 2025 («мало сделок»).

## Development paths

- Run stage B as soon as the arm vectors exist (TK-1036's cells with the rt exit off / per-trade P&L of A, K, K′); the order is T7 and T6-reversed first (the only two cells with a stage-A sign), then T3 / T4 (the direct taker-flow mechanism), K′ before K.
- More failures: widen the retest set (a longer window or the second base cell) before reading a lift below 2 on FAILED; FP4 already has the power at 1,4–1,65.
- T7 as a dose: ≥ 1 vs ≥ 2 prints went opposite ways; a size-weighted version (short liquidation USD in 300 s, `liq_shortusd300` is in the sensor csv) is the next neighbour, counted when run.
- The reversed BTC sign: test «add / keep after a BTC drop» as its own pre-registered cell (a new trial, not a post-hoc flip).
