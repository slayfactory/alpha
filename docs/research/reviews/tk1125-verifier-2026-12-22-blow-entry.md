# TK-1125 verifier: `t3/tk1125-blow-entry` (22.12.2026)

Head `30b433c363c04b9bdbc7cf14ec0ce86663636752`, whole branch against master `0f54c1f2f`: 10 files, +2 068 −64 on the merged tree. **Verdict: LAND for the code (keys off by default). Two things stand before the registered run PS-1464: its gate (a) is not met as written, and `b2` must not be read yet.**

## What holds
1. **Keys off = the reference, byte for byte.** `equiv.log`: 48 of 48 files over six probes, rc 0. The binary is built from b2851ab66; the head differs from it by the card only. The reference binary is built from 1f9c5c586; master's `src/` differs from that by the one-line fix of the state-exit branch and its test.
2. **No look ahead**, by reading `blow.rs`, `gen_blow`, `wave_end`:
   - the blow compares a print with the last print at or before its time − `bw`;
   - the coin choice is the selector at the second of that print;
   - delay form: the extreme is read up to 50 ms before the order is in the book;
   - bounce form: the order stands `bf` after the bounce print; a deeper print before that moves the extreme and cancels the bounce;
   - the wave is asked at the last extreme and is a bar close; the order is gone `bf` after it.
   On the stored gate tables (11 240 filled orders in two passes): 0 filled before they were in the book, 0 bounces before the blow, bounce to book exactly 50 ms, every filled order is one lot of `fills.tsv` at the order's price.
3. **The stop is from the average.** On stored lots of single-lot positions (4 cells, no netted lot): all 333 stop exits had reached 5 % from the entry; of 1 646 other exits 3 had touched it, 0 in the wave cell (not traced; an exit order already in flight is the likely cause). In the two cells with a second order 5 of 244 stop exits do not fit the average I rebuild; the finding below explains such cases, I did not trace each.
4. **Gate against the scan, my own pairing:** 364 of 364 scan trades at the same millisecond, both sides (167 buys, 197 sells); scan +1 110 $, engine +1 087 $ on the pairs. `E1` with the state key = `E1`, cell 4030 = the stored run (4 043 lots): equal.
5. GC and Quality: success on the head SHA. Merge with master, with the hook branch and with the protocol branch: clean.

## Findings
1. **Gate (a) of PS-1464 is not met as registered.** It asks ≥ 97 % of BOTH lists and dollars within 2 %; "A failed gate = no reading". Measured: 100 % of the scan, **91.7 % of the engine (33 extra, −47 $), dollars −2.1 %**. The card says so and gives the cause: the engine's rule P waits for a new cross (`В-354`), the scan arms on any bar in favour; with the engine's arming the scan finds 397 of 397 (the executor's replay, not repeated by me). The cause is good, the registered text is not changed by it. Before the run: an amendment in the Chronicle.
2. **`b2`: the second order can fill after its first lot is gone.** `gen_core` takes the second order back only by the first lot's own exit order; the netting of `np=1` runs after the whole pass. So when an opposite blow has netted the first lot, the second one still fills and is a naked position; its stop also counts the closed lot in the average. Stored gate tables without LYN:

   | cell | second lots | after a netted first lot | their $ | cell $ |
   |---|---|---|---|---|
   | gate 7, 5 | 214 | 10 | −30 | +1 822 |
   | gate, 5 / 6 | 363 / 363 | 20 / 33 | −25 / +21 | +1 577 / +2 165 |
   | gate, 7 / 8 | 369 / 369 | 24 / 36 | −77 / −155 | +1 295 / +1 661 |

   No cell of the registered run uses `b2`, so it does not block. Fix it, or write it in the card, before any `b2` cell is read.
3. The card's "Netting" line should name this case.

## What the 18 open mutation checks leave unproven (by reading the tapes; not run, except 5 on a toy copy of the rule)

| mutant | what the tapes show |
|---|---|
| a touch fills · life 10 ms longer · quiet off by one · second order sent though beyond · average not read again · no stop from the fill print · second order outlives the first (by its own exit) · shares the ladder's ledger · `bb` not printed · no flight on the cancel · no flight when sent · wave not started again (bounce form) · the engine's wave never ends · 1-s move from the reference print | a tape has the very numbers that would change: 14 would be caught |
| **no new bounce after a deeper extreme** | **survives.** `a_bounce_arms_the_order_and_a_deeper_extreme_in_flight_asks_for_a_new_one` gives the same fill with and without the reset. One print more, (2 350, 92.9), tells them apart: no fill with the rule, a fill at 93.0 without it |
| `sr=a` keeps the old trigger time | a tape was written for it; I cannot tell by reading that it fails |
| the cap's matching print ignored | caught in the delay form, no tape for the bounce form, which is the form of the protocol |
| gone reason not written | `filled`, `wave`, `not sent` are asserted; `clock`, `refused`, `position left` are not |

- **No tape has a sell-side blow:** the helpers keep or assert buys only. The sell side rests on the gate (197 pairs at the same millisecond), not on a test.
- For the protocol's cells the bounce reset and the sell side are shown by the gate with the scan, which has the same rule. The gate cannot show a rule that both share wrongly.

Not checked: the ladder state columns `lad_*` against an independent count (the card says they have no tape); `ba=0` on real data.

Scope vs owner words: «искать взлом рынка в другом месте, либо в этом со стопом» - the entry without the ladder, with a stop or without, can now be run; «все долэно быть на раст» - the entry, the stop and the order log are Rust. No result is claimed.
Speed first: no engine run by me; stored tables only. The open tapes are two short ones (bounce reset, a sell) and cost a compile, not a run.

LAND t3/tk1125-blow-entry 30b433c363c04b9bdbc7cf14ec0ce86663636752
