# TK-1125 one position per coin (`onepos`): money equals `ctrl-live`, exit messages halve (executor, 19.12.2026)

Owner words: «по факту все отдельные»; «Центр, как сейчас» (ONE exit order for the whole position at the live centre, re-placed on each add; no take from the average entry); before it «и если у нас открывается новая сделка на открытую - то это не отдельная сделка а одна, с ведением позиции». Design and pre-registered reading E0 / E1 / E2: `design.md` (f18b7673c; nothing run when it was written). Decision: В-341 addendum. Trial count 1, noise 0 (deterministic, same fills, same tape); both months were read before (A = base month, B = R7's month); the per-coin pre-registration (PS-1423, L-1021) was in the Chronicle before the 16-part run, the coordinator's release of month B for per-coin money.

## Result (measured, srv, stored fills of 16 parts = 2 months × 2 bases × 4 phases, one cell pair per part)

Thesis of the brief — «`onepos` with one exit order at the live centre equals `ctrl-live` money to the cent on all 16 parts and needs fewer exit messages»: **met on both counts, 16 of 16 parts** (money: 0.00 $ on 902 of 902 coin-parts; exit messages V −47.9 … −54.2 % per part). Not a critic verdict: a count over stored rows, to be read by the critic before it is called settled.

- **E0 equal.** 21 711 of 21 711 per-fill rows (exit print, time, price, how, net bps, mfe, mae) of `ctrl-live-onepos` are bit-equal to `ctrl-live`; 0 close, 0 different. Net money per coin-part: **max |Δ| = 0.00 $ on 902 coin-parts** (month A 22 849.82 $, month B 12 556.18 $ in both cells and in the position book, `pos.f64`); largest MTM and realised drawdown difference 0.000000 pp. The reading of `design.md` § 3 labels this **E0: the thesis «one position changes money / drawdown per coin» is shown wrong at this definition — the unit changes, the money does not** (a label, no closure, В-282): every stack of 2+ fills exits at one print (5 349 of 5 349, `e0audit.md`), so one order at the live centre moves the same coins at the same price as N orders.
- **Positions.** 11 906 positions from 21 711 fills (54.8 %); the largest open size 10 lots (5 000 $; `1000000BOBUSDT`, B-r2-ph500); 742 of 902 coin-parts hold 2+ lots at some instant. Identity (engine, not a result): positions = per-window stacks of `ctrl-live` on every coin-part (0 coins differ). Stacks counted across windows are 11 873: **33 stacks span two windows** (32 coin-parts), and windows are walked one at a time in both modes, so they are 33 positions more; the fills of those stacks (174) exit at one print too.
- **Exit order messages** (Binance units of `latency-msgs-prereg.md` v3, § 6, branch `t3/ab3231f6`: **V = place + amend**, single calls, cancels not counted; an exit ends in a fill, so no cancel is sent), per-fill (`ctrl-live`) → one order per position (`onepos`), sums over the 8 parts of a month:

| month | places | amends | V total | max peak V10 | max peak V60 | 10-s buckets over 300 | minutes over 1 200 |
|---|---|---|---|---|---|---|---|
| A 14.10–13.11 | 11 987 → 6 423 | 954 466 → 445 638 | 966 453 → 452 061 | 120 → 30 | 720 → 180 | 0 → 0 | 0 → 0 |
| B 14.09–13.10 | 9 724 → 5 483 | 665 674 → 325 233 | 675 398 → 330 716 | 180 → 40 | 1 078 → 239 | 0 → 0 | 0 → 0 |
| both | 21 711 → 11 906 (−45.2 %) | 1 620 140 → 770 871 (−52.4 %) | 1 641 851 → 782 777 (**−52.3 %**) | 180 → 40 | 1 078 → 239 | 0 → 0 | 0 → 0 |

  The thesis «needs fewer exit messages» holds on every one of the 16 parts (V total −47.9 … −54.2 % per part, peak V10 −75 … −81 %, peak V60 −75 … −83 %; `data/msgs-table.md` has every part and cell). Per part, per-fill → one position:

| part | fills | positions | places | amends | V total | peak V10 | peak V60 |
|---|---|---|---|---|---|---|---|
| A-r2-ph0 | 1526 | 834 | 1526 → 834 | 129026 → 60104 | 130552 → 60938 | 120 → 23 | 720 → 133 |
| A-r2-ph250 | 1595 | 841 | 1595 → 841 | 126015 → 58691 | 127610 → 59532 | 120 → 24 | 720 → 134 |
| A-r2-ph500 | 1612 | 835 | 1612 → 835 | 131622 → 60209 | 133234 → 61044 | 100 → 20 | 574 → 120 |
| A-r2-ph750 | 1576 | 842 | 1576 → 842 | 131542 → 60792 | 133118 → 61634 | 120 → 30 | 720 → 180 |
| A-r3-ph0 | 1359 | 759 | 1359 → 759 | 108226 → 51148 | 109585 → 51907 | 120 → 23 | 720 → 120 |
| A-r3-ph250 | 1440 | 775 | 1440 → 775 | 106870 → 51763 | 108310 → 52538 | 110 → 23 | 660 → 120 |
| A-r3-ph500 | 1450 | 767 | 1450 → 767 | 109363 → 51526 | 110813 → 52293 | 100 → 20 | 574 → 120 |
| A-r3-ph750 | 1429 | 770 | 1429 → 770 | 111802 → 51405 | 113231 → 52175 | 120 → 24 | 720 → 126 |
| B-r2-ph0 | 1242 | 701 | 1242 → 701 | 86142 → 43045 | 87384 → 43746 | 180 → 40 | 1078 → 238 |
| B-r2-ph250 | 1304 | 721 | 1304 → 721 | 98076 → 45117 | 99380 → 45838 | 160 → 30 | 960 → 180 |
| B-r2-ph500 | 1264 | 712 | 1264 → 712 | 87489 → 42883 | 88753 → 43595 | 160 → 40 | 959 → 239 |
| B-r2-ph750 | 1307 | 720 | 1307 → 720 | 92397 → 42613 | 93704 → 43333 | 160 → 40 | 959 → 239 |
| B-r3-ph0 | 1108 | 633 | 1108 → 633 | 69744 → 36291 | 70852 → 36924 | 180 → 40 | 1078 → 238 |
| B-r3-ph250 | 1188 | 677 | 1188 → 677 | 83881 → 40846 | 85069 → 41523 | 160 → 30 | 960 → 180 |
| B-r3-ph500 | 1133 | 652 | 1133 → 652 | 72475 → 37089 | 73608 → 37741 | 160 → 40 | 959 → 239 |
| B-r3-ph750 | 1178 | 667 | 1178 → 667 | 75470 → 37349 | 76648 → 38016 | 160 → 40 | 959 → 239 |

## One caveat that changes the reading

Only the **exit flow** is counted (X-place + X-amend). The entry flow (E-place / E-amend / E-cancel of the rungs) is the same in both modes and is **not** in these numbers, so the account's total is higher than shown; the exit flow alone already reaches 1 078 of the 1 200 per minute (90 %) in month B at `ctrl-live` and 239 at `onepos`. An add to an open position counts as one amend (a change of size at the same order; if the venue needed cancel + place it would be two messages, not counted here). V-batched and the UFR / GCR columns of the prereg are not computed here.

## How the equality was reached (a defect of our comparator, not of the walker)

The first `onecmp` pass showed 10 different rows and 6 coin-parts with |Δnet| > 0.005 $ (THEUSDT 0.28 $, BLESSUSDT 22.69 $, TAUSDT 0.77 $ and their twins). Every one sat on a key `(coin, D, src, ie)` shared by two or three fills (several rungs filled at one print, one `ie`, different entry prices): the join kept the last `onepos` row for all of them and summed the second cell's money through the join. In the same pass the position book (`pos.f64`) already equalled the `ctrl-live` lot money to the cent on those coin-parts (51.1291 $ = 51.1291 $ on THEUSDT A-r3-ph0, 7.6976 $ = 7.6976 $ on BLESSUSDT B-r3-ph500, 136.4467 $ = 136.4467 $ on TAUSDT A-r3-ph750), so the walker was right and the instrument was not. Fix: the key carries the occurrence number inside its cell, the second cell's money is summed over its own rows; the pass was rerun from the walks with the rebuilt binary (final numbers above; the first pass is not used). One more difference was a counting rule, not a result: positions against stacks counted across windows differ on 32 coin-parts, which is the 33 two-window stacks above; the comparison column is now per-window stacks (and the cross-window count beside it).

## What was run

- Build `/data/tk1125/one-position/bin/alpha-wick` md5 `701b42cf31ef8bbed0fff95ae101ffc0` (srv); cells `data/cells2.tsv` (`ctrl-live` and the same row as `ctrl-live-onepos` with the trailing field `onepos`, md5 `41601057…`); driver `tools/p42/tk1125/run_onepos.sh all` (one `systemd-run` unit under the engine lock, `MemoryMax 40G`, 8 threads), the 16 walks with `--exit-msgs`, then one `alpha-wick onecmp` over all 16 parts in one process.
- Tests: `bash tools/vps-check.sh <tree> test wickwalk` — 83 passed, 0 failed (run on the tree with `onecmp` wired, before the comparator fix); `test position_tests` — 6 passed (the equality with `stack_walk` lot by lot and in the equity of the marks on 5 random tapes, two fills → one position, an opposite fill reduces, two positions, buffers sized once, the cell mark parse); clippy `-D warnings` (all targets, srv, exit 0) and `rustfmt --check` on the final tree; `kb.py check` and `chron.py check` in the card. `onecmp` has no unit test of its own (the 16-part run is its check).
- Outputs here: `data/compare.md` (per part: bit-equal rows, differences, coins, the identity columns), `data/compare-coin.csv` (902 coin-parts: fills, stacks, per-window stacks, positions, largest size, net and drawdown of both cells in % of the coin's capital and $, the position book $), `data/compare-fills.txt` (empty: no row differs), `data/msgs-table.md`, `data/wall.txt`, `e0audit.md`.
- Wall (measured, srv, 8 threads, engine lock held): the 16 walks 4.4 – 9.2 s each, **99.3 s in all** (two cells per part with the exit-message counter and the position marks); `design.md` § 4 modelled ≈ 30 s from 1.23 cell-walks/s, so the walks ran about 3.3× over the model (not profiled; nothing here depends on it); `onecmp` over all 16 parts in one process **0.3 s** (base 0.5 s, the `e0audit` over 16 parts).

## Not done, and what comes next

- The tab layer «Фитили · одна позиция» (one row per position, average entry, size, ONE exit) is not built: the owner's «go, minimal» of this brief did not include it. The data is in `pos.f64` of each walk (`POS_COLS`).
- Cross-window adds are not merged into one position (deviation, `design.md` § 1 had it as an option): 174 fills in 33 two-window stacks, all of them exit at one print, so money is unchanged.
- Entry flow of the account is not counted here; adding it to the exit flow is the step that answers whether the exchange limits are met by the whole account at `onepos`.
- At merge with the tab branch the two В-341 files add/add: keep the tab branch's text and this branch's addendum.
