# TK-1125 coin levers: executor state (round 5, 18.12.2026) — DONE, waiting for the critic

Branch `t3/tk1125-coin-stop-shortlist-levers-2` (fast-forwarded from `t3/tk1125-coin-stop-shortlist-levers` e534ab02f). Protocol: Chronicle PS-1420 (text fixed).

Done: clippy -D warnings exit 0, lint 8 of 8, 45 wickwalk tests, fmt 0; `alpha-wick-coin5` built; S+off equality 24 of 24 files (eq_max_diff 0); controls PASS; 12 lever cells walked on 8 parts; block null 1 000 draws; labels; README `kb/task/TK-1125/coin-levers/README.md`; Chronicle result L-1014 (verdict empty); L-1013 is an accidental empty entry, corrected by L-1015.

Next: the critic reads the README first (D4 / Q2 size match, PTB-out, the q_c reading). V1 not run (needs month B fills). `chron.py check` fails on the PC (WinError 267, git cwd): run it on srv before a merge.
Outputs on srv: `/data/tk1125/wickwalk/coin/{out,null,logs}`; glue `/data/tk1125/wickwalk/coin-glue/`.
