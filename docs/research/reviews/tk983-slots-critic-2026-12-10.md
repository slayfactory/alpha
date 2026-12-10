# TK-983 critic — «position = whole deposit» (slot finding), 10.12.2026

Claim under attack (coordinator calc 10.12, told to the owner): P-42 base trades are almost never open together, so the owner table L-860 (month Σ $ ÷ 5 ÷ 1 500 $ = capital for 3 simultaneous positions) understates the return on the deposit; with ONE position = the whole deposit, K0N + e 0,25 makes +2,97 % / +3,25 % a month (2025 / 2026 Jan–Nov) unleveraged, +8,93 / +9,79 % at leverage 3.

Owner reaction (verbatim): «ух ты что ты нашел. да сокращать объём нельзя было а он сокращался. покажи сравнение без сокращения позиции, без плеча и с 3 плечом».

Method: stored TK-960 engine cells only, no engine run (srv busy). Code [tools/p42/tk983/slots_check.py](../../../tools/p42/tk983/slots_check.py) (srv `/data/tk983`, `nice -n 19`, stdlib); full output [kb/task/TK-983/data/slots-check-out.txt](../../../kb/task/TK-983/data/slots-check-out.txt). Rows = the same window cut as `cmp.ld` (asserted per window: n and Σ equal). Engine code read: `src/breakout/tick/run.rs` (portfolio `Book`, lot 2), `tick/settle.rs` (fees, funding), `costs.rs`, `params.rs` (`PortCfg`).

## Verdict

**The claim holds.** Every number of the coordinator's table reproduces (one Sharpe differs by 0,01). The «find» is capital use, not a new edge: the same trades at ×3 size give ×3 % — stops, small losses and wins per month all grow ×3 (vessels table below); Sharpe, win rate, stop counts and days to a new high stay as they were. The one open false+ risk is item 2: dropping overlapping trades after the fact is not the same as an engine run with one place (`p 1`) — a cap-rejected signal leaves its level alive, so a `p 1` run may add replacement trades (≤ 24 levels in 2025, sign unknown).

## Per item

