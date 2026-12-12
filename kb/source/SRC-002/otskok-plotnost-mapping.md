# SRC-002 mapping, sheet «Отскок от плотности»: his rules (O-numbers of `otskok-plotnost-system.md`) onto the П-42 short breakout

Vessels, statuses and the mirror key: as in `perestavlyash-mapping.md`. A source is a lead, not a result; old labels are directions (В-282).

His setup is a **long bounce off a large old bid wall** (limits at 0.1-0.2 % from it). Our engine shorts a **break** of a level, so the mirror «short off an ask wall» is a different setup (H-023, dropped Bybit-era mirror). What fits our trade: the same wall is **a place where our short ends** (a bid wall under the level), **an anchor for the stop** (an ask wall over it), or a **quality flag of the level**.

## Do we have the book data (checked on srv 12.12)

- **No stored order book.** Same statement as in `perestavlyash-mapping.md` (section «Do we have the book data»): collector stopped 09.12, `/data/book-keep/` = best bid / ask ±60 s for 12-05 / 06 / 09 only, vendor L2 replayable per event from 28.06.2025 (`tools/p42/tk930/extract.py`, key file `/root/.chft.env` present), free `bookDepth` bands ±1…5 % / 30 s too coarse for a wall at 0.1-0.2 %.
- The old density era (Bybit, H-001 … H-170) ran on its own book collector; that data was deleted with the other exchanges (06.12, `kb/machine/srv.md`). What stays are the Binance tests TK-927 / TK-930 / TK-956 / TK-977 / TK-996 and their extractors.
- Tape (O11, O13) is in the tick store (28.06.2025 → 10.12.2026): have.

## Mapping

| # | his rule | mirrored short | vessel | do we have it | data it needs |
|---|---|---|---|---|---|
| OF01 | O01, O02: the density is large, stands out, stood long | an ask wall over the level that is large (≥ k × normal at that distance) and old | FILT | part: TK-930 wall detector (≥ 2 × normal within 1 %, no difference by outcome); H-162 (old walls ≥ 1 h hold the first touch, «не работает», Bybit); H-027 (absolute minimum size, «не ясно»); H-161 | L2 book: vendor replay |
| OF02 | O03: density on a round number | wall / level on a round number | FILT / SZ-UP | part: row **H-387** (round numbers as a level family, SRC-002), H-008 (walls at round numbers bounce more, «кандидат», Bybit), H-029 (dropped) | prices; L2 only for the wall part |
| OF03 | O04: the density has been touched, no more than 2-3 times | the level / wall touched 1-3 times before | FILT | part: H-138 (touch number as a bounce factor, «не ясно»), H-143 (approach number), H-038 (very many touches = a stubborn player, dropped), `tau` / `l_days` in the engine | ticks: have |
| OF04 | O05: the approach to the density is sharp | a sharp fall to the level | FILT | part, **opposite sign to the old test**: H-006 (a sharp 30-60 s plunge breaks a wall, a slow drift reverses, «не работает»), H-061 (impulse ≤ 1 min, «не ясно»), H-163 (knife, dropped), H-254 (sharp approach), `ex` caps the overshoot | ticks: have |
| OF05 | O06: limit orders 0.1-0.2 % from the density, 1 to 5 units | passive limit 0.1-0.2 % under an ask wall, size by its strength | SZ-UP | part: H-023 (short from ask walls, dropped, Bybit), TK-930 / TK-927 (walls at L, no difference by outcome), TK-977 (wall money labels: «does not»); unit count by wall strength is not an engine key | L2 book |
| OF06 | O07, O08: drop units at 0.5-0.7 %, buy again when price returns to the density, in a circle | scale out of a short at 0.5-0.7 %, re-sell on the return to the level, repeat | WIN / SMALL | part: row **H-392** (SRC-002, same loop from «Пружинка»); engine re-entry (`zn`, `reentry`) is after a stop only (TK-992 «does not») | ticks: have |
| OF07 | O09: the last unit after 1 %, or ride if there is potential | the last unit rides | WIN | have: take ladder `n_tp` / `q` / far part `fp` / `fz`, trails; H-374 (far take beyond 2 with an insurance stop) | ticks: have |
| OF08 | O10: stop right behind the density | stop right above an ask wall | STOP | new: row **H-401** (also from the sheet «Переставляш»); our stop is level-based (`sl`, `sm`, H-224); H-107 says a thin wall does not protect | L2 book |
| OF09 | O11: strong tape activity in front of the density | strong buy activity in front of the level | STOP / SMALL | part: H-059 (flow before the touch, «не ясно»), H-046 (flow diverging at the wall), H-243 (taker burst), TK-979 (burst / approach entry, «does / unclear») | ticks: have |
| OF10 | O12: the density is actively eaten | the ask wall over us is eaten from below, or the bid wall under our trade is eaten (our take is now open) | STOP / WIN | part: H-081, H-036, TK-956 (wall eat model: ranks eats, AUC 0,95-0,97, as a K5N skip «does not»), TK-977 («does not»). Folded into **H-401** (stop side) and **H-402** (take side) | L2 book |
| OF11 | O13: no bounce; price squeezes against the density and trades under it | no fall after the break; price sticks to the level and trades under it | SMALL | have: `sk` stuck exit (TK-999 partial: DD 8,0 → 4,2 %, money ≈ 0), `tt` / `tb`, H-240 (cutters); TK-998 (stalled trade under a wide stop, «does not») | ticks: have |
| OF12 | O01-O06, O13 read as an exit: a large old bid wall is where a fall meets support | take profit 0.1-0.2 % above a large old bid wall under the level, or cover when price reaches it | WIN / SMALL | new: row **H-402**; H-390 (cover at a knife low, SRC-002) is the nearest; H-065 (target beyond the second wall, «не работает»), H-021. Old tests asked wall → bounce for an entry, not as the end of our trade | L2 book |
| OF13 | the whole sheet: the wall itself is the setup | short off an ask wall | (own setup) | part: H-023, H-001, H-003 (placebo control: is the wall the cause), TK-930 / TK-977: no difference by outcome, wall money labels lose in both years. Not a lever of the breakout engine | L2 book |

## Counts

- 13 rules (O01-O13) in `otskok-plotnost-system.md`; 13 mapped features (OF01-OF13).
- by status: **have 2** (OF07, OF11) · **part 9** (OF01-OF06, OF09, OF10, OF13) · **new 2** (OF08, OF12). Sum 13.
- H rows: **H-401** (stop behind a wall, shared), **H-402** (take above a bid wall); referenced, not duplicated: H-387, H-392, H-390. One new for this sheet in its own right: H-402; H-401 serves both sheets.
- OF01-OF05, OF08, OF10, OF12, OF13 need the L2 book (not stored; vendor replay); OF06, OF07, OF09, OF11 run on the tick store.
- The old density era (H-001 … H-170) tested the same wall as a bounce **entry** on Bybit; most labels are «не работает» / «не ясно». They are directions: the new rows differ by using the wall as a stop anchor and a take point of the breakout.
