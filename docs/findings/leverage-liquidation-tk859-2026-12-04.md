# Leverage and liquidation of the 44 TK-858 stop variants (TK-859, 04.12.2026)

Owner 04.12 (verbatim): «вопрос не во сколько сошлось по деньгам. а как безопаснее торговать в случае плеча. поднимай по одному плечо и где раньше ликвидация та стратегия и проиграла»; then «надо все варианты твои прогнать плюс стопы 2.5 и 2».
Prereg: PS-1155 (base 4 % vs flat 3 %), PS-1156 (all variants + flat 2 / 2,5 %), PS-1157 (exchange-feasible sizing, written after the PS-1156 run exposed a defect, before its own run). Card [[TK-859]]. Found on these data (the 429 trades of TK-858).

## Answer first

- **With Binance's real coin limits (PS-1157, the reading run), base 4 % and flat 3 % die on the same trade.** CROSS: base 4 % at L 36, flat 3 % at L 35. The trade is APTUSDT 24.03 06:30 UTC, 1,3–1,4 % against, before either stop. By the prereg rule base 4 % wins by one step, but it is a tie in substance: no stop fires before that kill.
- **Neither line liquidates at L ≤ 16.** Of the 44 variants, the earliest CROSS kill is at L 20 and the earliest ISOLATED liquidation at L 15.
- **ISOLATED: flat 3 % is safer.** The first liquidation is at L 20 for flat 3 % (RED 08.04, +3,0 % against) and at L 17 for base 4 % (GWEI 28.04, +3,9 %). An isolated position is liquidated before its stop once 1 / L − MMR is smaller than the stop distance plus slippage.
- **Ranking of all 44 variants (ALL, feasible):** flat 2 % is first (CROSS 40, ISOLATED 20), then t15_hi 38, S3a 38, t15_c5x2 37 and flat 2,5 % 37. Base 4 % is 11th (36) and flat 3 % 13th (35). The worst are the structure stops o2_* / p5_prev / c15 (20). They die on NEIRO 14.04 at +2,9–3,0 % against: those rules keep lot 2 open longer before their stop fires.
- **B alone (25.09–24.11, feasible):** no variant dies under CROSS up to L 50. The coins of B are capped at 10–20×, so higher L changes nothing. ISOLATED first liquidation: base 4 % and flat 3 % at L 42, flat 2 % at L 43 (INJ 15.11).
- **At L = 3 (ALL, feasible), base 4 % vs flat 3 %:** max drawdown −17,1 % vs −18,3 %; worst trade −12,2 % vs −9,2 % of equity; worst 3 losses in a row −6,9 % vs −9,9 %; final 1 650 $ vs 1 279 $. Flat 2 %: −18,6 % / −6,2 % / −6,9 % / 1 083 $.
- **The literal PS-1155 sizing ignores the coin cap and is not a stop result.** Under it flat 3 % dies at L 9 and base 4 % at L 8. Every kill there is a position Binance would not open, or two concurrent full-size positions. LYN (cap 5×, MMR 10 %) dies with the price 0,23 % in our favour; MYX + BTR die together on 06.02; AKE 31.07 dies at +3,3 % with a 28 k$ notional on a 5× tier.

## Definitions (PS-1155 / PS-1157)

