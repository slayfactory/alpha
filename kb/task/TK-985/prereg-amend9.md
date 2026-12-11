# TK-985 amendment 9 — arm 3 widened: event-driven management inside the trade (main line) — written 10.12.2026 BEFORE any count

Owner 10.12 on the Part 3 read (verbatim, relayed by the coordinator): «широкий стоп понятно почему сработал. пересидка банальная. я верю что мне часть детерминированных правил надо заменить на ивент дривен поведенческие паттерны. ну типа в моменте менять стоп и его длину. в моменте менять объём, ведение позиции, вход выход. в моменте что то еще делать. потому что как мы уже обсудили - детерминрованныые правила обкладывают по кругу сетапы которые едва их касаются, и по сути это не является действительной стратегией».

Replaces the A3 design of PS-1341 §2 (exit / tighten only, inside P only). «Wide stop + far take» (Part 3 grid winner) is labelled sitting out the loss, not a candidate, and is not a comparator. Basis unchanged: lines K0N + e (`x_e25_cn`), K5N + e (`k5n_e25`); periods Aug–Dec 2025 / Jan–Nov 2026 (amendment 6), position = deposit, L1, first-come, fees Bybit VIP 3.

## 1. Rules (12; one threshold each, from its thesis; none tuned)

Every definition uses data ≤ t (tick store trades with aggressor side; CryptoHFTData L2 from 28.06.2025; BTCUSDT trades for the leader). Short below a level; «our way» = down. States: P = lot 1 open, lot 2 pending; F = lot 2 filled, before the break; B = after the price went 0,1 % beyond the level.

| # | lever | event (causal at t) | action | thesis (one line) | threshold |
|---|---|---|---|---|---|
| E1 | stop length | absorption: taker-sell volume toward the level over 30 s ≥ 2 × its 30-min pre-entry median while the price moved ≤ 1 bp (P, F) | stop → 1,0 % from entry | a resting buyer eats the sellers who must break the level; when they stop, the buyer lifts the price | 2×, 1 bp |
| E2 | stop length | exhaustion: taker-sell volume of the last 30 s < ⅓ of the 30 s before entry (P) | stop → 1,0 % | the approach was one burst; nobody is left to push through | ⅓ |
| E3 | stop length | stop-hunt spike: the price reaches the hard stop on a single taker-buy burst (≥ 3 × the 30-min median 5-s taker-buy volume) and the 5-s VWAP after it is back inside the stop | the stop fires only on a 5-s VWAP beyond it (hold through the spike, cap at 4 %) | a thin-book spike that takes stops is not buyers taking control | 3×, 5 s, cap 4 % |
| E4 | size (cut) | leader against: BTC 1-min return up > 1 × its 60-min 1-min σ (any state) | close half the position | the market lifts all coins; a short fights the tide | 1 σ |
| E5 | size (add) | break with fuel: state B and taker-sell volume over 30 s ≥ 2 × the 30-min median | add a third lot of half size, its own stop = the level + 0,25 % | forced / aggressive sellers keep coming after the break: the move has fuel | 2× |
| E6 | size (entry) | no fuel at the signal: taker-sell volume of the 60 s before the signal < its 30-min median | half size for the trade | a level approached without sellers is a drift, not a break | 1× median |
| E7 | management | flow flip after profit: MFE ≥ 0,5 % and the taker-buy share over 30 s ≥ 60 % | stop → entry + fees (BE) | the fuel of the move reversed while we are in profit | 0,5 %, 60 % |
| E8 | management | liquidation flow ends: long liquidations > 0 in the 60 s before t − 30 s and = 0 over the last 30 s, state F or B, in profit | exit the remainder | the forced sellers that carried the move are done | > 0 then 0 |
| E9 | entry | wall between price and level: L2 bid size between the price and the level ≥ 5 × the coin's 30-min median level size at the signal, refilled ≥ 80 % within 5 s after a hit | do not enter (skip) | a defended bid blocks the break | 5×, 80 %, 5 s |
| E10 | exit | stall: still in P at entry + 530 s | exit | 90 % of working approaches reach lot 2 within 530 s; a stalled one has failed | 530 s |
| E11 | exit | trap after break: return through the level with taker-buy volume over 30 s > the taker-sell volume of the 30 s that made the break (B) | exit | sellers of the break are trapped and will cover | ratio > 1 |
| E12 | exit | sweep: the break went ≤ 3 ticks beyond the level on a thin book (bid depth within 10 bp < 30-min median) and spent < 5 s beyond | exit | stops under the level were taken, no real sellers | 3 ticks, 5 s |

