## TK-951 prereg — the trader's «минус 2 секунды» and the eat triggers entered by the ENGINE with their own exits (external entry time `xe`), the wall-holds exit (`xx`), causal random-timing null

Written 07.12.2026 before any engine count of the cells below (the binary and the entry file are built; no variant has run). Follows TK-950 (PS-1225 / PS-1226 / PS-1227), whose verdicts rest on an exit proxy (an entry rides the touch part's or the base trade's exits).

**Owner / trader words (verbatim).** «тут попробуй еще по частичному снятию, динамике снятия или ускорению снятия»; trader: «вот он и входит в точках, где разъедают последние остатки плотнях на 99»; owner: «наша задержка 4 мс».

**Question.** With honest exits (each entry's own 2,5 % stop, own return exit, the K5N takes — all from its own fill), does entering a K5N setup at (1) the TK-950 model's fire or (2) an eat trigger (partial / speed / acceleration) beat the base K5N and a causal random entry moment in the same setups, in both years? And (3) does cutting a held base trade when the wall at L holds (not eaten H s after the price reached L) help?

**Engine.** Keys `xe=<cell>` / `xx=<cell>`, file `P42_XE` (`cell,sym,sig_ms,t_ms`, epoch ms). `xe`: the base first lot at the signal is the anchor only (the setup lives until its exit); a row → the whole stake (one lot, 2 500 $ position) sells at market at t + lat, fill = the worse of the last seller-aggressor print and the last print within 1 s (no print → no trade); a row before the base entry or at / after the anchor's exit → no trade; no row → no trade, no slot. `xx`: every lot of the base position exits at market (kind `tx`) on the first trade at or after t. Both off → byte-equal to the earlier binary (gate: c5n `short-trades.csv` equal to `/data/tk936/y25|y26/<w>/c5n` in every window, else the batch is void).

**Population and windows.** The 571 K5N setups of TK-943 `join.csv` (2025-07…2026-12-04); one batch over the windows y07…y12 (2025) and m01…n1 + fwd (2026), own days as in `join.py`. Base = the c5n trade of the same setups (both lots).

**Cells of the entry file** (built by `tools/p42/tk951/export.py` from the TK-950 frames and fires; entry time = the decision moment, the engine adds `lat`):
- 1 — base entry moment (b_entry − 4 ms): engine-equality check against `k5n1` (= c5n with e2 = 0); ≥ 99 % of setups identical, else the batch is void.
- 2 — the touch (the k5n2 touch part's trigger, t_entry − 4 ms): the timing comparator.
- 3, 4 — TK-950 model fires, variant a, labels «eat within 2 s» (w2) and the trader's point label (pt2), q 2 %, walk-forward W (fires exactly as in TK-950, `m3b/fires.pkl`); 2025 = the W test months.
- 11…61 — the 51 eat-trigger cells of TK-950 amendment 1 (same rules, thresholds from 2025), first trigger per setup.
- 101…120 — causal null, model family: entry at b_entry + d_k, d_k = the 2,5 … 97,5 % quantiles (20) of the waits (b_entry → fire) of the model fires (cells 3 + 4, both years), for EVERY setup. 121…140 — the same for the eat family (waits of all 51 cells' fires). A delay is chosen without any look at the setup's future (no touch time, no eat time, no exit).
- 201…205 — exit «the wall holds»: arrival at L + H s, H = 1 / 2 / 5 / 10 / 30, for touched setups whose density at L is NOT eaten (≤ 10 % of peak, TK-950 a) by then (eaten setups — no row, the trade as before).

**Variants (one engine batch, lat 4 ms main).** c5n (base), k5n1 (gate), xe cells 1, 2, 3, 4, 11…61, 101…140 at lat 4; cells 2, 3, 4, 11…61 also at lat 0 and 200 ms; c5n + xx 201…205.

**Money and metrics.** net × 5 (500 $ margin, lev 5, 2 500 $ position), simple P&L, all taker. Per year AND month: stops n · $, small minuses n · $, wins n · $ (separate lines), Σ $, new P&L highs n, longest days without a new high, max drawdown $ and % of 500 $; trade lists; 4 ms main, 0 / 200 ms beside.

**Nulls.** (N1, main) same setups: for each setup of a look, a random delay cell k (uniform of the family's 20) → that setup's trade in cell k (no trade = 0 $); 200 draws → percentile of the look's Σ. (N2, beside) random setups: n random setups of the year's population, a random k each; 200 draws.

**Verdict rules (written now).**
- **Model look** (w2, pt2) **passes** if in BOTH years: Σ look > Σ base (same months) AND percentile vs N1 ≥ 95 AND Σ look > Σ touch entry on the same setups. «работает» = a look passes (best of 2 flagged); «не работает» = none passes, with the list of what was not checked.
- **Eat cells:** rank the 51 on 2025 by Σ at 4 ms → top 5 carried to 2026; a cell passes if in 2026 Σ > base AND ≥ p95 of N1 (eat family) AND Σ > touch on the same setups. Family «работает» = a top-5 cell passes and an adjacent cell (X / p / k neighbour) has the same sign of Σ − base in 2026; «не ясно» = a pass without neighbours or only outside the top 5 (best of 51 flagged); «не работает» = no pass. The reverse direction (rank on 2026 → check 2025) is reported beside (thresholds are 2025 = in-sample there).
- **Exit «the wall holds»:** H picked on 2025 by Σ → checked on 2026: passes if Σ > base in 2026; reported with both cost lines (stops n · $, small minuses n · $) per month; a cell that cuts both cost lines in both years with Σ ≥ base − 5 % of |base| is reported as a cost cutter (В-263). Reverse pick reported beside.
- 0 ms is an unreachable bound and never decides; 200 ms is shown beside.

**Also measured (descriptive).** The engine fill vs the TK-950 CHFT replay fill at the same moment (bps, model / eat / touch rows); the engine random-timing null vs the TK-950 proxy null (how much of the TK-950 null came from the proxy).

**Trial counter.** 231 (TK-950) + 2 model looks + 51 eat cells + 5 exit cells = 289.
