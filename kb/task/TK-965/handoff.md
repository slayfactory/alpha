# TK-965 executor handoff (08.12 ~04:10 UTC)

## Done
- Protocol chain: PS-1247 → PS-1250 → PS-1251 → PS-1252 → PS-1253 → PS-1254 → PS-1255 → **PS-1256** (amendment 6, `amend6.md`, critic PASS) + Deviations in `kb/task/TK-965.md` (fill-bias rule on orders ≤ $5k; fits / RL replay: last 20k rows full, older 1-in-4 by fixed hash, weight 4).
- Engine `src/pump/` at f1b2d07f3: 10 tests green on Sofia, clippy clean. Binaries on srv: `/data/tk965/alpha` (ada2d7f17, amendment 6, used by the build), `/data/tk965/alpha2` (f1b2d07f3, + replay subsample) — use alpha2 for all runs.
- FIGHT build `/data/tk965/fight` (decisions.bin, labels.bin, models.txt, build.log): 93,774 decisions; numbers in the card Status.
- Report script `tools/pump/tk965_report.py` (copied to /data/tk965; tested on synthetic data on srv): `venv/bin/python tk965_report.py fight-b --rl fight-rla fight-rlc --w0 2026-11-28T22:00 --w1 2026-12-03T08:00`.

## Running on srv (coordinator froze tk955-old, tk956-*; tell the coordinator when compute ends — it thaws them)
- `tk965-fit`: `venv/bin/python tk965_fit.py /data/tk965/fight --models $(cat fight/models.txt) --procs 7` → fight/preds.bin, preds_placebo.bin, fits.csv; ≈ 2.5 h from 04:00 UTC (7 models / 442 s).
- `tk965-rla`: RL-A with dummy preds (only to fix the start points = the first fit time, d_fit 200), `--threads 1`, out /data/tk965/fight-rla (rl_RLA.csv, trades_RLA_<seed>.csv).

## Next
1. When fits end: `alpha2 pump runs --stream /data/tk965/stream --out /data/tk965/fight-b --w0 2026-11-28T22:00 --w1 2026-12-03T08:00 --step-e8 100 --levels 1370500 --threads 6 --preds fight/preds.bin --placebo fight/preds_placebo.bin --arms B,RLC` (unit tk965-runs, MemoryMax 24G, CPUQuota 700 %); RL-C rows go to fight-b/rl_RLC.csv.
2. Report → `kb/task/TK-965/report-fight.md`; critic before any «works / does not work»; then EVAA / POWER transfer arms (PS-1252).
