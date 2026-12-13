# TK-1036 stage 1 — result critic (2026-12-13)

Object: branch `worktree-agent-af6ed06b65915151d` at SHA 0ae02dda0, prereg PS-1378, card `kb/task/TK-1036.md`, data `kb/task/TK-1036/data/` (`tables-engine.md`, `monthly.md`, `tables-model.md`, `engine-extras.json`), reader `tools/p42/tk1036/`, null `tools/p42/tk1024/null.py`. Protocol critic: `tk1036-critic-protocol-2026-12-13.md` (PASS on v2).

Owner words (verbatim): «я думаю что помимо тупых тейк стопов и трейлов надо потестить ретесты» · «для ретестов на время можно выключить или ослабить выход по возврату за уровень» · «ретестами я хочу увеличить длинную прибыль и чуть зайти в зону снижения коротких убытков … сообщающиеся сосуды».

**Verdict: FIX** (7 items: labels, the headline, an equal-risk line, wording). No engine rerun is needed. The measurement holds: frozen binary, G-off 16/16, G-reader pass, preregistered values, no cell picked after the look.

## 1. My reading of the numbers (all seen data, measured unless labelled)

**The clean lever is A8 on L1, not L2.** A8 L1 (`rf 0.5 rk 0`, the same 2.5 % stop and position as the base) against the base, paired by setup: Δ +3.56 / +2.72 pp a month (2025 / 2026), 90 % intervals [+1.13, +6.66] and [+0.76, +5.00] (each year above 0), pooled +2.98 [+1.46, +4.87]. Δ ≥ 0 in 13 of 16 months. Stops 19 / 22 against 20 / 22, max stops in a row 1 / 2 (= base), перехай 37 / 56 against 40 / 49 days. On a $500 deposit that is +$33 / +$30 a month against +$15 / +$16.

**Is +2.86 on L2 the return-exit lever or the wide stop?** It is the return-exit lever. It is paired against the L2 control, which already has the wide stop. The same lever gives +2.98 on L1. The wide stop alone (L2 control − base) is +3.42 / +1.48, pooled +2.09. The two add up: A8 L2 − base = +6.69 / +4.15 ≈ 2.98 + 2.09. So the L2 headline +8.10 pp a month is **two levers**, and only +2.86 of it is the retest / return-exit lever.

