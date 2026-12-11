# TK-985 stage 1b — the cheapest decisive test of the event-driven direction — written 11.12.2026 BEFORE any number of it is computed

Plan: `docs/plan/event-driven-plan-2026-12-11.md` stage 1b (coordinator 11.12; critic round 1 of the plan). Run at once after the critic PASS (systemd-run, ≤ 2 cores, no engine). No outcome of a rule is chosen from it; one definition per event, one value each.

## 0. Definitions (fixed; = critic round 13 V5, one value each)

All on the coin's tick tape (1-s bars of `ev_tape.py`), CHD liquidations per second (`/data/tk931/liq/all`, side BUY = a short liquidated = forced buyer, SELL = a long liquidated = forced seller), BTCUSDT minute closes. Reference window of a trade = [signal − 30 min, signal) (as `Ctx.ref`).

- **L↑ short-liquidation cluster of the coin** (forced buyers — adverse to our short): a 60-s window with ≥ 3 short-liquidation prints OR short-liquidation notional > 0 and ≥ the coin's 95th percentile of 60-s short-liquidation notional over the reference window. Print counts come from the per-second print count column (V5 code); where only notional exists for a second, a print = a second with notional > 0 (lower bound, labelled).
- **S stop-hunt spike** (forced buyers via stops): 5-s taker-buy notional ≥ 3 × the reference-window median of the rolling 5-s taker-buy notional (the E3 burst clause without «at our stop»).
- **B BTC minute ≥ 3 σ up** (beta move against a short): a BTCUSDT 1-min return ≥ 3 × the sd of the prior 60 one-minute returns (≥ 30 valid).

A second with an unreadable day (`ok` = 0) or a liquidation hour without a file (`liq_ok` = 0) is «no data», never «no event»; such anchors are counted apart and left out of that event's rates.

## 1. Part (a) — inside our trades

Trades: the first-come trades of both lines (K0N + e, K5N + e) of the arm-3 extraction, union (a trade of both lines counted once); periods Aug–Dec 2025 (choice) and 1 Jan – 13 Nov 2026 (check; tick days ≥ 14.11 isolated).

- Anchor of a stop = its hard-stop trigger second (`trig_ms`; the last lot's trigger if two), age a = anchor − entry.
- Matched open trades of that stop = every trade of the same period (stops included, the stop itself excluded) whose base exit is after entry + a; its anchor = its entry + a (same age).
- Window = [anchor − 5 min, anchor − 10 s): the last 10 s are left out, so the stop's own trigger burst (a buy burst by construction) cannot count; the window may start before the entry (the pre-signal tape is extracted).
- Event present = the event condition holds on ≥ 1 second of the window.

Read per event × period (and per line for information): «of 100 stops N preceded» (x_i ∈ {0, 1}) vs «of 100 matched open trades N» (m_i = the share of stop i's matched trades with the event; the matched rate = mean m_i), n stops, n matched pairs, no-data anchors. Test: z = Σ (x_i − m_i) ÷ √Σ m_i (1 − m_i) (one-sided, more events before stops). Also by month (counts), and the age distribution of the stops.

**(a) positive** = for at least one event: z ≥ 2 in both periods AND stops rate ÷ matched rate ≥ 1,5 in both. Holm over the 3 events printed for information.

## 2. Part (b) — market-wide pilot (labelled pilot)

- Universe: the 539 coins of c539 (В-175) with tape in the month; BTCUSDT included as a coin.
- Month: November 2025 (inside the choice period; the 10.10.2025 cascade is NOT in it).
- Event: **long-liquidation cluster** (forced sellers — the fuel of our short breakouts) with the L↑ definition mirrored (long prints; reference = the coin's prior 30 min). Episode start t₀ = the first print of the first qualifying 60-s window; end t₁ = the last print before 30 s with no long liquidation; a new episode needs ≥ 5 min since the previous end.
- Reaction: return in bps from the last trade price at t to the last trade price at t + h, h = 5 s, 15 s, 30 s, 1, 2, 5, 15 min, sign + = price down (continuation of the forced selling); at t₀ and at t₁.
- Matched quiet moments: same coin, the same UTC hour on other days of the month, no long-liquidation episode within ± 15 min, realised volatility of the prior 15 min (sd of 1-s log returns) within ± 25 % of the event's; up to 5 per event (nearest volatility first), with replacement across events. Effect of an event = its return − the mean of its matched returns.
- Read: per coin with ≥ 3 episodes the mean effect; share of coins with a positive mean, sign test over coins; the distribution (10 / 25 / 50 / 75 / 90 % of per-coin effects); episodes n, coins n, per-day share of episodes (max day share; if one day > 25 % the read is repeated without it); raw, before costs; the 10 % of coins with the most episodes read apart.

**(b) positive** = at h = 1 min or 5 min, at t₀ or t₁ (4 primary tests): sign test over coins with Holm-adjusted p < 0,05 AND ≥ 60 % of coins in the same direction AND |median per-coin effect| ≥ 5 bps (above the round-trip taker cost scale of a reaction worth trading: 2 × 3,15 bps). Direction either way (continuation or reversal both count as a reaction). Other horizons are description.

## 3. Decision rule

- Both (a) and (b) negative → the direction is empty for these coins at this resolution; the plan stops at stage 1b with the false-minus attack list below written beside.
- Either positive → priority for stages 2–4 (the positive part names which event goes first).

False-minus attack list (fixed now, printed with a negative verdict): (1) one definition per event (no thresholds tried); (2) one month for (b); (3) clock bars of 1 s and ≤ 1 liquidation print per symbol per second (stage 1 audit bound); (4) the window 5 min / 10 s gap for (a); (5) our ≈ 15–22 stops a period → (a) has power only for a large ratio (MDE printed); (6) mark price not used (liquidations trigger on the mark); (7) short-liquidation side only in (a) and long-liquidation side only in (b); (8) no order book (sweep / spread not seen); (9) raw reaction, no conditioning on a level (stage 4b); (10) thin coins pooled with liquid ones.

## 4. Code and run

`tools/p42/tk985/s1b.py` (numpy; reads the arm-3 extraction `/data/tk985/ev/out` for (a); for (b) the tick store + CHD files directly per coin-day, ≤ 2 cores), tests on synthetic data (event detectors at the defined second, matched-set construction, no-data handling) before the run. Outputs `/data/tk985/s1b/`, tables `kb/task/TK-985/data/s1b.md`, findings section. Depends on: the stage 1 liquidation audit (clock offset CHD vs tape — if > 1 s, the window boundaries above are widened by the measured offset and that is stated before the run).
