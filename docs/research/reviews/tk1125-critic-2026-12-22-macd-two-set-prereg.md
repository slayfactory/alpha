# TK-1125 critic: two-setting MACD exit (H-465), protocol draft before code and run — FIX

Date 22.12.2026. Object: `kb/task/TK-1125/macd-exit/two-set-prereg.md` @ b4bb3eb46. Nothing was run and no engine code changed: only stored lots were read (`/data/tk1125/retune-macd/bar100/main/H-J-p*` cost row c1, and `offstop/H-J-p*`; Oct 1 – Dec 18 2026, no LYN). These rows have no stop and re-entry on. Every number below is measured there unless marked otherwise.

**Verdict: FIX (8 items).** The idea stays open. The draft as written cannot test it: with «wait until S is green» the first set decides almost nothing.

## 1. The main finding: the draft's rule Z is mostly «the slower set alone»

Nothing exits before the middle, and the slower histogram S turns green after the fast one F. So F's cross changes nothing, and Z = rule P on S alone. Checked on the stored pair x1 (2 / 39 / 15) and x2.5 (5 / 98 / 38), both on 0.1-s bars, first position of a rung per window, 13 977 pairs over 4 phases:

| fact | value |
|---|---|
| S crosses later than F | 99.4 % of lots; lag 0.5 / 1.3 / 2.6 s (10 / 50 / 90 %) |
| Z with «wait for green» gives the same exit as S alone | 88.4 % of lots (the rest: S already favourable at the entry, 11.5 %) |
| S crosses only after F's green run is over | 41.8 % of lots |
| lots closed by S's own signal in the end | 20 216 of 20 222 |

The draft asks for «supports … also against the same set used alone». On 88 % of the lots that difference is zero by construction, so «supports» is nearly unreachable whatever the market does.

## 2. Answers

**Q1. Does rule Z say what he said?** Partly.

| place in the draft | whose | comment |
|---|---|---|
| middle = colour change of the histogram | his: «середина это 0 да. смена цвета» | right |
| other settings after the middle, on the trail | his: «после середины, именно на трейле другие настройки» | right |
| S must be green before the trail starts (§ 2 item 4) | **ours, changes the object** | he switches settings at the middle; the draft switches 1.3 s later (median) |
| F going back closes the lot (the proposal) | **ours** | a different exit on 42 % of the lots, not a safety net |
| the break = ONE lower 0.1-s bar | his «тренд зеленых прервется» + ours (one bar) | see Q5: it decides the width of the trail more than the periods do |
| «чуть пошире» = all three periods × k | ours | x3 is not «чуть»; drop it |
| an entry already in the favourable colour waits for a new change | ours (В-354 says so) | 23.2 % of first lots; label them |
| bars 0.1 s | his question «Может попробуем макди 0.1с сделать?» | its stored label is «open», not chosen |
| first set 2 / 39 / 15 | his: «с дефолтной настройкой 2 39 15» | right |
| book H-J, four phases, +100 ms and 2 ticks | ours | conventions, keep |

Question for the owner, not blocking (both readings are in the cells): «В момент смены цвета быстрой гистограммы медленная почти всегда ещё красная, в среднем около секунды. Трейл по медленной начинаем сразу или ждём, пока и она позеленеет?»

