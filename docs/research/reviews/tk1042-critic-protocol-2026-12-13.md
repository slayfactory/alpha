# TK-1042 — critic on the stage-2 prereg DRAFT, fixed retest family (2026-12-13)

Object: `kb/task/TK-1042/prereg-stage2-draft.md` and `kb/task/TK-1042.md` (SHA b0fd9fac7). Background: TK-1036 (PS-1378 / PS-1380 / PS-1381), `kb/task/TK-1036/data/slot-split.md`, my records `tk1036-critic-protocol-2026-12-13.md` and `tk1036-critic-result-2026-12-13.md`, RULEBOOK §2–§4.

Owner words (verbatim): «для ретестов на время можно выключить или ослабить выход по возврату за уровень»; «меня интересуют устойчивость стратегии и помесячные метрики» (В-299).

**Verdict: FIX** (4 items). The draft is careful: the window's blind spot is counted before the run, all labels are «seen only», the unseen window is not re-used, gates are in place, the monthly headline follows В-299, and the last three months are printed separately.

## 1. Framing check (his / ours)

| condition | his / ours | changes his object? |
|---|---|---|
| «ретест» = a return after a break of **1 %** below the level (`rwd 1`) | ours (TK-1029, PS-1378) | **yes, now measured**: only 35 of the 441 rt exits come after such a break; the returns the stage-1 lever paid on (the first return above L + 0.2 % after a shallow dip, median 20 s after the fill) are outside it. His «ретест» in trader words is any return to the broken level; the depth is ours |
| «на время» = `rw` minutes from the break | ours (reading (b) of PS-1378) | no, kept |
| «ослабить» = threshold L × 1.005 inside the window (`rwt 0.5`) | ours (PS-1378 v2) | no |
| «выключить» inside the window (`rwt -1`, A6x) | his word | no; it is blind at `rwd 1` (FIX 1) |
| «устойчивость … помесячные метрики» = monthly table + robustness block as the headline | his (В-299) | no; done right |
| `rm` maker return exit, `rf 0.75`, B6 | critic's list, not his | no; labelled so in the draft |

No owner question. The decisive «ours» (the 1 % depth) is handled by running his object at reachable depths beside ours (FIX 1).

## 2. The coordinator's question: re-anchor the window or drop it?

**Re-anchor along the depth axis; do not drop it.**
- A **time** window cannot separate the payoff from the cost here. Both the 161 conversions and the 280 deeper rt → rt exits happen in the first minutes (median rt exit 20 s, 371 of 441 within 5 min). Any window that reaches the conversions also reaches the costs: at full reach it is A8; at the 1 % anchor it reaches almost nothing (ceiling +0.18 / +0.07 pp a month).
- The only thing a break-anchored window can add over A8 is **selection by the depth of the dip before the return**: do returns after a deeper dip convert more often than A8's 36.5 % (break-even ≈ 27 %) and cost less per rt → rt? That is the D axis. D ∈ {0.3, 1, 2} % was already the preregistered depth axis of PS-1378 §6.2 (model, MD readings), so D03 is not new.
- Dropping the window would leave «для ретестов … на время» untested at any depth that has events. The maker return exit (A8m) and the follow-through gauge are **cost and regime levers beside it**, not replacements. The gauge can only be described now (seen rows); as a rule it needs new days (FIX 4).

## 3. Answers to §8

1. **Extras.**
   - Keep **D03** (the PS-1378 axis value) and **D01** (nearest to the touch, i.e. to his retest as the first return after a shallow break).
   - Keep **B6** (stop L × 1.01): it tests the cause the stage-1 model named (the 0.8 % stop is hit first in 58–83 % of fills), per RULEBOOK §3 «mechanism → 1–3 fixes → compare».
   - Strike **D05** (an interpolation; open it, counted, if D03 and D01 differ).
   - Strike **A6x at `rwd 1`** (≤ 35 setups, blind; «выключить» goes onto the D cell that shows reach, counted when opened).
   - Counter: 49 → **56** (A8m × 2, A12 × 2, D03, D01, B6).
2. **B against A8 «by group»** is not enough. Pairing by setup IS possible: give each re-entry trade's P&L to the setup that produced it, then form the paired day-difference (B cell − A8) on the R-pool setups. This replaces the impossible «same 228 events vs A5 / A6»: A8 is the right «stay in» comparator for those setups, because their rt fires before the break, so no break-anchored window can keep them. Knock-on setups are counted separately (stage 1 showed 614 / 615 common). FIX 2.
3. **The 50 %-of-A8 yardstick** for A5 / A6 is already decided by the count: the ceiling of 35 setups makes «≥ 50 % of A8's long wins» impossible. That would be a falsifier true by construction. Replace it with efficiency per touched setup against A8 on the same setups: conversion share (vs A8's 36.5 % and break-even 27 %), payoff per conversion (A8 +0.73), cost per rt → rt (A8 −0.27). Keep the 50 % reach line only as a description. FIX 3.
4. **`rm`: run it.** Two param cells, a regime-free cost lever. TK-870 / TK-886 were on another line and at rf 0.2, where the give-ups (72, −50.9 $ against 40.8 $ of fees saved) dominated; at rf 0.5 the exits are deeper and the give-up mix is unknown. My +0.5 pp a month was fees only (model), so the falsifier as written is right. Print the give-ups and their Σ, and the fees saved, per year.

