# SRC-002 sheet «ПУ(Потянуть)»: mapping onto the П-42 short breakout

Rules: `kb/source/SRC-002/pu-potyanut-system.md` (PO-R01-PO-R14). Vessels, statuses and data as in `pu-impuls-mapping.md` (FILT / SZ-DN / SZ-UP / WIN / STOP / SMALL; have / part / new). Directions, not closures (В-282). No trade sample on the sheet: every row is a lead.

| # | his rule | mirrored short | vessel | do we have it | data it needs (srv) |
|---|---|---|---|---|---|
| PO-F01 | PO-R01, R02: higher-TF level, base ≥ 3 five-minute candles before it, raised volume | higher-TF support, base of ≥ 3 five-minute candles above it | FILT | part: `tf`, `n_bounce`, H-246 (5-15 min compression «не работает»), H-382 | ticks: have |
| PO-F02 | PO-R03: Flat Breakout = base break on raised volume | same, downward | FILT | part: H-382; volume at the break `ov` / `ow` (weak-break keys) | ticks: have |
| PO-F03 | PO-R04: trend-line break, 3+ touches, spacing ≤ NATR of the pattern | break of a rising line of lows with 3+ touches | FILT / WIN | have: the slanted-line family (`jw` lot share of the line, `jk`, `jg`; H-217 mentions the slope line); the NATR-spacing condition is a cell | ticks: have |
| PO-F04 | PO-R05, R10: 2 parts, 1 limit at the level, 2 on activity; he chose 2 parts after doubt | limit at the level + second lot | — | have: `e`, `e2`, `lq` (ladder) | ticks: have |
| PO-F05 | PO-R05: after a fly-in, enter into activity at the level | after a sharp approach, enter only on a sell-print burst | FILT | part: H-254 (`ra` skip «не работает» TK-761), H-243 (burst «не работает»); same cell as IM-F04 | ticks: have |
| PO-F06 | PO-R06: stop = 5-min ATR% × 1.5, dragged by 50 % of the wave | stop 1.5 × 5-min NATR, trail gives back half of the move | STOP / WIN | have: `sg` (stop multiplier), `sl`, trail `tg`; H-224 (stop by volatility «не работает» TK-676), H-209 (hard stop 2,5 % per lot) | ticks: have |
| PO-F07 | PO-R07, R08, R11: exit in 5 parts, each dropped on a reason (stop in the target zone, spoof / prints / resistance, structure break, settling beyond a cluster) | ladder of exits by reason instead of by distance | WIN | part: `n_tp` ladder is by distance; the reason triggers are **H-385** (row from sheet «ПУ(Импульс)»); part-splitting for execution is not a lever | ticks: have; spoof needs the book |
| PO-F08 | PO-R13: «даже на активных монетках есть смысл ставить короткие стопы» (a stop only against a false close) | a tight stop above the level on the short | STOP / SMALL | part: TK-985 part 3 (tight stop × far take per R = 2026-only candidate), H-374 (wide insurance stop), H-224 | ticks: have |
| PO-F09 | PO-R14: price action and cluster consolidation on 5m-30m by the breadth of the move | 5-30-min frame chosen by the size of the move | FILT | part: `tf` (level candles), `natr_p`; the consolidation-above-an-anomalous-cluster test needs volume-at-price (a cell of H-385) | ticks: have |
| PO-F10 | PO-R09, R12: priorities (efficiency, simplicity, clarity); manual if there is time | process | — | have: `docs/research/RULEBOOK.md`; manual management is not an engine matter | none |

## Counts

- 14 rules (PO-R01-PO-R14); 10 features (PO-F01-PO-F10); no trade statistics on the sheet.
- by status: **have 4** (PO-F03, PO-F04, PO-F06, PO-F10) · **part 6** (PO-F01, F02, F05, F07, F08, F09) · **new 0**.
- H rows from this sheet: none new; PO-F07 is carried by **H-385**; PO-F05 by the cells of H-254 / H-243.
