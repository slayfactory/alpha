# TK-1125 retune spec v4: the controls only on the three strict tune blocks (srv, 20.12.2026, engine lock, own unit `tk1125-v4-ctrl2`)

Spec: `../SPEC.md` (v4). No candidate cell was run or read. Script: `tools/p42/tk1125/retune/controls_v4.sh` (glue; the computation is `alpha-wickentry run` with `np=1` and `alpha-wick cache / walk / equity / fastcmp / calmonth`), summary: `tools/p42/tk1125/retune/controls_summary.py`.

| file | what |
|---|---|
| `controls.tsv` | 8 live control parts × 3 strict blocks (Oct 1 – 31, Nov 1 – 30, Dec 1 – 18): net $, net per 30 days, peak open notional, DD $, positions, Sharpe, the block's share of the three blocks' per-30-day sum |
| `fastcmp.tsv` | the F1 equality gate on the same 24 parts: engine fast path against the `onepos` walker per fill, per coin, per position (24 of 24 equal, 25 376 fills, 13 738 positions, max \|Δ\| 0.000000 $) |
| `summary.json` | the numbers the spec quotes (peaks, D0 = 10 000 $, October share, worst block) |
| `wall.txt` | engine and walker walls; the fast path 44.8 s for the 24 cell-parts, the whole script 282.4 s |

Inputs: the strict contexts `/data/tk1125/retune-v3/ctx/one/<YYYY-MM>/`; binaries `/data/tk1125/retune-v4/bin/alpha-wickentry` (md5 6faf14ed) and `alpha-wick` (md5 e96c0477), built from this branch; `calmonth` from `/data/tk1125/month-c/bin/alpha-wick.v3` (branch `t3/tk1125-month-c-calendar-walks`, not landed). A first attempt with the F1 binaries returned 0 fills after 13.11 (the tape bound `DAY1`); kept on srv as `/data/tk1125/retune-v4/controls-nobound-0fills`, cause and fix in SPEC § 4.5.
