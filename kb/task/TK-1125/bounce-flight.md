# TK-1125 / H-582: a smaller bounce so that the order already stands at the second hit (seen days 1 Oct - 18 Dec 2026)

Owner: «надо как то придумать чтобы не втыкаться посередине палки если она еще летит» · «почему 50мс. у нас же задержка 4мс расширенная и можно подумать над снижением до 2 мс если это чето даст».

## Item 1: the blind count (no $, no R; `bounce-flight/lead.md`, `looks/src/bouncelead/`)

3 639 blows of cell 1504 (the same in all four grids). Gate: the reader's first 2 % print is the engine's `t_bounce_ms` in 3083 of 3087 orders never refused.
- Same millisecond as the 2 % print, same extreme: 0.5 % 59, 1 % 61, 1.5 % 65 of 100 (fine step 59 / 60 / 64). Median lead 0 ms; p75 144 / 98 / 33 ms. Under 80, so the full grid runs.
- **The lead buys almost no hit.** Of 100 hit blows the order is in time (hit later than the flight) at 8 ms: 0.5 % 57.9, 1 % 57.8, 2 % 57.7; at 2 ms 65.3 / 65.2 / 64.6. The hit comes either within a few ms of the 2 % print's millisecond or long after every print.
- The first Z % print stands at an earlier extreme than the 2 % one in 30 / 24 / 13 of 100 live blows (0.5 / 1 / 1.5 %): there the smaller order is sent into a stick that still goes on, and 15 - 18 of 100 first prints are beyond their extreme more than 8 ms later.

## The row named before the engine turn (committed before the run)

**Bounce 1 % at 8 ms** (the brief's row, kept). Prediction from item 1, written before any money: it does not beat the 2 % bounce at 8 ms, because it wins no time at the second hit and adds earlier orders. The turn runs 25 cells: bounce 0.5 / 1 / 1.5 / 2 / 3 % x flight 2 / 4 / 8 / 12 / 20 ms; two universes; 50 rows looked at.

## State for a resume (removed when the report is done)
Done: items 1, 2 (all gates equal), item 3 rows / stops / lots in `bounce-flight/f{2,4,8,12,20}/`. Running on srv: `tk1125-bounce-flight-cuts` (-> `/data/tk1125/bounce-flight/cuts.tsv`), `tk1125-bounce-flight-place` (-> `place/place.tsv` or `place/gate-third.tsv`).
Next: copy `cuts.tsv`, `place.tsv`; `python -I tools/p42/tk1125/bounce-flight/table.py kb/task/TK-1125/bounce-flight > .../tables.md`; `alpha-look bounce-lots` (engine-like marks build) -> `concentration.tsv`, `moved.md`; write the report; delete `/dev/shm/tk1125-bounce-flight`.
