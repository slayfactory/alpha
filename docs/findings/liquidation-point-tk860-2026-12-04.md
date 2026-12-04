# Leverage raised 1…50 on a sequential account: where each stop dies (TK-860, 04.12.2026)

Owner 04.12 (verbatim): «вопрос не во сколько сошлось по деньгам. а как безопаснее торговать в случае плеча. поднимай по одному плечо и где раньше ликвидация та стратегия и проиграла»; on TK-859: «ты неправильно сделал. надо было плечо повышать и смотрет ьточку ликвидации»; correction: «не, реинвест включаем. как будто торгуем последовательно».
Prereg: PS-1158 (sequential account, isolated), PS-1159 (full-margin sizing, written after the PS-1158 run exposed a sizing defect, before its own run). Card [[TK-860]]. Chronicle verdict L-703, corrected by L-704 after the verifier (flat 3 % read in tape order: 24, not 22). Found on these data (the 429 trades of TK-858, 01.01–02.12; B = 25.09–24.11).

## Answer first

- **Flat 2 % dies last: at L 32. Then flat 2,5 % at L 27, flat 3 % at L 24, base 4 % at L 17.** The order is the same with every sizing and ordering tested.
- **Killing trades (ALL, reading run):**
  - flat 2 %: AIOT 01.05, +1,94 % against at 20×.
  - flat 2,5 %: PUMP 10.09, +2,44 % at 27×.
  - flat 3 %: LIT 13.01, +2,91 % at 24×.
  - base 4 %: ETHFI 24.08, +3,97 % at 17×.
  In every case the liquidation price sits inside the stop, and the price crosses it before the stop print in tape order.
- **Flat 3 % is read in tape order (24).** The run's convention applies a fill only to prints of a later millisecond. At L 22 it therefore kills flat 3 % on GWEI 28.04 (+3,05 %): that print comes after the stop print within the same ms 1777368213854, when the position is already closed. So L 22 is an artefact of that convention (verifier). In tape order (each trade's tape cut at its stop print), flat 3 % dies first at L 24, and the other three lines are unchanged.
- **Up to L 16 no line dies.** At L 10 all four are alive: final 3 309 / 3 853 / 4 879 / 6 947 $ (flat 2 / 2,5 / 3 % / base 4 %), max drawdown 52 / 44 / 46 / 46 %. At L 20, flat 2 %, 2,5 % and 3 % are alive (2 753 / 3 012 / 5 053 $, drawdown 69 / 66 / 58 %); base 4 % is dead.
- **Ranking of all 44:** flat 2 % 1st (32), flat 2,5 % 2nd (27), then t15_c5x2 / S3a / c15_re (26). Flat 3 % is at 24 in tape order: the 24 group, 7th–15th. Under the run's convention it is at 22, 17th–23rd. The other variants are ranked under the run's convention; the verifier found 10–19 trades per main line with later prints in the same ms. Base 4 % is last (44th, 17). The rule: a tighter stop survives longer, because the liquidation price is about 1 / lev − MMR from the entry and the stop must fire before it.
- **B alone (25.09–24.11):** every line dies at L 42–46 on the same trade, INJ 15.11, at +1,1–1,2 % against. Lot 1 alone dies 183 s before lot 2 fills; no stop is involved. Flat 2 % L 43; flat 2,5 % / flat 3 % / base 4 % L 42. The stop does not decide anything there.

## Definitions (PS-1158 / PS-1159)

- Fills, fees and stop slippage are those of the TK-858 MODEL. They come from the TK-859 fill emitters, with every trade's net asserted equal to TK-858.
- **The account:** start 500 $, full reinvest. Trades are taken one by one in lot-1 order, as if sequential: overlaps are ignored, and each trade uses the whole equity left after the previous one.
- **Sizing (PS-1159, the reading run):** lev = the largest l ≤ L that the coin's Binance tier allows for the notional l × E. N = lev × E, split into lots N / 2. A trade with lev < L is counted as «cap».
- **Isolated margin:** N / lev, which is E when both lots are open and E / 2 with lot 1 alone. It is released pro rata on partial exits.
- **Death:** the first print (last trade price) where margin + unrealized ≤ MM. MM = notional × MMR(tier) − cum(tier), from the Binance USDⓈ-M brackets snapshot of 04.12.2026. The first liquidation kills the account at that L.
- **Liquidation distance:** after each entry fill, LP = (margin + entry notional + cum) / (Q × (1 + MMR)), with the tier consistent at Q × LP. The trade's distance is its minimum, measured in % from the lot-1 entry.
- Metrics per L: alive or dead, the killing trade, median and min liquidation distance, final $, max drawdown (equity marked at every print), worst trade % of equity, worst 3 losses in a row (compounded), n cap.
- **Per-trade diagnostic (the first brief):** every trade alone, 500 $ margin, same sizing. Reported: n liquidated at L.

## Tables

All tables are in [[kb/task/TK-860/]]:

