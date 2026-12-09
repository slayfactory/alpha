### TK-968 968-A — warm vs snapshot-anchored replay, raw tables (amendment 10, PS-1289)

RUNNING since 09.12.2026 11:37 UTC (15:37 GMT+4): srv unit `tk968-snapwarm` (`tools/p42/tk968/snapwarm.sh`; log `/data/tk968/snapwarm/run.log`; steps prep → extract `--nosnap` → feat → annot → compare, marks `/data/tk968/snapwarm/.done-*`). Output `/data/tk968/snapwarm/report.md` + `features-cmp.tsv`; the tables are copied here when the unit prints SNAPWARM-DONE. Critic FIX 1–2 (amendment 10a, PS-1290, `docs/research/reviews/tk968-amend10-critic-2026-12-09.md`): the extractor-version control runs as unit `tk968-snapwarm-ctl` (12 exact windows, the new extractor WITHOUT `--nosnap`, `/data/tk968/snapwarm-ctl/report.md`); the wall-miss table also in $ (tables C / C2) and normL warm ÷ stored are in `compare`. Fable third pass T5 (amendment 10b, PS-1295): θ check 2026 → 2025 with the exact windows swapped to warm (H1) beside 2025 → 2026 (H2), decision models without `wu_min`, Spearman per feature, phantom walls in rule 5(a), rule 5(b) with the «without format-dependent» re-read, rule 5(c) only where the stored CI excludes 0,5 — all in `compare` (deployed before the compare step). No reading before the critic (decision rule: [[kb/task/TK-968/amend10.md]] item 5). Pipeline smoke on 8 windows: `/data/tk968/snapwarm-smoke` (extract 262 s, feat 130 s, compare 40 s; numbers of 8 setups are not a result).

#### Extractor control (amendment 10a FIX 1, PS-1290) — DONE 09.12 12:09 UTC, unit tk968-snapwarm-ctl, `/data/tk968/snapwarm-ctl/report.md`

Execution notes: the seeded draw gave 12 windows; BTCUSDT (touch 1796425740000) was killed by the OOM killer at MemoryMax 10G (unit peak 10G; 7 coins done) and dropped from the control, so the control has 11 windows (5 engine trades, 4 touches, 2 no-fills), still >= 10 with >= 3 trades; the main run `tk968-snapwarm` has 3 BTCUSDT setups, so its MemoryMax was raised from 20G to 30G at runtime (`systemctl set-property --runtime`, peak 5,5G before BTC) to keep the multiprocessing pool from hanging on an OOM kill; main run state 12:12 UTC: 64 of 366 windows extracted, estimate extract done ~14:50, feat ~16:30, compare ~16:40 UTC. BASUSDT: the control meta says cov.exact False (the stored window is exact through a snapshot older than anchor - 90 min, which the unmerged control replay does not reach); its features are bit-equal all the same.


Cells compared within rtol 0.0001 / atol 1e-06 (NaN = NaN counts as equal); «exact» = bit-equal. Control windows 11, found in full2 11, engine trades 5.

| setup | class | frames stored / control | τ equal | cells | within eps | bit-equal | NaN in one only | max rel Δ | tick s / c | D s / c | normL s / c | n_norm s / c | status s / c | exact s / c |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ALGOUSDT 1791473970447 | touch | 1441 / 1441 | yes | 236324 | 100 % | 100 % | 0 | 0 | 1e-05 / 1e-05 | 122 / 122 | 1981.8431396484375 / 1981.8431396484375 | 1770 / 1770 | ok / ok | True / True |
| BASUSDT 1783244335019 | loss | 1441 / 1441 | yes | 236324 | 100 % | 100 % | 0 | 0 | 1e-06 / 1e-06 | 390 / 390 | 20.119890213012695 / 20.119890213012695 | 1770 / 1770 | ok / ok | True / False |
| BUSDT 1788671552284 | win | 1441 / 1441 | yes | 236324 | 100 % | 100 % | 0 | 0 | 0.0001 / 0.0001 | 20 / 20 | 7817.84228515625 / 7817.84228515625 | 1770 / 1770 | ok / ok | True / True |
| GTCUSDT 1791841219022 | touch | 1441 / 1441 | yes | 236324 | 100 % | 100 % | 0 | 0 | 1e-05 / 1e-05 | 290 / 290 | 380.99700927734375 / 380.99700927734375 | 1770 / 1770 | ok / ok | True / True |
| LUMIAUSDT 1791657315510 | nofill | 1441 / 1441 | yes | 236324 | 100 % | 100 % | 0 | 0 | 1e-05 / 1e-05 | 112 / 112 | 1023.8602294921875 / 1023.8602294921875 | 1770 / 1770 | ok / ok | True / True |
| MMTUSDT 1795183955368 | win | 1441 / 1441 | yes | 236324 | 100 % | 100 % | 0 | 0 | 0.0001 / 0.0001 | 28 / 28 | 27875.5625 / 27875.5625 | 1770 / 1770 | ok / ok | True / True |
| SAHARAUSDT 1781093976291 | touch | 1441 / 1441 | yes | 236324 | 100 % | 100 % | 0 | 0 | 1e-05 / 1e-05 | 20 / 20 | 25537.607421875 / 25537.607421875 | 1770 / 1770 | ok / ok | True / True |
| SOONUSDT 1776476909241 | nofill | 1441 / 1441 | yes | 236324 | 100 % | 100 % | 0 | 0 | 0.0001 / 0.0001 | 23 / 23 | 14888.689453125 / 14888.689453125 | 1770 / 1770 | ok / ok | True / True |
| STRKUSDT 1792176350269 | touch | 1441 / 1441 | yes | 236324 | 100 % | 100 % | 0 | 0 | 1e-05 / 1e-05 | 75 / 75 | 20482.26171875 / 20482.26171875 | 1770 / 1770 | ok / ok | True / True |
| TAGUSDT 1792931827874 | win | 1441 / 1441 | yes | 236324 | 100 % | 100 % | 0 | 0 | 1e-07 / 1e-07 | 55 / 55 | 918.769287109375 / 918.769287109375 | 1770 / 1770 | ok / ok | True / True |
| TRUMPUSDT 1787940437368 | win | 1441 / 1441 | yes | 236324 | 100 % | 100 % | 0 | 0 | 0.001 / 0.001 | 29 / 29 | 189481.328125 / 189481.328125 | 1770 / 1770 | ok / ok | True / True |

Total: setups 11 · τ equal 11 · every cell within eps in 11 setups · cells 2599564 · within eps 100 % (2599564) · bit-equal 100 % (2599564) · NaN in one side only 0.
