# TK-1003 — coin pools, filter at the entry: rules written BEFORE any per-coin, per-kind or pool number was read (11.12.2026)

Owner 11.12.2026 (verbatim): «вот эта новая механика она по твоему давала прибыль но не везде. очевидно что эта механика скорее работает как пост стратегический фильтр. я думаю что нам надо попробовать фильтрацию на входе на самом. если мы попробуем выяснить почему же хуйня происходит н каждой монете в 2025 году, мы сможем еще до всех больших торгов срезать часть монет или статы. мне кажется что нельзя торговать весь рынок. мне кажется должны быть пулы».
Thesis under test: the losses (stops, small minuses) sit on a definable part of the coins; a pool chosen from information known BEFORE the trade cuts them more than it cuts wins.

## Row of VESSELS § 2 (В-272, В-276)

| field | content |
|---|---|
| vessel | stops (n, L) and small minuses (n, S) by choosing which coins to trade; the price is wins n × W (a skip removes wins too) and the capital idle on skipped trades |
| reason | the loss lines are not spread evenly over coins; a coin kind that is known before the entry (liquidity, volatility, age, funding, beta, the coin's own earlier record) carries them → the payer is the coin we should not have shorted |
| size of the move | Δ pp a month at position = deposit: − Σ % of the removed stops and small minuses − Σ % of the removed wins |
| ceiling (counted before any pool was read, `kb/task/TK-1003/data/ceiling.txt`) | every stop removed and nothing else: K0N +5,89 / +3,72 pp a month (2025 / 2026), K5N +4,88 / +2,26. Hindsight coin pool (drop every coin whose net over the whole window is negative; known only afterwards): K0N +4,40 / +3,81. Rolling rules on the coin's own past: **46 stops lie on 45 coins; only one coin (USELESSUSDT) has two** → R1 «a stop of the coin in 92 days» touches 34 of 639 trades with 0 stops among them (ceiling +0,00 pp a month), R2 «… in 365 days» 54 trades, 0 stops (+0,00), R3 «negative own record» 50 trades, 2 stops (+0,16 K0N, +0,08 K5N) — all three below the 0,2 pp bar of § 2: run for the record, descriptive, they are not a lever on these data. The kind cells (2a) have no ceiling before they are chosen; it is printed at the choice |
| opposite direction | trade ONLY the excluded pool (the complement), counted in the same pass for every pool |
| data | stored engine rows (`x_e25_cn` to 10.12.2026, `k5n_e25` to 08.12.2026, `/data/tk1000/p/run`, `/data/tk999/p/run`) + the coin's own 1-minute bars before the entry (`/data/bars/m42`, the TK-1000 window cache): they see the coin kind and the coin's earlier trades; no engine run, no download |

What was seen before this text: the base totals and the 17 months (TK-1001), the H-371 lead (coins that moved ≥ 35 % in 24 h — a third of the trades, found on these data), the counts above (stops per coin, ceilings). NOT seen: any per-coin table, any per-kind table, any pool result, any 2025 / 2026 split by feature.

## Data, periods, units

Cells: K0N + e (`x_e25_cn`) and K5N + e (`k5n_e25`). ALL stored rows of a cell (650 / 552, entry days 01.08.2025–10.12.2026 / 08.12.2026); the one-position set («first-come», ev_tape) is the base: 639 / 545 trades. % of the deposit = P&L / 25 (position = deposit). Month attribution by entry day UTC. Periods: **2025** (01.08–31.12), **2026** (01.01–10.12; K5N to 08.12), and apart **14.11–10.12.2026** (27 days; the rules of 2a are fixed without it; K5N 14.11–08.12). pp a month = Σ % ÷ (days ÷ 30,4375). Three lines everywhere: stops n · Σ, small minuses n · Σ (a non-stop exit with P&L ≤ 0), wins n · Σ.

## Features of a trade (all from data strictly before the entry; `tools/p42/tk1003/feat.py`, `rules.py`)

`liq30` median daily quote volume of the 30 UTC days before the entry day; `vol30` median daily (high − low) ÷ open of the same days, %; `age` days since the coin's first day in the minute store (the store starts 12.12.2024: a coin there on that day has a lower bound only); `pre24` move in the 24 h before the entry, %; `rng24` 24 h range ÷ low, % (H-371: ≥ 35,1 % was the cut found on these data); `fund_bps` the last funding rate on the coin at or before the entry minute, bps; `beta30` slope of the coin's hourly returns on BTC's over the 30 days before the entry day; history of the coin from the SAME cell's earlier rows (shadow results of every earlier row, whether or not a pool would have taken it; a row counts only after its exit): `pn90` earlier rows of the coin entered in the last 90 days («earlier setups»), `ps183` earlier stop rows exited in the last 183 days, `pnet183` Σ % of the earlier rows exited in the last 183 days (`none` = no earlier row). Sector: not in the store — not read, listed as untested. The history starts 01.08.2025 (no earlier rows exist): the first months have no memory.

Kinds (bins): quartile features (`liq30`, `vol30`, `pre24`, `rng24`, `beta30`) → Q1…Q4 with the edges = the 25 / 50 / 75 % points of the K0N 2025 trades (first-come), fixed once and used for both years and both cells; `age` <90 / 90–179 / 180–364 / ≥365; `fund_bps` <0 / 0…1 / >1; `pn90` 0 / 1 / 2+; `ps183` 0 / 1+; `pnet183` none / negative / non-negative. 10 features, 36 bins (a bin with no value is `n/a`, never cut).

## Step 1 (description only, no verdict)

Per coin: trades, stops n · Σ, small n · Σ, wins n · Σ, net, by year. Concentration of the stops: how many coins carry the 16 stops of Aug–Oct 2025 and all 46 (top 10 / 20 coins' share), against 5 000 shuffles of the stop label over the same trades (coins with 2+ stops expected under chance). Per kind: three lines + net + per trade + stop share, 2025 and 2026 side by side. Looks counted: 36 bins × 2 years.

## Step 2 (pools; walk-forward; the five pools are fixed here)

Mechanics: a pool is a rule `exclude(row)` on a row's features and history; the kept rows go through the first-come one-position rule again (a skipped row frees the slot for a later row); the base is the same cell without a pool.

- **2a, kinds fixed on 2025 by a mechanical rule** (cells = the 36 bins; a cell qualifies with ≥ 20 K0N 2025 trades and Σ % < 0 in 2025): **A1** = the one qualifying cell with the lowest 2025 Σ %; **A2** = for every feature its lowest-Σ qualifying cell, all together (union). No qualifying cell → «no kind qualifies» is the result of 2a. Edges and cells from K0N 2025 only; read on 2026 and on 14.11–10.12 apart; 2025 is in-sample by construction and is shown, not counted as a check.
- **2b, rolling pools from the coin's own past:** **R1** exclude when the coin has ≥ 1 earlier stop exited in the last 92 days; **R2** the same with 365 days; **R3** exclude when the coin has ≥ 2 earlier rows exited in the last 183 days and their Σ % < 0. Every period is out of sample (the rule uses only the past of the coin); the choice of 92 / 365 / 183 days and 1 / 2 rows is made here, not tuned.

Reported per pool and cell and period (2025, 2026, 14.11–10.12): trades kept (n, % of base), stops n · Σ, small n · Σ, wins n · Σ, net, pp a month and **Δ pp a month against the base**; rows cut %, stops cut % (enrichment = stops cut % ÷ rows cut %), Σ % of the removed non-stop trades; the key metrics over the whole window for the pool and the base: перехай (the longest run of days without a new high of the cumulative Σ %, entry day), worst month, months ≥ 3 %, stops a month, win rate; the same lines for the complement (the opposite direction). Random-cut null: 2 000 draws (seed 10031), each drops a uniform random subset of the cell's rows of the same size as the pool's excluded set, re-applies first-come; p = the share of draws with Δ ≥ the pool's Δ, per period.

## Verdict rule (fixed now)

- **works** — Δ pp a month > 0 on K0N 2025, K0N 2026, K5N 2025 and K5N 2026 (for A1 / A2 the 2025 sign is by construction: the check is the 2026 sign on both cells and the random-cut p ≤ 0,10 on K0N 2026) AND the random-cut p ≤ 0,10 on K0N 2026 (K0N 2025 too for R1–R3) AND stops cut % > rows cut % on K0N in both years.
- **a plus not separable from a random cut** — the signs hold, the random-cut p > 0,10.
- **does not work** — any sign fails; it comes with the list of what was not checked and the complement's number.
- 14.11–10.12 is reported apart (27 days, 24 K0N trades): it is not in the vote. The pool is read against trading everything, not against another pool. Every «works» is attacked as a false positive (2026 only? by construction? best of how many? few trades?), every «does not work» as a false negative (untested variants, opposite direction, Σ $ only, one-line story).
- Trial count: step 1 = 72 bin-years; 2a selects from 36 cells; 5 pools are read; nothing else is run. Anything else I look at goes into the finding as «after the fact».
