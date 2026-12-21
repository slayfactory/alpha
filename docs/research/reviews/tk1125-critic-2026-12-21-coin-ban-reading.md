# TK-1125 coin ban (В-352 titration): the critic's reading of 17 rules × 4 books

Object: the result on `t3/tk1125-liquidity-coin-ban-rust-2` @ 3d6630198 (`kb/task/TK-1125/liquidity-ban/README.md`, `tables.md`), the design `docs/research/reviews/tk1125-turbo-critic-2026-12-21-liquidity-coin-ban.md`, decision В-352. Scored here against the fill measure on master: `kb/task/TK-1125/fill-realism/liquidity-lots.tsv` (17 657 lots).

Owner words: «ненене. есть монеты в которые в целом нелльзхя заливаться потому что есть риски огромных проскальзываний и неоткрытий и незакрытий по тем ценам по которым нам надо» · «просто ну потому что там мало крутится» · «Над протитровать как лучше почасовой блок или на основе суточного» · «пусть супер критик перепридумает порог по ликвидности чтобы у нас не было такой ебанутой статистики и невозможной как по аке и лин».

**Verdict: FIX.** The counts stand; the reading the result carries («best row» = most net $ kept) answers the wrong question. Replace it with the per-row unfillable / fillable split below.

Scope vs owner words: his object is the coin we cannot fill or exit at our price; «best by $ kept» picks the row that bans least (h1h@1000: 40 of 4 006 `off` lots), which is not his object. Hourly vs daily (his titration question) is answered in § 3. AKE (his named coin) cannot be reached by any coin-turnover rule — told plainly in § 4, a gap against his words, not a fix inside this task.

False positive: P removes fillable lots `off` 1 239 (3 266 $), `stop` 1 359 (924 $), `c2` 2 034 (2 265 $), `c4` 2 001 (2 024 $); S1 `off` 826 (1 828 $), `stop` 909 (162 $).
False negative: P keeps unfillable lots `off` 620 of 1 115 (1 400 $), `stop` 279 of 557 (3 258 $), `c2` 54 of 167 (133 $), `c4` 76 of 210 (312 $); AKE 0 of its lots in every rule.
Drop basis: 17 conditions, 17 checked as detectors (only LYN December separates; ex-LYN every one is at the base rate), 0 only label.

Speed first: the engine pass is 58 s for 72 cells; this scoring is two pandas joins on srv, < 2 min each. No lever needed.

## 1. Method (one way, independent of the executor's tables)

- Unfillable lot (measured, fill-realism): `part_maker_fill > 1` — our maker $ over the market $ that could fill us in the fill second, by the entry and a maker exit alone (the hard core of that record). Softer twin: `part_maker_1m > 1`.
- A lot is removed by a rule when its coin is banned in the UTC hour of its entry fill (`ban.tsv` on srv, 277 704 coin-hours, 17 flags). Check against the dumps: P removes 1 734 / 1 637 / 2 147 / 2 135 (`off` / `stop` / `c2` / `c4`) = the gate's counts exactly; daily rules have 0 «kept, though expected». Hourly rules add 3 – 9 new lots per row («extra in ruled», 56 in all); those lots are not in the fill measure, so their fillability is unmeasured.
- Scripts: `/tmp/banread.py`, `/tmp/banread2.py`, output `/tmp/banread.out`, `/tmp/banread.tsv` on srv (scratch, not in git).

Base rate of unfillable lots (fill second): `off` 1 115 of 4 006 (27.8 %), `stop` 557 of 3 797 (14.7 %), `c2` 167 of 4 935 (3.4 %), `c4` 210 of 4 919 (4.3 %). In the 1-min window: 259 / 120 / 50 / 52.

## 2. Rows scored as a detector (selection of the 17; full 68 rows in `/tmp/banread.tsv`)

Precision = unfillable share of the removed lots (compare with the base rate); recall = unfillable lots removed / all unfillable; «fillable cost» = fillable lots removed and their net $.

