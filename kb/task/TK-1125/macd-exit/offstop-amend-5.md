# TK-1125 OFF + tight stop vs MACD: amendment 5 to PS-1448 (the MACD references at rule G, the owner's «трейл макди»; T kept as the old reading), registered 21.12.2026 BEFORE the run

PS-1448 and amendments 1 – 4 (PS-1450 – PS-1453) stand except where this section changes them. Amendment 4 (PS-1453) is registered and immutable, so this change is a new section. Nothing has been run.

Owner words (21.12.2026): «нет неправильно. выход должжен был быть как только тренд зеленых прервется.» The coordinator reads it as: «трейл макди» = rule G, not T. The decision card В-354 is being written by the 0.1-s-bars task.

## 1. The rule of the new references: the engine's rule G (`mr=G`), as coded

`src/wickentry/macd.rs`, for a SHORT: «G: the first green bar lower than the previous green bar (the trend of the greens turns; the previous bar may be the one before the entry)». A LONG is the mirror image: the first red bar higher (less negative) than the previous red bar. In the code (`macd_rules`), G fires on the colour against the position, for a second bar in a row, weaker than the bar before. Bars and costs are those of the other MACD rows: closed 250-ms bars, intrabar 0, the exit a taker after `ml` and with `mt`.

**Open point, for В-354 before the launch.** The coordinator's paraphrase is «first in-favour bar smaller than the previous one». The engine's G fires on the bar AGAINST the position (for a short the greens). It matches the owner's «тренд зеленых прервется» literally on a short, not on a long. If В-354 defines the rule as the in-favour colour weakening, that is a different rule with no engine key yet. Then the C2G / C4G rows of this run must not launch with `mr=G`: a further amendment names the new key first. This amendment registers `mr=G` as coded.

## 2. The cells (changes PS-1448 § 4, PS-1450 B)

Per cost row, 4 more MACD rows without a stop (role `combo0`):
- **C2G** = rule G, `Only` (mode 1, the MACD replaces the Kalman take);
- **C4G** = rule G, `OrTake` (mode 2, the Kalman take races the signal);

each at the best and at the default setting.

- **Best setting of G**: named by the same rule as C1 – C4. That is the stage-B cell with closed bars and intrabar 0 that has the largest median-phase net (`kb/task/TK-1125/macd-exit/stage-b/cells-<host>.tsv`). This rule reproduces the existing T cells exactly: H-J T1 (6, 52, 21), T2 (6, 39, 21); H-H T1 and T2 (6, 52, 21). For G it gives **(6, 52, 21)** for both modes on both hosts. Known before the run: G's stage-B median-phase net is 2 666 / 2 981 $ on H-J (mode 1 / 2) against T's 6 136 / 5 842, and 2 168 / 2 521 against 3 427 / 3 569 on H-H.
- **Default**: (2, 39, 15), as the T rows.
- **No G + stop rows.** The MACD + stop rows (amendment 1) stay at C2 / C4 best (T). A G line that goes to the check month has no stop add-on from this run.

Rows a pass: 4 × (1 + 24 + 8 + 4) = **148**, so **1 184 cell-phases** (was 132 and 1 056). Cell strings: 296. Of them, 2 OFF c0 rows equal run J and 38 are c0 repeats of the combos grid (the G rows are not in it), so 256 are new. Views: 4 × (1 off + 8 C + 1 sstar) = **40** (was 24). The C views `<cost>-C2G-<setting>` and `<cost>-C4G-<setting>` read every stop tail against the G rows, as for C2 / C4.

Glue: `tools/p42/tk1125/offstop_cells.py` (`COMBOS` with C2G / C4G, `BEST` with G, `STOP_COMBOS` = the T combos only); `DRY=1 offstop_run.sh` gives 148 rows, 1 184 cell-phases, 40 views. No Rust change: `pair_plan` pairs every OFF + stop row with every MACD row without a stop, and the twin of a MACD + stop row by its combo name (C2 / C4).

## 3. The reading (changes PS-1448 § 6, PS-1450 A 5, PS-1452 N2)

- **The labels on G are the reading.** For C2G and C4G at best and default, the label rule of PS-1448 § 6 with amendments 1 – 4 applies unchanged. That includes E with its band, M, X, the new highs, the trial correction for S* (≥ 8 of the 15 PS-1442 tails against the same C) and the cost rows.
- **The labels on T are printed beside them as «old reading».** They do not route anything.
- **Routing (PS-1450 A 5):** the check month goes to the frozen G line (C2G or C4G at the setting read) with S* as its reference.
- **The add-on rule (PS-1452 N2)** still runs on the T rows and is printed as «old reading». A G line has no add-on in this run.
- **The sensitivity rows** (PS-1452, PS-1453: thin lots out, LYN and AKE out) cover the G and the T rows alike.

## 4. Trial count (replaces PS-1452 «Trial count»)

Comparisons per host and cost row:
- 36 rows against OFF;
- 24 tails × 8 C;
- 4 MACD + stop rows × 3 references (twin, OFF + the same stop, S*).

That is 36 + 192 + 12 = 240. Over 4 cost rows × 2 hosts it is **1 920**: 288 against OFF, 1 536 E-labels in the C views (768 on G, the reading, and 768 on T, the old reading) and 96 for the MACD + stop rows. `offstop.md` must print, per host: pairs 960 = off 144, macd 768, twin 16, off_stop 16, s_star 16. A different count stops the reading.

The primary stays **8**: 4 G references (C2G and C4G at best and default) × 2 hosts at c1 on S*. The 8 T label lines are printed as «old reading» and are not primary. Disclosed: the reference rule was changed before the run, after the owner's reading of the trade charts, and both readings are printed.

## 5. Cost and stop rule (replaces PS-1450 D cost)

Model, from the combos grids' pass logs: 8 × (36 + 148 × 0.48 – 0.91 s) = 14 – 23 min on the speed-2 basis. Stop rule: a pass over 2 × (36 + 0.91 × 148) = 341 s stops the run for a re-plan. Disk: 1.1 – 2.9 GB.
