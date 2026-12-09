# TK-977 prereg — step 1: money of the two trades at the wall (labels + fact, no new model)

Problem statement (binding): `docs/research/reviews/tk977-fable-2026-12-10.md` @ b16025900 (Fable `thr_tt22sapqgs`), approved by the owner 10.12.2026. Hypothesis H-367. Written before any TK-977 outcome exists; nothing of TK-977 has been computed.

## Data

- Frames: `/data/tk956/walls/<sym>/<day>.npz` (TK-956 pass 2, K = 3, both sides, frames ≤ 30 bps of the wall), coin-days of `jobs3000.csv` with frames (2 575), test months 2025-09 … 2026-11 only (the months with a walk-forward model). Episodes: `walls/episodes.jsonl`.
- Price path: replay of the pass-1 stores (`/box/alpha/tk956/store/<sym>/<day>.t956`, read in place), independent of the episode state.
- Scores: `model-w2-<mo>.txt` of `/data/tk956/model` on ALL frames of the month (not the 1 / 32 pool); θ = `fit.json` `th` of that month (top 2 % of the last train month — causal); rule k = `rule_k`.
- Population of decision frames = the step-1 population: episode not dirty, frame before t_eat10 (live10).

## Rows (entries) — one per episode at most, per row

| row | entry frame | trade | exit |
|---|---|---|---|
| E «съедят» | the first frame of the episode with score ≥ θ | WITH the eaters: sell (bid wall) / buy (ask wall) | fixed hold H |
| B «silent» | the first frame with dist ≤ 1 tick of the wall and no fire so far | BOUNCE: buy (bid wall) / sell (ask wall) | min(H, the first later frame of the episode with score ≥ θ — «exit at once into the wall») |
| Bc (baseline c) | = B entries | = B | fixed hold H, no model exit (paired with B) |
| Ea (baseline a) | the first frame with rule score ≥ θ_a; θ_a per month so that the number of episodes fired = that of E (ties at the cut: all frames of the tie count, the realised count printed) | = E | fixed H |
| Ba (baseline a) | the first frame dist ≤ 1 tick with no rule fire so far | = B | min(H, the first later rule fire) |
| K kill-only | the first frame with the true w2 label = 1 (look-ahead, marked) | = E | fixed H |

Rule score = step-1 simple rule: towL1_P if dist ≤ k ticks else −1.

Holds H: 2 s, 10 s, 60 s, 300 s, 1 800 s.

## Fills (item 2)

- Entry order sent at the frame τ, arrives at τ + 4 ms; a fixed-hold exit is sent at the entry arrival + H and arrives 4 ms later; a model exit is sent at the fire frame τ′ and arrives at τ′ + 4 ms (if before the hold exit).
- Price = walk the book for the position notional at the arrival moment: book rows with t < arrival applied (anchors / resets as in `walls.kernel`), minus the prints since the last book row (trades with t_last_row < t < arrival reduce the level they hit on the side they hit, aggressor side by `tr_bm`); average price over the levels walked; never mid, never last trade. Not enough depth in the stored band → no fill (counted).
- Position 2 500 $ (headline); 500 $ side row = the same trades re-priced at 500 $ (eligibility and the one-position filter from the 2 500 $ run).
- Wall left at entry: ZL = $ of the 5 levels c ± 2 on the wall's side at the entry arrival after the print adjustment; ZL < 5 × 2 500 $ → no trade (counted per row).
- 200 ms beside: every latency above = 200 ms instead of 4 ms, the same entries.
- Net bps = 10⁴ × (exit / entry − 1) for a long, 10⁴ × (1 − exit / entry) for a short, minus 7,0 bps (taker 3,5 + 3,5; the 10 % refund not applied); $ = net bps × notional / 10⁴.

## Coverage (item 3)

A moment is in for all five holds (and both latencies) or out: [τ, τ + 1 800 s + 0,5 s] inside the store window (≤ day + 24 h), no unverified span (`meta.cov.unv`) and no trade-id hole (± as in walls) intersecting it, the book not crossed / empty at every arrival, every walk filled. Dropped n per row × reason × month printed.

## One position per coin (item 1)

Per row and per hold, per coin-day in time order: an entry is taken only if its arrival ≥ the exit arrival of the previous taken trade of that row. Realised fire share per month printed: episodes fired / episodes in the population, frames ≥ θ / frames (flat-θ check).

## Classes of a trade (В-263)

win: net > 0; small minus: −15 ≤ net ≤ 0 bps; stop: net < −15 bps (15 bps ≈ the fee 7 bps + two spreads of a typical K5N coin; fixed here, before any outcome).

## 4 cells (item 4, diagnosis after the fact — no rule uses it)

Per E / B trade: the wall within 2 s after the entry arrival — eaten (t_eat10 ∈ [entry, entry + 2 s]), pulled (why = cancel, t_end in it), other end (through / out), held. Tables E × {eaten, pulled, other, held} and B × the same: n, mean net, wins / small minuses / stops n · $. K beside, marked look-ahead.

## Baseline b — no-wall moments (item 5)

Candidates: every 10 s on the store grid, per side, where no approached episode of that side is open with its wall within 30 bps of the near best (best bid for a bid side) at that moment; the same coverage rule. 10-s speed = mid change over [t − 10 s, t] in bps, signed toward the side (falling = + for the bid side); bins (−∞, −10, −3, 0, 3, 10, 30, +∞). For every E (B / Bc) trade at hold H: a draw = one random candidate of the same coin, month, side and speed bin (empty cell → coin + side + bin over all months, counted), traded in the same direction with the same hold and fills (no wall condition, no model exit). 400 draws (rng 977) → the null distribution of the row mean; the row's percentile per year.

## Reading and verdict (item 6 of the statement)

- Per row × hold × year × month: n, net bps mean, Σ $ (2 500 $; 500 $ beside), win rate, R:R (mean win / |mean loss|), wins n · $, small minuses n · $, stops n · $, months positive; 200 ms beside; day-block bootstrap CI of the mean (500 draws, rng 977, day = coin-day block).
- Hold choice (cross-year): the H with the highest mean net on 2025 is read on 2026, and the H picked on 2026 is read on 2025.
- **«работает»** for row E or B (each separately), all of: (1) at the cross-picked H the mean net > 0 in both years and ≥ 2 / 3 of the months of each year positive; (2) the H picked on one year holds (> 0) on the other, both ways, and its neighbouring holds have the same sign in both years; (3) above both baselines at the same number of trades in both years: mean > row Ea (for E) / Ba and Bc (for B) mean, and above the 95-th percentile of the null b; (4) > 0 in both years without the top 3 coins and without the top 3 coin-days (by Σ $). Otherwise «не работает» for that row, with the 4 cells and the wall-size split for the false-negative check; «не ясно» if (1)–(4) hold at 4 ms but (1) fails at 200 ms (reported as «only at 4 ms»).
- 2025 vs 2026 comparisons only on the gap-clean subset (frame τ < first unrepaired gap + 30 min, PS-1284).
- Trials: 2 rows × 5 holds = 10 looks; sides and wall size (P_open / norm 3–5 / 5–10 / > 10) are descriptive splits, flagged «описательно» when quoted. Trade lists (top 3 coins, top 3 days, the 10 biggest wins and stops) for what a Σ rests on.

## Not in step 1

Step 2 (the money model) — its own prereg after this read (statement item 6). No account curve / перехай / Sharpe (statement item 9: random days, not continuous).

## Run

One batch on srv, `systemd-run`, MemoryMax 24G, ≤ 3 cores, no pkill. Code `tools/p42/tk977/`; out `/data/tk977/`.
