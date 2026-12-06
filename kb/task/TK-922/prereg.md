### TK-922 — S1 / R30 / S1 + R30 excess over a random ×1,5 of the same size, K0N / K5N, 2025 and 2026 (prereg, written before any placebo number)

Coordinator brief 06.12 (TK-920 framing audit rows A2-1, A2-4, A2-5): any ×1,5 on a base with Σ > 0 gains, so the real test of a size lever is its excess over a random ×1,5 of the same n; never done on 2025. Card `kb/task/TK-922.md`, code `tools/p42/tk922/levers.py`, input = existing trade files `/data/tk912/out/rows-{2025,2026}.csv` (TK-912 `dump.py`: TK-904 2025 run, TK-903 fixed-data 2026 gate root incl. forward to 04.12; flags s1 = TK-881 ctx, rep = R30 own list ≤ 30 d). No engine run.

**What was already seen (honest).** Lever ΔΣ on every base × year (TK-903 matrix-new, TK-904 matrix-2025): S1 K0N +76,6 / +237,6, K5N +103,5 / +250,1; R30 K0N +188,1 / +300,8, K5N +87,3 / +230,3 (2025 / 2026). TK-881 (K5, 2026 old data): S1 random-sizing P 0,23 for A2; TK-882 R30 K5 excess +100,7 (P 0,07). S1 band and R30 X = 30 were found on 2026 (trial counter ≈ 700); 2025 is the out-of-sample year for both. No placebo of 2025 and no K0N / K5N placebo of 2026 has been read.

**Gate.** ΔΣ of S1 ×1,5 and R30 ×1,5 per base × year from the dump = the registry values above to ±0,1 $; base trades 563 / 406 (K0N), 450 / 334 (K5N).

**Levers (each alone on the base, no w2, no other lever).** S1: ×1,5 when s1. R30: ×1,5 when rep. S1 + R30: ×1,5 when s1 OR rep (the L3 convention without w2 30). Bases K0N, K5N; years 2025 (01.01–31.12), 2026 (01.01–04.12) and pooled.

**Measures per lever × base × year.**
- Δ = 0,5 × Σ $ of the boosted set. Placebo: 10 000 random sets of the same size from the trades of that base-year, ×1,5 (seed 922); pooled = random sets stratified by year (same n per year). Excess = Δ − mean placebo Δ; P = share of placebo Δ ≥ actual Δ.
- Day-bootstrap interval (95 %, circular block bootstrap by calendar day, block ⌈days^{1/3}⌉, 10 000 resamples) of Δ and of the excess (per trade 0,5 × (1[boosted] − n_b / N) × $, summed by the dump's `day` field).
- Three lines of the boosted set vs the rest at ×1: big stops (kind = stop) n (%) · $, small minuses (non-stop, $ ≤ 0) n (%) · $, wins n (%) · $; stops expected in the set from the rest's stop rate + hypergeometric P. Risk per stop at ×1,5: every boosted stop's $ at ×1,5, the worst one and their Σ.
- Months: per month n boosted, Δ $, excess $ (Δ − 0,5 × n_month × year mean $ per trade).
- Rests on: Δ and excess without the top 3 boosted trades; top coins' share of Δ.
- dd $ and longest gap of base vs lever per year (closes, simple P&L).
- Overlap S1 ∩ R30: n per base-year, three lines, Σ $.

**Verdict rule (written now; Holm over the 6 pooled tests = 3 levers × 2 bases).**
- **real excess** — on BOTH bases: excess > 0 in 2025 AND in 2026, AND pooled P after Holm ≤ 0,05.
- **harmful** — on both bases pooled excess < 0 with P ≥ 0,95 (a random ×1,5 beats it), or Δ < 0 in both years on both bases.
- **by construction (фрейминг)** — everything else: the gain is the base's plus scaled; P ≥ 0,05 after Holm or the excess sign differs by year / base.
- The day-bootstrap interval of the excess is reported next to it; if the rule says «real» but the pooled interval covers 0, the label stays «real» with that line flagged (the interval is the R2 read, the placebo the rule).
- Trial counter: this check 3 levers × 2 bases × 3 periods = 18 reads on top of the ≈ 700 of В-259; found on 2026, 2025 is the check.
