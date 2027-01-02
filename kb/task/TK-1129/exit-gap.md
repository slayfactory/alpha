---
id: TK-1129-exit-gap
type: note
---
# The engine against the reader, by parts (2.01)
Engine minus this reader's sale of the same send, every stored 4 ms lot, 1.02 - 31.12.2026; raw $ of the four grids / 4, no brake
(modelled, `exit-gap/sum.tsv`). Reader: stop on the exchange paid at its level. Both charge the same fees.

| part, $ (minus = engine sells worse) | v4 | C | v4 colour | v4 stop | C colour |
|---|---|---|---|---|---|
| **whole gap** | **+88** | **-167** | **-465** | **+540** | **-863** |
| what the stop on the exchange loses against our own sale (the reader's alone) | +1645 | +3164 | 0 | +1645 | 0 |
| our stop's limit: 9A in the engine against 9A in the reader | -752 | -1482 | 0 | -752 | 0 |
| the book's price below the print of the ms (colour: our size is -8 of it) | -562 | -1177 | -216 | -346 | -434 |
| other print in the same ms (engine takes the last, reader the first) | -484 | -935 | -155 | -329 | -264 |
| reader's walk over consecutive prints | +193 | +294 | -16 | +209 | -21 |
| take filled in one and not in the other | +104 | +110 | 0 | +104 | 0 |
| no book: the backtest's charge | -83 | -171 | -78 | -6 | -144 |
| other ms (stops only) | +19 | +22 | 0 | +19 | 0 |
| unexplained (no engine row, other exit kind) | +9 | +10 | 0 | 0 | 0 |

- Without the exchange's part, engine against our own sale: **v4 -1557 $, C -3331**. Colour: -13.5 | -11.0 bps of the lot.
- By lot size, whole gap v4 | C: under 100 $ -10 | -22; 100-300 $ +78 | -1; 300 $ and more +20 | -144.
- By spread: under 10 bps +108 | +75; 10-30 +24 | -122; 30 and more -41 | -115. By span: Feb-Jul +168 | +153; Oct - 18 Dec -49 | -136.

## Which reader is right (spec v14, two live lots)
- Stop on the exchange: the reader sold it at the bounce behind the touch (wrong; now at its level, [stop-further.md](stop-further.md)).
- Print of the ms and the book: the engine by spec 11.4 / 9A; live it is open, a market order lands somewhere among the ms's prints.
- Lot 1 (MAGMAUSDT 1.01 14:08, stop 3.29404, none on the exchange): our sale 3.34131, engine rule 3.33758, reader 3.34364.
- Lot 2 (2.01 04:33, colour): take 3.34860 in both and live; colour exit engine 3.33711, reader 3.33712, exchange 3.33756 (1.3 bps better).
  Both lots' rule prices are by hand from the dry unit's prints, no stored row. Two lots decide nothing about the level of the cost.

## The year's base: my «repair» was wrong
On 2.01 I moved the anchor to `ctl-lim` and published 5 289 | 9 466 $, saying 674 $ had been counted twice. It had not: the reader's
`own` arm is our own 9A sale, so engine minus `own` is one rule against itself; the move handed the exchange's stop the bounce back.
The anchor is on `ctl-walk` again, the over-1 % skip is out. **Right base: v4 2 904 $, C 5 879, C half 5 610** (`stop-further.md`).

## Selling the colour exit in parts (PS-1582), counted on the replaced 5 289 | 9 466 base
| $ against one sale (year; Feb-Jul; 1 Oct - 18 Dec) | v4 | C | C half |
|---|---|---|---|
| **two halves 100 ms apart (main)** | -4; -1; +7 | +18; +7; +7 | +16; +8; +6 |
| two halves 50 ms | -16; +1; +5 | +14; +10; +3 | +20; +9; +3 |
| two halves 250 ms | +26; +5; +7 | +41; +22; +6 | +26; +15; +3 |
| three thirds 50 ms | -12; -3; +8 | +20; +11; +7 | +15; +9; +7 |
| three thirds 100 ms | +17; +5; +10 | +38; +19; +9 | +27; +14; +9 |
| three thirds 250 ms | +20; +5; +10 | +47; +32; +6 (fall +0.21) | +59; +22; +9 |
| parts by the last second's prints | -7; +1; +1 | +11; +7; +0 | +11; +7; +1 |

Worth nothing. Version 4 passes the registered rule only with the size bound added (Feb-Jul -0.9 $ by time, +2.0 bound), while PS-1582
says both that the bound is never added into the verdict and that the rule adds it: read it as not passed. The bound: 3 $ a year for
halves, 5 for thirds. H-661 (the maker's price): [maker-exit.md](maker-exit.md), not recounted on the right base.

How: `xdoor gap` + `gap-sum` (`xdoor/gap.rs`, stops limit against limit); glue `tools/p42/tk1129/exit-gap.sh gap|parts`; PS-1582 rows `exit-gap/parts-rows.tsv`.
