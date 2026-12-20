# TK-1125 retune spec v3: measured inputs (srv, 20.12.2026, engine lock, own units)

Spec: `../SPEC.md` (v3). All files here are measured outputs copied from `/data/tk1125/retune-v3/` on srv; scripts in `tools/p42/tk1125/retune/`.

| file | what | script |
|---|---|---|
| `counts.tsv` | armed windows per calendar month Dec 2025 – Dec 2026: stored rule (`old`, 5 known), strict (`strict`, A / B inputs, 6 known), `one` (the one strict build through 18.12.2026); by month of D and by window end; coins | `ctx_v3.sh` (unit `tk1125-v3-ctx`) |
| `cmp2.txt` | strict (A / B inputs) vs the one build: set-equal on coin, D, window end, source, d-floor in Dec 2025 – Oct 2026; Nov differs by 4 windows that straddle 13.11 | `ctx_v3.sh` |
| `wall.txt` | wall of every context cut (39 cuts, 59.3 s in all) | `ctx_v3.sh` |
| `cal/calmonth-<part>.tsv` | the live control by calendar month, one file per part: `r0-ph{0,250,500,750}` = the R3 base `r3:0.33:0:1:0`, `W10s10-ph*` = the R2 base `r2:10:p15:a0.33@1`; months Sep 13 – 30, Oct, Nov, Dec 1 – 18 2026, deposit = the segment's peak | `calparts.sh` (unit `tk1125-v3-cal`) |
| `oct-share-and-peaks.tsv` | per part and tune block: net $, net per 30 days, peak open notional, DD $, positions, Sharpe, the block's share of the three blocks' per-30-day sum (October: median 57.5 %, 43.7 – 71.0 %) | derived from `cal/` |
| `tape.tsv` | per month: coins with tick-store tape, tape coin-days, USDT perps listed in the 09.12.2026 snapshot, tape coins not in the snapshot, listed without tape | `tape_vs_listed.py` (unit `tk1125-v3-tape`) |
| `hyp-ids.md` | `chron.py hyp` ids H-454 … H-464 with the check-month number that bears on each | — |

Repeat (srv, own units only, `systemctl stop <own unit>`): copy the scripts to `/data/tk1125/retune-v3/`, `systemd-run --unit=<name> --collect -p MemoryMax=40G bash <script>` under `flock /data/p42-engine.lock`.
