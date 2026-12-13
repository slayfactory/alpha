# TK-1042 stage 2 — result critic (2026-12-13)

Object: `kb/task/TK-1042.md` and `kb/task/TK-1042/data/` (`tables-s2.md`, `slot-s2.md`, `r0b.md`, `equal-risk-s2.md`, `monthly-robust-l1/l2.md`, `gates42.md`) at SHA fdd1ac9ea; prereg PS-1382; Chronicle L-949. My protocol record: `tk1042-critic-protocol-2026-12-13.md`.

Owner words (verbatim): «для ретестов на время можно выключить или ослабить выход по возврату за уровень»; «меня интересуют устойчивость стратегии и помесячные метрики».

**Verdict: PASS.** The measurement holds and nothing changes a label:
- the four prereg fixes were applied;
- G-off passed 16 / 16 in all four batches;
- the reader asserted entry ≤ 13.11 on all 27 cells, so no unseen row was read;
- the counter is 56;
- the labels follow PS-1378 §11 as amended by PS-1380.

Below are the reading, the two deviations judged, the cells, and the development paths.

## 1. The two deviations

1. **The efficiency falsifier is degenerate for the window cells. This is my error** (prereg critic FIX 3). Inside its window a window cell decides exactly as A8, so «the cell against A8 on the same setups» is identical by construction and prints False for every cell.
   - The selection read added after the first look (A8 on the touched setups against A8 on the rest) is the question my §2 actually asked: does selecting by dip depth pick setups where the lever pays better?
   - **Forking risk: low.** It is a description; no label rests on it; D03's label comes from the unchanged §11 rule. It stays marked «found after the look», which is right.
2. **`chron.py check` reports 24 instead of 22.** The two extra entries are TK-1040's L-948 / PS-1383 on another branch. This is expected across branches. The coordinator re-runs the check on master after both merges.

## 2. What the numbers say (seen data, measured)

### The window along the depth axis (D03 / D01) is a smaller A8 that selects A8's weaker setups

D03 against the base is +0.79 pp a month pooled [+0.05, +1.67]; each year's interval contains 0 (+0.94 / +0.72). By transition (`slot-s2.md`, pp a month):

| transition | Δ pp a month |
|---|---|
| rt → trail | +2.48 |
| rt → rt | −2.06 |
| trail → trail | +0.30 |
| knock-on | +0.07 |

So the retest-origin net is only **≈ +0.42**. The +0.30 trail → trail part also appears in A8 (+0.37) and D01, so it is not specific to the window.

The selection table answers the depth question. On the setups D03 touches, A8 itself earns +0.01 / +0.06 pp per setup; on the setups D03 leaves alone, A8 earns +0.15 / +0.13. R0b (b) gives the reason:

| dip before the base rt exit | setups | runner share | payoff per runner | cost per deeper rt exit | share of A8's rt-origin gain |
|---|---|---|---|---|---|
| < 0.1 % | 122 | 28.7 % | +1.24 | −0.22 | 60 % (+24.5 of +41.0 pp) |
| ≥ 1 % | 36 | 72 % | +0.37 | −0.41 | 13 % |

Deeper dips convert more often but run shorter and miss more expensively. At the base's day SD, D03 earns +0.39 / +0.01 over the base (`equal-risk-s2.md`).

**In his words:** the loosening does not pay because of retests of a broken level. It pays mostly on trades whose price barely went below the level and came back. The base's return threshold (L + 0.2 %, with the entry about 0.18 % above the level) sits at about the entry price: it is a scratch at entry. A8 gives that scratch about 0.3 % of room. So the money is in **not scratching at the entry**, not in the retest. This changes the object: what we called «retest lever» is a stop / scratch-geometry lever.

### Maker return exit (A8m)

A8m − A8 = −0.09 [−0.20, +0.01]. Fees saved: +0.13 / +0.11 pp a month. Give-ups cost −0.20 / −0.14 (41 / 65 trades, 40 % of the limits). That is the TK-870 pattern at a new depth.

### rf 0.75 (A12)

A12 − A8 = +0.08 [−0.77, +1.09]: the depth curve is flat from 0.5 to 1.0. The price rises along it: DD 12.7 % against 10.7 %, cost per deeper exit −0.42 / −0.49 against −0.25 / −0.29.

### Re-sell on the retest (B1–B6), engine exit

- All B cells are below the control and below A8. B1 − A8 setup by setup on the R pool: −6.79 [−11.80, −2.23] / −4.18 [−6.65, −1.92].
- Vessels: long wins rise about as much as A8's (+8.66 / +6.00). Small minuses stay the same (0.0). **Stops rise far more** (−11.01 / −8.45).
- Stop-first in 64 % / 67 % of fills; E −0.11 / −0.14 pp per fill.
- The wider stop (B6, L × 1.01) is worse: −4.54.
- The limit at the level (B3 −1.37; B5 −0.82, 2026 +0.50) is the least bad.
- Engine and model agree in sign (the model check G-model-engine was not repeated here).

