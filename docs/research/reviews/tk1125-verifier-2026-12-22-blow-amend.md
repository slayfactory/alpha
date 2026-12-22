# TK-1125 verifier: `t3/tk1125-blow-amend` (22.12.2026)

Head `7ba17756ff69f230995da4e1ba6f77d95cce0c6c`, delta to `00b2f8f48`: 6 md files, +407 −15, no code. **Verdict: LAND. All FIX texts are in and in place. One wrong row number came in with the critic's text: row 117 does not exist, the row is 17. It must be corrected before the risk-reward protocol is registered.**

## The question asked: every FIX text in, in place, no old bar left
Every sentence of the critic's quoted texts was compared with the protocol by a script (white space levelled).

| protocol | sentences found | missing | registered |
|---|---|---|---|
| `distance-prereg.md` | 48 | 0 | PS-1465, text equal to the file |
| `blow-entry-amend-1.md` | 33 | 0 | PS-1466, text equal to the file |
| `risk-reward-prereg.md` | 43 | 1 | not registered yet |

- The one difference: a bracket on the generator's names (4ec6e73cf) is put into the sentence of the three main cells. It is harmless. `blow-s2-s1-w0-n0-p0` and `blow-t-s1-k2-q1` are in `cells-rr.names`; the base `blow-b2-s1` is not there yet, as the text says («still to be written»).
- Places: read by me against the critic's line numbers; the three main questions stand in the table, § 3 and § 4 alike.
- Old bars: +530 and +662 stand only in the sentences that withdraw them; +946, ±349, «two main questions», the 13 and the 25 cells are gone. 97 % stands only in the new gates.
- Counts: 14 engine cells = the 14 rows of the cell files. 46 rows − 7 base rows − 2 rows for the distance run = the «other 37». Row 119 = D11 and row 120 = D14 by keys, but for the rung's stop, which both lack.
- `lad_*`, `b2`, `gone` (mutants not run) are used by none of the base rows and by neither D11 nor D14.

