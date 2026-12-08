# TK-965 executor handoff (08.12 ~04:10 UTC)

## Done
- Protocol chain: PS-1247 → PS-1250 → PS-1251 → PS-1252 → PS-1253 → PS-1254 → PS-1255 → **PS-1256** (amendment 6, `amend6.md`, critic PASS) + Deviations in `kb/task/TK-965.md` (fill-bias rule on orders ≤ $5k; fits / RL replay: last 20k rows full, older 1-in-4 by fixed hash, weight 4).
- Engine `src/pump/` at f1b2d07f3: 10 tests green on Sofia, clippy clean. Binaries on srv: `/data/tk965/alpha` (ada2d7f17, amendment 6, used by the build), `/data/tk965/alpha2` (f1b2d07f3, + replay subsample) — use alpha2 for all runs.
- FIGHT build `/data/tk965/fight` (decisions.bin, labels.bin, models.txt, build.log): 93,774 decisions; numbers in the card Status.
- Report script `tools/pump/tk965_report.py` (copied to /data/tk965; tested on synthetic data on srv): `venv/bin/python tk965_report.py fight-b --rl fight-rla fight-rlc --w0 2026-11-28T22:00 --w1 2026-12-03T08:00`.

## Running on srv (coordinator froze tk955-old, tk956-*; tell the coordinator when compute ends — it thaws them)
- 08:20 zero-price trade rows found → first B run void (`/data/tk965/fight-void`). Binary `/data/tk965/alpha5` (drops them; runs wait for preds files).
- `tk965-build` → /data/tk965/fight (rebuild); then `/tmp/tk965_dummy.py` (writes fight-rla/dummy.bin for RL-A start points), then `tk965-fit` (same command as before), then B (`--arms B --threads 4`, out fight-b) and RL-C (`--arms RLC`, out fight-rlc) started ~30 min before the fits end (they wait for preds).
- `tk965-rla`: RL-A on alpha5, waits for fight-rla/dummy.bin after its pass.

## Next
1. Report: `venv/bin/python tk965_report.py fight-b --rl fight-rla fight-rlc --w0 2026-11-28T22:00 --w1 2026-12-03T08:00` → `kb/task/TK-965/report-fight.md`; critic before any «works / does not work»; then EVAA / POWER transfer arms (PS-1252).