| # | item | verdict | numbers |
|---|---|---|---|
| 1 | `pnl` = net $ of the whole position on 2 500 $ notional | **holds** | `pnl` = (gross − fees + funding) × 5 = (net lot 1 + net lot 2) × 5 to 5e-6 on all 918 / 748 rows. Engine notional `NOTIONAL_U` = 500 $ (lot 1 250 $ market, lot 2 250 $ conditional at level − d), × 5 = 2 500 $. Filled notional **never above 2 500 $**: K0N + e 2 500 $ in 563 trades, 1 250 $ (lot 2 never filled) in 355; K5N + e 451 / 297. So «position = deposit» means the deposit is the maximum; the average filled position is **82 % of the deposit** (2025) / 79 % (2026). % of deposit = pnl / 2 500 is right for that sizing. Fees 3,15 bps per taker leg (В-63 Bybit VIP 3, 10 % rebate), 0,061 % of filled notional per trade. |
| 2a | capital reserved by resting orders before / after the trade | **holds** | First order placed at most 91 ms before entry (the market e1 order latency); no order event after exit (0 ms). Lot 2 is a conditional entry order alive only while lot 1 is open (`lot2_decision` cancels at lot 1 exit); takes are reduce-side limits; stops never widened (0 lots). Time «in position» = time «orders working». |
| 2b | engine shares state across coins (post-hoc drop ≠ engine with 1 place) | **holds for pauses; open for level reuse** | The `Book` (`run.rs:351`) shares: places `p = 3`, cooldown 5 min per coin, coin pause after 3 stops, common pause after 4 stops in 10 min, consumed levels. Over all 23 windows rejections by busy / coin pause / common pause / cap are **0 / 0 / 0 / 0** in both cells, and the 24 dropped 2025 trades have **0 stops** and are on other coins than the open one (0 of 24), so no pause in a `p 1` run differs. Not checked: a `p 1` run rejects the 24 signals with «cap», which does **not** consume the level (`reject` returns before `consumed.insert`); the same level can signal again after the open trade closes (median hold 1,3 min) and trade at a later price; the cooldown of the dropped trade's coin also disappears. Upper bound: 24 extra trades in 2025, 1 in 2026, sign unknown. Needs one engine batch with `p 1` (3–5 min, after srv is free). |
| 3 | funding, margin of resting orders, liquidation at L3 | **holds** | Funding is modelled (`settle.rs`, payment between entry and exit): 15 trades, Σ −4,35 $ of +1 976 $ (K0N + e); 7 trades, −2,90 $ (K5N + e). Resting orders hold no extra margin (item 2a). Stop = 2,50 % of price in every trade (s_pm 2500, max 2,50); stops never widened, so a lot that was not stopped never moved more than 2,5 % against; a stopped lot — its stop fill. Worst adverse bound **4,22 % of the deposit at L1** (one gapped stop; p99 2,50 %), **12,7 % at L3** — far from liquidation (≈ 33 % adverse move at L3 on the whole deposit). МПУ is not stored; this bound replaces it. |
| 4 | overlap rule: first-come vs split | **first-come is the most conservative** | 2025 K0N + e: 24 dropped (16 wins, 8 small, 0 stops, +219 $ = +8,8 % of a 2 500 $ deposit), 6 of them in Feb 2025 (+122 $). Month mean L1: first-come **+2,97 %**, «second while open = ½» +3,34 %, keep all at full size +3,73 %. Months that move: Feb +6,56 / +9,11 / +11,81; Sep −0,32 / +0,37 / +1,06; Oct −0,15 / +0,30 / +0,74 (months < 0: 4 → 2). 2026: 1 dropped (Sep, +44 $): +3,25 / +3,34 / +3,42. K5N + e 2025: 7 dropped, +6,7 $ — no change (+2,12 / +2,12 / +2,14). Keep-all needs ×2 notional for the overlap minutes (lev 2 at «L1»). |
| 5 | independent recompute | **holds** (table below) | All coordinator numbers reproduce. Sharpe K0N + e 2025 L1 = **2,28** (coordinator 2,29; daily return compounding vs $ — 2,28 is the value of this method). The coordinator's script prints only mean month / DD / days; days to a new high measured to the year end (TK-663 method) give the same 103 / 52. |
| 6 | capacity | **not checked — no stored data bounds it** | The engine fills do not depend on order size (fixed 250 $ lots, market fill at the tape price + 1 bp); short-orders has sizes of our own orders only. No book depth at entry in the stored rows. Sources that could bound it: tick-store trade sizes around the fill, CryptoHFTData L2 book (Binance from 28.06.2025), `/data/book-keep` (forward only, from 06.12.2026). |

## Recomputed table (whole deposit, one position at a time, first-come)

| line · year · leverage | mean month % | months ≥ 3 % | months < 0 | worst month % | avg stop % | worst trade % | max DD % | days to new high | Sharpe | stops n | small n | WR % | stops / minuses in a row | R:R |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| K0N + e · 2025 · L1 | +2,97 | 6 of 12 | 4 | −3,45 | −1,55 | −4,25 | 11,2 | 103 | 2,28 | 36 | 220 | 49,5 | 2 / 9 | 1,44 |
| K0N + e · 2026 · L1 | +3,25 | 6 of 11 | 1 | −0,26 | −1,62 | −3,05 | 4,7 | 52 | 2,94 | 22 | 146 | 55,7 | 2 / 5 | 1,33 |
| K0N + e · 2025 · L3 | +8,93 | 7 of 12 | 4 | −10,24 | −4,64 | −12,75 | 31,5 | 105 | 2,26 | 36 | 220 | 49,5 | 2 / 9 | 1,44 |
| K0N + e · 2026 · L3 | +9,79 | 9 of 11 | 2 | −1,63 | −4,87 | −9,16 | 13,9 | 53 | 2,93 | 22 | 146 | 55,7 | 2 / 5 | 1,33 |
| K5N + e · 2025 · L1 | +2,12 | 4 of 12 | 5 | −1,99 | −1,56 | −4,25 | 7,4 | 100 | 1,87 | 30 | 179 | 50,0 | 1 / 8 | 1,36 |
| K5N + e · 2026 · L1 | +3,95 | 9 of 11 | 1 | −1,27 | −1,61 | −3,05 | 4,2 | 39 | 3,82 | 15 | 115 | 59,1 | 2 / 5 | 1,47 |
| K5N + e · 2025 · L3 | +6,31 | 6 of 12 | 5 | −6,16 | −4,67 | −12,75 | 22,1 | 103 | 1,85 | 30 | 179 | 50,0 | 1 / 8 | 1,36 |
| K5N + e · 2026 · L3 | +12,11 | 9 of 11 | 1 | −3,84 | −4,82 | −9,16 | 12,3 | 40 | 3,82 | 15 | 115 | 59,1 | 2 / 5 | 1,47 |

