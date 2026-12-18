# TK-1125 — turbo-critic recount for spec v3 (18.12.2026)

Five scripts behind `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v3.md`; stored csv only, no engine.

Run: `python -I <script> <repo>/kb/task/TK-1125/data/wick-only` (numpy only; 1 - 40 s each).

- `paired_drawdown.py` — drawdown per coin E1 base vs R2 base, own capital, the phase range of drawdown (record 1.2, 1.3, 1.5)
- `fills_tail_null.py` — halves, 8-day blocks, episode tail, floating bound, random-refusal null, 1 000 draws, seed 7 (1.1, 1.3, 1.4)
- `grid_neighbours.py` — R2 runs and flag neighbours, gate families vs UAI, R0 gate cell vs the R2 base (1.1, 1.5, 1.6)
- `book.py`, `book_splits.py` — the book in $ and % of its own capital, R5 key rows (1.3)
