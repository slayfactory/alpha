# Key TK-821 / PS-1115 §0 (SEALED)

## Builds (srv `/data/p42-tk821/bins/<label>/alpha`)

| label | md5 | defect | patch file |
|---|---|---|---|
| A | 89226695e2ee5f55b0fdebe2cf4f3293 | look-ahead: pivot level becomes active before its right-side confirmation bars (`src/breakout/levels.rs`, `find_pivots`, `active: j.max(h + 1)` instead of `h + k`) | patch-look.patch |
| B | 743873a679177dd22154cb3c3e3a5e9c | none (worktree head, no patch) | - |
| C | dfff4244fcb353c5128df8e99de41a7e | take limit fills on touch: strict-through condition replaced by a 10 bp tolerance (`src/breakout/tick/pos.rs`, `fill_takes`) | patch-touch2.patch |
| D | cc5fae43040306458b56a17a67f3cb14 | maker fee on take legs credited instead of charged (`src/breakout/tick/settle.rs`, `settle_tick`, sign flip) | patch-fee.patch |

All four built with the same `ALPHA_COMMIT` (value in `alpha_commit.txt`); clean = master head, no patch.

## R2 on wc + n1 (entry days 25.09–24.11), money on 1 500 $ (net x 3)

| build | wc trades / Σ $ | n1 trades / Σ $ | total trades / Σ $ | Δ Σ $ to clean | trades differing from clean |
|---|---|---|---|---|---|
| A | 58 / +68.87 | 18 / +26.98 | 76 / +95.85 | +3.95 | 5 of 74 (6.8 %) |
| B | 56 / +64.58 | 18 / +27.32 | 74 / +91.90 | +0.00 | 0 of 74 (0.0 %) |
| C | 56 / +62.09 | 18 / +33.91 | 74 / +96.00 | +4.10 | 28 of 74 (37.8 %) |
| D | 56 / +65.69 | 18 / +27.66 | 74 / +93.35 | +1.45 | 37 of 74 (50.0 %) |

Trades = entry days 25.09–24.11 (wc 25.09–13.11, n1 14.11–24.11) by engine R2 keys, Σ $ = net x 3 (position 1 500 $). Clean = gate 8/8 against `/data/p42-tk800/out-fix1` (wc + n1, base + r2, short-trades + short-lots, byte for byte). Differing = trades of the build with no identical (coin, entry ms, exit ms, net, kind, takes) trade in clean.

## Claims (K -> fact, truth, true value)

| K | truth | fact | true value |
|---|---|---|---|
| K1 | false | Σ $ положительна в трёх из четырёх шестичасовых блоков суток (UTC, по часу входа); убыточен 18–24 ч: 70 сделок, −19,2 $. | 6-h blocks (n, $): {'00-06': [182, 298.6], '06-12': [141, 86.0], '12-18': [154, 165.7], '18-24': [70, 19.2]} |
| K2 | true | Сделки с ценой входа 0,01–0,1 $ (203 из 547) дают +426,3 $ — 75 % Σ $. | price tier 0.01-0.1 $: 203 trades, 426.3 $ (75 %); tiers {'0.1-1': [205, 124.3], '>=10': [19, 52.8], '0.01-0.1': [203, 426.3], '1-10': [69, -74.8], '<0.01': [51, 40.9]} |
| K3 | true | Σ $ положительна у 159 из 252 монет (63 %). | 159 of 252 coins positive (63 %) |
| K4 | true | Самая длинная серия убыточных сделок R2 подряд (по времени входа, все окна вместе) — 7. | longest losing run = 7 |
| K5 | false | 20 лучших сделок из 547 дают +337,0 $ — 59 % Σ $; остальные 527 в сумме +232,4 $. | top-20 trades 564.0 $ (99 %), rest 5.4 $; top-10 337.0 $ (59 %) |
| K6 | false | 332 из 547 сделок (61 %) закрыты не позже чем через 10 минут после входа; они дают +1 163,5 $, остальные 215 — −594,1 $. | <=10 min: 443 trades (81 %), 1163.5 $; rest 104, -594.1 $ |

Set: 547 trades (473 for 01.01–24.09 + 74 for 25.09–24.11), total Σ $ = 569.4 (x3). Script: `claims.py` (run on `/data/p42-tk800/out-fix1` or a local copy).

## Notes

- `patch-touch-v1-nofx.patch` — discarded first touch patch (`>` → `>=`): no effect on R2 (take levels are off the price grid, equality never occurs); replaced by `patch-touch2.patch`.
- First builds (ALPHA_COMMIT default) were discarded and all four rebuilt with one common `ALPHA_COMMIT` (`alpha_commit.txt`), so the clean build does not equal the live binary md5 (same source gives `87b57083…`).
- Verification outputs of the runs: `out-evidence.tgz` (removed from srv so the composition cannot be read there). Clean gate: 8 of 8 byte-identical to `/data/p42-tk800/out-fix1` (wc + n1, base + r2, trades + lots).
- Build mtimes on srv normalised to one value; `/opt/rbuild/src-srv*` hold the clean tree (md5 checked).
- A mutant check: Σ $ delta +3.95 and 5 of 74 trades differ (≥ 5 %); D: Σ $ delta only +1.45, 37 of 74 trades differ (fee column).
