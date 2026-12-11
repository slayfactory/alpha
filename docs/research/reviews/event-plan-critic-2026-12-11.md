# Critic — event-driven plan (docs/plan/event-driven-plan-2026-12-11.md) — 11.12.2026

Critic thread `thr_ze86mztkv6`. Design review only (no data, no run). Owner order (verbatim): «вообще план сформируй большой под это все».

## Round 1 — plan @ master (merged into bb/tk-984-985-v1-thr_ze86mztkv6) — **FIX (12 items)**

Holds: the chain «payer → event → reaction → end» with the action tied to the event price; data audit first, with a known cascade day as ground truth; market-wide study with matched quiet moments and a protocol before the run; stage 6 «engine = counterfactual within error»; risks «few stops», «trade length», «many attempts», «clock offset» named.

### 1. Owner words — missing or misplaced

| # | defect | fix |
|---|---|---|
| 1 | method «thought experiment (budget from the target) → hypothesis» stands at the top but no stage does it before the study: business-plan rows appear only in stage 5, after the costly stage 4. The thought experiment's arms (stops / small losses / size on good / more wins) must rank the catalogue | stage 2 row gets a **budget ceiling**: which cost line the event can move and its maximum at the next rung (e.g. K0N + e 2026 at 500 $: stops −35,7 % over 11 mo = −3,2 pp a month, small losses −1,6 pp; at 2 500 $ small losses −2,2 pp); rung 3 → 4 needs +0,7 pp at 500 $, +1,8 pp at 2 500 $. An event that cannot reach the gap even at 100 % precision is parked before stage 4 |
| 2 | «внутри монеты а не средними» vs the stage 4 gate «≥ 2 SE above the matched base in both periods» on pooled events — an inefficiency that lives «раз в 2 месяца по 15 минут» in one coin is killed by a pooled gate (false−), and a per-coin read of 539 coins × definitions × horizons is a false+ factory | the gate states its unit: per event the reaction is measured against **the same coin's own matched moments**, pooled as a distribution of per-coin / per-episode effects (share of coins with an effect, sign test, heterogeneity), not one pooled mean; a per-coin claim needs that coin's forward episodes (stage 7); the family-wise count over coins is printed |
| 3 | В-271 ladder: «next rung only» is in the frame but the stage 7 gate calls the rung reached from the **market-wide reaction** (fast) — the rung is a month % of the trade line | rung reached = forward months of the trade line ≥ the rung (В-271 rule), at the stated deposit; the forward reaction is a health check only |
| 4 | «данные и формат данных» — covered (stage 1, 3); missing: the mark price / index price as a source (perps liquidate on the mark, not on the last trade) | add mark / index price (Binance 1-s mark stream; history availability) to the stage 1 audit |

### 2. Order and gates

| # | defect | fix |
|---|---|---|
| 5 | **missing stage between 4 and 5**: «the event exists market-wide» does not show it acts inside a breakout trade (short, just below a level, minutes after a sell burst — a selected context where flows differ) | stage 4b: the reaction of each surviving event **conditioned on the breakout context** — all engine signals of the 539 coins (filled, cap-rejected, skipped, other cells; thousands vs our ≈ 600) with the event inside [signal, signal + 15 min], against the same signals without it; only then the action on our trade (stage 5) |
| 6 | stage 1 → 4 is serial; the cheapest decisive measurement waits behind stages 1–3 (see §3) | pilot right after the liquidation part of stage 1 |
| 7 | stage 5 «size on good trades» at position = deposit is leverage (В-271 «без плечей»); upward size exists only when the deposit exceeds the position — i.e. inside the capacity track (depth) | state: size lever = cut on bad (any deposit) and up to min(deposit, depth-sized cap) on good; never > deposit |
| 8 | the stage 4 false− list («other definition, opposite direction, other horizon») is open-ended — each item is a new trial | the list of definitions per event is fixed in the protocol before the run; the count enters the Holm / family line |

### 3. Cheapest decisive test (missing, should be first after the liquidation audit)

| # | item |
|---|---|
| 9 | **Two cheap measurements, both on data already on srv, hours not weeks:** (a) **inside our trades**: for every stop (44 / 33 per line) and every trade still open at the same age (b_t-matched), the rate of catalogue events (short-liquidation cluster of the coin, stop-hunt spike, BTC ≥ 3 σ minute) in the minutes before — if stops are not preceded by forced-flow events more often than matched survivors, event-driven management of **this line** is empty; (b) **market-wide pilot**: the most canonical forced flow — liquidation clusters (CHD from 29.06.2025), one definition, one month, all 539 coins, price path 5 s – 15 min vs the same coin's matched moments. Both negative → the direction is empty for these coins; either positive → stages 2–4 get their priority. Put them as stage 1b |

### 4. Catalogue of forced participants (perpetual futures)

| # | defect | fix |
|---|---|---|
| 10 | missing / wrong rows: (a) liquidations trigger on the **mark price** (index of spot venues), so the forced flow is timed by the index, not by our tape — needs mark / index data; (b) **ADL** (auto-deleveraging: profitable counterparties closed by force) — inferred only; (c) **spot–perp basis** on the same venue (spot leads, arbitrageurs close the gap — the owner's «схлопывание арбитражей» example is literally this) — listed only as «between venues»; (d) **scheduled forced changes**: margin-bracket / leverage cuts, delistings, contract changes (announced, forced reduce); (e) the funding timestamp itself (flow before settlement) — parked with funding, say so; (f) «market makers pulling quotes» and «trapped breakout traders» are not forced — the first is an indicator, the second becomes forced only via its stops (merge into «stop clusters behind a level»); (g) open interest falling with the price = forced or voluntary closing — the identifier, its resolution (Binance history 5 min) decides whether it can time anything | rewrite the catalogue with a column «forced: yes / via stops / no» and «timed by: tape / mark / scheduled» |

### 5. Risks not named; «Where we stand» vs what was computed

| # | defect | fix |
|---|---|---|
| 11 | «No lever found among entry-time features: the gain has to come from what happens after the entry» — not what was computed: none was **proven**; skips remove somewhat more stops than random (−1,9 / −2,3 sd, round 7); far take alone +4,43 / +3,41 / +4,49 / +4,29 and no hard stop alone +4,02…+4,87 vs base 3,05–3,90 are above the base in 4 / 4 but within the MDE (1,2–1,9 / 3,0–7,5 pp) = undetermined; tight stop × far take = 2026-only candidate. «Has to come after the entry» is an inference. Also capacity: 5 000 $ = 1,2 / 1,9–2,1; 10 000 $ = −0,6…+0,6 | write it so: «none proven; undetermined: …; 2026-only candidate: …»; the capacity numbers as measured |
| 12 | risks not named: (a) storage / compute of a full ordered event stream for 539 coins × 17 months (CHFT L2 is large; srv free ≈ 46 GB, one run at a time) — the format stage needs a budget; (b) events cluster on a few volatile days → months lumpy; the study's «both periods» can be decided by 2–3 days — print the per-day share of events; (c) the tradable reaction must be net of the depth cost at the stated deposit (thin coins: the reaction exists where it cannot be traded); (d) forward data: collectors are stopped (owner 09.12) — stage 7 is blocked without a data decision; that decision belongs to the owner **now**, not after stage 1 | add to «Risks»; move the forward-data decision to the owner list with its date |
