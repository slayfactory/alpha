# TK-1107 · Wave 1 · 1D — the pass P-PATH and the table COUNT-AGE (O20)

What it is: one per-trade table of the price path and the tape from the stored ticks, for the **639 K0N + e first-come trades** (01.08.2025 – 10.12.2026: 615 seen + the 24 trades of the 27 read days 14.11 – 10.12), built once; the age table of O20 on top of it. Numbers are **измерено** on seen data, not pre-registered; directions, no verdict. Money = the stored engine net, % of the deposit, position = deposit, no leverage (fee: engine, VIP 3 maker 1.4 / taker 3.5 bps, delay 4 ms); this pass computes no P&L of an action.

Read first: `count_age.md` (the tables), then this file for the columns.

## Where

| what | where |
|---|---|
| per-trade arrays (639 files, 540 MB) | srv `/data/tk1107/path/out/path/<id>.npz` (`<id>` = `<sym>-<sig ms>`) |
| per-trade table, 639 rows × 104 columns | srv `/data/tk1107/path/out/path_trades.csv` = `path_trades.csv` here |
| trade list | srv `/data/tk1107/path/out/trades.csv` |
| BTCUSDT 1-min table, 01.08.2025 – 10.12.2026 | srv `/data/tk1107/path/out/btc_1m.npz` (arrays `o h l c bv sv cnt ok`, scalar `m0` = first epoch minute) |
| the age table | here: `count_age.csv` (per trade, 639 rows), `count_age.md` (tables), `count_age_long.csv` (class × age × form × month, with money) |
| code | `tools/p42/tk1107/path_pass.py` (pass), `tools/p42/tk1107/count_age.py` (tables), test `tools/p42/tests/test_tk1107_path.py` |

Rerun (srv, ≈ 90 s): `systemd-run --unit=tk1107-ppath --collect -p MemoryMax=40G -p Nice=10 /data/tk592/venv/bin/python -I /data/tk1107/path/code/tools/p42/tk1107/path_pass.py /data/tk1107/path/out --jobs 8 --ref /data/tk1107/path/code/rows.csv` (add `--reuse-btc` to keep the BTC table); then `python3 tools/p42/tk1107/count_age.py path_trades.csv <dir>`.

## The trade list

