# TK-1125 / H-507: the rule on Bybit's tape - blind stage (PS-1513); no $, no R

## State: STOPPED, `public.bybit.com` answers 403 to srv (23.12, 05:42 UTC). No counts yet.
- Two passes of November, both refused after about 125 of 551 contracts: at 7 streams, then (after a pause) at 4. After the first stop a single request was 200 again; a missing file is 404, so 403 is a refusal. `api.bybit.com` (candles) answers 200. Nothing was tried from another machine.
- A likely cause (guess): a limit on the count of requests in a time window, not on the streams.
- Next, the coordinator's decision: wait for the block to lift and go slowly. Needed first (not written): a minimum gap between file requests and a cache of fetched files, so that a restart asks for nothing twice (the pass writes its results only at the end; the 139 MB in `/dev/shm/tk1125-bybit/store` are partial).
- Then: `bash /data/tk1125/bybit/bybit_run.sh nov 2026-11:2026-11-01:2026-11-30 nov` under `systemd-run --unit=tk1125-bybit-nov`; rest: the same with `rest 2026-10:2026-10-01:2026-10-31,2026-12:2026-12-01:2026-12-18 nov,rest`.
- Branch `t3/tk1125-bybit-tape-blind`: code `src/wickentry/bybit/`, scripts `tools/p42/tk1125/bybit_{run.sh,gate.py}`; `bybit price` (PS-1513 «Price») written and tested on made-up prints, not run on any stored lot.
- srv: `/data/tk1125/bybit/` (binary md5 eb15ddbb = code of 4aee15705, universe `u/`).

## Measured so far
- Reader gate, three coin-days against an independent script: PIPPINUSDT 12.11 (4 321 prints), SHIB1000USDT 05.11 (25 952), ETHUSDT 20.11 (1 606 547): prints, first, last, high, low, size EQUAL.
- One print: a Bybit row is the fill of one resting order; consecutive rows of one ms, side and price are joined, as Binance's aggTrades are.
- Contracts: 550 (4aee15705: 551) of the critic's 553; dropped from his table: LYNUSDT (В-356), ONUSDT (Bybit's is the ON Semiconductor stock, 67 $; Binance's is a coin). Price ratio of 453 pairs trading now: one off by more than 5 % (INITUSDT, 0.192 / 0.167).
