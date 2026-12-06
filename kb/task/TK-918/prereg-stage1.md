TK-918 stage 1 (В-261: the rule alone, no levers) — far take «hold» with a drawdown fix, on K0 and K5N (+ K0N for continuity with TK-914), 2025 + 2026. Written before any number of these cells.

**Seen data.** 2025 and 2026 are SEEN for the far take: L-710 / TK-865 (H family, 2026), TK-914 L-769 (H10 / H20 on K0N / K5N, both years, 21-value subgroup splits, verifier: dd ×2–4, interval covers 0 in 3 / 4). Everything selected here is «найдено на этих данных». The out-of-sample check is 2024 (TK-916 builds it): the 12 cells × 3 bases frozen below run there unchanged, with the same rule (2024 H1 / H2).

**Question.** H10 (50 % of each lot held to a 10 NATR take, 24 h, the lot's 2,5 % stop, no trail, no return exit) adds ≈ +1 000 $ / yr at lev 5 but doubles–quadruples the drawdown (2026 dd 378–477 vs base 121 at ×5). Do a smaller far share, a tighter stop on the held part and / or a shorter hold keep the gain and bring dd within 1,2 × base?

**Engine.** Keys `fp fz fza fzf fzt` (TK-865) + new `fzs` (TK-918, commit 1340bc97f): the far part's own hard stop in % of its entry (the lot's other stops still tighten it); and the main part's take share `q / (100 − fp)` made exact for any `fp ≤ 100 − q` (TK-865 needed `q·100/(100 − fp)` whole, i.e. only fp 50 at q 50). Breakeven of the far part after the lot's first take — no engine key, not run.

**Cells (12 per base, the same keys on each base; all with `fz=10000 fza=-1 fzf=-1`):** fp ∈ {30, 50} × far stop ∈ {1,5 % (`fzs=1.5`), 2,0 % (`fzs=2`), 2,5 % (= the lot stop, no `fzs`)} × hold `fzt` ∈ {360, 1440} min. Names `<base>f<fp>s<15|20|25>t<06|24>`. The cell f50s25t24 = TK-914 H10 (gate: byte-equal to `/data/tk914`). Hold 12 h dropped to keep ≤ 12 cells per base (the interior point between 6 h and 24 h; read from the neighbours). Subgroup-only cells (X coins, 08–12 GMT+4) — not in stage 1 (stage 1 = the rule alone).

**Bases.** Verdict on K0 (`c0`: no night skip, no overheated skip) and K5N (`c5n`, the current base В-257). K0N (`cn`) reported, not in the verdict.

**Data.** 2025 = windows y01–y12 (entry days 01.01–31.12.2025); 2026 = m01…n1 (entry days 01.01–24.11) + forward (25.11 – last bot day; rows ending «forced» after 03.12 dropped, TK-863). A trade belongs to the window that owns its entry day. Gate: c0 / cn / c5n byte-equal to TK-912 in all 22 history windows, forward prefix-equal.

**Money.** $ = engine net × 3 (п. 42, the 1 500 $ position), % of the 500 $ margin; daily P&L by the exit day (UTC).

**Rule (per base × cell).** PASS if in EACH year (2025, 2026): ΔΣ > 0 in each half (2025 H1 01.01–30.06 / H2 01.07–31.12; 2026 A1 01.01–30.06 / A2 01.07–end incl. forward; half by the exit day) AND the max drawdown of the year ≤ 1,2 × the base's max drawdown of the same year. Stage-1 verdict: the far take with a dd fix PASSES stage 1 if ≥ 1 cell passes on BOTH K0 and K5N; a passing cell with no passing neighbour (one key step) on both verdict bases is marked «isolated»; the best cell is best-of-24 (12 cells × 2 verdict bases) and flagged so. Nothing else changes the verdict.

**Reported, not in the rule.** Σ, ΔΣ with the day-block bootstrap interval of ΔΣ per year (block ⌈n^⅓⌉, 4 000 resamples, seed 918; 95 % and 99,8 % ≈ Bonferroni over 24), Sharpe (daily, √365), dd $ and % of margin, re-high max / mean / p90 / tail days, wins / non-stop losses / stops n·Σ (stops counted once — the TK-914 `stats.py:54` defect fixed), far hits / new stops / reach vs break-even, months Δ both years, p = 1 greedy replay (model, on the assumption that a p = 1 engine keeps the same trades); for the top cell per base: Σ w/o top 3 / 10 trades, top 5 coins and their share, the alt-market tercile (median 24 h return of all contracts after the signal hour, TK-914 verifier index), the trade list of far hits and new stops.

**Trial count.** This batch: 24 verdict cells + 12 K0N. Before it on the same data: TK-865 / L-710 H / T / M families on 2026, TK-914 H10 / H20 × 2 bases × 2 years + ≈ 252 subgroup looks.

**Frozen for 2024 (TK-916).** All 36 cells above + the 3 bases, `tools/p42/tk918/cells.txt` at commit 1340bc97f, the same rule with 2024 H1 / H2. Stage 2 (+ each В-259 lever one by one) and stage 3 (lever combinations) run only for cells that pass stage 1.
