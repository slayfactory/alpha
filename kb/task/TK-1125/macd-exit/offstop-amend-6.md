# TK-1125 OFF + tight stop vs MACD: amendment 6 to PS-1448 (amends PS-1454: the MACD references at the peak rule P, `mr=P`, decision В-354; the rule G rows are void), registered 21.12.2026 BEFORE the run

PS-1448 and amendments 1 – 5 (PS-1450 – PS-1454) stand except where this section changes them. PS-1454 is registered and immutable, so this change is a new section. Nothing has been run.

Owner words (21.12.2026), on the ATUSDT trade of 12.12: «нет неправильно. выход должжен был быть как только тренд зеленых прервется.» · «да идея пика была такаова, что сначала из зоны выходим в ноль, потом в противоположной идет тренд, и когда в противоположной тренд нарушается - то выход». Decision В-354 (branch `t3/tk1125-macd-01s-exit-rule-p`, `kb/decision/В-354.md`): «трейл макди» is the peak rule **P**, not T and not the stored G. Its protocol: PS-1455 + PS-1456 + PS-1457 (the 0.1-s bar run, same branch). PS-1454 § 1 left one open point for В-354 (which G, or a new in-favour rule needing a new key). В-354 settles it: the rule is P, an engine key that already exists on the rule-P branch (`mr=P`), not G.

## 1. The rule of the references: P (`mr=P`), replacing PS-1454 § 1

Rule P as in В-354 and PS-1455 § 4 (code `RULE_P`, `src/wickentry/macd.rs` of the branch above): it is ARMED when the histogram crosses zero into the position's favour (a long entered on a red histogram waits for green); once armed, it exits at the end of the first bar lower than the bar before it (a long: the first green bar lower than the previous green bar; a fall from a rising green straight to ≤ 0 is lower too). Two points are OUR readings of the owner's words, not his (PS-1456 A3): an entry already in the favourable colour waits for a NEW cross, and a «trend» may be one bar (P fires on the 2nd favourable bar when it is lower). A silent bar is a bar like any other for P (PS-1456 A2). Bars, costs, intrabar 0 and the exit as a taker after `ml` with `mt` are those of the other MACD rows (closed 250-ms bars, `mw` not set).

The stored rule G (the colour AGAINST the position weakening, before any cross; PS-1454 § 1) is not the owner's rule (В-354 item 3). **The C2G / C4G rows of PS-1454 are void: nothing of PS-1454 was run, so they have no book and no label.** They are not kept: a G row would add a reference of a rule the owner said is wrong, not a second reading of his.

## 2. The cells (replaces PS-1454 § 2)

Per cost row, 4 MACD rows without a stop (role `combo0`):
- **C2P** = rule P, `Only` (`mx=1`, the MACD replaces the Kalman take);
- **C4P** = rule P, `OrTake` (`mx=2`, the Kalman take races the signal);

each at two settings:
- **default**: (2, 39, 15), the owner's setting (В-351), as the T rows;
- **`best`**: (6, 52, 21) for both modes on both hosts. **This is not P's own best.** The stage-B rule used for T and G («the stage-B cell with closed bars and intrabar 0 that has the largest median-phase net») cannot name it: stage B has 0 P cells (it ran R, G, T and their unions: 112 R, 112 G, 112 T and 16 union cells a host). (6, 52, 21) is named now, before any P cell has been run, as the setting of the owner's ATUSDT lot on which he read the rule (PS-1455 § 7); it is also stage B's T best on 3 of the 4 (host, mode) cells (H-J OrTake: 6 / 39 / 21). It is ours and it carries T's selection on the same months, so it is disclosed as «the chart setting, T-selected»; the string stays `best` in the cellmaps and views only because `retune combos-tables` reads the setting names `best` / `default`.

Rows kept as in PS-1454: OFF, the 24 stop tails, the old reading rows C2 / C4 (rule T, best and default) and the MACD + stop rows. **No P + stop rows**: the 4 MACD + stop rows (PS-1450, best setting, stop at G 5 s, X 0.1 / 0.3 %) stay on C2 / C4 best (T), as in PS-1454 § 2; a P line has no stop add-on from this run.

