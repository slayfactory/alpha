# TK-1125 critic: run M-MACD pre-registration (Chronicle PS-1443) — 21.12.2026

Object: PS-1443 (branch `t3/tk1125-retune-run-m-tables` @ 01f92851a, commit 03a2c9374), card `kb/task/TK-1125.md` «Retune run M-MACD». Read only; nothing run.

**Verdict: FIX (text only, F1 – F6 below), then the run may start.** The cell set matches the owner's order. The reading rule has three gaps: the owner's loss-of-deposit measure is not an axis, there is no family-wise guard over 83 hosts, and nothing is said about an edge.

## Written blind to the combos results?
Yes, by the timestamps. Commit 03a2c9374 is from 12:38:11 +04:00 and PS-1443 was registered at 12:41. The combos grid results came later: commit 4d10e351b at 12:44:50, and L-1064 / L-1065 / L-1066 at 12:49. The generator (`cells_m_macd.py`) reads only run M's cell rows, not any `risk.tsv`. Two inputs are earlier results, both named in the text. Stage B gave the best settings 6 / 52 / 21, used for host 0 only. The first combos grid (X 2 – 10 %, read before PS-1442) sat beside the impulse-breathing record when G was fixed at 10 s. Neither input picks or ranks a ladder: every host gets the same G and the same setting, so neither biases the host comparison.

## Scope vs owner words
- «нахуя без макди … для макди надо»: yes. 2 016 of the 2 544 rows per phase are MACD combo rows, and the old exit appears only as the OFF control (84 rows) plus OFF + stop (420 rows).
- «протитровать сетку лимиток»: yes. There are 80 ladder hosts (`ls` 5 × `lr` 4 × `ln` 4, cap none) plus 4 references. The grid is centred on the old exit's top, though, which leads to F5.
- «стопы добавляем также 0.1 - 0.3 - 0.5 - 0.7 - 1%»: yes. X takes exactly these five values, and G is 10 s.
- «5% это не стоп это взлом … взлом системы надо искать не в расширении стопа»: half. No X above 1 % is in the run, and each host is compared only with R1 at the same (C, X), which is right. PS-1442's sentence «a wider stop is never an improvement by itself» is not carried into PS-1443, and the owner's deposit-loss measure is «printed beside, not an axis» (F1, F4).

## Speed first
The cost is a model: 60 – 106 min on speed-3, or 91 – 164 min if the gain does not carry to `dump-site`. It is built on measured combos pass walls, and the stop rule per pass is sound. The combos grid has finished (12:44), so the lock order «combos grid first» is already met. **Lever (F6): order the passes phase-major.** Run all 4 chunks at p0 first. A provisional p0 table is then ready after about 4 of 16 passes, roughly 15 – 27 min (модель), so the owner sees a direction early. The label still needs all 4 phases. Disk use is 9.7 – 25 GB against 32 GB free; the remove-after-`risk.tsv` rule and the 12 GB start floor cover it.

## False positive
1. **Best-of-N without a family-wise guard (F2).** Each slice compares 83 hosts against R1 with a one-sided 5 % band. If ladders made no difference, about 0.05 × 83 ≈ 4 hosts per slice would still «beat R1» (догадка: the hosts are correlated, so the real number is uncertain). Across 20 slices that is about 80 draws. Neighbouring ladders share most of their fills, so a noise bump has correlated neighbours and the plateau rule (≥ half the neighbours) passes it easily.
2. **A weak R1 draw (F2).** R1 is a single ladder. If host 111 happens to be poor in a slice, most hosts «beat» it together, which looks like a plateau. Nothing in § 4 detects this case.
3. **The 20 slices are not independent.** They share the hosts, and the five X levels of one combo are close relatives. «≥ 12 of 20 slices» therefore counts far fewer independent confirmations than 12. The rule «3 of 4 combos and 3 of 5 X» helps but does not fix this. Keep it, and print the correlation (F2).

## False negative
1. **An edge (F5).** The grid is centred on run L's best ladder under the OLD exit: `ls` 0.6, `ln` 11, `lr` 1.2. The MACD exits free lot slots faster, so the optimum can lie below `ln` 9, below `ls` 0.45 or outside `lr` 1.1 – 1.25. The thesis would then read «partly» or «no» on a surface that was never bracketed.
2. **One MACD setting on 83 hosts.** This is named in § 6 and accepted: the setting is the owner's default.
3. **Cap none only, `lk` 1 only.** Both are named in § 6 and accepted. The cap-8 probe is in Next.

## Drop basis
Nothing is dropped and no new drop condition is added. (a), (e) and (p) are printed, not used as filters. One risk is not named: `calmar` is computed on the fixed D0 of 10 000 $. A deep ladder (`ln` 15) uses more notional than R1, so its return and its DD both grow. The ratio stays near scale-free, but a position's loss against the capital the owner actually puts up does not (F1).