Rules tried: 12 × 1 value, stated in every table; E11–E12 are description (≤ 4 / 2 after-break stops a period, amendment 5 §0).

## 2. Comparator «price alone» (the bar every rule must clear)

TK-968: price alone ≥ every book model for «a stop is coming» at + 60 s and + 3 min. For each rule a **price-alone twin** fires the same number of times per line-period, at the moments chosen by price only (the logistic of excursion since entry + time in trade + state, fitted on the other period — 2025 ↔ 2026), and takes the same action. A rule counts only if it beats its twin.

## 3. Read (two steps, per line-period and month)

1. **Signal:** firings n; «из 100 срабатываний N перед стопом / перед минусом / перед плюсом» + base rate of the state; ΔAUC over price alone at the same moment (paired CI); hit rate vs the twin at the same firing count.
2. **Action (counterfactual on the tick path):** vessels — stops n · %, small n · %, wins n · %; Δ month % from each vessel; class changes on the trades touched (base → rule: n, Δ $); WR, R:R, months < 0, days to a new high, max DD, max stops / minuses in a row, Sharpe; ex-stop loss vs the amendment 6 budget (T 3 / 4 / 5). Paired Δ net per trade vs the base and vs the twin (paired SE).

«Real» = ≥ 2 SE above the twin AND above the base in all 4 line-periods; the vessels budget beside. Holm over 12 rules for information. Survivors only → an engine key (own amendment) and forward dates; nothing is called a setup from the counterfactual.

## 4. Counterfactual rules (approximations, labelled)

Exit / cut at the first trade after t + `latx` (4 ms) at that price, taker fee; stop moves read on the stored tick path from t to the base exit; adds fill at the first trade after t + `lat`, exit with the remainder or at their own stop; first-come slots not refilled (as A1). Tick store days ≥ 14.11.2026 are isolated (not opened). L2-based rules (E1 depth part, E9, E12) only on trades ≥ 28.06.2025 with a verified book window (TK-930 `extract.py` status ok); others marked «no book».

## 5. Code and columns BEFORE any count (critic checks this list)

- `tools/p42/tk985/ev_tape.py` (srv): per trade of the two lines, tape from the tick store (`StoreTape`, as `tools/p42/tk701_tape.py`) over [signal − 30 min, base exit + 15 min] + BTCUSDT; liquidations from CHFT. Output per trade: 1-s bars — t, last price, taker-buy qty, taker-sell qty, liquidations long / short qty; BTC 1-min returns.
- `tools/p42/tk985/ev_book.py` (srv): L2 windows via `tools/p42/tk930/extract.py` (reuse TK-968 / TK-930 windows that cover the trade); per second: bid depth within 10 bp, bid size between price and level, refill flag.
- `tools/p42/tk985/ev_rules.py`: the 12 events as pure functions of (bars, book, trade) → first firing ms and state; the twin's price model.
- `tools/p42/tk985/ev_cf.py`: the counterfactual per rule per trade → new pnl, class, exit ms.
- `tools/p42/tk985/ev_read.py`: tables of §3.
- Columns per (trade, rule): sym, ent, w, line, state at t, t_fire, px_fire, exc_since_entry, time_in_trade, base_cl, base_pnl, cf_pnl, cf_cl, cf_ext, twin_t, twin_cf_pnl, book_status.
- Tests (`tools/p42/tests/test_tk985_ev.py`): each rule on a synthetic path fires / does not fire at the defined moment; causality (shifting data after t changes nothing); counterfactual of «no firing» = the base row byte for byte.
- Order: code + tests → critic → tape / book extraction on srv (systemd-run, ≤ 3 cores, engine lock not needed — no engine) → counts.