## To correct before the risk-reward registration
1. **Row 117 does not exist** in `/data/tk1125/blow-entry/cells-prereg-p*.tsv`: the rows are 0 – 24, 101 – 113, 116, 118 – 124. E14 (no stop, 6/52/21 alone) is **row 17**; `mk2.py` says so («E1's twin is E14 (its own number)»). The number 117 stands in both critic texts, in `blow-entry-amend-1.md` lines 9, 24, 28, in `risk-reward-prereg.md` line 24, and in `risk-reward-keys.md` item 13 of the other branch, which takes the rows «literally». The words beside the number name the cell without doubt, and a literal look-up fails loudly, so no wrong run can come of it. PS-1466 is immutable: it needs one more amendment line.
2. The md5 of the risk-reward cell file is not in the text yet; the text itself asks for it before the start.

## Gaps in the distance protocol, not contradictions of the critic
3. § 3, the way back: the share is defined «of D1 and of D1 − D0», though D6 is MAIN 1 and 3. The stopped twin is D10, which is D1's. For D6 the first print beyond −5 % has to be counted on D6's own trades, as a share of D6 and of D6 − D0.
4. § 3, positions of 6 and more lots: «D1 against D0» only; D6 belongs there too.
5. § 7 says what follows from D1 − D0 above 0. It says nothing for D6 − D0 across 0 with D1 − D0 above 0, the case in which the form that can be sent is not shown.
6. § 2 (b) carries «144 of the 168», «99.7 and 99.5 %». My count is 168 of 168 and 250 of 250 (`tk1125-verifier-2026-12-22-keep-distance.md`), so 100 %. The bar is not touched.
7. The duty of PS-1466 § 3 (the ten worst trades and the way back before any dollar) for S1-ns and S2-ns now falls on D11 and D14; PS-1465 names only D0, D1, D6 for it.

## Checks
- CI on the head SHA: GC success, Quality success.
- Merge without conflict into `origin/master` (11c47cc62) and with `rust-only-hook`, `keep-distance`, `blow-follow`, `risk-reward`. `kb.py check` on the merged tree: 0 errors, 5 warnings.
- Against `origin/master` the branch also brings the files of `t3/tk1125-distance-prereg` (`В-368`, `В-369`, the bank, one line of the rulebook), judged at 00b2f8f48.
- No secrets, no new code.
- Chronicle: `chron.py check` shows 6 broken links, none of them from PS-1464 … PS-1466. PS-1464 points to PS-1466.

Not checked: the critic's numbers themselves (2.8 SE, bands); the line «not run, folded …» under PS-1464, which I see only as the link to the amendment.

Scope vs owner words: «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» - the blow entry is not run for itself and goes into the run with a stop; «возможно кстати причина в наивности выставления лимиток» - the distance run asks just this
Speed first: docs only; the comparison is a script over git and the Chronicle, seconds. The fold saves a run of 46 rows.

LAND t3/tk1125-blow-amend 7ba17756ff69f230995da4e1ba6f77d95cce0c6c

---

# Re-check: `23986d79c1225f0886082c99700af2dbf382b83e`, delta to `7ba17756f` (3 md files, +16 −5)

**Verdict: LAND. All my points are in, no bar is changed. But the stopped twins, named after the text, do not carry what PS-1467 item 1 registers: they reach only 54 % of the trades of D6 beyond −5 %. A Chronicle line on this is needed before any way back is read.**

## My points
| point | where | state |
|---|---|---|
| 1, row 117 → 17 | `blow-entry-amend-1.md` (3 places and a note), `risk-reward-prereg.md` (2), PS-1468 | in; `risk-reward-keys.md` item 13 on `t3/tk1125-risk-reward` still says 117 |
| 2, md5 of the risk-reward cell file | — | open by its own text, due before that start |
| 3, way back of D6 | PS-1467 item 1 | in, see below |
| 4, avalanches of D6 | item 2 | in |
| 5, D6 not visible while D1 is | item 4 | in |
| 6, 168 of 168, 250 of 250 | item 5 | in, numbers equal to mine |
| 7, D11 and D14 | item 3 | in |

**No changed bar.** Items 1 – 3 add prints, 5 – 7 state measured numbers. Item 4 adds a sentence for a case that had none; it is stricter than § 7 of PS-1465 («nothing goes to the site from this run»). The message peaks of item 7 equal `msg-peaks.tsv`. On the two grids it does not name, D6 with one limit stays at 45 in 10 s and 165 / 151 a minute, D1 with one limit is over the venue's 300 (339 / 378).
PS-1467 equals the file. The commit is of 05:33 UTC; the walk through the real book was written at 05:36:55, the registration is stamped 05:37. So «the walk has not been made» was true when committed, no longer when registered.

## The control rows 6114, 6115, 6116
- All four cell files: each line equals its twin (6106, 6111, 6113) but for `ihs=5;sr=a;sg=0` at the end; all other columns are equal. The same three keys part 6109 from 6100 and 6110 from 6101. Binary e686f0a6, rc 0 four times.
- Outputs, four grids, LYN out: every lot of a control row is a lot of its twin. Lots that are not stopped leave at the same time; only D14 has 14 that do not, none of them the first lot of a position.

## What they do not measure
`sr=a` stops at 5 % from the **average of the position**. The unit of the reading is one 500 $ order, and PS-1467 item 1 speaks of the trade's own first print beyond −5 %. Deeper lots improve the average, so the twin often has no stop there; a rung spent by an earlier stop has no twin at all. Counted on the first lots of all positions, four grids together, worst move from the lot's own fill:

| cell | trades beyond −5 % | stopped in the twin | twin not stopped | no twin |
|---|---|---|---|---|
| D6 | 278 | 151 = 54 % | 95 | 32 |
| D1 (twin D10) | 262 | 149 = 57 % | 85 | 28 |
| D11 | 223 | 145 = 65 % | 78 | 0 |
| D14 | 224 | 146 = 65 % | 78 | 0 |

A difference taken only from the twins gives the other 35 – 46 % a way back of zero or none, and the share that decides «пересидка» would rest on half of the trades. The same holds for the words «the same trades in D10» of PS-1465.

**The exact control exists in the engine:** `ihs=5;sr=f;sg=0`, the stop from the lot's own fill price (`macd-exit.md` § 2). Four rows (D1, D6, D11, D14), about a minute a grid. The rungs it spends still leave some trades without a twin: they are counted and named as a line. Without that run: the trades with no stop in the twin are printed apart, with their number, and priced at −5 % and the slip measured on the stopped ones; the share is never quoted from the stopped ones alone.
Either way item 1 needs an amendment line: the first print is not taken from D6's own trades, and what stands in its place.

## Checks
GC and Quality: success on the head SHA. Merge into `origin/master` (46ef8c4f5) and with `blow-follow` and `risk-reward`: no conflict; `kb.py check` on the merged tree: 0 errors, 5 warnings. No code, no secrets.
Not checked: whether anyone read a dollar before the amendment; dollars of any cell.

Scope vs owner words: «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» - the amendment widens the print to D6, D11, D14; the twins as they are would understate the very thing he forbids
Speed first: stored tables, seconds a count; the exact control costs about 4 minutes of engine.

LAND t3/tk1125-blow-amend 23986d79c1225f0886082c99700af2dbf382b83e