| book | rule | removed | unfillable removed (prec / recall) | unfill. net $ removed | fillable cost: lots, net $ | LYN removed Oct / Nov / Dec |
|---|---|---|---|---|---|---|
| off | P d:7d:2000 | 1 734 | 495 (0.285 / 0.444) | 3 452 | 1 239, 3 266 | 0/31, 0/24, 58/58 |
| off | S1 d:7d:1000 | 1 206 | 380 (0.315 / 0.341) | 2 831 | 826, 1 828 | 0, 0, 54/58 |
| off | h7d@2000 | 1 646 | 467 (0.284 / 0.419) | 3 500 | 1 179, 3 081 | 0, 0, 58/58 |
| off | h6h@2000 | 227 | 96 (0.423 / 0.086) | 1 395 | 131, 654 | 0, 0, 47/58 |
| off | h1h@2000 | 89 | 57 (0.640 / 0.051) | 1 476 | 32, +56 | 0, 0, 40/58 |
| off | h1h@1000 | 40 | 30 (0.750 / 0.027) | 1 181 | 10, −161 | 0, 0, 30/58 |
| stop | P | 1 637 | 278 (0.170 / 0.499) | 3 656 | 1 359, 924 | 0/27, 0/24, 57/57 |
| stop | S1 | 1 133 | 224 (0.198 / 0.402) | 3 200 | 909, 162 | 0, 0, 53/57 |
| stop | h1h@1000 | 38 | 28 (0.737 / 0.050) | 910 | 10, −23 | 0, 0, 29/57 |
| c2 | P | 2 147 | 113 (0.053 / 0.677) | 719 | 2 034, 2 265 | 0/51, 0/39, 61/61 |
| c2 | S1 | 1 537 | 108 (0.070 / 0.647) | 717 | 1 429, 572 | 0, 0, 57/61 |
| c4 | P | 2 135 | 134 (0.063 / 0.638) | 577 | 2 001, 2 024 | 0/51, 0/39, 61/61 |
| c4 | S1 | 1 524 | 121 (0.079 / 0.576) | 524 | 1 403, 376 | 0, 0, 57/61 |

**The whole separating power is LYN December.** Without LYN, every rule removes unfillable lots at the base rate (measured):

| book | base ex-LYN | P prec / recall | S1 | h1h@1000 | h1h@2000 | h24h@1000 |
|---|---|---|---|---|---|---|
| off | 0.266 | 0.261 / 0.423 (lots 1 676) | 0.284 / 0.316 | 0 of 10 removed | 0.367 / 0.017 (49) | 0.271 / 0.093 |
| stop | 0.137 | 0.146 / 0.455 | 0.167 / 0.356 | 0 of 9 | 0.298 / 0.028 (47) | 0.143 / 0.093 |
| c2 | 0.027 | 0.037 / 0.588 | 0.049 / 0.550 | 0 of 11 | 0.125 / 0.061 (64) | 0.069 / 0.237 |
| c4 | 0.035 | 0.046 / 0.569 | 0.056 / 0.491 | 0 of 10 | 0.127 / 0.048 (63) | 0.070 / 0.186 |

By the previous day's mean $ per minute (all coins), the unfillable share of `off` lots is 29 % under 1 000 $, 29 % at 1 – 2 k$, 36 % at 2 – 5 k$, 43 % at 5 – 20 k$, 24 % above 20 k$ (655 of the 1 115 unfillable lots are on days above 20 k$ per minute). Coin turnover does not sort the fill-second failures; they are a property of the touch, not of the coin-day — LYN December excepted.

1-min twin, ex-LYN: P removes 98 of 221 `off` lots (44 % at 43 % of lots removed: no lift); in `c2` 25 of 32 and `c4` 27 of 34 (78 – 79 % at 44 %: a 1.8× lift, on 32 – 34 lots in 19 coins — thin evidence).

## 3. Hourly vs daily (his question), with 68 rows tried

