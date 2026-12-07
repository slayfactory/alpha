## TK-933 prereg — spot «закол» on TICKS (pierce + return within seconds) as a CANCEL predictor of the futures short; written before any outcome split

Owner 07.12.2026 (verbatim): «под заколом я имел в виду именно прокол и возврат обратно. как бы предикт на отмену сценария».
Why: TK-932 (PS-1202, 1-min spot bars) found almost no spot закол before the futures signal and pointed at the tick-scale shape it could not see — spot pierces the level and returns within seconds around the futures break (ETHFI 24.08.2026; MOVE, ENA, USTC, TWT at «0 min after entry»). Written before any P&L / line split by the tick flags was computed or looked at (the TK-932 1-min outcomes ARE known — see trial counter).

**Trades.** K0N (`cn`) and K5N (`c5n`, the current base), 2025 + 2026, the TK-932 / TK-911 set (`/data/tk911/trades.csv`, `/data/tk932/flags.csv` for L_s), spot-listed only. Money = engine net × 5 (500 $ margin, lev 5, p = 3), simple P&L. Lines (п. 48): big stops (`kind = stop`), small minuses (non-stop, $ ≤ 0), wins ($ > 0).

**Levels.** L = futures level of the trade. **D1** = the matched spot level of TK-911 SP1 at 25 bp (`D1_Ls` of TK-932). **D2** = L × the 60-min spot / futures basis (`D2_Ls` of TK-932). Spot prices × mult for prefix pairs.

**Ticks.** Spot trades `/data/spot/tick-store` (TK-907; source µs, store ms), futures trades `/data/tk901/tick-store` (≤ 11.12.2025) and `/data/p42-tk599/tick-store` (≥ 12.12.2025); decoder `tools/p42/tk911/tick.py`. Times: t_s = signal ms, t_e = engine entry ms, t_x = engine exit ms (window base + `*_ms`).

**Episode (tick закол).** A spot «below-run» = the spot trades strictly below L_s between a spot trade ≥ L_s (t_down = first trade below) and the next spot trade ≥ L_s (t_up). Pierce = the first trade of the run below L_s × (1 − δ), at t_p. **Закол(δ, R)** = pierce exists and t_up − t_p ≤ R; a pierce with no return within R = «held». A run already in progress at the window start counts from its first trade below L_s (looked up to 60 min back).
- δ — 2 settings: **5 bp** and **0,1 × NATR** (the trade's `natr`). R — **5 / 30 / 60 s**. Primary cell (verdict): δ = 0,1 NATR, R = 30 s; the other 5 cells = the plateau (sign of the neighbours).
- Futures side, descriptive: futures min price over [t_down, t_up] vs L in bp; «futures broke» = a futures trade < L inside the run.

**Windows.**
- **PRE (skip, causal):** t_p ≥ t_s − 60 s and t_up < t_e (the return is known at the entry ms). Skip Δ = −Σ $ of the flagged trades.
- **X60 (exit inside the ±60 s window):** t_p ≥ t_s − 60 s, the first t_up ∈ [t_e, min(t_s + 60 s, t_x)).
- **XT (exit during the trade):** t_p ≥ t_s − 60 s, the first t_up ∈ [t_e, t_x).
- Exit fill: the futures last trade price at t_up + 200 ms (latency), + 1 bp slip; counterfactual = TK-932 `wick.counterfactual` (every engine fill after T replaced by a close of the open size at that price; a lot 2 not yet entered is dropped; engine fees kept).

**Microscope:** counts per definition × base × year; the three lines n · $ of the flagged trades vs expected n (the universe shares of the same D × base × year); months; trade lists (coin, signal UTC, t_p − t_s, return time, depth bp · NATR, futures min vs L, line, $); what Σ rests on (without top 3 / worst 3). Stage 1 of В-261 only (the rule alone, no levers); stages 2–3 only after a stage-1 pass.

**Verdict rules (fixed now), read per D (D1 and D2 separately) on the primary cell:**
- **Skip (PRE):** n ≥ 10 flagged trades in every base-year (else «проверка слепа»); Σ flagged $ < 0 in both years on both bases; random-skip placebo (10 000 random sets of the same size from the same D × base × year universe) P(Δ_random ≥ Δ) ≤ 0,10 in every base-year; plateau — skip Δ > 0 in ≥ 4 of the 5 neighbour cells on K5N in both years. All → PASS, else FAIL.
- **Exit (X60, XT):** Δ $ (exit − engine) > 0 in all 4 base-years; K5N day-block bootstrap (block ⌈n^{1/3}⌉ days, 2 000 draws) 90 % interval of Δ per year excludes 0; n < 10 in a base-year → «слепа» there.

**Gate T (before any outcome table):** on 40 random D2 trades (seed 933) the spot tick min / last price per 1-min bucket over [t_s − 60 min, t_s) equals the TK-911 spot 1m cache low / close (× mult) on ≥ 95 % of the minutes with both; trades without spot or futures ticks in [t_s − 60 min, t_x] are counted and listed as «no tick».

**Books (owner «надо со стаканами»):** primary cell, both D, PRE + XT trigger episodes, deduplicated by coin + signal, entries ≥ 28.06.2025; TK-932 `books.py` with t_w = the ms of the lowest spot trade of the episode (directly from the tick scan), CHFT spot + futures full L2, band 1 %, states t_w − 5 s / + 60 s and t_e − 5 s / + 60 s; same wall / «wick hit a wall» / «emptiness» definitions as PS-1202. Spot book is warm (no snapshots; replay from t − 120 min) — limit stated. If > 150 events: all PRE + all big stops + a seed-933 random sample of the rest up to 150. Raw hours deleted after each coin; nothing already extracted by TK-930 / TK-932 is downloaded again (their 20 events reused when the same coin + signal).

**Trial counter (looks):** 2 δ × 3 R × 2 D × 3 windows × 2 bases × 2 years = 144 (verdict on 2 D × 3 windows × 4 base-years = 24 primary looks). Same trades already looked at: TK-911 208, TK-932 44 (TK-932 outcomes known, incl. its exit trigger list). «Найдено на этих данных» for 2025 + 2026.
