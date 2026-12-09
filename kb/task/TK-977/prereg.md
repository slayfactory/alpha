# TK-977 prereg — step 1: money of the two trades at the wall (labels + fact, no new model)

Problem statement (binding): `docs/research/reviews/tk977-fable-2026-12-10.md` @ b16025900 (Fable `thr_tt22sapqgs`). Owner, 10.12.2026 GMT+4, relayed by the coordinator (verbatim): «надо после завершения исследования по проеданиям» — a sequencing order (the combo waits for this study); the reading «the statement is approved» is the coordinator's (START message 10.12), not the owner's words. Hypothesis H-367. Amended by Fable review 1 (FIX, 12 items, @ 71d301dfd). Written before any TK-977 outcome exists; nothing of TK-977 has been computed.

## Data

- Frames: `/data/tk956/walls/<sym>/<day>.npz` (TK-956 pass 2, K = 3, both sides, frames ≤ 30 bps of the wall), coin-days of `jobs3000.csv`, test months 2025-09 … 2026-11 (the months with a walk-forward model). Episodes: `walls/episodes.jsonl`.
- Price path: replay of the pass-1 stores (`/box/alpha/tk956/store/<sym>/<day>.t956`), independent of the episode state. Clocks: book rows carry the exchange event time (`event_time`), prints the trade time (`trade_time`) — both exchange clocks.
- Scores: `model-w2-<mo>.txt` on ALL frames of the month (not the 1 / 32 pool); θ = `fit.json` `th` of that month (top 2 % of the last train month — causal); rule k = `rule_k`.
- **Score gate (item 9), before any read:** the scores re-predicted from `model-w2-<mo>.txt` on the pooled rows reproduce the logged AUC of `fit.json` in all 15 months (|Δ| ≤ 1e-9), else stop.

- **G1 replay identity gate (Fable review 2), before the batch:** on every entry frame the distance recomputed from the `book_q` replay at τ (near best to c, ticks) equals the stored `M[:, 2]`; mismatches printed, must be 0 (else stop) — first on a 3-coin-day smoke with the measured seconds per coin-day, then on the whole batch before the read.

## Population (item 3)

- Main = the step-1 population: frames before t_eat10, episode not flagged dirty.
- The dirty flag of `episodes.jsonl` is set at the end of the episode (a wall drop next to a bad data span) — selection by the future. Printed per year: episodes with a wall drop (eaten or cancel), dirty among them, and the E / B entries lost through the flag that pass the coverage rule. If they are > 2 % of a row's entries: sensitivity rows E / B on the causal population (dirty episodes kept, frames up to the dirty moment — the frames written before it); a different verdict → «не ясно: данные».

## Rows (entries) — at most one per episode per row

