# TK-1125: critic on the reading of the per-lot fill cap (21.12.2026)

Object: `t3/tk1125-fill-cap` @ 92bec7d1d (`kb/task/TK-1125/fill-cap/README.md`, `tables.md`, `cut.tsv`, `check.txt`, `cross.md`), the code of the split maker exit (`src/wickentry/engine.rs::cap_exit`, `walk.rs` `how` codes), the design and its reading rule (`docs/research/reviews/tk1125-turbo-critic-2026-12-21-liquidity-bar.md` § 2, § 4, § 7), the fill-realism lot table (`kb/task/TK-1125/fill-realism/lots-lyn-ake.tsv`, master). My own counts: one awk pass over `/data/tk1125/fill-cap/dump/{fills,fills-cap}.tsv` on srv (rows aligned, 0 misaligned) and over `lots-lyn-ake.tsv`. Labels: «measured» = a count of dump rows; «model» = the design's linear scaled net.

Owner words: «по лин самая большая прибыль и один из самых больших убытков. ни то ни это невозможно достичь на такой марже там просто нет такого объёма» · «ake такая же хуйня какой там объём то вообще».

Scope vs owner words: his question is about extremes — the biggest lots / events of LYN and AKE and whether the volume for them existed. The README answers by book net and coin net; the lot-level extremes are not shown (F4). In scope here: claims 1 – 4 of the brief, LYN / AKE extremes, the pre-written rule § 7. Not done: any run.

Speed first: n/a — a reading; the pass itself took 62 s against a 58 s base (README), no slowdown to judge.

False positive: 4 / 4 / 4 / 4 lots (off / stop / c2 / c4) cut by the cap although the fill-realism measure puts them at ≤ 100 % of the market in the fill second (check B, measured).
False negative: 8 / 8 / 12 / 13 entries kept whole although the measure says > 100 % (check B); plus the uncapped `how` 1 exit remainders, 465 lots (off) / 231 (stop) / 8 (c4) (F1, measured).
Drop basis: 3 conditions (cap 100 %, cap 25 %, coin ban P), 1 checked as a detector (cap 100 % against the fill-realism measure, check B), 2 only label (cap 25 % — no queue data; coin ban P — a label in this pass).

**Verdict: FIX.** The numbers of claims 1 – 2 reproduce; the reading of claim 3 does not hold, and two items of the pre-written rule § 7 were triggered and not applied.

## Claims, checked

1. **Book net none → cap 100 % → cap 25 %** — reproduced from the dump: cap-100 sums 13 561.7 / 8 716.5 / 5 067.8 / 4 879.4 $ (off / stop / c2 / c4), equal to `tables.md`; `net_usd` in the dump is already weighted. Holds as numbers. Its label is F1 / F3.
2. **LYN is 48 – 77 % of the cut; December −30 … −41 %** — reproduced: LYN 1 218 / 1 777 (69 %), 833 / 1 084 (77 %), 604 / 896 (67 %), 353 / 728 (48 %); December 3 829 → 2 434 (−36 %), 3 110 → 2 185 (−30 %), 1 803 → 1 060 (−41 %), 1 620 → 1 105 (−32 %). These are one fact, not two: LYN December is 88 / 90 / 81 / 66 % of each book's December cut (off 1 221 of 1 395 $, stop 833 of 925, c2 603 of 743, c4 342 of 515). Say so (F6).
3. **«The engine sells the unfilled part a second or more later and keeps 91 – 100 % of the net»** — the ratio is right (off 2 515 / 2 754 = 91 %, stop 4 563 / 4 574 = 99.8 %), the reading is not. See F1: the later exit is mostly an **uncapped taker**, so it does hide unfillable volume.
4. **Deviations** — stated honestly; F1 adds one the README does not list: the remainder of a split exit that ends by `how` 1 is neither capped nor in check A.

## Findings