**Is the L2 money at the base's risk?** No.
- Per trade: the worst-case loss is 6 % against 2.5 % (2.4×). The realized average stop is −3.06 … −3.66 % against −1.48 … −1.62 % (2.2×, measured).
- DD: A8 L2 has 6.6 / 9.3 % against the base's 8.0 / 4.6 %. A8 L1 has 10.7 / 9.0 %, so DD doubles in 2026 even at the base's stop.
- At equal risk (model: scaled from the cells' own day-Sharpe and DD in the table; not yet the measured `affected.equal_risk` line):

| cell | pp a month as run | at the base's day-SD | at the base's max DD |
|---|---|---|---|
| base L1 | +3.05 / +3.20 | — | — |
| A8 L1 | +6.61 / +5.92 | ≈ +4.7 / +4.0 | ≈ +4.9 / +3.0 |
| L2 control | +6.47 / +4.68 | ≈ +4.6 / +3.8 | ≈ +8.1 / +2.9 |
| A8 L2 | +9.74 / +7.35 | ≈ +5.9 / +4.5 | ≈ +11.8 / +3.6 |
| A1 L2 | +9.93 / +14.20 | ≈ +3.2 / +4.6 | ≈ +5.5 / +4.4 |

At equal day volatility, A8 still beats the base in both years on both lines (Sharpe 3.7 / 3.7 on L1 and 4.6 / 4.2 on L2, against 2.4 / 3.0). At equal max DD the 2026 gain is about 0 on L1. The base's 2026 DD of 4.6 % is unusually low, and one DD figure per year is a single-path, noisy measure. A1 L2 at equal day-SD is about the L2 control: most of its raw +12.86 is size of risk, not edge.

**Vessels (his words), A8 L1 against the base, Σ pp a month (n):**

| vessel | base 2025 / 2026 | A8 L1 2025 / 2026 | change |
|---|---|---|---|
| long wins | +9.80 (62) / +6.06 (70) | +18.69 (123) / +14.37 (168) | **+8.9 / +8.3** |
| small wins | +1.68 (66) / +1.93 (136) | +0.01 (1) / +0.05 (6) | −1.7 / −1.9 |
| small minuses | −2.51 (99) / −1.54 (140) | −6.42 (104) / −5.26 (172) | **−3.9 / −3.7 (worse)** |
| stops | −5.92 (20) / −3.25 (22) | −5.67 (19) / −3.25 (22) | +0.25 / 0 |

His «увеличить длинную прибыль» is met (long wins about doubled, in both years). His «чуть … снижения коротких убытков» is **not**: the small minuses grew from about −0.12 % to −0.31 … −0.34 % each, because the exit now sits at L + 0.5 %. The stops did not move. So the price of the long profit is paid from the small-minus vessel, not from stops. This is the vessel picture to show him, beside the net.

A1 (rt off) is the opposite trade-off. The small minuses vanish (1–3 left), but the stops go from 20 / 22 to 72 / 91 on L1 and from 6 / 8 to 28 / 35 on L2 (−24.8 / −13.8 pp a month on L2). Max stops in a row is 4 on L1 against 2.

**Shape of the gain (push the way it is not leaning):**
- The gain rests on the tail. A8 L1 without the 5 best setups is +1.62 / +1.07. Three months (2025-11, 2026-01, 2026-05) carry about 54 % of the 16 monthly Δ (my sum from `monthly.md`).
- The gain thins at the end: the A8 L1 − base Δ in 2026-09 / 10 / 11 is −1.7 / −1.5 / +0.5. The unseen window follows directly, and the base already lost money in it (−5.36 %).
- Strong against chance: a **monotone dose-response** in both years and on both lines, with A7 (rf 0.1) negative and the loosenings at or above the base (A2 smallest; A3 / A8 / A9 at +2.7 … +3.4). A9 − A8 ≈ 0, so this is a plateau, not a picked peak, and rf 0.5 was preregistered.

**The label machinery is blind here, and one label is mis-cited.** `tools/p42/tk1024/null.py:50` draws a same-count random set from base ∪ cell and sums Σ(cell − base). Setups the lever does not touch carry Δ = 0. So for a global exit lever touching 65–77 % of setups, the null p50 is already 60–80 % of Δ, and where affected = all it equals Δ (P = 1.00: `a1_l2 vs x_e25_cn`, `a9_l2`, `a3_l2`). «> null p95» therefore tests the share of setups touched, not the lever. The card's weak points say so; the labels do not act on it.

`tools/p42/tk1036/tables.py:76`, the fallback branch, prints «plus, not distinguishable from volatility (rule 4 …)» for A8 L2, A9, A3 and A4 L1. Prereg rule 4 means «net > 0 and the twin / the wide-stop dumb rule NOT beaten». For A8 L2 the dumb rule (the L2 control) IS beaten, with the interval above 0 in each year. So rule 4 does not apply, and the label is wrong by the letter. As written, A8 L2 falls into a gap of the reading rule: not works / candidate (degenerate null), not rule 4 (twin beaten), not unclear (interval excludes 0). RULEBOOK §4 path: an amendment, not a hand relabel.

**Model arm B and the adds.**
- Re-entry at the band, as a bracket on ticks: E < 0 in both years in 16 of 20 readings. The real − twin intervals span 0 (e.g. B1x1 maker: T0 [−0.13, +0.17], T2 [−0.12, +0.08], N3 [−0.14, +0.07]).
- The stop L × 1.005 sits 0.8 % from the fill and is hit first in about 58 % of fills, the same as for the random moments. At this geometry the retest adds nothing measurable over a random moment.
- This stays provisional: G-model-engine was not run, and the bracket (take 1–4 %) is not the engine's exit (ladder + trail).
- Adds C1 / C2a: the exposure-neutral excess is negative in all 8 rows. On A1, the add raises stops from 72 to 93 (C1, 2025).

## 2. Two axes

| result | cell | attack |
|---|---|---|
| A8 L1 (rt lever at the base's stop) | **true+ leaning, candidate at this definition** (seen data) | tail-carried (without the top 5 setups +1.6 / +1.1); 2026 tail months negative; DD × 2 in 2026; small minuses worse; unseen not read |
| A8 L2 «+8.10, +2.86» | true+ for the lever (+2.86 additive); the headline mixes two levers and 2.2–2.4× the per-trade risk | label mis-cited (FIX 1) |
| A3 / A9 (rs 30 / rf 1.0) | true+ leaning (plateau neighbours of A8) | same tail shape; A9's small minuses at −0.65 … −0.74 % each |
| A1 rt off (L1 / L2) | **unclear in 2025, framed by risk** (possible false+ as a money claim) | 2025 interval spans 0, without the top 5 setups −2.5 (L1) / −0.5 (L2); stops × 4–5; at equal day-SD ≈ the L2 control |
| A7 tighter | true− (no money at this definition), the opposite direction counted | consistent with the dose-response |
| B re-entry (model) | true− at this geometry, **false− risk** | fixed take ≠ engine exit; 0.8 % stop; G-model-engine not run |
| adds C1 / C2a | true− at this definition (exposure-neutral) | add with base `s`, on L1 only |

## 3. FIX list (`file:line → change`)

1. `tools/p42/tk1036/tables.py:76` and `kb/task/TK-1036/data/tables-engine.md` (Reading labels) → the fallback label stops citing rule 4 where the dumb rule is beaten; print «not labelled: null degenerate for a global lever (affected k / N = 0.64–1.00), paired interval > 0 in both years» for A8 L2, A9 L1 / L2, A3 L1 / L2. Write a Chronicle amendment to PS-1378 (`chron.py psec add`, an amendment, not an edit). For a global exit lever, the null clause is replaced by the paired per-year interval plus the other В-267 clauses. A8 L1 «candidate» stands by the letter (2025 Δ 3.56 > p95 3.5: thin).
2. `kb/task/TK-1036.md` (State / Result headline) → lead with **A8 L1 vs the base: +2.98 pp a month [+1.46, +4.87], same stop, same position**. Give L2 as two levers (wide stop +2.09 + rt lever +2.86 ≈ +4.95 over the base), never «+8.10 from retests».
3. New side table `kb/task/TK-1036/data/equal-risk.md` → `affected.equal_risk` (DD and day-SD scaling, `tools/p42/affected.py:277`) for A8 L1, A8 L2, A3 L2, A1 L2 and the L2 control against the base, per year. Measured lines replace my model table above.
4. `kb/task/TK-1036.md` Weak points, the line «rt fill is optimistic … the Δ of the loosened cells is, if anything, understated» → «direction not established». A8 replaces about 160 rt exits with trail exits (293 against 132); both are stop-type fills at the trigger print. The E + Δ line is not computed (the protocol critic's FIX 8 wording).
5. `kb/task/TK-1036.md` Result → state the vessel trade in his words: long wins up (+8.9 / +8.3 pp a month), small minuses worse (−3.9 / −3.7), stops unchanged. «Чуть снизить короткие убытки» is not met by any A8 / A9 / A3 cell; only A1 / A4 remove them, by moving them into stops.
6. `kb/task/TK-1036/data/monthly.md` → add WR and Sharpe per month (prereg §7) and the four vessel lines by month for A8 L1, A8 L2 and A1 L2 (the coordinator's request); add the line of monthly Δ A8 L1 − base with the top-3-month share.
7. `kb/task/TK-1036.md` Weak points → add: A8 L1's Δ in 2026-09 / 10 / 11 is −1.7 / −1.5 / +0.5. The unseen window (base −5.36 %) follows these months, so a weak unseen read is expected from the trend, not only from chance; say so BEFORE that read.

## Development

- **What part works and why:** the base return exit at L + 0.2 % (`rk 1`) is cut by retest wicks. Every loosening pays in both years, monotonically (A7 < base < A2 < A3 ≈ A8 ≈ A9), on both stop lines, and the gain adds to the wide stop rather than repeating it. Mechanism by trades (the card's group table): about 230 trades that the base exits and that then retest and fall become trail wins. The middle cells keep most of that and leave the no-retest trades nearly alone, which is why A8 / A9 / A3 beat rt off at equal risk.
- **The cost to work on next (his small-minus vessel):** with the threshold at L + 0.5 %, each small minus costs about 0.32 % instead of 0.12 %. Variants to try, each a counted trial:
  - (a) the knee rf 0.3 / 0.4;
  - (b) A3 + A8 (hold 30 s at depth 0.3–0.5): the wick filter may get the same long wins with smaller minuses;
  - (c) a maker return exit (`rm`) at the loosened depth, to cut the fee and slip on the 281 remaining rt exits;
  - (d) the loosened depth only after a break (the `rw` window, A5 / A6), so the no-retest trades keep the tight exit;
  - (e) A8 with a 4 % stop, between L1 and L2.
- **Next in order:** FIX 1–7 (tables only, no engine); then the unseen window once for A8 L1 / A8 L2 / A3 (and A1 L2 as the outsider), with the trend caveat written first; then A5 / A6 against A8 after the `rw` build.
- **Outsiders kept alive:**
  - A1 rt off on L2: the largest raw line, mostly risk at equal day-SD. Develop it with a stop that tightens after the first take.
  - B re-entry: the model says the 0.8 % stop is the problem. Try the engine exit (ladder + trail) after `rre`, a stop at L + 1 NATR or L × 1.01, or a take ≥ 4 %.
  - The long side on the failed retests.
  - Adds sized smaller (f 25 %) on A8 rather than on A1.
  - The literal H-376 (B3–B5) and rt off inside the break window (A5t / A6t).

---

## Re-check of the fixes (SHA 13f9fca08), 2026-12-13

**Verdict: FIX (1 item, a reconciliation; the rest PASS).**

Applied and correct:
- Amendment 1 = PS-1380 is written as an amendment, not an edit. It is strict in the right direction: a global lever that passes every paired clause prints «paired clauses pass (null degenerate)», never «works». The rule was set after the look, so withholding «works» is the honest choice.
- Rule 4 is no longer mis-cited. The headline is A8 L1 +2.98 [+1.46, +4.87]. L2 is split into two levers (+2.09 + +2.86).
- The fill-bias wording now reads «direction not established».
- The vessel trade is stated in his words.
- The monthly table now has WR, n, stops and small minuses per month: A8 L1 has 15 of 16 months ≥ 0 (base 12) and beats the base in 13.
- 2026-09 / 10 is flagged before the unseen read.
- A10 / A11 were pre-stated before the run (counter 47 → 49), on the frozen binary; G-off is 16 / 16 and A2 / A8 are byte-equal to stage 1.

**FIX 1 (reconciliation).** `kb/task/TK-1036/data/equal-risk.md` (from `tools/p42/tk1036/equal_risk36.py:30-33`) has an «as run» column that does not match the headline table of the same cells:
- base 2025: +3.49 against +3.05;
- A8 L1 2025: +6.83 against +6.61;
- A8 L1 2026: +5.55 against +5.92.

The ratio is not constant (1.14 in 2025, 0.99 in 2026 for the base), so the cause is the year / month rule, not a unit. `A.line` uses the year tag of `load_trades`, and the script's months are 5 / 11, while the reader of `tables-engine.md` uses its own. Reconcile the «as run» column to the headline per year (same year rule, same month count) before quoting «+1.45 / +0.40 at the base's day SD». My estimate with the headline values and the table's own scale f (model): A8 L1 at the base's day SD ≈ 6.61 × 0.72 = +4.76 against +3.05 (2025) and 5.92 × 0.64 = +3.79 against +3.20 (2026), i.e. about **+1.7 / +0.6**. The direction is unchanged: positive in both years, small in 2026. Only the quoted numbers move.

**Is «plateau» fair?** Partly. The pooled curve is a **ramp**, then flat:
- rf 0.2 → 0.3 → 0.4 → 0.5 gives +0.55 → +1.60 → +2.32 → +2.98 (steps +1.05, +0.72, +0.66);
- rf 0.5 → 1.0 gives +3.15 (step +0.17; A9 − A8 is −0.43 / +0.44 with intervals spanning 0).

«Plateau» holds only from 0.5 to 1.0, on two points; 0.75 was not run. Each single step on the ramp spans 0 in at least one year (A10 − A2 2025, A11 − A10 2026, A8 − A11 both), so the ramp is a pooled trend, not a sequence of significant steps. «Not a spike» is fair: there is no isolated peak, and the opposite end (A7, rf 0.1) is negative. Suggested wording for the card (line 89): «monotone ramp rf 0.2 → 0.5, flat 0.5 → 1.0 on net (two points); the price rises along the ramp (DD 7.8 → 10.7 → 15.0 %, small minus −0.12 → −0.34 → −0.7 % each)». This is wording, not a blocker.

**Two axes, A8 L1 (rf 0.5 rk 0 at the base's stop): true+ leaning, at this definition and on seen data only** — label «candidate (null degenerate); paired clauses pass».
- For true+:
  - the value was preregistered;
  - the monotone dose-response rf 0.1 < 0.2 < 0.3 < 0.4 < 0.5 ≈ 1.0 holds in both years and on both stop lines;
  - each year's paired interval is above 0;
  - the stops are unchanged;
  - 15 / 16 months ≥ 0.
- Against it (what could make it a false+):
  - the tail carries it (without the 5 best setups +1.62 / +1.07);
  - at the base's day SD the 2026 gain is about +0.6 (model, pending FIX 1);
  - the last months fade (2026-09 / 10 Δ −1.7 / −1.5);
  - the E + Δ fill line is not computed;
  - the unseen window is unread, and the base lost money there.
- The cell is a label: the unseen pass is the next check, not a verdict.

## Development (re-check)

- **What works:** loosening the return exit from L + 0.2 % to L + 0.4 … 0.5 % lets the retest wicks pass. The long wins about double, the stops do not move, and the price is a larger small minus (about −0.25 … −0.34 % each).
- **Next, in order:**
  1. FIX 1 (table only).
  2. The unseen window once for A8 L1 (and A11 L1 as its neighbour on the ramp, A3, A8 L2), with the fade caveat written first.
  3. Cut the price on his small-minus vessel: A3 + A8 (hold 30 s at 0.4–0.5); a maker return exit `rm` at the loosened depth; the `rw` window so that only trades after a break get the loose exit (A5 / A6 against A8).
  4. rf 0.75 if the flat part matters for choosing a depth.
- **Outsiders alive:** A1 on L2 (risk-framed), A9 (equal to A8 on net, higher DD), B re-entry with the engine's exit after `rre`, the long side on failed retests, smaller adds on A8.

---

## Attack on the unseen read (SHA 5bef4fa18, PS-1381), 2026-12-13

**Verdict on the measurement: PASS.** PS-1381 was registered before the read; the gate (`x_e25_cn` on `fwd` byte-equal to the stored cell) passed; the read was done once on the named cells; the seen numbers and labels are unchanged; the result sits beside them as «unseen, once». The equal-risk table is reconciled: +1.73 / +0.72, «as run» equal to the headline. Nothing to fix. The reading follows.

### 1. Total or month rate, and against the noise of 27 days

- **−4.79 pp is the total over 27 days** (% of the $500 deposit, ≈ −$24). As a month rate (27 days ≈ 0.89 month) it is ≈ −5.4 pp a month. The seen effect predicts about +2.65 pp over the same 27 days, so the miss is ≈ −7.4 pp.
- Noise (model): the 2026 paired 90 % half-width (±2.1 pp a month over ~10.45 months), scaled to 0.89 month, gives about ±7.3 pp a month, i.e. ±6.5 pp over 27 days. The band around +2.65 is [−3.9, +9.2]; −4.79 sits just below its lower edge. That is a strong sign against, not a proof: 27 days carry no test (PS-1381 §4).

### 2. The sum opened (measured, `data/unseen.md` §1 and §5)

- **It is not one or two trades.** A8 differs from the base on 17 of the 24 setups; 14 of the 17 are worse, by −0.01 … −0.69 pp each (the largest: ELSA −0.69, MMT −0.59). Without the two worst the gap is still ≈ −3.5 pp. My sum of the 17 rows is −4.77, which reconciles with −4.79.
- Vessels, A8 L1 against the base on the 27 days:

| vessel | base | A8 L1 | change |
|---|---|---|---|
| long wins | 3 · +1.33 | 4 · +1.39 | +0.06 |
| small wins | 5 · +1.01 | 0 · 0 | −1.01 |
| small minuses | 12 · −1.36 | 16 · −5.19 | **−3.83** |
| stops | 4 · −6.35 | 4 · −6.35 | 0 |

- **Mechanism:** the cost side behaved as on the seen data; the payoff side did not show up.
  - On the seen data (`data/slot-split.md`) the loosening turns 161 of the 441 rt setups (36.5 %) into trail exits, worth +0.73 pp each, and cuts the other 280 deeper, −0.27 pp each. The break-even conversion share at those sizes is ≈ 27 %.
  - On the unseen days: 3 conversions of 17 (18 %), and together they made −0.18 pp, not +0.73 each. The 14 «rt → rt» setups cost −0.33 each, about the seen −0.27.
  - Binomial (model): P(≤ 3 conversions | 17, 0.365) ≈ 8 %. Rare, not impossible.

### 3. One regime shift with 2026-09 / 10?

A8 L1 − base by period, pp:

| 2026-07 | 2026-08 | 2026-09 | 2026-10 | 11 (1–13) | 11 (14–30, unseen) | 12 (1–10, unseen) |
|---|---|---|---|---|---|---|
| +4.9 | +2.8 | −1.7 | −1.5 | +0.5 | −2.8 | −2.0 |

- Over the seen 16 months only 3 months had Δ < 0, and two of them are the last two full months. The fade starts in September 2026, while the base still earned in September (+5.3). So the lever weakened before the base did.
- **My reasoning, not a verdict:** the lever is a bet on follow-through after the retest. When breaks stop running, the conversions vanish and only the cost remains. That fits one shift from about September, but it rests on ≈ 3.4 months, i.e. 5 pieces, and was found after the look.
- **What decides it (not computed):** the per-month conversion share and the per-conversion payoff on the seen rows. Both can be read from the existing `slot36.py` output by month, no engine. If the share falls below ≈ 27 % from 2026-09, the regime story has a number.
- **What the market did in the 27 days: not computed here.** All I can read from the trades: 14–30.11 the base was flat (+0.52, 0 stops); 1–10.12 it lost −5.88 with 4 stops, WR 23 %. That is breaks that reversed and retests that did not fall. One cheap row would settle it: BTC and the alt-index return, realized volatility, and the share of the 24 unseen entries with 24 h MFE ≥ 2.5 % / 6 % (the TK-1026 table) against the seen 85–91 % / 66–71 %.

### 4. Two axes, A8 L1 after the unseen read

- On the seen data it stays a **true positive for what happened**: the mechanism is measured setup by setup, on 614 common setups with no slot effect.
- As a standing rule the cell moves from «true+ leaning» to **«unclear: possibly a regime-dependent true+ (Aug 2025 – Aug 2026), a false+ risk as a rule»**.
- Attack on «false+»: 27 days, 17 differing setups, about 8 % by chance under the seen rate, so one bad stretch can do this.
- Attack on «true+»: the miss is not random in shape (the payoff side is absent while the cost side is intact), and it continues a 2-month fade that began on seen data.
- The stage-1 label stays (PS-1381); the cell is a label, not a closure.
- **The unseen days are now used up.** Any regime-conditioned or window version picked now is in-sample through 10.12, and no days after 10.12 exist (collectors stopped 09.12). An honest check needs new days; that is the owner's data decision (collectors restart, M4), relayed by the coordinator.

## Development (after the unseen read)

- **What part may still work, and why:** the payoff per conversion is large (+0.73 pp) against a small cost per non-conversion (−0.27). The lever is good when conversions run and costs ≈ 0.3 pp per touched setup when they do not. So: keep the payoff, shrink the cost, or switch it by regime.
- **Shrink the cost, regime-independent** (run on the seen data now, check on new days):
  - **A5 / A6 (`rw` 5 / 15 min from the break, code landed).** Loosen only after a break. The 184 rt setups with no retest then keep the tight exit; they pay the cost with no chance of a conversion. Read against A8 on the conversion share and on the cost per rt → rt.
  - **Maker return exit (`rm`) at the loosened depth.** It cuts fee and slip on about 280 deeper rt exits. Small (model ≈ 0.5 pp a month) but needs no regime.
  - **A10 (rf 0.3):** a smaller cost per rt → rt, on the ramp. Its unseen read would be a second use of the window: label it in-sample if done.
- **Regime-conditioned loosening** (found after the look; own prereg; new days only):
  - Loosen only while a causal follow-through gauge is above the break-even. Example gauge: the share of the last N base rt exits after which the price fell ≥ X % within H h (known H h later), or the rolling share of entries with 24 h MFE ≥ 2.5 %. Threshold near the measured ≈ 27 %.
  - First step, cheap: the per-month conversion share on the seen rows, to see whether a gauge would have switched off around September.
- **Push the other way (outsider):** in a stretch where breaks reverse and retests do not fall, the opposite trade may be the vessel — the long side on failed retests or reversals (33 seen rows, 24 h +5.5 % p50). Count it on the same months.
- **Outsiders alive:**
  - A8 L2 (lost least: −1.44; Dec piece +0.56; its conversions ran: 5 long wins +3.95);
  - A1 L2 (risk-framed);
  - B re-entry with the engine's exit after `rre`;
  - smaller adds;
  - rf 0.75.