- Short hourly rules (h1h, h6h) are a LYN-December detector and nothing else: `off` h1h@1000 removes 40 lots, 30 of them LYN December; ex-LYN it removes 0 unfillable lots in any book. Its high precision (0.60 – 0.75) is LYN, one coin-month.
- Daily rules and the 7-day hourly rule catch LYN December whole (P, h7d@2000: 58 / 58) and also cut ~43 % of all other lots at random with respect to fillability — `off` P pays 1 239 fillable lots / 3 266 $ for it, S1 826 lots / 1 828 $.
- With 68 rows and one separating coin-month, the data do not rank hourly against daily by fillability; any rule that removes LYN December looks «right». The choice between them is the owner's risk word («в целом нельзя заливаться» reads as a whole-day / whole-coin block), not a measured edge.
- Block edges: no look-ahead in the flags (medians of minutes strictly before the block; the executor's numpy recount, 0 mismatches over 277 704 rows; not re-derived here). The `stop` S2 lot across midnight is an execution edge, not look-ahead: an order armed on an allowed day fills inside a banned one because a ban stops arming but does not cancel a resting order. Daily rules: 5 such lots over all rows; hourly: 56 (24× the edges). Small, but in live trading the ban should cancel resting orders at the block start.

## 4. LYN and AKE, every month

- LYN October / November is fillable in three of four books (fill-second unfillable: `stop` 4 / 0, `c2` 0 / 0, `c4` 4 / 0 of 27 – 51 lots; 1-min: 0 everywhere; previous-day mean 23 – 30 k$ per minute). `off` is the exception (8 / 31, 15 / 24). No rule except d1h@2000, d6h@2000, h24h@2000 touches it, and not touching it is correct on this measure. LYN December is the thin month: previous-day 2 894 $ per minute, 57 of 58 `off` lots unfillable; P, h7d@2000 remove all of it, S1 53 – 57.
- AKE: no rule touches it because its previous-day mean is never under 15 767 $ per minute (median 79 191). Its unfillable share is the book's own: `off` 48 of 189 (25 % vs 27.8 %), `stop` 16 of 181, `c2` 3 of 259, `c4` 3 of 260; 1-min: 8 / 0 / 0 / 0. Its lots are often stacked (median ours in the fill second 1 000 $, two lots on one print), but across the whole book the unfillable share rises only 26 → 36 % from a 500 $ to a > 2 100 $ burst in `off` and is flat in `c2` / `c4`. AKE's odd statistics are not a liquidity-of-coin effect a turnover bar can reach; the fill-realism record points at `c2` / `c4` taker exits priced at the other side's print (AKE valid-print class 65 / 51 lots) — a price artefact for the next pass, not a ban.

## 5. Reading (direction, not a winner)

- **Best working variant for his object: a daily block (S1, 7-day median minute < 1 000 $, or P at 2 000 $).** It removes LYN December whole or nearly (53 – 61 lots per book), touches no fillable LYN October / November, and matches his words of a coin we do not trade at all. S1 costs two-thirds of P's fillable money in `off` (1 828 vs 3 266 $) and under a fifth in `stop` (162 vs 924 $) for 4 fewer LYN lots.
- **The caveat that changes the decision:** outside LYN December no rule removes unfillable lots better than chance — the 27.8 / 14.7 / 3.4 / 4.3 % unfillable lots stay, and every lot P removes beyond LYN is a random cut of the book (`off` net 15 338 → 8 620 $). The ban is a risk rule on his word, as the design said; it is not the fix for the fill-second problem.
- What works: catching a coin-month that went thin (LYN December) ex-ante. Why: a 7-day median minute under the bar is exactly that event. What to try next: a per-touch rule on the second's flow at our level (the fill-cap idea of design v1) for the remaining unfillable lots, and the price artefact of taker exits for AKE; pre-register before scoring.

## 6. FIX items for the result as written

1. Drop «best / worst row by net $ kept» from the README table; add the unfillable split (removed, precision, recall, fillable cost) per rule × book — § 2 is the template.
2. State that the hourly rules' «extra in ruled» lots (56) have unmeasured fillability.
3. State that no rule can touch AKE and why (§ 4), so the owner's AKE question is answered, not silent.
4. Item 6 of the design (§ 7 counters `coin_ban_days` / `coin_ban_seconds`) is still not done — keep it listed as not done.

Not checked: the flags' ex-ante property was not re-derived here (the executor's numpy cross is trusted); fill-realism's own biases (queue ahead not counted, taker depth understated) carry into every count above.