**Row and comparison counts are those of PS-1454, because P replaces G one for one:** 4 × (1 + 24 + 8 + 4) = **148 rows** a pass, **1 184 cell-phases**, 296 cell strings, of them 2 OFF c0 rows equal run J, 38 c0 repeats of the combos grid (the P rows are not in it, as the G rows were not), so 256 new; views 4 × (1 off + 8 C + 1 sstar) = **40**; the C views `<cost>-C2P-<setting>` and `<cost>-C4P-<setting>` (instead of `…-C2G-…`) read every stop tail against the P rows. The family count is unchanged by G: **G contributes 0 rows and 0 comparisons** (it was never run), so no G count has to be carried.

Glue: `tools/p42/tk1125/offstop_cells.py` (`COMBOS` with C2P / C4P, `BEST` with P, `check_keys` accepting `mr=P`); `DRY=1 offstop_run.sh` gives 148 rows, 1 184 cell-phases, 40 views. No Rust change in this amendment (`pair_plan` and the tables name rows by combo, not by rule).

## 3. The reading (replaces PS-1454 § 3, same structure with P for G)

- **The labels on P are the reading.** For C2P and C4P at best and default, the label rule of PS-1448 § 6 with amendments 1 – 4 applies unchanged: E with its band, M, X, new highs, the trial correction for S* (≥ 8 of the 15 PS-1442 tails against the same C) and the cost rows.
- **The labels on T are printed beside them as «old reading»** and route nothing.
- **Routing (PS-1450 A 5):** the check month goes to the frozen P line (C2P or C4P at the setting read) with S* as its reference, subject to § 4 below.
- **The add-on rule (PS-1452 N2)** still runs on the T rows only and is printed as «old reading».
- **The sensitivity rows** (PS-1452, PS-1453: thin lots out, LYN and AKE out) cover the P and the T rows alike.
- **P's own columns are printed beside the P rows, as counts, with no label here** (PS-1456 A1 – A3, from `retune combos-tables`): the exits by P, `p_newhigh_pct`, `p_brk_*`, the silent-bar breaks, and the entry-colour lines. The reading note of PS-1456 A3 applies: if `p_fav_entry_pct` is above 50 on either host, the E label of that P row is written with «mostly favourable-colour entries (P waited for a new cross)».

## 4. The routing guard, copied from PS-1457 R1 (applies here)

PS-1448 § 2 routes the next MACD work on the c1 label on S* («tight stop above» / «MACD above»); PS-1448 § 6 and PS-1452 print the c0 and c2 labels and the sensitivity labels beside it, and they decide nothing. That is the exposure PS-1457 closed for the bar decision (a routing that rests on a c1 label which reverses under the 250-ms order delay or without LYNUSDT and AKEUSDT). The same guard is added:

- **A P reference C carries its c1 label into § 2's routing only if the OPPOSITE label is not read for the same C on S* on c2 and in S-coin (LYNUSDT, AKEUSDT out, PS-1452 / PS-1453).** Opposite = «MACD above the tight stop at equal drawdown» against a c1 «tight stop above MACD at equal drawdown», and the reverse. If it is read on c2 or in S-coin, the routing of that C is «open» (§ 2 «undecided»: the check month with both lines frozen) and its c1 label stays printed as it is.
- **A veto only.** A c2 or S-coin label that is «partly», «undecided» or on the same side neither adds nor removes a carry. «The label moves on c2» / «moves without LYN, AKE» is still written when it differs (PS-1448 § 6, PS-1452).
- **S-part (thin lots out) stays printed and vetoes nothing**: PS-1457 names c2 and the coin-out row only, and the S-part window and per-lot rule (PS-1453 N3) are not part of the guard it restored. Whether S-part should veto too is left to the critic's re-check, not decided here.
- Counted: **0 labels changed**. The guard reads labels already printed. The chance that the routing fires under no effect stays не посчитано.