Mean month = mean of the compounded monthly returns; every trade compounds on the current deposit. Share of time in a position: K0N + e 0,71 % (2025) / 0,34 % (2026), two at once 0,021 % / 0,000 %, median hold 1,31 / 0,53 min; K5N + e 0,54 / 0,25 %, two at once 0,005 / 0,000 %.

## Communicating vessels (owner model): ⅓ deposit, all trades → whole deposit, one at a time

Per class: n · % of deposit (simple, Σ $ ÷ 7 500 $ for ⅓, ÷ 2 500 $ for the whole). Means per month:

| line · year | trades | stops n · % | small losses n · % | wins n · % | net % | position size, % of deposit |
|---|---|---|---|---|---|---|
| K0N + e · 2025 | 44,2 → 42,2 | 3,0 · −1,55 → 3,0 · −4,64 | 19,0 · −0,86 → 18,3 · −2,49 | 22,2 · +3,64 → 20,9 · +10,08 | +1,23 → +2,96 | 27 → 82 |
| K0N + e · 2026 | 34,5 → 34,5 | 2,0 · −1,08 → 2,0 · −3,25 | 13,3 · −0,54 → 13,3 · −1,62 | 19,3 · +2,76 → 19,2 · +8,11 | +1,14 → +3,25 | 26 → 79 |
| K5N + e · 2025 | 35,4 → 34,8 | 2,5 · −1,30 → 2,5 · −3,89 | 15,2 · −0,69 → 14,9 · −2,04 | 17,8 · +2,71 → 17,4 · +8,05 | +0,71 → +2,12 | 27 → 82 |
| K5N + e · 2026 | 29,0 → 28,9 | 1,4 · −0,73 → 1,4 · −2,19 | 10,5 · −0,42 → 10,5 · −1,27 | 17,2 · +2,51 → 17,1 · +7,36 | +1,35 → +3,90 | 26 → 79 |

What is paid: the counts barely move (24 trades a year dropped in K0N + e 2025, 0 stops among them), every loss line costs ×3 more of the deposit (a stop −0,52 % → −1,55 %), and the dropped trades cost 1,3 wins (+0,83 %) and 0,7 small losses (−0,10 %) a month = −0,73 pp of the possible ×3. The coordinator's vessels numbers (K0N + e 2025: 3,0 · −1,55 → 3,0 · −4,64; 19,0 · −0,86 → 18,3 · −2,49; 22,2 · +3,64 → 20,9 · +10,08; +1,23 → +2,96; dropped 16 wins +9,9 %, 8 small −1,2 %, 0 stops) — **all reproduce**.

### K0N + e 2025 per month (⅓ → whole)

