# TK-1125 critic: reading of the in-episode ladder (branch `t3/tk1125-ladder-episode` @ 59bfb90bb), 17.12.2026

Verdict: **FIX the reading** (3 claims too broad; the numbers reproduce from `fills.csv.gz` / `coins.csv`). Seen data, one pass, nothing registered: everything here is a description, not a verdict on the method.

Owner words: «лимиток может быть сколько угодно много» · «лимитки следуют за ценой» · «некоторые открывают сделки, уходят в плюс и потом обратно в минус. это хуета какая то» · «опять ты блять в средние числа уводишь зачем» · «… очень длинными шпилями … это должно быть именно подгонкой … на монете свои рисунки».

Counts were recomputed by the critic from the branch's own tables (scratch scripts, not committed): per coin from `coins.csv` (`usd_*`, `committed_*`, `tail_*`), per episode and per rung from `fills.csv.gz` (peak open $ = the sweep of entry / exit instants, 500 $ a position, the executor's `committed_at_once`).

## Scope vs owner words
Scope vs owner words: the run is narrower than «сколько угодно много» (denser rungs in the same band, no deeper rung) and does not count «в плюс и обратно в минус»; details below.
- «лимиток может быть сколько угодно много»: the run tested **more rungs inside the same depth band**, not more depth. `rungs_of` puts R rungs at `linspace(0.15, 0.85, R)` of the depths: rung 1 (15 %) and the last rung (85 %) are the same in base / b10 / b20 (rung 1: 5 128 fills, last rung: 231 fills, +1 473 $ in all three). No setting put a rung beyond the 85 % quantile, so the long wicks («очень длинными шпилями») past the deepest rung are not reached by any ladder here. «more rungs = size» is a statement about density, not about «сколько угодно».
- «лимитки следуют за ценой»: the entry rungs already follow the Kalman centre each second (base); setting c moves the exit target too. Neither moves the depth with the wick in progress.
- «в плюс и потом обратно в минус»: not counted by the executor (no favourable-excursion field in `fills.csv`); a lower bound is given below.
- «в средние числа уводишь»: the report's «money per $ at once 3.4 / 3.4 / 3.5» is a pooled average; per coin and per episode it is a spread, not equal (item 1).

## Speed first
Speed first: no speed finding; run 242 s for 13 settings, read-only review.
Read-only, ~25 min wall, no run. The executor's run (242 s for 13 settings, vf ≈ 1 min, agg 58 s against the 16-min levers pass) is not a speed problem; nothing in this reading needs a re-run except the untested variants listed in item 3.

## 1. «More rungs = size, not shape»: true as the median, not per coin / per episode
Peak open $ grows ×2 / ×4 (per coin median 2.0 / 4.0; q10–q90 1.5–2.15 and 2.5–4.5).

| $ per 1 000 $ of peak open | base | b10 | b20 |
|---|---|---|---|
| per coin (99 coins), q10 / median / q90 | −20.8 / 26.1 / 196.7 | −18.6 / 28.1 / 180.1 | −18.8 / 26.9 / 193.1 |
| coins up / down | 76 / 23 | 77 / 22 | 78 / 21 |
| tails $ per 1 000 peak, per coin median | −45.5 | −41.9 | −39.7 |
| tails $ per 1 000 peak, per episode median | −3.4 | −2.3 | −1.4 |

- **Per coin the return per 1 000 $ moves both ways**: b20 vs base 46 coins better / 42 worse / 11 within ±0.5, the difference q10 −24.4 / q90 +27.8 $ per 1 000. b10: 40 / 45 / 14, q10 −20.7 / q90 +21.9. The median difference is 0.0, which is all the «same» claim sees.
- **$ ratio b20 / base per coin**: q10 0.98, q25 2.46, median 3.75, q75 4.56, q90 5.58 against a peak ratio 4: a quarter of the coins get less than ×2.5 for ×4 money in the book, a tenth more than ×5.5. Sign flips: 3 coins plus → minus, 5 minus → plus.
- **Per episode** (563 with a fill): b20 vs base 248 better / 220 worse / 95 equal per 1 000 peak (q10 −10.9 / q90 +11.2); 8 episodes plus → minus (−181 $), 16 minus → plus (+921 $). So a denser ladder does change which episodes pay, at the edges, in both directions.
- **By rung inside the band (b20, rung 1 = 15 %, rung 20 = 85 %)**: $ per fill rises with depth, 1.06 (rung 1: 5 128 fills +5 423 $) → 6.38 (rung 20: 231 fills +1 473 $); the tail share rises too, 14.7 % → 19.5 %; $ per rung slot falls (5 423 → 1 473). The money of the extra rungs is mostly in the shallow-middle band (rungs 2–8: 34 626 $ of 69 586).
- Tails per $ committed are slightly lower with more rungs (medians above), so «tails ×1.8 / ×3.4» in the report is in $, not per $ held.
- The worst coins under b20 are the base's worst, magnified: POWERUSDT −418 → −2 045 $ (peak 3 000 → 10 500), UAIUSDT tails −2 196 → −8 822 $; best SIRENUSDT +2 319 → +10 216 $.
- **Fix**: replace «size, not shape» by «denser inside the 15–85 % band: median per-$ return unchanged, per coin ±25 $ per 1 000 both ways (46 / 42), no rung deeper than base rung 5 was tested».

## 2. Live exit target (c): +619 $ is five episodes; it fixes part of «в плюс и обратно в минус» and pays for it on the winners
Fill-by-fill match of c to base on (episode, side, rung, entry instant): 8 507 matched (base +16 811 $, c +16 399 $, −412 $), 915 fills only in c (+986 $: the earlier exit frees the rung), 26 only in base (−45 $). c always exits at or before the base (0 later).

