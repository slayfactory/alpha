# TK-1069 part 2 — vessel for hypotheses H-211 … H-419 (notes of executor 2 of 2)

Source: one call `chron.py hyp list --json` (419 rows, 3.5 s), rows 211–419 = 209 rows, all era P-42 (one with an empty era), none had a vessel or a task. Nothing was written to the DB.
Files: `part2.tsv` (id, vessel, task; 208 rows — the one row with neither value is left out), `part2-reasons.csv` (id, title, vessel, reason ≤ 12 words, sure yes / no).
Check: `python tools/chron.py hyp set --from kb/task/TK-1069/part2.tsv --dry-run` → rows 208, changed 208, no error. Applied: nothing.

## Counts (измерено, from the csv)

| vessel | rows that carry it |
|---|---|
| stops | 145 |
| wins | 154 |
| size | 53 |
| small-minuses | 15 |
| gauge | 0 |
| none | 0 |
| empty (no decision) | 6 — H-242, H-273, H-274, H-275, H-285, H-335 |

A row may carry several vessels, so the column does not sum to 209. By combination: stops,wins 106 · size 30 · wins 18 · stops,wins,size 17 · stops 9 · stops,small-minuses 4 (+ small-minuses,stops 2) · wins,size 4 · stops,small-minuses,wins 3 · small-minuses 2 · small-minuses,wins 2 · wins,small-minuses 2 · wins,stops 2 · stops,size 1 · size,stops 1 · empty 6. Sure «yes» 97, «no» 112 (the «no» rows are listed in the csv; they are readings of the lever, not facts of the row).
Task filled: 134 rows (see the rule below). Verdict / status of a row was never used to choose the vessel — a «не работает» row sits in its vessel like any other.

## Rules used (a reading of the text, written so the next person can redo it)

- A skip filter, entry feature, coin pool or regime flag → `stops,wins` (VESSELS §1: «a skip filter removes stops and wins together»). 106 + 17 rows follow it; where the row also says «size up / halve size» the third value `size` is added.
- A size / lot-share / ×1,5 / ×0,5 lever → `size`. A stop lever → `stops`; a stop moved to breakeven → `stops,small-minuses`; return-to-level exit levers → `small-minuses`; take / trail / far take → `wins`.
- An exit trigger on an open trade (no-progress, no-touch timer, liquidation, BTC turn, spot laggard) → `stops,wins` (it cuts stops and winners together, the notes of those rows say so in numbers).
- Separate event lines of H-362 (H-362 … H-366, H-370) and the new long line H-368: not a rule of the breakout trade (VESSELS §3), so the vessel is the line's own P&L: `wins` (+ `size` where the row says «increased size» / leverage). Unsure on purpose, flagged «no».
- `gauge` and `none`: not used. H-311, H-402 and H-406 read MFE / MAE as their measure, but the lever they move is stops / wins; gauge was not added. Infrastructure, data, arbitrage and speed rows are not in this range.
- `task`: the TK-N in the row's verdict field only (the tasks the status rests on) — 132 rows — plus two from the row text: H-371 → TK-1003 (the notes name it as the after-the-fact count), H-409 → TK-1040 (its next step names the card). TK-N inside next_step / notes were NOT used: they are mostly references (H-375 → TK-1028 map, H-400 → TK-930 extractor, «EXTENDED (…, TK-1043)» source mapping). L-N entries were not resolved to their tasks (one call only, no per-row lookups).

## Five hardest rows

1. H-362 (and its children H-363 … H-366, H-370) — a small-move, high-hit-rate line traded with big size: it is not a lever of the breakout trade, yet its P&L is still wins × W; `wins,size` is a reading, the coordinator may rule these `none` or empty.
2. H-273 (and H-274, H-275) — joint grid search of keys and features, frozen candidate lines, re-selection method: every vessel at once, none alone → left empty.
3. H-405 — «no burst after the entry → cover, then re-enter on the second crossing»: the cover touches stops and small minuses, the re-entry makes wins → three vessels, unsure.
4. H-229 — a maker limit instead of the taker return exit: the fee sits on small minuses, an unfilled limit makes the stop larger (VESSELS §1), the notes only show money → `small-minuses,stops`, unsure.
5. H-368 — owner idea «level + wall + eat forecast on a volatile coin, entry for a new high, with leverage»: a new long line, leverage collides with В-274 (position = the deposit), no lever named → `wins,size`, unsure.

## Development paths

- The 112 «no» rows are the ones to look at first when the coordinator fixes the vessels; the empty six need a decision (a whole-line / method row type, or `none`).
- If `known --vessel stops` is to show the tail reads, rows 311 / 402 / 406 could carry `gauge` as a second value.
