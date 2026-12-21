# TK-1125 critic: re-check of the offstop reading after the fixes (PS-1448 + amendments, PS-1459), 22.12.2026

Object: branch `t3/tk1125-offstop-lyn-run` @ 664eb3d78, `kb/task/TK-1125/offstop/`, `tools/p42/tk1125/offstop_{read,compare,spart_list}.py`, `offstop_spart_srv.sh`, `src/wickentry/retune/lotdrop.rs`. Previous record: `tk1125-critic-2026-12-21-offstop-reading.md` (FIX F1 – F3). Rule: PS-1448 § 6, PS-1450 A 3 / A 5 / A 6 / C, PS-1453 N3, PS-1458 § 3 – 4, PS-1459 § 1 / § 3.

Owner words (relayed by the coordinator): «лин не может быть в выборке. это неторгуемо» · «в процентах, просадке и перехаях речь тут».

**Verdict: FIX** (three README text items and one open registered check; no label and no number moves, no engine rerun). The previous F1 – F3 are closed. The labels are right; what is said around the C2P label is incomplete.

Scope vs owner words: LYN is out of the primary, S-coin and S-part («лин не может быть в выборке»); the label is read in %, equal drawdown and new highs (C2P default: S* ahead on days with a new high 45 / 17 on H-J, 48 / 36 on H-H); no extra set was run.
Speed first: the S-coin set took 14.7 min and S-part 14.9 min against the 23-min base (README § 5, not re-measured); this review ran no engine, its longest timed script on stored tables took 38 s.
False positive: S* by month is even (H-J 34 / 32 / 34 %, H-H 40 / 34 / 27 %; last block, 18 days, 34 / 27 %; best month 34 / 40 %); its best 5 days carry 40 / 37 % of the net and the tables' `top5_share_pct` is 55 / 57 % (top-10 trades: «не посчитано»); the C2P default label leans on a weak reference (calmar 0.37 / 1.78) and on H-H by only 4.75 pp at the 5 % end.
False negative: against C2P / C4P at `best` the point E is 38.05 / 15.12 and 43.13 / 14.27 pp toward the stop, held at «partly» by the trial correction (2 and 1 of 15); on the MACD side the best rows keep a calmar of 2.8 – 3.8 and 3.7 – 4.7 times less return than OFF at a drawdown 3.7 – 5.9 times smaller, so they stay alive as development lines.
Drop basis: 8 conditions (stop level, G, cost rows, equal-drawdown scale, the row without 23 Oct, LYN out on the owner's order, AKE out in S-coin, participation above 100 % in S-part), 0 checked as detectors, 7 only label; LYN out rejects trades, on his order.

## Item 1. The six labels: closed

All 128 label lines (4 sets × 4 C × 2 settings × 4 cost rows) were recomputed by an own script from `off_eq_lo` / `off_eq_hi` of the C views, M and X of `offstop-pairs-<host>.tsv` and the count over the 15 PS-1442 tails: **0 of 128 differ** from `labels-{main,nolyn,scoin,spart}.tsv`. The diff against 83a9c96de changes exactly the 6 lines the old F1 named (nolyn C4P best c1 – c3, nolyn C4 default c1 – c2, main C4 best c3). The two README tables (§ 3, § 3b) equal the output of `offstop_compare.py`.

## Item 2. C2P default: the label is reproduced

| set (c1) | E band H-J | E band H-H | tails of 15 | M | X | label |
|---|---|---|---|---|---|---|
| primary | 31.75 … 156.50 | 4.75 … 52.79 | 15 | 3/0, 3/0 | cell / cell | tight stop above MACD |
| S-coin | 29.12 … 138.55 | 2.97 … 42.09 | 15 | 3/0, 3/0 | cell / cell | the same |
| S-part | 35.62 … 158.82 | 6.12 … 53.59 | 15 | 3/0, 3/0 | cell / cell | the same |

- It holds on c0 – c3 in all three sets (the smallest 5 % end: 2.02, S-coin c2, H-H). New highs agree with E on both hosts.
- From the stored day tuples (`risk-days.tsv`, 8 passes, own code, primary c1): E points 75.88 / 23.94 are exact; X without 23 Oct is 6.9903 against 0.5924 (H-J) and 6.2971 against 1.8877 (H-H), equal to the table to 4 digits; an own block bootstrap gives 30.97 … 158.37 and 5.27 … 53.91 (other random draws).
- The other three P rows are «partly» in the primary and route nothing: right.

## Item 3. The lot filter is alike on both sides; the uncapped stops can move the label

**The filter does not flatter the stop.**
- One key list per pass is read by every cell, so a lot held by both books leaves both. The pass-wide rule adds only 246 row-lots over the 8 passes to what each row's own participation takes out (counted from `drop-stats.tsv`). Acceptance A and B 8 of 8 in the log, fills equal 8 of 8.
- **It does use the second after the entry.** The window is [t, t + 1 s), as registered (PS-1453 N3), so the filter is a label for sensitivity and not a rule one can trade.
- That second cannot see a stop: 0 of 11 309 S* stop exits come earlier than 10 s after the entry. C2P default has 223 of 27 670 exits inside it (0.8 %).
- The lots taken out are net positive on both sides: a pass loses 222 – 313 $ (S*) against 260 – 275 $ (C2P) on H-J, 71 – 195 $ against 59 – 103 $ on H-H. In $ the stop loses about as much or more.
- E still rises in S-part on H-J because C2P's drawdown grows (1 373 → 1 484 $) and the scale k with it (1.369 → 1.480), not because the stop earns more.
- The primary label stands without the filter, and S-part can only veto. So the filter cannot create the routing.

**The uncapped stops can flip the C2P label to «partly», under a one-sided extra slip.** Measured on this run's own books at c1 (`fill-real` tables of the LYN-out set, 4 phases):

| host | S* stops | S* lots over 100 % only because of the exit, as a share of the stops (upper bound: it also holds the `how` 1 / 3 exits) | C2P default lots over 100 % only because of the exit |
|---|---|---|---|
| H-J | 7 957 | 3 368 (42 %) | 6 917 of 20 231 exits (34 %) |
| H-H | 3 352 | 1 165 (35 %) | 2 108 of 7 431 exits (28 %) |

The 23 % of the fill-cap README is the zero-cost stop book of another run; the share here is larger. Model (extra slip on that share of the stop notional, day by day, drawdown and k recomputed, own bootstrap; the slip itself is not measured):

| extra slip charged to | H-H 5 % end reaches 0 | H-J 5 % end reaches 0 | E point reaches 0 (H-H / H-J) |
|---|---|---|---|
| the S* stops only, own shares | **about 39 bps** | about 75 bps | about 174 / 150 bps |
| the S* stops only, 23 % | about 57 bps | about 138 bps | about 264 / 276 bps |
| both books, own shares, 50 bps | 5 % end 18.33 (up from 5.27) | 5 % end 102.77 (up from 30.97) | not reached |

- The binding leg is H-H. Past about 39 bps the label reads «partly, toward the stop» and **routes nothing**.
- One-sided is the hard case for the stop, not the likely one: C2P leaves 100 % by taker and has about twice as many exits over 100 %. Charged alike, the slip moves E further toward the stop. The c3 row (5 ticks on both) says the same: 51.53 and 9.04 at the 5 % ends.
- The opposite label («MACD above») needs the whole band below 0 on both hosts. One-sided at 100 bps on ALL stop notional gives −29.2 … −2.5 on H-J but still −22.7 … 1.3 on H-H, so no veto comes from here at any slip tested.
- What decides: the measured slip of the excess, stops and MACD exits alike (the prints-only walk of the fill-cap README, «Next» 0). Until then: «не посчитано».

## Item 4. The routing sentence: right, but half of the rule is missing

- «The next MACD variants are read against OFF + tight stop» follows from PS-1448 § 2 with the guard of PS-1459 § 3 (c2, S-coin, S-part: no opposite label).
- It leaves out the other half, which is what keeps MACD first. PS-1450 A 5: «the next step is MACD + stop», and the held-back check month goes to the frozen MACD line, «and not to OFF + stop alone». PS-1458 § 3: «the check month goes to the frozen P line (C2P or C4P at the setting read) with S* as its reference». Without it a reader can take the sentence as a move from MACD to the stop.
- Nothing in the README closes the MACD direction in words; § 7 item 3 lists P's own best and the P + stop rows.

## FIX items

- **F1. `kb/task/TK-1125/offstop/README.md:105` (and the table at :100, `readings-nolyn.md` § 7, `offstop_read.py:216`) → add the missing half:** the check month goes to the frozen C2P default line (no stop add-on at the default setting, PS-1459 § 1) with S* as its reference, and not to OFF + stop alone; the next step stays MACD + stop. One sentence: «the label names the reference for MACD, it does not close MACD».
- **F2. `README.md:113` → correct the add-on sentence.** It says the add-on pick «runs on the T rows only». PS-1459 § 1 says the reverse: the add-on rule runs on the P rows at `best`, and the T rows have no stop row («old reading: no stop row»).
- **F3. `README.md` § 4 → add the uncapped exits.** The file does not mention them. Text: stop exits and MACD exits are uncapped; 42 % / 35 % of S*'s stops (upper bound) and 34 % / 28 % of C2P default's exits are over 100 % of the matching $ in the exit second; a one-sided extra slip of about 39 bps on that share takes C2P default to «partly» on H-H (model); charged to both sides it does not. Put it next to the label wherever the label is quoted.
- **F4. PS-1450 A 6 (d) is still open (`README.md:25`).** The registration allows X in the label only after a verifier has read `offstop_tables.rs`; no such record was found, and without X «partly» is the strongest label allowed. My recomputation agrees with X on both hosts for S* and C2P default, so I expect no change, but a critic does not replace the registered check. → A verifier reads the file before the Chronicle entry and before the routing is used; the README carries the label as «pending (d)» until then.

Not blocking: `README.md` § 3b says that in C4P default «the thin lots were pulling its H-H leg into the band». The 5 % end moves by 0.71 pp (−0.21 → 0.50) in a band 43 pp wide; write «the 5 % end crosses 0 by 0.71 pp», without a cause.

## Development

- What works: a 10-s grace and a 0.1 % stop cut OFF's drawdown from 5 244 to 1 003 $ (H-J) and from 2 355 to 756 $ (H-H), with a positive result in each of the 3 blocks. Likely why: failed impulses leave early while the maker take on the rest is kept (the thesis of PS-1448 § 3, not tested apart here).
- Next, MACD first: the P + stop rows already run (C2P / C4P `best`, G 5 s) against their twins; P's own best setting (stage B has 0 P cells); C4P default on a longer window, its label sits on the edge (−0.21, 0.50).
- Outsiders to keep: C2P and C4P at `best` (drawdown 603 – 960 $, calmar 2.8 – 3.8); MACD on part of a lot, with the maker take on the rest, since the all-taker exit is where P pays.
- One prints-only pass for the slip of the excess on stops and MACD exits settles F3 with a number.

## Seven moves (short)

- Speaker off: labels, X and E were recomputed from tables and day tuples, not read from `readings-*.md`.
- Question: the label says which line is ahead at equal drawdown on 79 days against this C; it does not say that MACD P is worse as an exit in general.
- Object: the day bootstrap sees days, not exit depth; F3 is outside its band.
- Whose words: % / drawdown / new highs are his; the 100 % bar, the 1-s window, the equal-drawdown scale and the 8 of 15 are ours.
- What the bar could see: one market phase, 4 phases that are near copies.
- Open the sum: C2P default earns −87 / −366 / +925 $ by block on H-J, so the reference itself rests on December (1 – 18); S* earns 2 337 / 2 183 / 2 344 $.
- Push the other way: a one-sided slip against the stop moves the label at about 39 bps; the two-sided one strengthens it.
- CI on 664eb3d78: GC and Quality success (`gh run list`). No engine run, no data of Feb – Jul 2026 opened.