**Q2. The open point.** Main variant: **S is read from the middle on, whatever its colour; exit at the first bar where S is lower (in the position's favour direction) than its previous bar.** Reasons:
- it is the only reading where his middle does something;
- no lot is left without a signal, so no closer is needed;
- with x1 it is rule P bar for bar (after the cross the previous bar is green), so the control stays exact.

The F-back closer is rejected. Computed from the stored lots (both histograms against the position at entry): on the 42 % of lots it touches, it gives −19.4 bps against x1 (day-block SE 1.9) and −0.6 against simply waiting for S (SE 5.4). Overall it is −0.2 against x1 (SE 1.5). It also guards an empty set: S's own signal closed all but 6 of 20 222 lots.

May S's break be read on a bar where F has already turned back? **Yes.** After the middle F is not read at all. The first bar that can fire is the one after the middle bar, as in rule P.

**Q3. Confounds.**
- *Same entries:* sound. All 13 981 first lots of x1 exist in x2.5 too (13 981 joined). Use first positions per window; the column `ep` is not the window, the key is `win_d_ms`.
- *Longer hold:* **not controlled.** Median hold is 1.28 s for x1 and 2.94 s for x2.5. In stage B a plain timer earned more the longer it held (0.25-s bars, zero slip): 2 566 $ at 10 bars, 6 562 $ at 40, 10 605 $ at 240. A hold-matched timer is needed.
- *Slot freed:* does not touch first positions; it does touch the live book. The re-entry rule in § 4 reduces it.
- *Stop before the middle:* cannot happen with 10 s of grace. No x1 lot lived over 10 s (0 of 21 341), 50 of 20 222 for x2.5, and no middle came later than 10 s. The stop is inert here; say so and do not credit it.
- *Controls:* x1 separates nothing but the code. «S alone» separates two settings from one slower one **only** with the main variant above.

**Q4. The reading rule.** Day-block bootstrap on x2.5 minus x1 (3 494 first lots a phase, 79 days, SE 2.55 bps):

| true effect, bps | passes «supports» (two sets) | passes for one set |
|---|---|---|
| 0 | 2 % | 5 % |
| 5 | 32 % | 47 % |
| 7 | 53 % | 69 % |
| 10 | 78 % | 90 % |

Noise rarely passes; a real effect often fails. With no effect «against» appears in 9 % of draws, so the usual answer is «mixed», which says nothing. «3 of 4 phases» adds little: the phases' daily differences correlate 0.65 – 0.84. Smallest visible effect 2.8 × SE = **7.1 bps a lot, about 1 250 $ a phase at 500 $ a limit** (12 % of 10 000 $). The two sets of this simulation are x2.5 and the 0.25-s bar, a stand-in for neighbours. The SE of the new main variant is not measured.

**Q5. What the stored results already say.** First lots, H-J, bps a lot:

| pair | difference | SE | Oct / Nov / Dec |
|---|---|---|---|
| P x2.5 − P x1 (≈ the draft's Z) | −0.5 | 2.6 | −2.6 / −2.8 / +7.3 |
| T x2.5 − P x1 | +3.3 | 3.6 | −1.8 / +2.5 / +14.4 |
| T x2.5 − P x2.5 | +3.8 | 2.6 | +0.8 / +5.3 / +7.1 |

- Against: a slower set with the one-bar break brings nothing visible. Live book C2 (printed table, LYN included): return 4.30 % for x1 and 3.20 % for x2.5; drawdown 10.55 % and 13.85 %.
- Against the thesis sentence «a wider second set breaks later»: from its own cross to the exit x2.5 lasts 0.5 s, x1 0.3 s (medians). Most of the extra hold is waiting for the colour (lag 1.3 s), not a wider trail. After the exit the trend made a new high (same table) in 62.6 % of x2.5 exits and 52.5 % of x1 exits, so the wider set breaks early MORE often. One lower bar is noise at any period: 60 – 62 % of bars in a green run are lower than the one before.
- For: x1 does leave early (52.5 % new highs afterwards). Where S crossed while F was still green (58 % of the lots counted for the closer), S earned +13.7 bps over x1 (SE 2.1). That group is known only afterwards, so it is a hint, not a rule.
- For: holding the slower set to its zero line (rule T) points up in all three months against its own one-bar break. Not past the visible limit.

**Q6. Smallest cell list:** 16 cells, see § 3, fix 4.

## 3. FIX list with replacement text (`kb/task/TK-1125/macd-exit/two-set-prereg.md`)

**Fix 1, § 1 «Wrong if».** Replace with:
> Wrong at this definition if, on the same first entries, the second set read from the middle on is not better than 2 / 39 / 15 alone, or not better than a timer with the same median hold. Known before the run: the slower set used alone (x2.5) gives −0.5 bps a lot against x1 (SE 2.6).

**Fix 2, § 2 items 3 and 4.** Replace both with:
> 3. After the middle only S is read (F no longer matters). Exit at the end of the first bar after the middle bar where S is lower than its previous bar (a short: higher), whatever the colour of S. With S = F this is rule P bar for bar (unit test: every lot of a hand tape and of one real window).
> 4. «S starts at once, not when S turns green» is our reading; the other reading (wait for S green) equals the second set used alone on 88 % of lots (stored x2.5), so the «alone» cells show it. No extra closer: a lot without a break lives until the stop or, in the OrTake mode, the centre.
> 4a. Labels per lot, nothing removed: S's colour at the middle; the entry already in the favourable colour; seconds from the middle to the exit; S made a new high after the exit.

**Fix 3, § 3 common line, the stop.** Add:
> The stop cannot act in the first 10 s, and the stored x1 lots all closed before 10 s: it is expected to be inert. Its exits are counted per cell.

**Fix 4, § 3 cells.** Replace the list with:
> Mode «MACD only», bars 0.1 s, first set 2 / 39 / 15, second sets x1.5 = 3 / 58 / 22, x2 = 4 / 78 / 30, x2.5 = 5 / 98 / 38 (the stored neighbour).
> A. Paired part, one fill per rung per window: x1 = rule P (1) · rule Z with each second set (3) · each second set alone, rule P (3) · timers of 13, 16, 20, 25, 30 bars from the fill (5; `mk=t`, `mw=100`).
> B. Live book with the re-entry rule below: x1 and rule Z with each second set (4).
> 16 cells × 4 phases. Not run: x3, OrTake (in the stored C4 book P still closes 93 – 97 % of lots), rule T (stored).

**Fix 5, § 3 re-entry.** Replace «re-entry OFF» with the text in § 4 below.

**Fix 6, § 4 reading.** Replace the first and third bullets with:
> Statistic: the difference of net bps of the same first lot (all lots, also those without a middle), mean over the four phases together; band = 5 – 95 % of a day-block bootstrap. Before the middle both arms are the same position, so this IS the change of the captured move after the middle.
> Three comparisons for each second set: Z − x1 · Z − the timer with the nearest median hold (chosen by hold, never by money) · Z − the same set alone.
> «Supports»: for x1.5 and x2, or x2 and x2.5, the band of Z − x1 and of Z − timer is above 0. «Two settings matter»: also Z − alone above 0. «Against»: the upper end of Z − x1 is below 0 for all three sets. Otherwise «not visible», printed with the smallest visible effect (2.8 × SE of that comparison; about 7 bps on the stored x2.5 pair). Months, phases, the best day and the two best coins are printed beside, they decide nothing.

**Fix 7, new section «Drop basis» (В-350; the draft has none).** Add:
> | condition | whose | formula | checked | removes |
> |---|---|---|---|---|
> | LYNUSDT out | his (В-360 spec) | coin | — | one coin |
> | one position per rung per window (part A) | ours, for pairing only | first fill by `win_d_ms` | — | repeats: 1 764 of 5 194 lots (x1, phase 0); they stay in part B |
> | new-impulse rule (part B) | ours | § 4 of the critic record | not checked on his episodes: label only | see there |
> | fill not above the traded second | fact of the tape | cap on the second's traded $ | fill-cap record | count per cell |
> | entry waits for a new colour change | ours (В-354) | — | not checked: label only | 0 (23 % labelled) |

**Fix 8, § 5 cost.** Replace with:
> 16 cells × 4 phases; model 36 s + 0.75 s a cell per pass = 48 s, about 3.5 min in all. New code: rule Z with the second set's three keys (`macd.rs`, `run.rs`) and the re-entry value «new impulse» (`engine.rs`, both places that re-arm a rung). Gate: CI, and x1 with Z = rule P byte for byte.

## 4. Re-entry on a new impulse (owner input of 22.12)

His words: «да если был новый импульс мы пока такое рассматриваем. конечно. запрет на повторные входы наверрно был наследием предыдущей страты». A repeat inside the same impulse was **not named by him**; it is treated as not allowed until he says otherwise.

**Our definition, not his: a new impulse starts only after the price has come back to the live centre.** After an exit the rung stays off until the first print at or through the live centre of that second; from the next print it is armed as usual, and the usual burst and share conditions decide. Causal (past prints and the centre the engine already keeps), no new parameter.

Counted on book C2 (rule T, 6 / 52 / 21, no LYN), repeats of a rung in the same window; a centre exit of any stored lot on that coin and side proves the return:

| phase | lots | repeats | pass | do not pass | not decidable from stored lots | pass by «120 s since the exit» |
|---|---|---|---|---|---|---|
| 0 | 4 784 | 1 354 | **370 (27 %)** | 851 | 133 | 717 |
| 250 | 4 953 | 1 437 | 330 | 923 | 184 | 748 |
| 500 | 5 062 | 1 535 | 376 | 971 | 188 | 817 |
| 750 | 4 888 | 1 378 | 352 | 865 | 161 | 742 |

- So 370 to 503 of the 1 354 pass. Median time from the exit to the return: 328 s; half of the refused repeats come within 26 s of the exit.
- The alternative «the 120-s burst window holds only prints after the exit» passes 717, but in 354 of them no return to the centre is proven: the same wick can still be on. Kept as a label.
- Because the return comes minutes after an exit that differs by 1 – 2 s between cells, the later entries become almost the same in every cell. That also weakens confound 3.
- The refused lots were not losers here (+15.5 bps, 658 $ at phase 0, zero slip; first lots +22.1). The rule is for his notion of an impulse, not for profit. These are counts on a book where every repeat was allowed; a refused repeat could fill later, which only the run shows.

**Replacement text for § 3 («re-entry OFF»):**
> Re-entry. Owner: «да если был новый импульс мы пока такое рассматриваем». Part A: one fill per rung per window (pairing only). Part B: a rung may fill again in the window only on a new impulse. OUR definition: after any exit of the rung's lot, a print at or through the live centre comes first; the rung is armed from the next print. A repeat inside the same impulse is not named by the owner and is not taken until he says so; the number of refused repeats is printed per cell and month, with the stored reference (851 of 1 354 on C2, phase 0). Label beside: 120 s passed since the exit. Check before relying on it: 5 – 10 repeats shown to the owner, passed and refused.

## 5. Development

- **What works:** x1 does leave before the end of the trend; holding the slower set to its zero line points up in all three months.
- **Why the periods alone do not help:** the exit is one lower 0.1-s bar, and that happens on about 60 % of bars at both speeds.
- **Next, if Z is «not visible»:** keep the two settings and change the break: two lower bars in a row, or a fall by a share of the run's own peak, or S back at zero after the middle (rule T on the second set). Second: S on 0.25-s bars with 2 / 39 / 15, «пошире» by the bar and not by the periods.
- **Outsider kept:** switch to S only when F is still green at S's cross, otherwise rule P. The +13.7 bps group suggests it; it needs a causal form first.
- **Do first for him:** 10 – 20 trades with both histograms, the middle and both exits marked. That checks «чуть пошире» faster than a grid.

## 6. Record lines

Scope vs owner words: his middle and his second set are kept; three ideas of ours (wait for green, the F-back closer, x3) are taken out; re-entry follows his new words with our definition named as ours.
Speed first: stored lots only (the main read took 8 s), no engine run; the proposed run is 16 cells, about 3.5 min (model) against under 7 min in the draft.
Drop basis: 5 conditions, 0 checked as detectors, 2 only label (fix 7); the draft had no such section.
False positive: n/a — a protocol before a run; noted for the stored pair: December alone carries the + of x2.5 (+7.3 bps, Oct – Nov negative).
False negative: n/a — a protocol before a run; the draft's own rule would miss a true +5 bps in 68 % of draws.
Not checked: rule Z's main variant itself (it needs the tape), its SE, the second host, the effect of the stop and the fill cap on these entries.