## Other checks
- `sr=w`, `sp=1` and G 10 s match PS-1441 § 2. A stop row whose book equals its no-stop twin counts once, which is right.
- Equality (1) and (2) are sound. They do not cover a stop or MACD row on a geometric ladder of 13 – 15 rungs (`--ln-wide`): equality (2) covers host 0 only, which has `ln` 10 and stored spacing. The merge conflict is in `engine.rs`, in exactly this code (F3).
- Q4 says «k of 4» but lists about nine columns and does not group them (F4).
- `calmar` = «return / `dd_usd`» mixes % with $. It ranks correctly, but the units should be stated (F4).
- November: «≥ 2 of 3 blocks» plus «both October and December» is adequate. December has only 18 days, so its `calmar_month` is noisier. Print the day count beside it.

## FIX — exact text changes (an amendment to PS-1443 before the run, `chron.py psec add --prereg`)
**F1 (the owner's deposit measure becomes an axis).** In § 3, after the loss-per-position sentence, add: «and the same losses in % of the deposit at L×, where the deposit at L× = the row's `peak_notional_usd` / L (L = 2, 3, 5, 10): the worst position loss and the max drawdown as % of that deposit». In § 4, change Q4 from «k of 4» to «k of 5»: the 5th axis is «worst position loss in % of the deposit at 5× ≤ R1's at the same (C, X)». Change «the loss-per-position columns are printed beside (not an axis …)» to «the loss-per-position columns at 2 / 3 / 10× are printed beside». A slice says «the ladder matters» only when Q4 ≥ 4 of 5.

**F2 (family-wise guard and the R1 check).** In § 4 «A host beats R1», keep the per-host band and add a family band. From the SAME bootstrap draws, take per draw the maximum over the 83 hosts of (draw difference − observed difference). A beater whose observed difference exceeds the 95 % quantile of that maximum is «family-wise». **«The ladder matters» requires a family-wise beater.** A beater that only clears the per-host band makes the slice «partly». Per slice, print: the number of beaters against the chance count 0.05 × 83 ≈ 4.2, the rank of R1 among the 84 hosts, and, when R1 ranks in the lower half, the line «R1 weak in this slice». In that case a beater must also beat the slice's median host by the per-host band. Print beside the thesis label: the number of distinct best-plateau hosts across the 20 slices, and the median pairwise correlation of the slices' host `calmar` vectors.

**F3 (equality on the new combination).** In § 7, after «resolves it with its own gate», add: «the gate includes a test of the stop (`ihs`, `sg`, `sp=1`) on a 15-rung `lr` ladder with `--ln-wide`: the grace window restarts on each rung fill and a stop exit closes all of the position's lots. After pass `M0-p0`, per host print the number of the 5 stop rows that are byte-equal to their no-stop twin; a host with 5 of 5 equal in every combo is flagged "stop never binds" and read separately».

**F4 (Q4 grouping, units, same stop).** In § 4 Q4, replace the list with: «B2 liquidations (`liq_iso2`, `liq_iso3`, `liq_iso5`, `wipe_2500` all ≤) · B3 15-day gaps (`gap_over_15d` ≤) · B4 positive months and weeks (`pos_months` ≥ and `pos_weeks_pct` ≥) · B5 highs (`hi_days` ≥ and `gap_max_h` ≤) · B6 the F1 deposit loss at 5×». In § 3, write `calmar` = marked return $ / `dd_usd` $. In § 4, add PS-1442's sentence: «hosts are compared only at the same (C, X); a wider stop is never an improvement by itself; a best-across-X line is a print, not a finding; ranking is by `calmar` and B2 – B6, never by net $».

**F5 (edge).** In § 4, add: «if the best plateau host of a slice sits on a grid edge (`ls` 0.45 or 0.8, `lr` 1.1 or 1.25, `ln` 9 or 15), that slice's label carries "edge, not bracketed" and Next names the one-step extension on that axis (e.g. `ln` 7, `ls` 0.375); an edge best is never read as the surface's top».

**F6 (speed).** In § 7 «Order», replace the pass order with phase-major: «`M0-p0` (equality and wall), then `M1`–`M3` at p0, then a provisional p0 table (Q1 / Q3 per slice, labelled "p0 only, not the reading"), then the 12 passes at p250 / p500 / p750». The label of § 4 stays on the 4-phase medians.

## Record lines
Scope vs owner words: in scope (MACD on every reading row, the 80-ladder titration, the five stops of the order). The deposit-loss measure is an F1 fix.
Speed first: cost 60 – 106 min (модель, from the combos pass walls); lever: phase-major order (F6), first read at about ¼ of the wall.
False positive: 3 (best-of-N ≈ 4 chance beaters per slice of 83, a weak-R1 draw, 20 correlated slices); fixed by F2.
False negative: 1 open (an unbracketed edge, fixed by F5) + 2 accepted (one MACD setting, cap none / `lk` 1 only).
Drop basis: 2 conditions, 0 checked as detectors, 2 only label (run M's (a)/(e)/(p) and the combos' B1 – B5 are printed, not filters; nothing dropped).