## 4. RULEBOOK §2 line by line

Thesis ✓ · data see the object (ticks; the window's reach now counted) ✓ · his words in columns ✓ · smallest effect and dumb rule ✓ (A5 / A6 ceiling far below the bar: «expected unclear») · plan vs design, unit cost × count ✓ · smoke slice ✓ (`m02`, affected counts printed) · prereg contents ✓ · compute only the delta (cell store searched) ✓ · trial counter ✓ (restate to 56) · non-PGO build is the stated PS-1378 §14 deviation with the coordinator's call ✓ · seen / unseen: the `fwd` window is in the run list for the G-off prefix gate, so unseen rows sit on disk next to the reader; a hard assert is needed (FIX 4).

## 5. FIX list (`file:line → change`)

1. `kb/task/TK-1042/prereg-stage2-draft.md:42-44` (extras), `:70-71` (predictions) and `:80` (§7) → keep D03, D01, B6; strike D05 and A6x (both named as «kept alive, counted when opened»); counter 49 → 56; D03 marked as the PS-1378 §6.2 axis value, D01 / B6 as mine.
2. `prereg-stage2-draft.md:61` (pair reads, «B1 / B2 / B6 vs A8 on the R-pool setups … read by group») → a paired day-difference by parent setup key (re-entry P&L credited to its setup) on the R-pool setups, B cell − A8, with the 7-day block interval; the group table beside; knock-on setups listed with n and pp.
3. `prereg-stage2-draft.md:69` (A5 / A6 falsifier) → read the window and D cells by efficiency on the touched setups against A8 on the same setups: conversion share vs 36.5 % and 27 %, payoff per conversion vs +0.73, cost per rt → rt vs −0.27, per year. «Keeps the gain, pays less» = conversion share above A8's AND cost per rt → rt below A8's in both years. The 50 % reach line stays as a description; no falsifier rests on the 35-setup ceiling.
4. `prereg-stage2-draft.md:49` (§4 Data) and `:94` (§9 run plan) → (a) the reader asserts max entry day ≤ 13.11.2026 on every cell and fails loudly otherwise; (b) a no-engine descriptive step R0b before the batch, not a trial:
   - per-month conversion share and payoff per conversion of A8 L1 / L2 on the stored stage-1 rows (the gauge's first look, open since the unseen read);
   - the dip depth below the level before the base rt exit for the 441 rt setups (tick-store scan, `tools/p42/tk1029/retests.py` style), with the conversion share by depth bin.
   This shows where D must reach; label it «found after the look» if used to name a later depth.

## 6. Two axes (claims of the draft)

| claim | cell | attack |
|---|---|---|
| «A5 / A6 at `rwd 1` are nearly blind» | true (measured: 35 / 441, ceiling +0.18 / +0.07) | a «no effect» there is a true− about the 1 % anchor only, a false− risk about his idea; hence D01 / D03 |
| «A8m expected ≤ 0 from TK-870» | unclear (other line, rf 0.2) | give-up mix at rf 0.5 is unmeasured |
| «B expected E < 0» (stage-1 model) | true− at the 0.8 % stop, provisional | engine exit ≠ fixed take; B6 tests the stop |
| «any seen-only candidate is a lead for new days» | true | the unseen warning (A8 L1 −4.79 over 27 days) cannot be tested here; say it beside every label |

## Development

- **What part works:** the return-exit lever pays when the trade runs on after the first return (+0.73 pp per conversion) and costs about 0.27 pp when it does not. Stage 2 asks how to pay that cost on fewer setups: by depth of the dip (D cells), by a cheaper fill (A8m), and later by regime (the gauge, on new days only).
- **Next, in order:**
  1. R0b descriptions (no engine);
  2. A8m and A12 (param);
  3. D01 / D03 and A5 / A6;
  4. B1 / B2 / B6, paired against A8 by setup;
  5. then the outsiders B3–B5.
- **Kept alive (counted when opened):** D05, `rwd 2`, «выключить» on the D cell with reach, `rw` from the touch, A3 + A8, A8 with a 4 % stop, A10 / A11 with `rm`, the follow-through gauge as a rule on new days, the long side on failed retests, A1 L2 with a stop that tightens after the first take, smaller adds.
- **For the owner, through the coordinator:** every stage-2 label is seen-only, and the next honest check of any of them needs days after 10.12 (collectors restart, M4), which is his data decision.
