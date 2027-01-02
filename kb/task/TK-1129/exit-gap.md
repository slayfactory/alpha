---
id: TK-1129-exit-gap
type: note
---
# The engine sells worse than the reader: the parts (2.01)

Engine minus this reader's sale of the same send, every stored 4 ms lot, 1.02 - 31.12.2026; $ of the four grids / 4, no brake (modelled,
`exit-gap/sum.tsv`). Fees: 0 part.
| part, $ (minus = engine sells worse) | v4 | C | v4 colour | v4 stop | C colour |
|---|---|---|---|---|---|
| **whole gap** (bps of lot: -16.8, -15.0, -13.5, stop-limit -49.6, -11.0) | **-1172** | **-2415** | **-465** | **-711** | **-863** |
| other print in the same ms (engine takes the last, reader the first) | -1440 | -2936 | -155 | -1285 | -264 |
| the book's price below that print (colour: our size is -8 of it) | -846 | -1792 | -216 | -630 | -434 |
| the limit at the stop, engine's rule against the reader's | +1278 | +2798 | 0 | +1278 | 0 |
| reader's walk over consecutive prints | -288 | -588 | -16 | -272 | -21 |
| no book: the backtest's charge | -114 | -240 | -78 | -36 | -144 |
| other ms (stops only; colour decision and sale are at the same ms) | +162 | +255 | 0 | +162 | 0 |
| take filled in one and not in the other | +75 | +81 | 0 | +71 | 0 |
| unexplained (no engine row, other exit kind) | -1 | +8 | 0 | -1 | 0 |
- By lot size, v4 | C $: under 100 $ -25 | -51; 100-300 $ -414 | -648; 300 $ and more -733 | -1716.
- By spread at the decision: under 10 bps -276 | -625 (-11 | -9 bps); 10-30 -382 | -924 (-13 | -14); 30 and more -489 | -816 (-35 | -34).
- By span: Feb-Jul -454 | -1103; Aug-Sep -410 | -769; 1 Oct - 18 Dec -294 | -536; later -13 | -7. Fees are the same in both.
## Which reader is right (spec v14, two live lots)
- Limit at the stop: the engine is spec 9A, the reader's is its simplification. Print of the ms and the book: the engine by 11.4 / 9A.
- Lot 1 (MAGMAUSDT 1.01 14:08, stop 3.29404): exchange 3.34131 (our limit at the level, marketable), engine rule 3.33758 (-11 bps),
  reader 3.34364 (+7 bps): all 18 bps between the readers are the print of the ms.
- Lot 2 (2.01 04:33, colour): take 3.34860 at +441 ms in both rules and on the exchange. Colour: engine 3.33711, reader 3.33712 (takers
  at 890), exchange 3.33756 at 877 (1.3 bps better, real road about 2 ms). Bar end from the bot's grid, MACD not recomputed. **Two
  lots decide nothing about the level of the cost;** the live fills beside the backtest do.
## The repair and the corrected year
The reader's `lim` arm got the engine minus `ctl-walk` (our own closing) on top of its limit stop: the limit counted twice. `anchor.rs`
now reads `ctl-lim`. So of the 902 $ (v4, reader 5517 against 4615) **674 was this
count, 228 is the engine against the reader** (C: 1132 and 489 of 1621). Of the parts: time +162, real by the spec the book and the print. 1.02 - 31.12.2026, one 500 $ deposit: fall % / R:R / $ / lots (modelled; `exit-gap/parts-rows.tsv`, `every-rows.tsv`).

| base | version 4 | C | C half |
|---|---|---|---|
| before (rules mixed), year | 8.27 / 1.80 / 4615 / 2153 | 9.69 / 1.68 / 8334 / 4277 | 7.35 / 1.80 / 7390 / 4268 |
| **repaired, year** | **7.39 / 1.87 / 5289 / 2134** | **8.65 / 1.74 / 9466 / 4263** | **6.77 / 1.85 / 8188 / 4265** |
| repaired, Feb-Jul | 7.39 / 1.88 / 3376 / 1272 | 6.16 / 1.76 / 6974 / 2751 | 6.43 / 1.89 / 6125 / 2752 |
| repaired, 1 Oct-18 Dec | 5.41 / 1.94 / 979 / 359 | 5.20 / 1.87 / 1202 / 586 | 3.83 / 1.97 / 961 / 590 |
| engine's exit on every lot: year | 11.09 / 1.82 / 4367 / 2156 | 11.41 / 1.71 / 8015 / 4286 | 7.71 / 1.80 / 7140 / 4280 |
| same: Feb-Jul; 1 Oct - 18 Dec, $ | 2979; 654 | 6146; 848 | 5498; 741 |

**The repaired base rests on one old skip:** where the exchange's stop closed a lot and the engine's exit is over 1 % worse, the reader's
stays (155 v4 lots, -949 of the -1172 $ raw gap). The stored engine tables have no stop resting on the exchange: what it saves is the
reader's word alone. Without the skip: -922 $ (v4), -1451 (C), falls to 11 %.
## Selling better (PS-1582, registered before the run): the colour sale in parts
| $ against today's sale (year; Feb-Jul; 1 Oct - 18 Dec) | v4 | C | C half |
|---|---|---|---|
| **two halves 100 ms apart (main)** | -4; -1; +7 | +18; +7; +7 | +16; +8; +6 |
| two halves 250 ms | +26; +5; +7 | +41; +22; +6 | +26; +15; +3 |
| three thirds 100 ms | +17; +5; +10 | +38; +19; +9 | +27; +14; +9 |
| parts by the last second's prints | -7; +1; +1 | +11; +7; +0 | +11; +7; +1 |
The main cell passes the registered rule (falls within 0.06) and is worth nothing. The engine's book walk by size over 25 $ is 8 $ a year
of the colour sales: splitting keeps at most 3 $ of it (size bound).
## H-661 when a maker's fill does not pay the walk
Main cell on the repaired base: v4 7.39 / 1.87 / **5302 $** (+13; Feb-Jul -3, Oct-Dec +8), C 8.73 / 1.74 / **9469 $** (+3; -10, +5).
Added for the filled share: the book part +61 | +102 $, or the whole market-side difference (print, book, charge) +104 | +176 $ (raw lot $).
**Together +74 ... +117 $ (v4), +105 ... +179 $ (C) a year** (was +22 | +10 on the old base); ceiling 417 | 666 $.
How: `xdoor gap` + `gap-sum`, arms `xdoor/parts.rs`, `anchor every`; glue `tools/p42/tk1129/exit-gap.sh gap|parts|year|every`.
