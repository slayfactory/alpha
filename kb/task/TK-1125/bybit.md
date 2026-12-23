# TK-1125 / H-507: the rule on Bybit's own prints - blind stage (PS-1513, amended by PS-1516); no $, no R

## State (23.12): November done; October and 1 - 18 December NOT run; the word is not read
- **Own lots a grid that would decide the word: 0** (kind `own`, fine step, 1 M$ and more, no holed minute). `own` fine step: 2.0 lots a grid, all under 1 M$. The bar to read the word is 100.
- Bybit's blows of November are mostly Binance's: `own` 25 of 622 (4 %), `near` 97, `both` 497, no Binance tape 3.
- November's fetch took 66 min (the brief: go on to October and December only under 60). The tape itself about 10 min; the one-minute candles 56 min at under 3 requests a second.
- Prints: the vendor's recording only (`bybit/<day>/<HH>/<SYM>_trades.parquet`). `public.bybit.com` is not asked by any code (403 to srv on 23.12).

## Gate (PS-1516 point 4; the three held public days, RPI rows left in)
| coin-day | rows public / vendor | blows 5 % public / vendor | extremes equal | difference |
|---|---|---|---|---|
| AKEUSDT 13.11 | 3 947 087 / 3 945 465 | 22 / 22 | 22 | 1 622 rows only in the public file (recording holes; 844 in blow hour 06) |
| ESPORTSUSDT 01.11 | 2 705 298 / 2 705 298 | 17 / 17 | 17 | the same fills, another order inside a ms (one joined print more) |
| RLCUSDT 06.10 | 2 555 624 / 2 555 505 | 4 / 4 | 4 | 119 rows only in the public file (recording holes) |
- First, last, high, low equal on all three days; no trade time differs by a ms. Calm hours equal. Blow hours equal to the order inside a ms except AKE hour 06.
- RPI share of the size 25 / 0 / 33 %; the blows without the RPI rows are the same count. AKE: the critic counted 25 blows, the engine's rule (one a minute and side) gives 22.

## November, counts
- Contracts 548 (crypto, listed on both, LYNUSDT out). Missing at the vendor: FUNUSDT, PUMPUSDT, ZKJUSDT. Without candles: 0.
- Hours held 60 141 (59 826 of November); files asked 65 443, missing 511; 8.57 GB; days written 1 153 (394 MB); peak memory 2.3 GB; rows given twice 0.
- Hour sum (decides nothing): size differs from the hourly candle in 314 of 59 826 hours (0.52 %), under 99 % in 194; hours without a candle 297.

| minutes of November | held | holed |
|---|---|---|
| named by the one-minute candles (5 % span) | 11 071 (10 445 without a blow on the tape) | 48 (0.43 %; bar 5 %) |
| other | 2 652 962 | 2 113 (0.07 %) |
| the `own` blows of the fine step | 10 | 0 |

| blows of 5 % on the tape | count |
|---|---|
| all (104 contracts) | 622 |
| long / short | 350 / 272 |
| fine step / other | 170 / 452 |
| under 1 M$ the day before | 147 |
| `own` / `near` / `both` / no Binance tape | 25 / 97 / 497 / 3 |
| touch a holed minute | 8 |

- Clock: common 5 % blows 497, within 30 ms 246, Bybit first by 30 ms or more 25, Binance first 226; median 9 ms; 21 days corrected, median 2 ms.

| a grid (four grids / 4) | `both` | `near` | `own` | all |
|---|---|---|---|---|
| lots | 206 | 32.75 | 4 | 244.75 (+2 with no Binance tape) |
| orders without a fill | 229.75 | 57.25 | 13 | |
| lots that touch a holed minute | 2 | 1 | 0 | |
| orders without a fill that touch one | 1.75 | 1 | 0 | |

- Orders a grid: 620 engine rows, not sent 75.25, sent 544.75, filled 244.75. Exits: MACD 106.75, stop 131.75, other 6.25.
- Not computed: 2.8 SE of the sum in $ (no deciding lot, and no money is read at this stage).
- By contract and by day: srv `/data/tk1125/bybit/run-nov/tables/blows-by-{contract,day}.tsv`; all lot keys: `summary.tsv`, `lots-by-grid.tsv`; minutes: `nov/minutes.tsv`; holes by month: `nov/holes.tsv`.

## The candle API
- `api.bybit.com` answered 10006 «Too many visits» and stopped two passes (at under 5, then at about 1 request a second; another executor was asking from the same server). Now: under 3 a second, a 10006 is waited out a minute, at most twice a request, then the pass stops; 6 waits in the November pass.
- The one-minute candles are asked before the vendor's files, so a refusal costs no file.

## Commands to repeat
```
BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/bybit/alpha-wickentry
scp tools/p42/tk1125/bybit_run.sh srv:/data/tk1125/bybit/
# on srv, under: systemd-run --unit=tk1125-bybit-<x> -p MemoryMax=16G -p CPUQuota=300% bash /data/tk1125/bybit/bybit_run.sh ...
bybit_run.sh estimate nov 2026-11:2026-11-01:2026-11-30
bybit_run.sh fetch    nov 2026-11:2026-11-01:2026-11-30
bybit_run.sh engine   nov 2026-11:2026-11-01:2026-11-30          # takes the engine lock
# the rest of the days, not run:
bybit_run.sh fetch  rest 2026-10:2026-10-01:2026-10-31,2026-12:2026-12-01:2026-12-18
bybit_run.sh engine all  2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18 nov,rest
# gate, per coin-day, env from /root/.chft.env:
alpha-wickentry bybit gate --sym AKEUSDT --day 2026-11-13 --public /data/bybit-tape/raw/AKEUSDT/AKEUSDT2026-11-13.csv.gz --out <dir>
```
- Code: `src/wickentry/bybit/` (vendor, candles, hours, coin, fetch, gate, blind). `bybit price` (PS-1513 «Price») is written and tested on made-up prints, not run on any stored lot.
- The decoded tape of November: srv `/dev/shm/tk1125-bybit/store` (lost on reboot).
