# TK-905 — premium to the index and funding at the entry (H14) on K5N, fixed data: five cells (written BEFORE the cell run; after the descriptive tables of 06.12)

Owner 06.12: «нк короче верни из отработанных» (premium to the index, «справедливая цена», back into work); levers = «рычаги» (В-259).

**Base** K5N on the fixed data (TK-903 gate root `/data/tk903/gate`, cell `c5n`): 334 trades 01.01–04.12, Σ +1 014,5 $ (engine net × 5: 500 $ margin, lev 5, p = 3, simple P&L), 20 stops, A1 +568,0 / A2 +446,5, dd A1 120,8 / A2 64,6 $, longest gap 39 d. A1 = entry 01.01–30.06, A2 = 01.07–04.12 (forward included, as TK-903). The same cells are applied to K0 / K0N / K5 with the same thresholds (matrix rows, В-259).

**Data.** Binance USD-M `premiumIndexKlines` 1m (data.binance.vision daily zips, sha256 = .CHECKSUM, only the coin-days of the trades and of the m06 / wa candidates: `/data/p42-premium`, 3 024 zips incl. funding, 25 premium coin-days 404); funding = monthly `fundingRate` zips 2025-12…2026-11 + `/data/klines/binance/<SYM>/funding.csv` (from 01.09). Causal: a premium minute is used only if it closed before the signal (open + 60 s ≤ sig_ms); funding = last settled rate (time ≤ sig_ms).

**Features** (bp = ×1e4, code `tools/p42/tk905/prem.py`): `p0` premium of the last closed minute (≤ 5 min old); `p15` / `p60` mean premium of the 15 / 60 closed minutes up to it (≥ 10 / ≥ 40 present); `f8` last funding rate × 8 / interval h. Binance premium = 0 exactly while the index lies inside the impact bid / ask (130 of 443 trades have `p0` = 0) — real, not a gap. Defined on K5N: p0 321, p15 321, p60 320, f8 329 of 334; an undefined feature never flags.

**What the descriptive tables showed (step 1, `kb/task/TK-905/data/desc-c5n.md`; both halves were seen — the cells below are «найдено на этих данных»):** the crowded SHORT side (the lowest A1 quintile: p60 < −25,78 bp, p15 < −26,79, funding f8 < −16,07 bp / 8 h; the premium and funding extremes are mostly the same trades, 76 of 86) does NOT enrich stops — 3 of 19 stops in 21 % of the trades (P(≥) 0,79) — and is the best bucket per trade in both halves (p60 Q1: A1 37 trades +89,8 $, A2 29 +205,5; f8 Q1: A1 39 +109,4, A2 29 +276,8). The middle of the premium (p60 −5,86 … −0,22, the A1 Q3) is the weakest (A1 −43,4, A2 +23,7). The crowded long side (p15 ≥ +3,34) is average in A1 (+118,4 / 37) and below average in A2 (+51,4 / 26, 2 stops).

**Cells (thresholds = the A1 quintile edges of K5N, fixed numbers, the same for all 4 bases):**

| id | kind | definition |
|---|---|---|
| P1 | skip | drop when p15 < −26,79 (crowded short — the owner's thesis «break into a crowded side fails») |
| P2 | skip | drop when p15 ≥ +3,34 (crowded long — the mirror thesis) |
| P3 | lever | ×1,5 when f8 < −16,07 (funding crowded short); budget-neutral: every size × 1 / mean size over the A1 trades of the base |
| P4 | lever | ×1,5 when p60 < −25,78 (premium crowded short); budget-neutral |
| P5 | lever | ×1,5 when p60 < −25,78, ×0,5 when −5,86 ≤ p60 < −0,22 (neutral premium); budget-neutral |

Skip = the trade is dropped from the trade file (fu = 1 closes the level of a skipped candidate, p = 3 never binds, TK-878 / TK-879); this is proven for P1 by one engine run on m06 + wa with a `--ftab` CSV column `h3n ∨ P1` (`tools/p42/tk903/run.sh`, /data/p42-engine.lock): the engine trade list must equal the K5N list minus the P1 drops (byte-level on the trade rows), else the derived numbers of P1 / P2 are void.

**Rule (PS-1175):** a cell passes on a base if ΔΣ > 0 in A1 AND in A2 against that base and the dd of each half ≤ 1,2 × the base's (K5N limits 145,0 / 77,5). A pass = a candidate lever in В-259, not an adoption. Shown for every cell and base: n, Σ $ and %, Sharpe, dd $ / %, longest gap with dates, wins / non-stop losses / stops (n · Σ · avg), A1 / A2, ΔΣ; skips — trades cut, stops cut k of K (hypergeometric P), non-stop removed n · Σ; levers — ×1,5 / ×0,5 counts, budget factor, the excess over random sizing on K5N (same flag counts shuffled within each half, 10 000 draws, seed 905, information only).

**Trial counter:** ≈ 700 (TK-903) + 4 features × 2 splits looked at + 5 cells × 4 bases. Found on these data; no holdout; the confirmation is forward / 2025.