`ev_tape.load_cell` rows of the cell `x_e25_cn` (K0N + e): old windows y08 … wc from `/data/tk1036/batch1/run`, n1 + fwd from `/data/tk1036/unseen/mix`, first-come over the whole list. Checked row by row against TK-1003 `rows.csv` (`fc` = 1): **639 of 639 equal in (sym, ent), ext, pnl, class**. `level_e8` (`L8`) is the price of the broken level from `short-setup.csv`; `e8` is the engine's entry price. Classes: stop = kind stop; win = net > 0; small minus = the rest. Seen = entries to 13.11.2026 (615: stops 42 · small 239 · wins 334); the 27 read days = 24 trades (stops 4 · small 12 · wins 8), kept apart (`unseen` = 1).
Brief wording «639 + 24»: the 639 already contain the 24 (615 + 24 = 639; the plan's «639 + 24» is the same set), no other trade exists in the engine rows to 10.12.

## Conventions

- Prices are e8 integers (price × 10^8); times are epoch ms (UTC); **age = print ms − entry ms**; a print at the entry ms itself is not in the path (prints strictly after the entry fill).
- The engine's fill price is a modelled price (book depth), not a print: `e8` equals the print price at the entry ms in 0 of 633 checked trades. Position statements use `e8`; path statements use prints. A short: «our way» = price down; `mfe` = (e8 − lowest print) / e8, `mae` = (highest print − e8) / e8, `ret` = (e8 − last print) / e8, all in bps, **signed** (a negative mfe = the price never went below e8).
- `depthL` = (L8 − lowest print) / L8 in bps, positive = below L (stops stay above L, so their depth is negative).
- Isolation line moved to 11.12.2026 00:00 UTC (11.12 and later stay unopened). Windows that would pass it are cut and flagged `full24` = 0: **RIVERUSDT-1796896817153, POWERUSDT-1796908046510, IOTXUSDT-1796915226350** (entries 10.12). Every other trade has all day files of its 24 h before and after the entry (`miss_days` empty, `ok_pre24` = 1 for all 639).
- Ticks (the TK-985 reader; no zip check, no `--store-verify`): the proven store `/data/p42-tk599/tick-store` holds days from 12.12.2025 on only; the 2025 days (28.06 – 11.12.2025 and the overlap to 31.12) live in `/data/tk901/tick-store`, read through the symlink farm `/data/tk1055/r/tk904w/ticks` (the ev_tape default `/data/tk904/w/ticks` is gone from srv; a rerun with that default cannot read the 2025 trades). **Coverage of the 639 trades: 247 trades of the windows y08 … y12 (entries 01.08 – 31.12.2025) read the farm → `/data/tk901/tick-store` (627 day files) and the proven store for their days after 12.12; 392 trades (windows m01 … fwd, entries 01.01 – 10.12.2026, with the 24 trades of the 27 read days) read the proven store alone; none of the 639 is «not read»** (`miss_days` empty for all). A rerun needs `/data/tk901/tick-store` to stay on srv; the per-trade arrays here do not.
- **Pre-entry columns include the 4 ms between the signal and the fill** (`tools/p42/tk1107/path_pass.py:206–210`): `pre1h_hi/lo`, `pre4h_hi/lo`, `pre24_hi/lo`, `p0` and `n_pre24` are taken from the prints at or before `ent` (= `sig` + 4 ms), so they hold the prints of (`sig`, `ent`]. A wave-2 row that must use only what was known at the signal cuts at `sig` (prints with t ≤ `sig`, e.g. from `te_t` / the bars before `k_ent`), not at `ent`.
- Per-T columns (`_30s _60s _5m _30m`) are path statistics from the entry price for **every** trade, open or not; restrict to open positions with `alive_<T>` (life > T).

## `path/<id>.npz` (per trade)

| keys | shape | content |
|---|---|---|
| `s_last s_hi s_lo` | 86400 int64 | **1-second path, entry-aligned**: bar k holds the prints with age in (k s, (k+1) s]; `s_last[k]` = last print at age ≤ (k+1) s (an empty second carries the last price; before any print: `p0`) |
| `s_cnt s_nbuy` | 86400 int32 | prints per second and taker-buy prints per second (print rate and side split) |
| `s_bv s_sv` | 86400 float32 | taker-buy / taker-sell notional per second (price × quantity, USDT) |
| `s_ok` | 86400 bool | the day file of that second was readable; `n_s` = number of valid seconds (86400 unless cut) |
| `b60_* b300_* b1800_* b3600_*` | 1456 / 304 / 64 / 40 | **clock bars** (epoch-aligned 1 min, 5 min, 30 min, 1 h): `o h l c` (e8), `cnt nbuy bv sv`, `tr` (true range, e8), `atr` (sum of `tr` over the 14 bars ending at the bar ÷ 14, e8; NaN for the first 13), `ok`. Bars start at `b<tf>_t0` ms; index `b<tf>_k_ent` (= 15) is the bar **that holds the entry**: its close is the first closed bar after the entry; indices 0 … 14 are the 15 bars before it. Bars run to the end of the 24 h |
| `btc_o btc_h btc_l btc_c btc_ok` | 1501 | BTCUSDT 1-min bars from `btc_m0` (epoch minute) = entry minute − 60 to + 1440; index 59 = the last full minute before the entry minute, index 60 = the minute of the entry |
| `te_t te_p te_v te_b` | n | raw ticks [ent − 2 s, ent + 60 s]: ms, price e8, notional, taker-buy flag |
| `tx_t tx_p tx_v tx_b` | n | raw ticks [ext − 10 s, ext + 60 s] (exit window; ST-C3 wick, SM-18 burst) |
| `ent ext e8 L8 p0` | scalars | entry ms, exit ms, entry price, level price, last print at or before the entry |

Caution (look-ahead): the bar of the entry (`k_ent`) holds prints after the entry; **a value known at the entry uses bar `k_ent − 1`** (e.g. `b300_atr[14]`). `atr` at `k_ent` is the value at the first bar close.

```python
import numpy as np
z = np.load('/data/tk1107/path/out/path/CFXUSDT-1754039707964.npz')
p60 = z['s_last'][59]                      # last print at age <= 60 s
atr_known_at_entry = z['b300_atr'][int(z['b300_k_ent']) - 1]   # 5-min ATR(14) before the entry bar, e8
first_close_5m = z['b300_c'][int(z['b300_k_ent'])]             # first closed 5-min bar after the entry
```

## `path_trades.csv` (one row per trade)

Groups (all in the example below): identity and engine row (`pnl_pct` = engine net / 25, % of the deposit) · quality (`life_ms`, `ent_vs_L_bps` = (e8 − L8) / L8, `full24`, `ok_pre24`, `miss_days`, `p0`, `n_pre24` prints in the 24 h before, `n_24h` prints in the 24 h after) · before the entry (`pre1h/4h/24h_hi/lo`, e8, from prints at or before the entry) · raw extremes of the 24 h and 4 h after the entry (`x24_pmax/pmin/pend`, `x24_tmax_ms/tmin_ms` = age of the first extreme) · **ages**: `age_lt_L_ms` / `age_le_L_ms` = age of the first print below / at or below L (empty = never in the 24 h), `age_mfe10_ms` = age of the first print 10 bps our way, `below_L_in_life` = `age_lt_L_ms` ≤ life · life measures `depthL / mfe / mae` over the life and over the 24 h · per age T ∈ {30 s, 60 s, 5 min, 30 min}: `alive`, `belowL`, `depthL`, `mfe`, `mae`, `ret` (bps), `nprint` · first closed bar after the entry for 5 min / 30 min / 1 h: `bc<tf>_age_ms` (close − entry), `_touched` (position open at the close, ext later than the close), `_c`, `_vs_L_bps`, `_vs_e8_bps`, `_atr_bps` (ATR(14) incl. this bar / close), `_below_L_atr` ((L − close) / ATR; positive = below L), `_ok` · BTC at the entry (`btc_c_ent`, `btc_ret_1h_bps`, `btc_ok_ent`).

`count_age.csv` = identity + the age columns + per T the flags `fireL_<T>` (alive and not below L by T), `fireTw0_<T>` (twin: alive and above the entry at T), `fireTw10_<T>` (twin: alive and never 10 bps our way by T) + the bar-close columns. `count_age_long.csv` = counts and Σ `pnl_pct` of the three forms by class, age and month.

### One example row (`CFXUSDT-1754039707964`, a stop, 01.08.2025)

| column | value |
|---|---|
| *identity, engine row* | |
| `id` | CFXUSDT-1754039707964 |
| `sym` | CFXUSDT |
| `w` | y08 |
| `day` | 2025-08-01 |
| `mo` | 2025-08 |
| `sig` | 1754039707964 |
| `ent` | 1754039707968 |
| `ext` | 1754040432731 |
| `kind` | stop |
| `cl` | stop |
| `pnl_pct` | -1.2963 |
| `e8` | 20648935 |
| `L8` | 20600000 |
| `lvl` | 7 |
| `unseen` | 0 |
| *quality* | |
| `life_ms` | 724763 |
| `ent_vs_L_bps` | 23.7549 |
| `full24` | 1 |
| `ok_pre24` | 1 |
| `miss_days` | (empty) |
| `p0` | 20651000 |
| `n_pre24` | 567484 |
| `lastday_ok` | 1 |
| `n_24h` | 468521 |
| *before the entry* | |
| `pre1h_hi` | 21246000 |
| `pre1h_lo` | 20651000 |
| `pre4h_hi` | 21530000 |
| `pre4h_lo` | 20600000 |
| `pre24_hi` | 22317000 |
| `pre24_lo` | 20380000 |
| *raw extremes after the entry* | |
| `x24_pmax` | 21466000 |
| `x24_tmax_ms` | 24880035 |
| `x24_pmin` | 18672000 |
| `x24_tmin_ms` | 67282285 |
| `x24_pend` | 18868000 |
| `x4_pmax` | 21394000 |
| `x4_tmax_ms` | 974011 |
| `x4_pmin` | 20600000 |
| `x4_tmin_ms` | 11072074 |
| *ages and life measures* | |
| `age_lt_L_ms` | 16162456 |
| `age_le_L_ms` | 11072074 |
| `age_mfe10_ms` | 11072064 |
| `below_L_in_life` | 0 |
| `depthL_life_bps` | -16.0194 |
| `mfe_life_bps` | 7.7171 |
| `mae_life_bps` | 251.8604 |
| `depthL_24h_bps` | 935.9223 |
| `mfe_24h_bps` | 957.4029 |
| `mae_24h_bps` | 395.6935 |
| *at 60 s (the same six columns exist for 30s / 5m / 30m)* | |
| `alive_60s` | 1 |
| `belowL_60s` | 0 |
| `depthL_60s_bps` | -16.0194 |
| `mfe_60s_bps` | 7.7171 |
| `mae_60s_bps` | 58.6301 |
| `ret_60s_bps` | -55.2401 |
| `nprint_60s` | 655 |
| *first closed 30-min bar after the entry (the same for 5m / 1h)* | |
| `bc30m_age_ms` | 892032 |
| `bc30m_touched` | 0 |
| `bc30m_c` | 21363000 |
| `bc30m_vs_L_bps` | 370.3883 |
| `bc30m_vs_e8_bps` | 345.812 |
| `bc30m_atr_bps` | 218.0673 |
| `bc30m_below_L_atr` | -1.6378 |
| `bc30m_ok` | 1 |
| *BTC at the entry* | |
| `btc_c_ent` | 11493840000000 |
| `btc_ret_1h_bps` | 39.3842 |
| `btc_ok_ent` | 1 |

## Which wave-2 row reads what

| row | reads |
|---|---|
| ST-A5, W-15 (tape form), W-14, W-18, SM-18 | `s_cnt s_nbuy s_bv s_sv s_last s_hi s_lo` (tape per second), `b60_*` (1-min impulses, climax candles: `tr`, `atr`, `bv + sv`), `te_* tx_*` (ms ticks: SM-18 burst in the 200 ms after the return trigger = prints of `tx_*` after `ext`) |
| ST-C2 | `btc_*` (1-min path, entry minute − 60 … + 1440), `btc_c_ent`, `btc_ret_1h_bps`; the TK-1045 fire list is external |
| ST-C3 (price part) | `tx_*` (prints after the stop exit: does price come back through the stop level `e8 × 1.025` within 3 / 10 / 30 s), `s_hi s_lo` |
| ST-C6 | `pre24_lo` (context: the entry vs the 24-h low), `s_last[:600]` (1-s closes in 10 min), `b300_atr[14]` / `b60_atr[14]` for NATR (ATR / price, known at the entry) |
| SM-19 | the 15 pre-entry bars of `b1800_*` (7.5 h) and `b3600_*` (15 h), `b300_*` (1.25 h), `pre24_hi/lo`; a longer base needs a longer pre-read |
| W-07, W-11 | `s_last`, `b300_c b1800_c b3600_c` since `k_ent` (bar-close trail), `mfe_*` |
| COUNT-AGE (SM-01, ST-C1, ST-A3, timers) | `count_age.csv`, `count_age.md` |

Not in this pass: the order book (P-BOOK), the mark price (P-MARK), liquidations, funding, a pre-entry 1-s path (pre-entry is bars only: 1 min / 5 min / 30 min / 1 h × 15 and the hi / lo of 1 h / 4 h / 24 h).

## Checks made (one-off, outside the branch)

- trade list = TK-1003 `rows.csv`: 639 of 639 · stops: 42 of 42 seen stops (and 44 of the 44 stored in the p1 rows) reached +250 bps against the entry in life, i.e. the engine's 2.5 % stop was hit by a print in the tick path · a print exists at exactly the engine exit ms for 633 of 633 trades with stored orders (the ms alignment of the ticks and the engine rows holds) · touched at the first 5 min / 30 min / 1 h close: 227 · 79 · 43 to the ms, 222 · 79 · 43 with a 1 s margin (the plan's counts; five 5-min trades exit 27 – 640 ms after the close).
- the facts of O20 (critic's count) reproduced by the table: the 42 stops never print below L or at L in life (0 of 42), 32 of 42 never go 10 bps our way, the depth below L in life, counts by bins (bps below L: never below L · 0 – 10 · 10 – 30 · 30 – 100 · ≥ 100; `count_age.md` §1): stops (42) 42 · 0 · 0 · 0 · 0; small minuses (239) 25 · 88 · 81 · 44 · 1; wins (334) 2 · 7 · 25 · 141 · 159 — 159 of 334 wins reach ≥ 100 bps below L and 126 of 239 small minuses reach ≥ 10 bps (the critic's «92 bps» and «10 bps» sit on these bins).