| row | entry frame | trade | exit |
|---|---|---|---|
| E «съедят» | the first frame of the episode with score ≥ θ | WITH the eaters: sell (bid wall) / buy (ask wall) | fixed hold H |
| B «silent» | the first frame with dist ≤ 1 tick and no fire so far; enters only if 0 ≤ dist ≤ 1, a first such frame with dist < 0 = no B entry (counted) | BOUNCE: buy (bid wall) / sell (ask wall) | min(H, the first later frame of the episode with score ≥ θ — «exit at once into the wall») |
| Bc (baseline c) | exactly the B-taken entries (B's one-position filter), overlap inside Bc allowed | = B | fixed H, no model exit; read = per-trade difference B − Bc |
| Ea (baseline a) | the first frame with the rule firing | = E | fixed H |
| Ba (baseline a) | as B with the rule fire in place of the model fire | = B | min(H, the first later rule fire) |
| K kill-only | the first frame with the true w2 label = 1 (look-ahead, marked) | = E | fixed H |

- dist = ticks from the near best (best bid for a bid wall) to the wall centre c, negative = beyond the wall.
- Rule score = the step-1 simple rule: towL1_P if dist ≤ k ticks else −1. The rule fires at a frame with rule score > θ_a, or = θ_a on a tied episode picked by a seeded hash (crc32 of sym | day | episode | 977 < p_tie); θ_a per month = the n_E-th largest per-episode max rule score (n_E = the model's fired episodes of the month, main population), p_tie = (n_E − above) / tied → the expected fired count = n_E (item 11); the realised count printed, must be within 10 % of E.
- Holds H: 2 s, 10 s, 60 s, 300 s, 1 800 s.

## Fills (items 1, 2, 10)

- Entry order sent at the frame τ, arrives at τ + 4 ms; a fixed-hold exit is sent at the entry arrival + H and arrives 4 ms later; a model exit is sent at the fire frame τ′ and arrives at τ′ + 4 ms (if before the hold exit).
- Price = walk the book at the arrival: book rows with t < arrival applied (anchors / resets as in `walls.kernel`), minus the prints since the last book row (trades with t_last_row < t < arrival reduce the level they hit on the side they hit, aggressor by `tr_bm`); average price over the levels walked; never mid, never last trade. Entry: 2 500 $ notional. Exit: the entry quantity (coins).
- **Entry-side failure** (not enough depth in the stored band, crossed / empty book, |mid − R| > 30 bps at the arrival) = no trade, counted.
- **Exit-side failure** = the trade STAYS: the unfilled remainder (or all of it if the book is crossed / empty) is priced at the worst stored level of that side or the worst print of [arrival, arrival + 10 s], whichever is worse; flagged; n per row × hold × year printed.
- **Wall left (item 2):** ZL = $ of the 5 levels c ± 2 on the wall's side at the decision frame τ (rows t < τ, raw book); ZL < 5 × 2 500 $ → no trade (counted). The fill walks whatever stands at the arrival.
- **G2:** exit-side failures as a share per row × year; above 1 % the row is also printed with the crossed / empty-book exits priced at the worst print of [arrival, arrival + 10 s] only (a stale level of a warm book must not make a 150-bps stop); a different verdict → «не ясно: данные». Exits arriving with |mid − R| > 30 bps are counted. An exit with nothing to price (no level, no print in 10 s) is excluded from the means and counted per row × hold × year.
- **G3 clocks:** the store keeps only the book `event_time` (not the transaction time), so prints with trade time in (batch transaction time, batch event time] cannot be told apart; the print adjustment skips every print with trade time ≤ the last applied book row (`tr_t <= t_last`), so they are NOT subtracted and the book may still show liquidity that is already eaten; the «worse of two batches» column (item 10) is the guard (Fable review 3b wording).
- 500 $ side row = the same trades re-priced at 500 $ (eligibility and the one-position filter from the 2 500 $ run).
- 200 ms beside: every latency = 200 ms, the same entries.
- **Book batches (item 10):** printed — median / p90 gap between the book-row timestamps around the 4-ms arrivals of E / B entries. Beside column: fill = the worse of (walk at the arrival) and (walk on the first book batch at or after the arrival), entry and exit each; the sign of the mean net flips at the picked H → «не ясно: книга между пакетами».
- Net bps = 10⁴ × (exit / entry − 1) for a long, 10⁴ × (1 − exit / entry) for a short, minus 7,0 bps (taker 3,5 + 3,5; the 10 % refund not applied); $ = net bps × 2 500 / 10⁴.

## Coverage (item 1)

Only data-quality spans known without the price drop a moment, for all holds and variants: [τ, τ + 1 800 s + 1,4 s] outside the store window (day + 24 h), or touching an unverified span (`meta.cov.unv`) or a trade-id hole (− 30 s / + 3 s as in walls). Dropped n per row × reason × month printed.

## One position per coin (item 1 of the statement)

Per row (E, B, Ea, Ba, K) and per hold, per coin-day in time order: an entry is taken only if its arrival ≥ the exit arrival of the previous taken trade of that row. Bc uses B's taken set. Realised fire share per month printed: episodes fired / episodes, frames ≥ θ / live frames (flat-θ check).

## Classes of a trade (В-263)

win: net > 0; small minus: −15 ≤ net ≤ 0 bps; stop: net < −15 bps (15 bps ≈ the fee 7 bps + two spreads of a typical K5N coin; fixed here, before any outcome). Per coin in time order: max stops in a row, max minuses in a row (small minus or stop).

## 4 cells (item 4 of the statement, diagnosis after the fact — no rule uses it)

Per E / B trade: the wall within 2 s after the entry arrival — eaten (t_eat10 in it), pulled (cancel end in it), other end (through / out), held. For B also the wall state at the exit: gone before the exit (t_eat10 or the end ≤ the exit arrival) / standing. Tables E × cells and B × cells: n, mean net, wins / small minuses / stops n · $. K beside, marked look-ahead.

## Baseline b — no-wall moments (item 7)

Candidates: every 2 s on the store grid, per side, where no approached episode of that side is open with its wall ≥ −3 ticks and ≤ 30 bps from the near best; the same coverage rule; 4 ms, 2 500 $, the same fill rules (entry failure = no candidate). Speeds signed toward the side (bid side: falling = +): 10-s mid change with bins (−∞, −10, −3, 0, 3, 10, 30, +∞) bps and 1-s mid change with bins (−∞, −1), [−1, 1), [1, +∞) bps. For every taken E (B, Bc) trade at hold H: a draw = one random candidate of the same coin, month, side, 10-s bin and 1-s bin (empty cell → the same coin, side and bins over all months, counted; still empty → no draw, counted), traded in the row's direction with the same hold (no wall condition, no model exit). 400 draws (rng 977) → the null distribution of the row mean; the row's percentile per year. Printed per row × year: the mean |10-s| and |1-s| speed of the entries vs of their draws; draws < 80 % of the entries' mean speed (either) → «weak match», and check (3)-b reads «не ясно», not passed.

## Reading and verdict

- Per row × hold × year × month: taken n, net bps mean, Σ $ (2 500 $; 500 $ beside), win rate, R:R (mean win / |mean loss|), wins n · $, small minuses n · $, stops n · $, max stops / minuses in a row, months positive, exit-side failures n; 200 ms and «worse of two batches» beside.
- Intervals (item 6): bootstrap with the calendar day (UTC, all coins of that day) as the block, 2 000 draws, rng 977.
- Hold choice (cross-year): the H with the highest mean net on 2025 is read on 2026, and the H picked on 2026 is read on 2025.
- **«работает»** for row E or B (each separately), all of, for both directions of the cross-pick: (1) at the picked H the mean net > 0 in both years, ≥ 2 / 3 of the months of each year positive, and the CI of the mean net on the confirming year excludes 0 at 1 − 0,05 / 4 (4 confirming reads: 2 rows × 2 directions); (2) the picked H holds (> 0) on the other year, and its neighbouring holds have the same sign in both years; (3) above both baselines in both years: E − Ea, B − Ba (difference of means, days resampled jointly) and the paired B − Bc with a 95 % CI > 0; above the 95-th percentile of the null b (not a «weak match»); (4) > 0 in both years without the top 3 coins and without the top 3 calendar days (by Σ $). Otherwise «не работает» for that row (with the list of what was not tested: maker entries, other exits, θ other than the top 2 %, K > 3, and the 4 cells / wall-size split for the false-negative check); «не ясно (only at 4 ms)» if (1)–(4) hold at 4 ms but (1) fails at 200 ms; «не ясно: книга между пакетами» per item 10.
- Verdict lines on the full set and on the gap-clean subset (frame τ < first unrepaired gap + 30 min, PS-1284); disagreement → «не ясно: данные». 2025 vs 2026 comparisons only on the gap-clean subset.
- Trials: 2 rows × 5 holds = 10 looks; sides and wall size (P_open / norm 3–5 / 5–10 / > 10) are descriptive splits, flagged «описательно» when quoted. Trade lists (top 3 coins, top 3 days, the 10 biggest wins and stops) for what a Σ rests on.

## Not in step 1

Step 2 (the money model) — its own prereg after this read (statement item 6). No account curve / перехай / Sharpe (statement item 9: random days, not continuous).

## Run

One batch on srv, `systemd-run`, MemoryMax 24G, ≤ 3 cores, no pkill. Code `tools/p42/tk977/` (`run.py eps → gate → score → theta → fill`, `read.py`); out `/data/tk977/`.