- Fills, stop slippage and fees are those of the TK-858 MODEL. Each variant has a fill emitter, and for every trade its net equals the TK-858 net exactly (asserted). Totals A+B × 3: base 4 % +688,71 $, flat 3 % +558,11 $; S1–S8 equal PS-1154 (S1a −68, S6 −177, …).
- Account 500 $, full reinvest. The equity is marked at every tape print of every open position (last trade price), so the drawdown is intra-trade.
- **Feasible sizing (PS-1157).** At lot 1: available = equity − the initial margin of open positions. lev = min(L, the coin's `maxOpenPosLeverage` for the notional tier). N = the largest notional allowed by both. Lots are N / 2. A concurrent trade only gets the free margin: in ALL, 2–3 concurrent trades get size 0 (as on the exchange when the margin is in use).
- MM = notional × MMR(tier) − cum(tier), from the Binance USDⓈ-M brackets: public `bapi …/friendly/future/common/brackets`, snapshot 04.12.2026 (all 429 coins present; srv `/data/p42-tk859/brackets.json`). These are today's brackets, not historical ones. Sensitivity runs use a constant MMR of 1 % and 2,5 % (the coin caps stay).
- CROSS: the account is dead at the first print where equity ≤ Σ MM. On a print that also fills a stop, the check comes first.
- ISOLATED: margin = the remaining entry notional / lev, released pro rata on partial exits. The position is liquidated at margin + unrealized ≤ MM; it loses its remaining margin and the account continues.

## Tables

All tables are in [[kb/task/TK-859/]]:

- `rank-feas.md`: the ranking of all 44 variants, ALL and B, PS-1157. This is the reading table.
- `rank-all.md`: the same ranking under the literal PS-1155 sizing (labelled «not a stop result»).
- `pair-feas.md` / `pair-all.md`: base 4 % vs flat 3 % for every L = 1 … 50, CROSS and ISOLATED, plus the final $ of flat 2,5 % and flat 2 %.
- `mark.md` / `mark-all.md`: last price vs 1m mark price on each killing trade.

Key rows (ALL, feasible, Binance brackets):

| variant | first liq L CROSS | first liq L ISOLATED | killing trade (CROSS) | MMR 1 % / 2,5 %: first CROSS L | L 3: max dd / worst trade / worst 3 / final $ | last alive L: max dd / worst trade / worst 3 |
|---|---|---|---|---|---|---|
| flat 2 % (owner) | 40 | 20 | APT 24.03, +1,40 % | 35 / 23 | −18,6 / −6,2 / −6,9 / 1 083 | L 39: −91,1 / −80,6 / −49,2 |
| flat 2,5 % (owner) | 37 | 20 | AVAX 05.02, +2,05 % | 31 / 21 | −15,5 / −7,7 / −8,4 / 1 196 | L 36: −89,1 / −46,8 / −48,9 |
| base 4 % | 36 | 17 | APT 24.03, +1,34 % | 31 / 21 | −17,1 / −12,2 / −6,9 / 1 650 | L 35: −84,2 / −51,3 / −31,1 |
| flat 3 % | 35 | 20 | APT 24.03, +1,40 % | 31 / 21 | −18,3 / −9,2 / −9,9 / 1 279 | L 34: −77,9 / −38,4 / −38,3 |
| worst: o2_c5x2 (= o2_pretouch, p5_prev) | 20 | 20 (5 positions, 671 $) | NEIRO 14.04, +3,02 % | 40 / 18 | −18,3 / −9,2 / −9,9 / 923 | L 19: −79,9 / −58,2 / −59,8 |

## Mechanism (п. 43)

- **CROSS.** The account dies when the move against the full position reaches about 1 / lev − MMR. That is 1,3–1,4 % at lev 35–36 on APT, where the MMR of the notional tier is about 1,5 %. Partial takes free margin that keeps backing the rest of the position, so on the high-cap coins CROSS outlives ISOLATED by 15+ steps. The stop matters only if it fires before 1 / lev − MMR. At L ≥ 30 nothing fires in time, so all variants converge to the same killer trade.
- **ISOLATED.** A position is liquidated before its stop when the stop distance plus slippage exceeds 1 / lev − MMR. That gives lev ≈ 1 / (stop + MMR + slippage): about 17–20 for a 4 % stop and 20–25 for a 3 % stop, which matches 17 vs 20.
- **Coin caps.** 145 of the 429 trades are on coins capped at 10× (tier 1), and 4 at 5×. Above the cap, L adds no risk on those coins. Only the 50–75× coins (APT, AVAX, NEIRO, …) carry the risk at high L.
- **Last vs mark price.** On the killing trades the 1m mark-price high is within 0,1 percentage point (pp) of the last-price high at the kill: APT +1,43 vs +1,34…1,40; AVAX +2,06 vs +1,98…2,06. ARX and NEIRO differ by −0,2…+0,5 pp, and the mark minute includes the seconds after the kill. Mark-price liquidation would come at the same L ± 1.

## Weak points

- The kill L is set by one trade (APT 24.03 or AVAX 05.02): n = 1 per line. The one-step difference between base 4 % and flat 3 % is a difference in compounded equity and bracket tier, not in the stop.
- The brackets are today's. Caps and MMR in January–July may have differed, for example on newly listed coins.
- Sizing assumes every signal at L × free margin. The engine sizes each trade independently; under PS-1155 that rule gives the infeasible kills above.
- The stops are the MODEL's: a fill at the first crossing print. Engine stops differ by −13…+4 $ in total (TK-858).
- 44 variants, not 45. The PS-1156 count was wrong; its list is exact.

## Artifacts

- Code: `tools/p42/tk859/` (`lev.py` run; `var859.py` fill emitters; `rep.py`, `pair.py` tables; `mark.py` mark price).
- srv `/data/p42-tk859/`: `lev.json` is the PS-1155 two-line run; `lev-all.json` is PS-1156; `lev-feas.json` is PS-1157. `lev-feas-v1.json` is the first PS-1157 run, where the isolated count included size-0 trades (fixed, superseded).
