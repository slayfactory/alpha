# TK-1107 · Wave 2 · 2A — the stop readers on P-PATH (ST-C1 · ST-A5 · ST-C2 · ST-C3 price part · ST-C6) and the O20 age twin

Label for everything here: **seen data, not pre-registered, a direction** (the critic's record on the plan is not final). Counts are «измерено», money is «модель» (prints, the lot model of `tools/p42/tk1107/w2a_lib.py`). Money = % of the deposit (500 $, position = deposit,
no leverage), engine fee VIP 3 (maker 1.4 / taker 3.5 bps a leg, 10 % rebate as in the engine), delay 4 ms, window 01.08.2025 – 10.12.2026: 639 trades = 615 seen (16 buckets) + 24 trades of the 27 read days (the 17th bucket, seen, used up, no setting chosen on them).
«Σ ÷ 16» = the Σ of the 16 seen buckets ÷ 16 (the plan's unit); no mean, median or per-trade figure is quoted.

## Read first

| file | what |
|---|---|
| `st-c1.md` | cover at the first closed 5 / 30 / 60-min bar unless the close is ≥ d ATR(14) below L: reach, 6 values of d, twins (top-n by the close above the fill in bps and in ATR, fixed X bps), hindsight bound with the plain number, bound only on trades already ≥ X bps against, opposite (close deep below L), months, cross-check with 1A and the «same 29 trades» fact |
| `st-a5.md` | tape absorption (E1) and the sell tape dies (E2) narrowed in the coin's units; cover and tightened-stop actions; price-alone twins in both directions; age of the firing; the opposite (hold while the tape lives, counts at the exits); months |
| `st-c2.md` | BTC bounce off its low (TK-1045 fire list reproduced) with cover and three tightened stops; the coin's own bounce twin; BTC at the entry; opposite (BTC still printing lows); months |
| `st-c3.md` | price part of the wick: return through the stop level within 3 / 10 / 30 s on the 46 stop exits, the delay-exit twin, the stops a wick rule would have kept, every stop named, months |
| `st-c6.md` | the situational stop on the 639: context table, 45 speed settings, 8 «no touch of L» settings, plain-price twins, the fired trades by name, opposite (quiet), months |
| `o20-twin.md` | the critic's note: the age rule «not below L by T» against its price-alone twins on the trades where they differ (13 seen + 1 of the 27 days at 60 s), named |
| `base-tails.md` | the base's MAE / MFE of life at the stop-lever distances by class (`В-293`: the tails first) |
| `fires_by_month.csv` | every setting × bucket: changed, stops, small, wins, Σ Δ pp (3 069 rows) |
| `card-lines.md` | the lines for the TK-1107 card (not edited here) |

## Code and rerun

`tools/p42/tk1107/w2a_lib.py` (money model, aggregation) · `w2a_rules.py` (the rules as pure functions of one trade's stored path) · `w2a_read.py` (one reader process over `path_trades.csv` + `path/<id>.npz`, the second lot from `short-lots.csv`) · `w2a_report.py` (the md tables) ·
test `tools/p42/tests/test_tk1107_w2a.py` (10 tests, synthetic paths).

```
srv (reader, 6.6 – 13 s, jobs 4, no engine, no tick re-decode):
  systemd-run --unit=tk1107-2a --collect --wait --pipe -p MemoryMax=20G -p Nice=10 /data/tk592/venv/bin/python -I /data/tk1107/2a/code/tools/p42/tk1107/w2a_read.py /data/tk1107/path/out /data/tk1107/2a/out --jobs 4
  layout: /data/tk1107/2a/code/tools/p42/tk1107/w2a_*.py + /data/tk1107/2a/code/tools/p42/tk985/ev_tape.py (byte-equal copy of the repo file); out: /data/tk1107/2a/out/w2a_recs.json (3 MB) + w2a_run.json
local (tables, seconds): python -I tools/p42/tk1107/w2a_report.py <w2a_recs.json> kb/task/TK-1107/data/wave1-1d/path_trades.csv kb/task/TK-1107/data/wave2-2a
```

## Money model («модель») and what it does not contain

One lot = 0.5 of the deposit (12.5 engine units per 1 %), the second lot (`short-lots.csv`: fill ms and price, 639 of 639 joined) counts only if filled by the moment of the act, else it is never opened. An act = a taker buy at the last print of the 1-s bin that holds the decision + 4 ms
(bar-close covers: the open of the next bar); a tightened stop is hit when a 1-s high reaches it, fill at max(S × 1.0001, bin low). Δ (absolute) = the money of the act rebuilt from the lots (3.15 bp entry + 3.15 bp exit) − the engine's stored net; «diff-model» = the Wave-1A differential form
(cover return − return at the engine exit print per filled lot). Not in it: spread, depth and impact of the cover (the base is line E; 1B counts the true book fill of the return exits as worse: rt −0.69 pp a month ÷ 16 at 500 $), funding, the base's ladder / return line after a hold
(a «hold» row is counts only), the engine's slot refill.

## Checks made («измерено»)

- touched at the first bar close: 227 · 79 · 43 (to the ms), classes 36·78·113 · 18·25·36 · 10·16·17 = the 1A and 1D counts; no bar with a data flag, no fallback price.
- TK-1045 BTC fire list on the 615: 6 cells equal (174·33·57·84, 115·22·37·56, 57·11·18·28, 27·4·9·14, 24·4·6·14, 13·1·2·10) and the coin twin Y 30 / 60 / 100 equal (146·38·46·62, 100·38·28·34, 69·37·12·20).
- the O20 flags recomputed from the 1-s arrays equal `count_age.csv` on all 639 trades × 4 ages × 3 forms (0 differences).
- 1A cross-check, 30-min bar, close above L by > 100 bps: 29 fires, the top 29 by the close above the fill = the same 29 trades; diff-model Σ ÷ 16 −0.35 = 1A's −0.35.
- the cover form at the TK-1045 cell (D 0 · X 10): −1.55 here (prints) against M8 B1 −1.68 measured on the engine rows.
- the model's exit rebuild against the engine's stored net (all 639, |difference| ≤ 0.05 pp): stops 43 of 46, small minuses 218 of 251, wins 194 of 342 (≤ 0.15 pp: 295; the wins' take ladder is not in the model: it errs on wins).
- pre-entry columns cut at `sig`: the 1-min bars 0 – 14 and the BTC bars 0 – 59 end at the start of the entry minute and `sig` and the fill are in the same minute on 639 of 639 trades (no print after `sig`); `pre24_lo` is set by a print inside the 4 ms (sig, fill] on 5 trades
  (contexts 0.13 – 0.70 % above the low, far under the lowest threshold 5 %): no setting changes by the cut. The 4-ms caveat of the 1D README is therefore closed for every column read here.
- trade list = the 1D `trades.csv` (639); the exit print found for 639 of 639.

## Trial counter (settings of the thesis; twins are controls)

ST-C1 18 (3 bars × 6 d) · ST-A5 122 (72 absorption + 50 sell-tape-dies) · ST-C2 48 · ST-C3 3 · ST-C6 53 (45 speed + 8 «no touch»; the old look of 30.11 tried 90 more) = **244 rule settings**; controls: C1 15 fixed-X rows + n-matched twins, A5 42 (28 adverse + 14 favourable), C2 24, C6 12.
The best cell of a family is a direction found after the look and cuts none of its neighbours.

## Wall

Reader 13.0 s (second run with the favourable twins; first run 6.6 s), jobs 4, CPU 25 s; tables 3 s on the PC; against the base 88 s for the whole path pass. No engine: the engine idle share does not apply.
