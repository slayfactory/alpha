TK-962 prereg — forward shadow line «K5N + entry zone e 0,25» beside the paper bot; written 08.12.2026 BEFORE the first shadow trade is computed. Frozen; nothing here changes after the first pass.

Lines (one engine run, the bot's binary and graph, `--ftab @hot`, the bot's tick-store args, window T0 05.11.2026, tree = the bot's closed UTC days; the bot p42-fwdbot is only read):
- bot = K5N e 0,30: base `tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5` + `fa=h3n fo=hi fv=0.5 fu=1` (= the bot's variant f190c). GATE: its closed trades must equal the bot's own run/f190c trades exactly (coin, signal ms, exit, kind, net) in every pass; a mismatch fails the unit.
- shadow = the same string with `e=0.25` (K5N + e 0,25; TK-961: centre of the stop plateau e 0,22–0,28).
- «K5N + e 0,25 + night skip» is the same variant: K5N = `fa=h3n` = overheated skip OR the night skip 00–04 GMT+4 (src/breakout/ftab.rs). One shadow line, no duplicate.

Counted: signal ≥ 25.11.2026 00:00 UTC (the bot's forward start); closed trades only (kind ≠ forced, exit before the cut = today 00:00 UTC); P&L = engine net × 5 (500 $ margin, lev 5, p = 3, simple); months by exit time (UTC). Every pass recomputes the whole window (later archive zips replace collector days, as in the bot).

Report (`shadow962.py status`, per month and total, bot vs shadow, owner key metrics 08.12): перехай = longest days without a new P&L high (line starts at 0 at 25.11, open stretch counts to the cut), win rate (net > 0), Sharpe (daily P&L by exit day, √365), max stops in a row, max minuses in a row (stop or small, in exit order), minuses n, stops n · $, small minuses n · $, R:R (mean win / |mean minus|), Σ $.

Expected from history (TK-961, K5N + e 0,25 vs K5N; stated now, scored later): stops −18…−32 %, small minuses +3…+9 %, max d unchanged; a Sharpe gain is NOT established on 2025. Forward 25.11 → 06.12 (descriptive): K5N 12 → 10 trades, stops 2 → 1.
Read: descriptive; with ~10–20 trades per line a month the forward line decides nothing alone; it is scored on stops n · $ and small minuses n · $ vs the bot, never on Σ $ or Sharpe alone.
