# TK-946 prereg (written 07.12.2026 before any count of the TK-946 features; TK-945 tables were read, so the triggers themselves are post hoc)

Input: TK-917 dumps `/data/tk917/out/rows-{2025,2026}.csv` (K0 / K5N verdict bases, K0N info), joined on (sym, ent) to TK-906 `/data/tk906/trades.csv` (lot2, age_d, h3, l685_n, m3, btc24) and to new causal regime inputs (`tools/p42/tk946/extract.py`): hourly closes of all 639 coins of the m42 store, Binance funding of all coins, 5-min OI value + long/short ratios of BTC, ETH, SOL, XRP, DOGE. Every feature uses only data closed before the entry (last closed hour; last funding print; last 5-min metrics row). Money 500 $ margin, lev 5, p = 3, simple P&L, no engine run. Classes: stop = engine stop exit; small loss = non-stop, ≤ 0 $; win > 0 $. Skip = removal (TK-917 / TK-945 method, shadow coin history).

Regime flags (thresholds fixed here): R1 BTC 7-d return > 0; R2 BTC 30-d return > 0; R3 BTC close > its 30-d mean of hourly closes; R4 alt breadth: share of coins with a positive 7-d return > 0,5; R5 median coin 7-d return > 0; R6 median coin 30-d return > 0; R7 market funding: median over coins of the last funding print > 0,0001 (above the 0,01 % default = longs pay more than neutral); R8 majors OI (Σ OI value of the 5 majors) 7-d change > 0; R9 share of OI-down entries among the K0 entries of the previous 7 days > the pooled 2025+2026 median of that share (outcome-blind cut).

## A. Small-loss pause (C7: the last trade on the coin a small loss, its exit ≤ 7 d before the entry → skip)

Causes first: for the C7 trades of K0 and K5N per year — stops vs non-stops and 2025 vs 2026 on: lot 2 filled on the previous (loss) trade and on the trade itself, hours since the loss, size of the loss $, OI-down / OI-up flags, premium p60 / P5 band, heat (h3, n60 ratio), 3-day rise m3, coin 7-d / 30-d return, coin age d, R1–R9. Count tables, no medians as an argument.
Candidate conditions (fixed): each of R1–R9 and its negation; lot2 of the loss trade = 1 / 0; hours since loss ≤ 24 / > 24; loss ≤ −3 $ / > −3 $; oidn; oiup; P5 band crowded short (p5 = 1,5) / not; age ≤ 90 d / > 90 d; coin 7-d return > 0 / ≤ 0 — variant = skip if C7 AND condition (≈ 32 variants).
Selection on 2025 K0 by excess $ over a random removal of the same count (10 000 draws; excess = ΔΣ − mean random ΔΣ); check on 2026 K0 and K5N. **Pass** = check-year excess ≥ 0 on both bases AND check-year stops cut ≥ expected at the base stop rate AND 2025 K5N excess > 0. Reverse direction (select on 2026 K0 → check 2025) reported too. Trial count reported; best-of-32 flagged.

## B. OI-down skip by regime (L4: 24-h OI down and below its 7-d mean → skip)

Variants: skip oidn only when Rk, and only when not Rk, k = 1…9 (18 variants). Causes first: oidn trades per year split by each Rk — stops / small losses / wins n · $ vs expected.
Selection on 2026 K0 by excess over random removal; check on 2025 K0 and K5N. **Pass** = 2025 excess ≥ 0 on both bases AND 2026 K5N keeps ≥ half of the plain-L4 stop cut. Reverse direction reported. Best-of-18 flagged.

## C. «Stop on the coin ≤ 90 d → ×1,5» (L9), В-261 stages 2–3, dd check

Stage 1 = TK-945 (alone on K0 and K5N, both years; not recomputed). Stage 2: L9 on top of each dump-available bank lever one at a time — S1 ×1,5, R30 ×1,5, O3 skip, O3 ×1,5 (OI up), P5 (×1,5 / ×0,5); factors multiply, skip = 0. Stage 3: L9 on top of all 32 combinations of these 5 levers. Levers needing the engine (w2 30, l2s, score) — not covered (stated). Per base-year: ΔΣ of adding L9, Δ stops $ / small-loss $ / wins $, dd, new highs n, gap d, excess over a random ×1,5 of the same count on top of the same combo.
**Stage-2 pass** = ΔΣ > 0 on top of every single lever in both years on K0 and K5N AND dd ≤ 1,2 × the dd without L9. Stage 3 reports the count of combos (of 32 × 2 bases × 2 years) with ΔΣ > 0 and with dd ≤ 1,2 ×.
dd mechanism first (K0 2025 dd 305 → 354): which boosted trades sit inside the dd episode. Pre-set fixes (3): L9a ×1,25 instead of ×1,5; L9b stop 8–90 d ago (exclude the last 7 d); L9c boost only if no other L9-boosted trade is open at the entry. Same pass rule.

## D. Pause after a stop (scope add): stop on the coin in the last 7 / 30 / 90 d / ever → skip

Descriptive (В-263): per year and month on K0 and K5N — stops n · $, small losses n · $, wins n · $, new highs, gap, vs random removal of the same count. No pass rule (verdicts exist: TK-871 / TK-917 / TK-945).

Reporting everywhere: stops and small losses as separate lines (n · $), never merged; per year AND month; new highs n; longest days without a new high; trade-offs in counts.