- `tables.md` is the reading run (PS-1159). It gives the four main lines for every L = 1 … 50, for ALL and B, and the ranking of all 44.
- `tables-stopfirst.md` is a sensitivity run: a stop that fills on the liquidating print goes first.
- `tables-maxn.md` is the PS-1158 run (max-notional sizing, labelled «sensitivity»).

Key rows (ALL, reading run):

| stop | first death L | killing trade | equity before it | lost (of equity) | last alive L: final $ / max dd % / worst trade % / worst 3 % | L 3: final $ / max dd % | per-trade liq n L 10 / 15 / 20 / 25 | first death L: stop first / max-notional |
|---|---|---|---|---|---|---|---|---|
| flat 2 % | **32** | AIOT 01.05, +1,94 % (LP 1,94 %, 20×, lot 1 only) | 241 $ | 121 $ (50 %) | L 31: 1 997 / 81,6 / −64,1 / −68,7 | 1 124 / 18,6 | 0 / 0 / 0 / 0 | 32 / 20 |
| flat 2,5 % | **27** | PUMP 10.09, +2,44 % (LP 2,43 %, 27×) | 2 814 $ | 1 419 $ (50 %) | L 26: 2 745 / 75,3 / −43,7 / −45,9 | 1 239 / 15,5 | 0 / 0 / 0 / 0 | 27 / 20 |
| flat 3 % | **24** (tape order; 22 under the run's convention) | LIT 13.01, +2,91 % (LP 2,89 %, 24×, lot 1 only); [22: GWEI 28.04, +3,05 %, after the stop print in the same ms = artefact] | 794 $ | 397 $ (50 %) | L 23: 4 507 / 62,6 / −35,3 / −32,6 | 1 319 / 18,3 | 0 / 0 / 0 / 3 | 24 / 20 |
| base 4 % | **17** | ETHFI 24.08, +3,97 % (LP 3,96 %, 17×; the kill print precedes the stop print = real) | 5 497 $ | 2 763 $ (50 %) | L 16: 6 966 / 51,1 / −32,9 / −23,5 | 1 688 / 17,1 | 0 / 0 / 12 / 12 | 20 / 17 |

## Mechanism (п. 43)

- **When a position is liquidated before its stop.** An isolated short is liquidated at about 1 / lev − MMR above the entry. At 20× with MMR 1,9–3 % (the 20× tiers of GWEI, RED and AIOT) that is 1,9–3,05 %. A 3 % stop survives 20× (GWEI's stop print comes first in the tape) and dies at 24× on LIT (LP 2,89 %). A 4 % stop dies at 17×: LP ≈ 1 / 17 − MMR = 3,96 % on ETHFI. A 2 % stop survives until AIOT, whose first tier is 20× with MMR 3 %, gets 20× on a small equity.
- **Coin caps decide which L kills.** Most killers are coins whose top leverage is 20–25× (AIOT, GWEI, RED, LIT, ETHFI tiers). Their lev only reaches the dangerous level when L × E still fits in that tier. Reinvest pushes the notional into lower-leverage tiers, so a richer account is capped lower.
- **The result is path-dependent.** Equity at each L decides the coin tier and so the lev a coin gets. Under the run's convention flat 3 % dies at L 22, survives at L 23 and dies from L 24; in tape order L 22 is alive as well.
- **Lost 50 %.** In all four main deaths only lot 1 was open, so the liquidation took half the equity. By the prereg rule the account is dead anyway.
- **B.** On INJ 15.11, lot 1 alone is liquidated at +1,12–1,16 % against at 42–43×, 183 s before lot 2 would fill and before any stop distance. All lines reach INJ 15.11 with lev ≥ 42 and die there together.

## Sensitivities

- **Stop first on the same ms** (`tables-stopfirst.md`) applies every fill of the print's ms before the check. Flat 3 % → 24 (= tape order). Base 4 % → 20, but that over-corrects: on ETHFI the kill print comes before the stop print within the ms, so 17 is a real death. Flat 2 % stays at 32 and flat 2,5 % at 27. The order is unchanged.
- **Max-notional sizing (PS-1158, TK-859 `feas_size`).** It opens the tier-ceiling notional at L and leaves equity idle. All four lines then die at 17–20: flat 2 / 2,5 / 3 % at 20, base 4 % at 17. Every one of those deaths is a ceiling position with margin below the equity, which is why it is not the reading run (PS-1159).

## Weak points

- One killing trade per line decides each first death L (n = 1). Flat 2 % at L 32 rests on AIOT 01.05 with the account at 241 $ (down from the start at that leverage).
- The brackets are today's (04.12), not historical. The liquidation is computed on last price, not mark price (TK-859: mark within ≈ 0,1 pp on its killers).
- Sequential order ignores real overlaps. The stops are the MODEL's: a fill at the first crossing print.
- 44 variants were compared; flat 2 % is first by 5 steps.

## Artifacts

- Code: `tools/p42/tk860/liq.py` (run; `--stopfirst`, `--maxn`) and `rep.py` (tables).
- srv `/data/p42-tk860/`: `liq.json` (the reading run), `liq-stopfirst.json`, `liq-maxn.json`, plus the tables.
