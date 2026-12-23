# TK-1125: scripts of the critic's check of the idea scan (22.12.2026)

Analysis only, not a base for a backtest (В-339). Record: `docs/research/reviews/tk1125-critic-2026-12-22-idea-scan.md`. Data on srv: `/data/tk1125/idea-scan-critic/`.
Order: `pass1.py` (features at the placement second, timers, controls) -> `r1.py`, `r2b.py`, `r3.py` (filters, search cost, late exits) -> `sig.py`, `sig2.py A|B`, `tgt.py` (signal exits, the half-way limit) -> `r5.py`, `mfe.py` (checks, MFE / MAE). `r1.py` stops at its last print line; `r2b.py` prints that split.