| base outcome → c outcome | fills | base $ | c $ | c − base |
|---|---|---|---|---|
| target win → win (smaller) | 4 644 | +38 583 | +27 708 | −10 875 |
| time-out loss → loss (earlier) | 968 | −15 209 | −8 823 | +6 386 |
| time-out win → win | 839 | +6 932 | +6 590 | −342 |
| **time-out loss → maker win** | **718** | **−8 391** | **+2 937** | **+11 328** |
| target win → loss (cut before the target) | 560 | +3 581 | −1 704 | −5 285 |
| time-out loss → time-out loss | 373 | −11 755 | −11 755 | 0 |
| time-out win → loss | 206 | +858 | −765 | −1 623 |

- **«в плюс и потом обратно в минус» — not counted by the executor; lower bound from this match: at least 718 base fills (−8 391 $, 256 episodes, 75 coins) were in net plus (c's maker exit above entry + fees was hit on the same tape) and closed at a time-out loss.** The other 968 + 373 base time-out losses (−26 964 $) are unknown (no excursion field). c turns the 718 into +2 937 $; that is the part of the owner's complaint it addresses.
- It pays for it: 4 644 base winners shrink by −10 875 $ (the live centre walks toward the entry, so the target does), and 560 + 206 fills that the base held to a profit are cut at a loss by c (−6 908 $).
- Per episode: 223 better (+9 357 $) / 318 worse (−8 737 $); the five best episodes (ARIAUSDT|8 +839, BULLAUSDT|13 +427, IRYSUSDT|13 +365, UAIUSDT|26 +348, TAKEUSDT|4 +260) carry it: **without them c − base = −1 619 $**; without the five worst +1 753 $. The report's «+619 $» and «the money stays where it was» should carry this split. At a wick c is −23 $ with 53 episodes worse / 13 better.
- What to try next (lead, not result): the live target only on fills that went into plus (a trailing floor at entry + fees once the price passed it), so the 718 are kept and the 4 644 winners are not shortened; this needs a favourable-excursion field per fill in `levers.exit_trade2`.

## 3. Our assumptions inside the refit that handicap it
The verifier's look-ahead finding (the instant settings know a wick before its candle close) is taken: read the refit on **a1c only**: −4 612 $ against the base (12 154 vs 16 766), at a wick +328 $ (269 fills +3 861 vs 272 +3 533). Every item below is our choice, none comes from the owner:
1. **Two wicks make a ladder.** The base ladder needs ≥ 5 known bursts (`coin_fit.MINKNOWN = 5`, `coin_fit.py:501`); the own ladder takes 2. Untested: a minimum of 3–5 own wicks.
2. **Quantiles 15–85 % of two depths put all 5 rungs strictly between the two wicks**: with depths d1 < d2 the rungs sit at d1 + 0.15…0.85 (d2 − d1), never at either seen depth, never beyond the deeper one. This is the narrow band the reading blames for the far grid — it is built in, not found. a3 (one rung at each own depth) tests the «at the seen depth» part (−4 002 $, but on the instant timing the verifier flags), nothing tests «beyond the deepest own wick».
3. **The own ladder replaces the base ladder** for the rest of the 24-h chain and never switches off. The owner's «в моменте» reads as a ladder for the minutes after the wick; the reading itself finds the loss far from a wick (13 036 far fills, tails −45 638 $). The pooled a2 dilutes the own wicks into the earlier bursts, so it is not the «base + own» union either. Untested: base ladder kept + own rungs added for N minutes after a wick.
4. **Both sides pooled**: `ladder_matrix` selects own wicks by episode, not by side, so an up-spike and a down-spike set one symmetric ladder. Same as the base, but against «на монете свои рисунки» if the coin's spikes are one-sided. Untested.
5. **Depth in pre-wick sigma** (`depth_sig`, sigma at the instant before the extreme) is replayed with the sigma of the moment; after a high-volatility wick the sigma is larger, so the same own depth lands further in price. Not checked by the critic; worth one table (own rung distance in bps vs the wick's distance in bps).
6. **Exit and reaction unchanged**: 25 % turn (`P_TURN = 0.25`), the frozen resting / virtual variant, target at / half way to the pre-wick centre, 600-s time-out. The refit fits depths only; the owner's «подгонка» of the reaction per coin is not part of it.
7. One position per rung: when a rung moves, its old position stays open — the a1c fill count (14 068 vs 8 533) is partly this re-arming; not separated in the tables.

## Critic axes
False positive: c +619 $ is five episodes (ARIAUSDT|8 +839 alone; without the top 5 −1 619 $); b20 +69 586 $: top coin SIRENUSDT +10 216 $ (15 %), last-quarter / best-month shares not counted for this reading.
False negative: the refit's −4 612 $ (a1c) is partly built in by our choices (item 3: 2 wicks, rungs only between two depths, no switch-off, sides pooled); the variants that would remove them were not run, so «the thesis does not hold» covers this construction only.

## Claims to fix in `reading.md`
- Item 4: «size, not shape» → per coin / per episode spread above; «no deeper rung was tested».
- Item 5: «+619 $» → five episodes, −1 619 $ without them; the 718-fill lower bound of «в плюс и обратно в минус».
- Items 1–3, 6: refit numbers on a1c (the verifier's finding); the narrow-band cause marked as our construction (item 3.2 here), not a property of the coin.
