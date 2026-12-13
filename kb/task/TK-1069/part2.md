# TK-1069 part 2 — vessel for hypotheses H-211 … H-419 (executor 2 of 2, tightened after the coordinator's RETURN)

Source: one call `chron.py hyp list --json` (419 rows), rows 211–419 = 209 rows, none had a vessel or a task. Nothing was written to the DB.
Files: `part2.tsv` (id, vessel, task; 187 rows — a row with neither value is left out), `part2-reasons.csv` (id, title, vessel, reason ≤ 12 words, sure yes / no).
Check: `python tools/chron.py hyp set --from kb/task/TK-1069/part2.tsv --dry-run` → rows 187, changed 187, no error. Applied: nothing.

## Rules of this version (the first version tagged 1.8 vessels a row and was returned)

1. The vessel is the one the lever ACTS on (VESSELS §2 «which of the four it moves»); the vessel that pays for it is never a tag. One vessel per row; two only when the row holds two separate actions, and the reason names both («take ladder and insurance stop»).
2. A skip / entry rule is tagged only by what its text says it removes or adds: removes stops → `stops`; adds winners → `wins`; a skip beside a size action → `size` (the skip part names nothing). Text that names neither → EMPTY, the reason says so. «Names» means: «N of M stops cut», «gain rests on N stops», «tested for stop enrichment», «squeeze», a source label of the row — not a guess at what a filter probably does.
3. `none` = the row is another strategy or plumbing, not a lever of the breakout trade: the block H-362 … H-370 (event lines of VESSELS §3 — liquidation flush, funding stamp, gap between venues — and the wall-model / new-long-line rows).
4. The verdict or status of a row is not read for the vessel: a «не работает» row sits in its vessel like any other.
5. `task`: the TK-N in the row's verdict field only (the tasks the status rests on) — 132 rows — plus two from the row text: H-371 → TK-1003, H-409 → TK-1040. TK-N in next_step / notes are mostly references (H-375 → TK-1028 map, H-400 → TK-930 extractor) and were not used; L-N were not resolved to tasks. 134 rows carry a task.

## Counts (измерено, from the csv)

| vessel | one-vessel rows | rows in two-vessel combos | rows that carry it |
|---|---|---|---|
| stops | 46 | 7 | 53 |
| wins | 20 | 4 | 24 |
| size | 39 | 4 | 43 |
| small-minuses | 6 | 1 | 7 |
| gauge | 0 | 0 | 0 |
| none | 9 | — | 9 |
| empty | 81 | — | 81 |

One-vessel 111 · two-vessel 8 (wins,stops ×2 · size,stops ×2 · stops,size · stops,wins · stops,small-minuses · wins,size) · none 9 · empty 81 = 209. Share carrying stops 25 %, wins 11 %.
Sure «yes» on the 128 assigned rows (119 vessel + 9 none): 70; unsure 58; the 81 empty rows are all stated with their reason (sure that the text names nothing).
`none` recheck (0 → 9): H-362, H-364, H-365, H-366 are sure (VESSELS §3 names these kinds as separate lines); H-363, H-367, H-368, H-369, H-370 are unsure (a child line of H-362, the wall-model lines, a new long line with leverage). Not `none`: method rows H-273, H-275, H-335 and old whole lines H-274, H-285 are left EMPTY (a search method or a whole line is not infrastructure); data rows (H-351, H-356 need a download) stay with the lever they serve. No row of this range is infrastructure or speed.
The 81 empty rows are mostly skip filters, coin / entry features and model-feature rows whose text gives only a result («0 of 24 cells», a $ delta): H-212 … H-213, H-245 … H-247, H-251 … H-256, H-262 … H-280, H-313 … H-328 (the spot block), H-353 … H-361, H-387 … H-389, H-408, H-413, H-415 and others — the csv lists each with the reason.

## Five hardest rows

1. H-362 … H-370 — `none` as a block: VESSELS §3 makes event lines separate, but H-367 / H-369 (wall model) and H-368 (owner's new long idea) are only «another strategy» by my reading; the coordinator may rule them empty.
2. H-244 — «бесконечный запил» read as the squeeze, so `stops`: the row does not count stops, the word does.
3. H-405 — exit-and-re-enter loop: the exit acts on the stop (a smaller loss), the re-entry is paid in wins → `stops`.
4. H-330 / H-332 — model rows: H-330 names a stop head and a small-minus head (two tags), H-332 names three labels → left empty.
5. H-409 — «stop-list or size scale per coin»: the stop-list part names no vessel, the size scale does → `size`.

## Development paths

- The 58 unsure rows and the 81 empty rows are the work list for the critic: an empty skip filter may take `stops` once the row's stop count is read from its task card (the card, not the hypothesis row, usually carries «N stops cut»).
- If `known --vessel stops` is to show the tail reads, rows H-311, H-402, H-406 (MFE / MAE named as their measure) could carry `gauge` as a second value; not added.
