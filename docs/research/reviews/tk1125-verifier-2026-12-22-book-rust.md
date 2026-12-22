# TK-1125 verifier: `t3/tk1125-book-rust` (22.12.2026)

Head `ddc7c63331a006aa372e5d881189d8c2e3529bb3` (code 10e5dd842, binary `alpha-wickentry.9c8f4101` on srv). 18 files, +4 954 lines, all Rust. **Verdict: RETURN.** The store, the exit walk and the reading are right: every number I counted again agrees. What is wrong is the new part for the taker entry: three errors in money or R, one way the key can get into an error text, and a one-line conflict with master. None of them touches the distance reading (PS-1465), which uses neither `--entry taker` nor `--risk`.

## To fix
| | where | what | size, measured |
|---|---|---|---|
| 1 | `src/wickentry/mod.rs` | conflict with master: `pub mod blow;` against `pub mod book;`, both stay | one line |
| 2 | `taker.rs` `size_from_risk` | every lot gets the full size, also one that the volume cap filled only in part: 100 $ filled becomes 467 $. The follow protocol says «the volume cap is read at 500 $» | gate file of `t3/tk1125-blow-follow`: 396 of 3 427 orders were filled for less than 467 $. One deposit, model price, cell 1: −4 091 $ by the code, −3 504 $ with no more than was filled; cell 2 −2 772 / −2 917; cell 0 +420 / +455 |
| 3 | `taker.rs` `walk_entries` | a lot closed by an opposite fill (`how` 21) is taken for a maker exit: engine price, 1.4 bps, no book. With taker entries the closing order is a taker's; the engine itself charges the pair 7.0 + 0. The depth is put on the zero leg, which one deposit never takes | 47 of 1 757, 13 of 1 299 and 3 of 419 trades leave with no depth and 2.1 bps too cheap; the pair together pays 9.8 bps in place of 7.0 |
| 4 | `walk.rs` column `r`, `risk_summary` | R = $ / risk. The protocol: R = the result / the planned loss of the row, 2.85 $ for the 0.5 % stop, where 500 $ cuts the size | R of the 72 map cells with that stop is 1.75 times too small |
| 5 | `fetch.rs` `from_env` | a key that is not valid UTF-8 is printed whole in the error («environment variable was not valid unicode: "…"»). Tried with a dummy value | rare (a stray byte in the key file), but it is the one way out for the value |

Fixes: 2. `size = min(size, l.notional())`, with a test of a 100 $ lot. 3. With `Entry::Taker` a `how` 21 lot walks the book at `t_out` and pays 3.5 bps; its zero leg (`t_in = t_out`, `how` 21) is 0 $, has a status of its own and is not offered to the deposit; test: the pair = 7.0 bps and one depth at each end. 4. Divide by `size × (stop + both fees)`. 5. `.map_err(|_| anyhow!("{KEY_ENV} is not set or not text"))`.

## Needed by the follow protocol before its step 2, not there yet
- The row «both ends, the exit walks 500 $ deeper» (gate (c)): `book walk` has no such option.
- The widened band: `read.rs` holds 2.93 as a constant. That is the factor of the distance scan (456 cells). The follow run asks for sup-t over 216 cells and 2 sides: a flag, or the `wide_*` columns are not used there.
- `--stop-pct` is one number a call: one call for each stop.

These three may come in the same head or in a later one; the reading of step 2 waits for them.

