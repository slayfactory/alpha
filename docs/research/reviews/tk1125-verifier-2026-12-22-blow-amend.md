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
