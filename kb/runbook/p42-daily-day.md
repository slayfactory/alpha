---
id: p42-daily-day
type: runbook
status: running
title: "srv: p42-daily-day.timer appends yesterday's Binance archive day (tick store + 1m bars of the window cache), no collectors (TK-1047)"
date: 2026-12-13
links: [srv, TK-1047, TK-1046, TK-1000, TK-899, В-258]
supersedes: []
---
Owner 13.12: «Зачем запускать коллектор? За вчера можно подгрузить». Code: `tools/p42/tk1047/` (`daily_day.py`, `fwd_pack.py` copy from `tools/p42/tk899/`, units `p42-daily-day.{service,timer}`, `deploy.sh`); on srv `/data/p42-daily/code/`, units in `/etc/systemd/system/`.

- **What a run does** (per missing day up to yesterday UTC): publish probe on data.binance.vision, full listing, completeness gate (c539 aggTrades ≥ 99 % of yesterday's store contracts, each with its 1m klines) → download (shared dir `/data/p42-tk616/fwd/dl`) → under `/data/p42-engine.lock`: `fwd_pack.py --go --from D --min-free-gb 5` (`.tk` into `/data/p42-tk599/tick-store`, zip → 0-B stub), links of D into `/data/p42-daily/win/tree`, `breakout convert` of the whole window → `.b42` per contract, bar check, atomic swap of `/data/p42-daily/win/cache`, `win/LAST_DAY`.
- **Binance publish lag (measured 13.12):** aggTrades ≈ 07–09 UTC next day, 1m klines ≈ 09–11 UTC; the timer fires at 08, 09, 10, 11, 12, 13, 15, 18 (:20 UTC); a run with nothing to do exits without network.
- **Log:** `/data/p42-daily/days.csv` (date, contracts, rows, status, bar_contracts, bar_rows, free_gb, run_utc; one line per attempt, `OK` is the only done state), `run.log`, `pack.log`, `convert.log`. Status `NOTYET` / `BUSY` end quietly and are retried by the timer; `FAIL …` turns the unit red.
- **Engine input of the new window:** `P42_FW=/data/p42-daily/win` (cache `win/cache`, trades tree `win/tree/aggtrades`, symbols `win/universe/symbols-crypto.txt`, T0 2026-11-05, grid 80 days → last day 2027-01-23). The TK-1000 window `/data/tk1000/w` stays as it was (to 10.12).
- **Manual day / dry check:** `python3 /data/p42-daily/code/daily_day.py [--day D] [--dry]` (under `systemd-run --unit=…`); stop the timer: `systemctl disable --now p42-daily-day.timer`.
