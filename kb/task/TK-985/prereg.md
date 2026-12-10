# TK-985 prereg — communicating vessels of the breakout line (written 10.12.2026 BEFORE the run)

Owner 10.12 (verbatim): «найди среди сделок или среди чего нибудь именно такие сообщающиеся сосуды математические … хочу чтобы ты провел исследование». The deliverable is a LAW (exact exchange rates between the owner's metrics and the frontier of real levers), not a best cell.

## 0. Data and basis (fixed)

- Lines: K0N + e 0,25 (`/data/tk960/b2 x_e25_cn`) and K5N + e 0,25 (`/data/tk960/b3 k5n_e25`), binary alpha-tk903.ecd4e417, TK-947 universe. Rows dumped by `tools/p42/tk985/dump.py` with the TK-983 loader (`/data/tk983/slots_check.py`), no engine run.
- Basis = TK-983: one position = the whole deposit, first-come (a trade that enters while another is open is dropped), leverage 1; trade return x = pnl $ ÷ 2 500 $ (pnl = engine net × 5; fees Bybit VIP 3 already inside, В-269).
- Years separately: 2025 = 01.01–31.12.2025, 2026 = 01.01–30.11.2026. Months separately; no yearly total as the key.
- Classes: stop = engine stop exit; small loss = other exit with pnl ≤ 0; win = pnl > 0.
- **Gate G1** (before any new number is read): the dumped rows reproduce the TK-983 table for both lines and years — stops n, small n, WR %, mean month %, months < 0, max stops / minuses in a row, days to a new high, max DD % (K0N + e 2025: 36 / 220 / 49,5 / +2,97 / 4 / 2·9 / 103 / 11,2; 2026: 22 / 146 / 55,7 / +3,25 / 1 / 2·5 / 52 / 4,7; K5N + e 2025: 30 / 179 / 50,0 / +2,12 / 5 / 1·8 / 100 / 7,4; 2026: 15 / 115 / 59,1 / +3,95 / 1 / 2·5 / 39 / 4,2). FAIL → stop and report.

## 1. Part 1 — the closed system

Primitives per line-year: N = trades per month; shares p_w, p_sm, p_st; mean sizes W (win), S (small loss, absolute), L (stop, absolute) in % of deposit and their in-class sd; f = mean filled position (% of deposit).

**1a. Identities (written, then checked numerically to 1e-9 on the rows):**
- per-trade mean μ = p_w·W − p_sm·S − p_st·L; per-trade sd σ from the class moments.
- month % (simple) = N·μ; expectancy in R = μ ÷ L (R = average stop).
- R:R = W ÷ (mean loss over small + stops) (TK-983 definition); break-even win rate with three outcomes WR* = Lₗ ÷ (W + Lₗ), Lₗ = (p_sm·S + p_st·L) ÷ (p_sm + p_st); edge = WR − WR*.
- Sharpe (annual) ≈ μ ÷ σ × √(trades a year) — model; compared with the measured daily Sharpe (× √365).
- P(month < 0), P(month ≥ 3 %) — normal compound-Poisson approximation: mean N·μ, sd √(N·(σ² + μ²)).
- longest stop / minus streak — Schilling approximation log_{1/p}(n·(1 − p)) and the permutation model below.
- days to a new high, max DD — scaling law: both ∝ σ² ÷ (N·μ²) at fixed horizon (drifted random walk); the decisive values come from the permutation model.

**1b. Model vs the real sequence.** Model M1 = «independent trades»: within a year, the observed trade returns are permuted over the observed trade times (arrival pattern kept, order broken); 2 000 draws, seed 985. For every metric (months < 0, months ≥ 3 %, max stops in a row, max minuses in a row, max days to a new high, max DD %, sd of month %), the observed value is read against the M1 [5 %; 95 %] band. 2 lines × 2 years × 7 metrics = 28 reads → ≈ 2,8 outside by chance. **Rule:** a metric shows a real dependence only if it is outside the band on the same side in both years of a line or in both lines of the same year; then it is named by three diagnostics fixed now — stops per day var ÷ mean (cluster), lag-1 autocorrelation of x in trade order, variance of month means ÷ σ²/N (regime). Otherwise «consistent with independent trades».

**1c. Exchange-rate table** (per line-year): the change in each vessel ALONE that buys (i) +1 pp of mean month % (exact, from the identity), (ii) «every month ≥ 0» = model P(month < 0) ≤ 4 % (≤ 0,5 negative month a year), (iii) model max days to a new high ÷ 2 (vs the model base value). Vessels: wins n / month (extra trades at W), stops n / month (removed), small losses n / month (removed), W, L, S (each ± %), N at the same mix, size (× position), win rate at the same loss mix (losses → wins). (ii) and (iii) by M1 simulation on the altered pool (1 000 draws per grid point, linear interpolation between grid points); «not reachable» if the vessel cannot reach the target inside the grid (fixed: counts ±100 %, sizes ±100 %, N ×4, size ×4). Size is expected to buy (i) but not (ii) / (iii) — a check of the identity, not a finding.

**1d. Few trades × big size.** Keeping a share q of trades: (a) Sharpe rises iff per-trade μ/σ rises by more than 1 ÷ √q; (b) month % at a size cap of 1× deposit (the position is already the deposit) rises iff q·μ_q > μ — i.e. only if the removed trades have a negative mean; (c) at a fixed risk per stop: all stops here are 2,5 % of price, so (c) = (b); (d) at equal sd of months the needed size is k = sd_base ÷ sd_q (> 1 means leverage). Applied to every lever of the TK-974 map with stored trades (payload.json; month sums per lever-year on its own base): per lever-year q = n1 ÷ n0, monthly Sharpe base vs variant, month Σ base vs variant, k. Reported as a list of all levers (count stated), no ranking by $.

## 2. Part 2 — measured exchange rates (TK-974 payload, stored rows only)

- Per lever-year (base n0, variant n1, Δ stops n · $, Δ small n · $, Δ wins n · $, size $): the random-removal line = removing |ΔN| trades with the base mix: E[Δwins] = ΔN · WR0 (WR0 = base win share of that lever-year), sd = hypergeometric. Distance z = (Δwins − E) ÷ sd. Levers with ΔN = 0 (exit / size) are reported on a separate axis (Δwins vs Δlosses at ΔN = 0, and $ per class) — no z.
- «Real» = |z| ≥ 2 with the same sign in both years and ≥ 20 affected trades in each year. Number of lever-years read = all rows of payload.json with months (stated). No Holm (description, not a trading verdict); the count of «real» expected by chance at |z| ≥ 2 both years same sign ≈ 0,1 % per lever — stated beside.
- Exchange rate «−1 stop costs k wins»: per lever k = Δwins ÷ Δstops (Δstops < 0) vs the random k₀ = p_w ÷ p_st of its base; reported as the full list and the pooled ratio ΣΔwins ÷ ΣΔstops, no medians. Same for small losses. A pair of vessels is «connected» if the pooled residual (observed − random) is ≥ 2 sd away from 0 in both years; «independent» otherwise.

## 3. Part 3 — stop × take surface in risk units (engine; NOT started before the coordinator frees srv)

- Grid per base (K0N + e, K5N + e): hard stop s ∈ {1,0; 1,5; 2,0; 2,5; 3,0; 4,0} % × take ladder scale m ∈ {0,5; 0,75; 1; 1,5; 2} (t_low_m = 1 000·m, t_high_m = 5 000·m, trail a_m / r_m unchanged) = 30 cells; + time exit tx_min ∈ {15; 30; 60} at s 2,5 m 1 = 3 cells; 33 × 2 = 66 cells, of which the base cell (s 2,5, m 1, tx 0) and K5N + e s 3,0 m 1 exist (TK-960, reused, В-213) → 64 new. Count of cells tried = 66, stated in every table.
- **Gate G3:** the base cell re-run byte-equal to TK-960 (`short-trades.csv` sha) in every window, else no read.
- Booking per cell: (i) position = deposit (as now); (ii) risk units — size × 2,5 ÷ s, so a stop costs the same % of deposit as the base; cap 2× deposit stated (s 1,0 → ×2,5 capped at ×2, flagged).
- Per cell, both years, by month: all vessels (N, stops n · %, small n · %, wins n · %, W, L, S, WR, R:R), month %, months < 0, max days to a new high, max DD, Sharpe, max stops / minuses in a row.
- Edge map = WR − WR* (WR* from the cell's own W and Lₗ, net of fees); beside it the barrier law WR₀ = (s + c) ÷ (s + t₁) (t₁ = the first take distance in %, c = round-trip fee) for orientation.
- **Reading rule:** a region of the surface is named only if its cells and their neighbours have the same sign of (risk-unit month % − base) in both years on both bases (plateau, not a peak); a single best cell is never a setup. The deliverable: the exchange rate stop distance ↔ win rate ↔ R:R (slope of the surface) and whether the edge (WR − WR*) is constant along the zero-edge law (= the stop/take choice is a free exchange) or moves (= a real lever).

## 4. Four cells and limits (fixed now)

- Part 1 outcomes are identities and a fit of an independence model — no trading verdict; a lever claim comes only from Part 2 («real» rule) and Part 3 (plateau rule). Every claim gets its В-264 cell.
- Known limits: first-come drop is post-hoc (TK-983 item 2b, `p 1` run open); M1 keeps trade times, so it cannot test arrival clustering, only outcome clustering; payload levers live on different bases (K0 / K0N / K5N ± e) at ⅓-deposit $ — ratios and z are basis-free, $ are not compared across bases.