**F1 (decides the stop / off label). The remainder of a split maker exit mostly leaves as an uncapped taker.** `cap_exit` re-walks the rest from the next second; if the walk ends with `how` 0 it is capped again (correct; `MAX_PARTS` 64 is never hit, max 5 parts), but if the centre is already through at the re-placement (`how` 1, «the target was already through at the arrival of the order (taker)», `walk.rs:130`) the whole rest exits at that print with no cap and no depth. Measured, lots with a split exit by the last piece's `how` (lots, blended net $):

| book | split lots | last piece maker (`how` 0, capped) | last piece taker `how` 1 (uncapped) | other takers (`how` 3 / 4 / 21 / 30) |
|---|---|---|---|---|
| off | 767 | 294, +308 | **465, +2 344** | 8, −12 |
| stop | 340 | 103, +1 308 | **231, +3 333** | 6, +36 |
| c4 | 24 | 13, +128 | 8, +71 | 3, +15 |

So 89 % (off) and 71 % (stop) of the split-lot net rides on a taker exit of the rest that nothing checks (check A is entries only; the README says the exit pieces are not in the dump). «Keeps 91 – 100 %» is the engine keeping its own uncapped fill, not evidence that the later exit was fillable. The engine's cap-100 net for off / stop is therefore not a bounded optimistic end of a fillable exit; the model (rest valued at 0) is the only bound that does not lean on uncapped volume. Fix: before off / stop reach the owner as one number, either (a) cap the `how` 1 rest like a maker piece (the rest rests at the centre; a print through our level is the volume that could fill it — the same `matching_usd` at the order's price), or (b) add the row the README's Next 2 offers (rest of a split exit dropped) and show the range. Until then: off 12.3 – 13.6 k, stop 5.0 – 8.7 k, as the README's range already says — but the top of the range is not «optimistic but fillable», it is «unchecked».

**F2 (rule § 7 triggered, not applied). LYN December capped net > +100 $ in off (+254 $) and stop (+121 $).** The rule: «> +100 $ = show him those lots before any further claim». Measured, what those lots are: off 38 LYN December lots — 29 of them are split exits ended by the `how` 1 taker, +239 $ of the +254 $; stop 38 lots — 17 split exits ended by `how` 1, +304 $, against −210 $ of `how` 4 stop exits. The biggest: 12-16 14:21:18, three lots +54 / +50 / +35 $ (one at w 0.59), each `parts` 1, `how` 1. Why the first piece was small (fill-realism lot table, maker exits of LYN in December): in 35 of 56 (off) and 27 of 33 (stop) the market on our side in the exit second was < 10 % of ours, so ≥ 90 % of the lot went to the uncapped next-second taker. That is the same unfillable volume the owner named («там просто нет такого объёма»): December LYN had 12.9 k$ of all prints in 5 minutes (design § 2). The model gives off LYN December +42 $, stop −217 $ (design § 2) — consistent with his word. Fix: the table of those lots in the README, and the sentence that the residual December LYN profit is the uncapped remainder of the exit.

**F3 (rule § 7 labels not printed).** Ratio capped / uncapped net, from the tables (measured ratios; the model end from `cross.md`):

| book | cap 100 %, engine | label | cap 100 %, model end | label | cap 25 % (S1), engine | label |
|---|---|---|---|---|---|---|
| off | 0.884 | real at 500 $ | 0.802 | real at 500 $ | 0.792 | partly paper |
| stop | 0.889 | real at 500 $ | **0.513** | partly paper | 0.783 | partly paper |
| c2 | 0.850 | real at 500 $ | 0.871 | real at 500 $ | 0.792 | partly paper |
| c4 | 0.870 | real at 500 $ | 0.870 | real at 500 $ | 0.819 | real at 500 $ |