## 5. Dependency and order (new)

- **The run needs the rule P code merged first.** Rule P (`mr=P`), its labels and columns are on branch `t3/tk1125-macd-01s-exit-rule-p` (head cb89a2a2b at this registration), NOT on master, and this branch's tree does not carry them. Order: (1) a verifier LAND of the rule-P branch, or its merge into this branch; (2) because both branches change `combos_tables.rs` (the rule-P branch's merge fix cb89a2a2b shows the overlap with `ladder_mm` `FillStat` fields), the merged head gets a new gate: `test wickentry`, clippy `-D warnings`, fmt, `kb check`; (3) the launcher guard (below) then passes. The code to run is the merged head (PS-1451's 45167a829 stays an ancestor).
- **The launcher.** `tools/p42/tk1125/offstop_run.sh` guard adds three lines from the rule-P branch: `'P' => RULE_P` in `run.rs` (the key `mr=P`), `mx_brk_x_silent` in `macd.rs`, `p_brk_silent_pct` in `combos_tables.rs`. A tree without them is refused (the engine would refuse `mr=P` anyway). `offstop_cells.py` and the launcher were edited, **not run**.
- **Order with the 0.1-s run.** The P rows here are on the 0.25-s bar (`mw` unset). PS-1455 § 2 / PS-1456 A4 / PS-1457 route «the MACD references of the offstop reading» to the 0.1-s bar if the 0.1-s run decides «0.1 s above». If that decision is read before this run launches and carries it, a further amendment names the bar (`mw=100` and the periods) before the launch; this amendment does not decide it. P default rows at c0, c1 and c2 are the same cells as the 0.25-s (c) P rows of PS-1455 (same keys, same books), read there against the bar and here against the stop; they are not one family.

## 6. Trial count (as PS-1454 § 4, G replaced by P)

Comparisons per host and cost row: 36 rows against OFF; 24 tails × 8 C; 4 MACD + stop rows × 3 references (twin, OFF + the same stop, S*): 36 + 192 + 12 = 240. Over 4 cost rows × 2 hosts: **1 920** = 288 against OFF, 1 536 E-labels in the C views (768 on P, the reading, and 768 on T, the old reading) and 96 for the MACD + stop rows. `offstop.md` must print, per host: pairs 960 = off 144, macd 768, twin 16, off_stop 16, s_star 16. A different count stops the reading.

The primary stays **8**: 4 P references (C2P and C4P at best and default) × 2 hosts at c1 on S*. PS-1454's 8 G primary labels are void (never run). The 8 T label lines are printed as «old reading» and are not primary. Disclosed: the reference rule has been changed twice before any run (T, then G, then P), each change after the owner's reading of the trade charts, and the T and P readings are both printed; the `best` setting of P is T's (§ 2).

## 7. Cost, stop rule, drop basis, what the bar could see

- **Cost and stop rule: PS-1454 § 5 unchanged** (model 8 × (36 + 148 × 0.48 – 0.91 s) = 14 – 23 min on the speed-2 basis; a pass over 2 × (36 + 0.91 × 148) = 341 s stops the run for a re-plan; disk 1.1 – 2.9 GB). The 0.48 – 0.91 s a row was measured on rules R and T; P adds one armed flag to the same scan and its wall a row has not been measured here: не посчитано, covered by the stop rule.
- **Drop basis (В-350; none removes a trade from a book):** this amendment drops the 4 G cells a cost row of PS-1454 and their 8 primary labels (never run, 0 trades) and adds the 4 P cells; it drops no other condition and adds one (the § 4 routing guard). The P `best` setting (6, 52, 21) is ours, taken from the lot the owner looked at.
- **What the bar could see (additional):** P has no stage-B selection of its own, so the `best` P rows are a transferred corner, not a tuned one; 79 days of one market phase; the entry-colour wait of P is our reading (§ 1); the stop add-on is read on T only, so «P + stop» is not measured by this run.
