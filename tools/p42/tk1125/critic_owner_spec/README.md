# TK-1125 — turbo-critic probe scripts for the owner's spec review (18.12.2026)

Read-only counts behind `docs/research/reviews/tk1125-turbo-critic-2026-12-18-owner-spec.md`. No engine run, nothing registered. Month = entries 14.10–13.11.2026 UTC; every $ figure is one coin.

- `make_fill_list.py` — the h6c-all fills of the month (from `kb/task/TK-1125/data/wick-only/k1-own-book/fills.csv.gz`) plus the owner's two example trades (from `h6-leg-depth/h6-fills.csv.gz`) → `fills_in.csv`.
- `features_srv.py` — srv only (`PYTHONPATH=/data/tk1125/code-k1`, tick store): causal pre-entry features of every fill (age of the arming wick, 60-min drift, levels pierced, share of the 60-s range made in the last 10 s, taker flow of the fill second) → `feat_out.csv`. Run: `systemd-run --unit=tk1125-critic-feat --property=Nice=19 --property=MemoryMax=24G … python features_srv.py fills_in.csv feat_out.csv 6`; wall 538 s on 6 processes.
- `counts_*.py`, `episodes*.py`, `find_owner_examples.py` — local counts with the csv module (the PC's pandas is broken); run from a directory that holds `fills_in.csv` and `feat_out.csv`. The path constant `R` points at the PC checkout.

Outputs: `kb/task/TK-1125/data/wick-only/owner-spec-critic/`.