c2 and c4 are «real at 500 $» at both ends (their exits are MACD takers; the cap moves them little). For stop the two ends give different labels, and by F1 the engine end rests on uncapped exits: the label is «not known without the exit side» (the spirit of § 7's P / S1 rule: do not average), off is on the 0.8 edge at the model end. No book changes sign between P and S1. These are labels, not closures (В-282); under 0.8 the next step of § 7 is the size axis.

**F4 (the question asked is about extremes). Add the lot-level table, top wins / losses, none vs cap 100 %.** Measured:
- LYN holds the three biggest winning lots of every book without the cap (off / stop / c4: 12-17 08:33:08, +173 / +150 / +139 $; c2: 12-17 08:00:42, +240 / +209 $ and 08:33:08 +159 $). After the cap none of the top three wins of any book is LYN (TAKE, AIN, AIOT, IRYS, +69 … +95 $). The profit extreme he named is gone at the entry side.
- LYN's loss extreme: c2, 12-17 08:00:36, seven lots −307 $ in all (−65 $ the biggest, the second-largest c2 loss). After the cap one lot remains, −63 $ at w 0.97 (484 $ of matching $ for 500 $ of ours): just outside the top three c2 losses (the third is −63.5 $), fillable at its entry, its exit a MACD taker (slippage not measured).
This table is the direct answer to «самая большая прибыль и один из самых больших убытков»; the coin and book sums are one step removed from it.

**F5 (AKE: the volume was there at entry; say it as that). The README's «its measured result is not an artefact of the cap» answers a question he did not ask.** AKE's extreme is one event: 28.11 05:45:59, **10 lots (5 000 $) filled in one second**, c2 −491 $, c4 −585 $ (the three largest c4 losses, −70 / −69 / −68 $), unchanged by the cap (w 1). Its volume, measured (fill-realism lot table): at entry 5 000 $ of ours against 1.26 M$ of matching $ in the second (0.4 %), 4.9 M$ of all prints in the minute — fillable many times over. At exit (MACD taker, 7 s later) 4.4 – 4.5 k$ of ours against 9.0 k$ (c2) / 62.4 k$ (c4) of same-side prints in the second (50 % / 7 %), 151 k$ / 273 k$ of all prints, 5 M$ in the minute: plausible volume, slippage of the c2 exit not measured. So AKE does **not** show an impossible extreme by volume; what it shows is concentration — ten rungs of the ladder in one wick-second. The answer to «какой там объём то вообще»: 1.26 M$ in that second at entry; the direction it points to is the ladder's per-event exposure, not liquidity.

**F6 (minor).** Claims 1 and 2 should say that the December cut is LYN December (88 / 90 / 81 / 66 %, see claim 2) — otherwise «December −30 … −41 %» reads as a second, independent effect.

## The seven moves (short)

1. Speaker off: every number above is a dump row count; the README's sums reproduce.
2. Question vs number: he asked about extreme lots and volume; the README gives book / coin net (F4, F5).
3. Object and what the data see: the cap sees maker entries and maker exit pieces; it does not see `how` 1 remainders, stops, MACD and end-of-tape exits — where the residual LYN December money sits (F1, F2).
4. Whose words: the labels and their 0.8 / 0.5 bounds are ours (design § 7); the cap value 100 % is not a choice; the 1-s life and the 25 % are ours.
5. What the bar could see: check A covers entries only; nothing checked the `how` 1 rest.
6. Sum opened: split-lot net by last piece (F1); December cut by coin (claim 2); LYN December by exit type (F2).
7. Pushed the other way: the cap does not only cut wins — it removed 6 of 7 lots of the LYN c2 loss cluster (−307 → −63 $), and S1 never flips a book's sign; the remaining loss tail (IRYS −342 $ off, AKE −70 $ c4) is fillable at entry and is, if anything, flattered by unmeasured taker slippage.

## What works, what next

The entry-side cap works as designed (check A 0 violations, check B 0 differences, keys-off bit-equal) and it does remove the LYN profit extreme the owner named; c2 / c4 are «real at 500 $» at both ends. Next, in order: (1) cap the `how` 1 rest (or the drop-the-rest row) — one pass, ~60 s — then re-label off / stop; (2) the LYN December lot table and the lot-level extremes table into the README; (3) AKE stated as «volume there, 10 lots in one second» and handed to the exposure axis, not the liquidity bar.