| month | stops n · % | small n · % | wins n · % | net % | trades |
|---|---|---|---|---|---|
| 2025-01 | 3 · −1,28 → 3 · −3,84 | 29 · −1,37 → 28 · −4,00 | 17 · +1,52 → 16 · +4,37 | −1,13 → −3,47 | 49 → 47 |
| 2025-02 | 3 · −1,72 → 3 · −5,17 | 21 · −0,86 → 18 · −2,16 | 21 · +6,40 → 18 · +13,88 | +3,81 → +6,55 | 45 → 39 |
| 2025-03 | 1 · −0,42 → 1 · −1,26 | 19 · −1,15 → 19 · −3,45 | 24 · +3,53 → 22 · +10,10 | +1,96 → +5,39 | 44 → 42 |
| 2025-04 | 2 · −0,82 → 2 · −2,47 | 18 · −0,70 → 18 · −2,11 | 18 · +2,55 → 17 · +7,39 | +1,03 → +2,81 | 38 → 37 |
| 2025-05 | 5 · −2,58 → 5 · −7,75 | 17 · −0,83 → 17 · −2,50 | 28 · +5,13 → 26 · +15,11 | +1,71 → +4,86 | 50 → 48 |
| 2025-06 | 0 · 0 → 0 · 0 | 7 · −0,32 → 7 · −0,95 | 5 · +0,44 → 5 · +1,31 | +0,12 → +0,36 | 12 → 12 |
| 2025-07 | 2 · −1,84 → 2 · −5,53 | 14 · −0,72 → 14 · −2,17 | 20 · +4,01 → 19 · +11,45 | +1,45 → +3,75 | 36 → 35 |
| 2025-08 | 5 · −2,14 → 5 · −6,42 | 12 · −0,37 → 12 · −1,12 | 14 · +1,83 → 13 · +5,40 | −0,68 → −2,14 | 31 → 30 |
| 2025-09 | 4 · −2,12 → 4 · −6,35 | 18 · −0,83 → 18 · −2,48 | 20 · +3,33 → 19 · +8,61 | +0,39 → −0,22 | 42 → 41 |
| 2025-10 | 7 · −3,43 → 7 · −10,30 | 33 · −1,53 → 31 · −4,26 | 41 · +5,26 → 38 · +14,55 | +0,30 → −0,01 | 81 → 76 |
| 2025-11 | 2 · −1,32 → 2 · −3,95 | 22 · −1,02 → 21 · −2,90 | 37 · +5,77 → 37 · +17,30 | +3,43 → +10,46 | 61 → 60 |
| 2025-12 | 2 · −0,86 → 2 · −2,59 | 18 · −0,64 → 17 · −1,78 | 22 · +3,87 → 21 · +11,52 | +2,37 → +7,16 | 42 → 40 |

September and October 2025 turn from small plus to small minus: the dropped trades there were wins (Sep 1 · +34,7 $, Oct 5 · +22,3 $). Other lines per month — [slots-check-out.txt](../../../kb/task/TK-983/data/slots-check-out.txt) (K0N + e 2026, K5N + e both years).

## Four cells (В-264)

| cell | what | check behind it |
|---|---|---|
| **true+** | «one position = the whole deposit gives ≈ 3 % a month unleveraged on K0N + e (2,97 / 3,25), 3,95 on K5N + e 2026» | pnl = whole position (identity to 5e-6), notional ≤ 2 500 $, no margin outside the trade, funding in, pauses never fired (0 rejections), numbers reproduce independently |
| **false+ (open)** | `p 1` engine ≠ post-hoc drop | levels of the 24 + 1 cap-rejected signals stay alive in a `p 1` run → up to 25 replacement trades; one engine batch decides it |
| **false+ (by construction)** | the ×2,4 is size, not edge | size does not change Sharpe (keep-all 2,70 = TK-971 2,71 at ⅓); first-come lowers it to 2,28 because the 24 dropped trades were winners; every loss line ×3; at L3 worst month −10,2 %, max DD 31,5 % (2025) |
| **false+ (selection)** | e 0,25 was picked on 2025 (TK-960 search) | 2025 numbers are on the selection year; 2026 is the check year (K0N + e +3,25 %, K5N + e +3,95 %) |
| **false− (old reading)** | «base = 1,2 % a month, the goal needs ×2,5–4» | **was a false−**: the 1 500 $ divisor reserved capital for 3 positions that are open together 0,02 % of the time; per deposit the same trades make ×2,4–2,9 (2,96 / 1,23 = 2,4 in 2025, 3,25 / 1,14 = 2,9 in 2026). The gap to 7 % a month is ×2,2–2,4 unleveraged, ×0,7–0,8 at L3 — not ×2,5–4 |
| **true−** | none claimed | — |

## Not checked

- Engine run with `p 1` (item 2b); capacity / slippage at deposit size (item 6); MAE from ticks (bounded by the stop instead, item 3).
- Rows = TK-960 cells (binary alpha-tk903.ecd4e417, TK-947 universe); 2026 ends 30.11.