## What holds
1. **Replay.** 3 000 random stored moments asked again: each equals the state at its last message (age 0) and the stored answer; 1 ms before that message the state is another one in 2 998. So nothing later is in the book. `store.rs` and the row-by-row replay agree in the tests over many segments, windows, ties, a second snapshot and breaks; the card's 417 733 rows against the Python reader stand as the executor's.
2. **Outside the kept minutes.** A moment 20 minutes before a window: the hour is asked from the vendor (here refused, no key), exit code 1, the store file untouched. `answer` refuses such a moment too. 404 on a known hour is an error, not an old answer.
3. **Exit walk.** Without the flags: 17 987 lots of the distance twins on grid 0, table and summary byte-equal for the binaries 7d581d3c, 93a5454a and 9c8f4101; `book moments` equal too. No part lot, frozen book or maker exit is lost: 251 371 lots = 250 381 walked + 798 frozen + 192 maker.
4. **Taker walk with `--risk 5 --stop-pct 2`,** my own arithmetic over the bands, 2 642 lots of cell 6118: real $, the lot alone, entry price, both costs and R agree on 2 632; 594 lots belong to orders of several lots; 8 are frozen at one end or both and rightly have no real price; 2 are the netted pair of point 3.
5. **`book read`.** Run again: all eight tables and `read.md` byte-equal to `read2/`. My own count of one 500 $ deposit for D0, D1, D6 by side: $, trades, ratio in $, differences, widened bands and way back agree (way back +154.79 / +153.34 / +171.40 $ = the critic's 155 / 153 / 171); band ends within 5 % of the width with my own random stream. The twin key has 0 duplicates in 251 371 lots.
6. **Key.** Header marked sensitive, URL taken off the errors, HTTP errors carry the code only; no assignment of it in the logs, lists and scripts of the two directories (searched by name; I did not load the value). 429, 5xx and any other failure: 3 tries with pauses, 2 more in the decoding thread, then a loud error; `book walk` writes nothing then. A cut file fails in zstd, parquet or the checksum.

## Worth a line in the card
- Chain breaks: 0 in 6 674 hour records, so the rule is proven by tests only. `book walk` does not look at `sgap`: a lot after a break would count as walked. Print the count.
- A 404 is kept for ever (`.missing`): an hour asked before the vendor has published it stays missing.
- `X-API-Key` is a header of ours, so `reqwest` does not take it off when a download is redirected to another host. Whether the vendor redirects I did not test.
- `--entry taker` on a ladder of resting limits is not a real price of those fills (cell 6118: 10 277 $ lost at the entry): only for cells that enter at market.

## Checks
GC and Quality success on `ddc7c633`. `kb.py check` on the branch: 0 errors. No Python in the branch. No download, no engine run; the walks ran on stored hours without the key. My directory on srv is removed.
Speed: 8 784 moments of 1 196 stored hours in 3.1 s on 2 threads. The two missed targets (34 s for 10 s; 1.1 s CPU a fresh hour for 0.1 s) are said in the card.

Scope vs owner words: «все долэно быть на раст» - met; «сразу для стаканов супер турбо ускорение» - the first list 2 101 s in Python, all lists 34 s here; «если у нас 5% стоп у нас должна быть сниженная позиция» - there, wrong for part fills (point 2)
Speed first: stored hours and tables, seconds a check; no engine run.

RETURN t3/tk1125-book-rust ddc7c63331a006aa372e5d881189d8c2e3529bb3: conflict in `mod.rs`; size of part fills; netted exits of taker entries; R by the planned loss; key in an error text

## Re-check: head `3e7a7eb4c38214c60485c213ad758ad79c4d1fc0` (22.12.2026)

**Verdict: LAND.** All five faults are gone, the three additions count right, nothing changed without the flags. GC and Quality green on this head; no conflict with master 4a05977c6, card check of the merged tree 0 errors; no conflict with `t3/tk1125-risk-reward` or `t3/tk1125-blow-follow` either. Binary `alpha-wickentry.50d456e2` is built from d2962c2d9 (cache key found again from its files); the head differs from it by one import line of the tests.

**The five faults**
| | result |
|---|---|
| merge | `pub mod blow;` and `pub mod book;` both stand |
| part fills | never sized up. Gate cell 1 of the follow branch, one deposit, model price: −3 635 $ by the old binary, −3 507.44 $ by the new one, −3 507.44 $ by my own count (1 665 trades); cells 0 and 2 equal to the cent too. The gate file was run again since my first record (1 704 lots, not 1 757), so −4 091 / −3 504 belong to the old file |
| netted exits | walk the book at `t_out`, 3.5 bps; the zero leg is `zero_leg`, 0 $, not offered to the deposit: 17 pairs, all right |
| R | $ / (size used × (stop + both fees)), in the column and in the summary |
| key | not in the text for a value that is not text (tested on both systems); redirects are followed by hand and the key goes only to the same scheme, host and port. Read, not tried against the vendor |

**My own count over the depth bands:** 36 734 lots (cells 6117 – 6121, grids 0 and 500, stops 0.5 / 0.5 / 1 / 2 / 5 from one `--stops` table): size, R, entry price, net in bps and $, the lot alone, and the three values of the exit 500 $ deeper: 0 differences. A cell with `-` or without a row stops the run.

**Without the flags, old binary (9c8f4101) against new:** `book walk` of 17 987 lots, its summary, `book moments` (plain, and with `--exit-add-ms 100`): byte-equal. `book read` on 251 371 lots: eight tables and `read.md` byte-equal to `read2/`.

**`--sup-t`:** 2.484 (all grids) and 2.510 (0+500) for the ladder set of the 14 distance cells × 2 sides; my own draws give 2.44 – 2.48 and 2.48 – 2.54. It is the largest deviation UPWARD at 97.5 %; both ways at 95 % would be 2.59 – 2.65. For «is the lower end above 0» the upward one is the right one. `--wide-se` and `--sup-t` exclude each other; `--deeper` on a walk without the columns stops.

**Chain breaks: print the line always.** The count is right (128 moments marked by hand → 50 lots, my count 50). But a missing line says the same for «0 breaks» and for «this binary does not count». Not a reason to hold this head: the card says when it is printed. It goes into the next head that touches `walk.rs` (`t3/tk1125-rr-read`): drop `if broken > 0`. The summary then gains one line, the tables stay.

**Texts, once, word for word** (none corrects a false sentence)
- Card, chain breaks, together with that change: «`book walk` always prints the count of walked lots priced after a break, 0 included; the table does not name them.»
- Card, `--exit-deeper`: «The entry stays as it is; a maker exit and a zero leg keep their price.»
- Card, `--sup-t`: «Upward deviations only (97.5 %), over the levels; the differences (`diff_wide_*`) take the same factor.»
- Card, gates, a new row: «new flags and the five fixes | verifier's own count over the bands, 36 734 lots of the distance twins: 0 differences; without the flags walk, moments and reading byte-equal».
- Card, `one500`: «Positions stand at once while their sizes fit into 500 $.»
- Follow protocol § 2: it says «One position at a time on the account»; the reader lets a second one in when both fit. At a 2 % stop (242 $) that is 2 of 421, 13 of 1 677 and 7 of 1 279 trades of the gate cells, at 1 % none or one. Text: «One deposit of 500 $, first come: a second position is taken only while both sizes fit into it (stops of 2 %: under 1 % of the trades).»

Before step 2 of the follow run: the hours of its entries are not in the store (the walk of its gate cells asks for the key), so `book moments --entry taker` and a download come first.

Scope vs owner words: «все долэно быть на раст» - met, no Python in the branch; «если у нас 5% стоп у нас должна быть сниженная позиция» - met, part fills included.
Speed first: stored hours only, no download, no engine run; 12 872 moments answered in 4.5 s.

LAND t3/tk1125-book-rust 3e7a7eb4c38214c60485c213ad758ad79c4d1fc0