### R0b (a): what faded in 2026-09 / 10 / 11

- The runner share did not fall: 50 / 28.6 / 50 % against break-even 27 %.
- The payoff per runner fell: +0.28 / +0.49 / +0.57 against +0.73.
- The cost per deeper exit rose: −0.43 / −0.28 / −0.45 against −0.27.

So a runner-SHARE gauge would not have switched off in September; a gauge must measure the SIZE of the follow-through. On the unseen days the payoff collapsed as well (3 runners, −0.18 in total).

## 3. Two axes

| reading | cell | attack |
|---|---|---|
| D03 «thin candidate by the letter, seen only» | **unclear, leaning a tiny true+**; as his object (a retest window) close to a **true−** for «pays less than A8 for the gain»: same price per unit of gain (2.06 / 2.70 against 2.27 / 2.24) and it selects A8's weaker setups | the pooled interval barely clears 0 (+0.05) and each year's spans 0; equal-risk 2026 +0.01; +0.30 of the +0.79 is not window-specific; found among 56 correlated trials |
| B family (re-sell on the retest band) | **true− at these definitions** (band / level maker entry, stops 0.5 % / 1 % / 1 NATR, engine exit); the thesis sentence «one small stop per failed retest» is shown wrong (stop-first 64–67 %) | false− risk only for an entry that waits for the turn (below), which was never tested; the entry here buys INTO the bounce, before any rejection |
| A8m | true− (no gain over A8; give-ups eat the fees saved) | the touch fill (maker upside) is not in the engine model |
| A12 | same as A8 on net, a higher price | — |
| A5 / A6 (his literal window from the 1 % break) | «few trades» (7–9 setups a year): **blind, not a no** | the 1 % depth is ours; his idea is not refuted by this cell |

## 4. Should the rt-loosening line rest until new days exist?

**Yes, as a search. My reasoning, not a verdict.**
- On the seen data the family is now mapped:
  - the depth ramp rises from 0.2 to 0.5 and is flat from 0.5 to 1.0;
  - the window cells give a smaller A8 at the same price per unit of gain;
  - the maker exit gives nothing;
  - the gain sits in shallow re-touches.
- The open question is persistence: the unseen −4.79 pp over 27 days, the 2026-09 / 10 fade, and the payoff collapse. The 615 seen setups cannot answer it, and every further rt cell is another correlated trial labelled «seen only».
- What does not rest: (a) preregistering NOW, before any new day exists, a payoff-based follow-through gauge and the A8 line as the cells to read on the first new days, so the new days are used once and honestly; (b) the reframing below, which is a new object, not another rt cell.
- New days are the owner's data decision (collectors restart, M4); the coordinator relays it.

## Development

- **What part works, and why:** giving the entry about 0.3 % of room instead of a scratch at the entry price lets about 37 % of the scratched trades run (+0.73 pp each) for −0.27 pp on the rest. It works best on trades that barely dipped below the level (60 % of the gain in dips < 0.1 %). It weakened from 2026-09 because the runs got shorter, not rarer.
- **Next variants, in order:**
  1. **Reframe as entry-noise geometry, not retests.** The scratch threshold measured from the ENTRY price (not the level): a no-scratch zone of X % around the entry for T seconds. This is closer to how the gain is made, and it is a new object with its own prereg; cells only on new days, or one titration on seen data labelled «found after the look».
  2. **A follow-through-SIZE gauge** (causal, lagged): the rolling payoff of the last N closed runners, or the rolling 24 h MFE of recent entries. Loosen only while it is above break-even. Prereg now, read on new days.
  3. **For his «ретест», the variant never tested: re-sell after the TURN, not into the bounce.** Causal trigger: after the band entry, a 0.3 % turn down from the running retest peak (TK-1029's «held» definition used as a live trigger, not a label), stop above that peak. It is the trader's confirmation of rejection, it fits the fixed family (distance-based), and it answers the B family's failure (entry before rejection, stop-first 64–67 %). One cell plus a model reading with T0 / T2 / N3 on seen data, labelled seen only.
  4. **The event-driven family (TK-1037)** is where the confirmation by flow or volume lives: read B's failure there.
- **Outsiders kept alive:**
  - A8 L2 (lost least on the unseen days; its runners ran);
  - A1 L2 with a stop that tightens after the first take;
  - B5 (limit at L, 3 min: 2026 +0.50);
  - the long side on failed retests (the opposite trade where breaks reverse);
  - D05 / `rwd 2`;
  - «выключить» inside a reachable window;
  - smaller adds.
- **Rigid only the measurement:** one use of the first new days for the preregistered gauge and A8 (plus whatever the coordinator names before they arrive); the trial counter stays cumulative from 56.
