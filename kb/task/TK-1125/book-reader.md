# TK-1125: the vendor's order book in Rust (`alpha-wickentry book`)

Owner: «я писал всё в раст» · «Попробуй взять из hft какого то там подрядчика. У нас ключ есть сравни с бинансом» · «Cryptohftdata вроде» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · 22.12: «брат у нас конвенция скорости. все долэно быть на раст за исключением мелких скриптов который не влияют ни на что» · «сразу для стаканов супер турбо ускорение иначе нет смысла никакого».

Branch `t3/tk1125-book-rust`. Code: `src/wickentry/book/` (subcommand `book` of `alpha-wickentry`).

## Commands

| command | what it does |
|---|---|
| `book store --list L [--store D --threads 6 --streams 16]` | every listed coin-hour not in the store: one download, written in the compact form |
| `book quotes --list L --out O [--info I --store D --threads --streams]` | answers each moment; a missing hour is fetched, stored and answered in the same pass |
| `book moments --fills F… [--have O…] [--cells] [--exit-add-ms 0] --out L` | moments a stored run needs: every taker exit (`t_out_ms`) and the first fill of every position |
| `book walk --fills F… [--books O…] [--store D] --out W [--cells]` | exit price through the real depth; a summary per cell |
| `book read --walk W… --out DIR [--cells C] [--first-lots F…] [--block 3day\|day\|coin-day] [--orders blow-orders.tsv]` | `levels, months, tails, beyond, wayback, unmatched, hold, worst` (.tsv) and `read.md` |

Key: environment `CRYPTOHFTDATA_API_KEY` only (srv `/root/.chft.env`), needed only when an hour is fetched. Default store: `/data/tk1125/book-store`.

## Columns

- List: `coin <tab> ms UTC`.
- Quotes: `T, bid, ask, age, sgap, b0.05 … b10, a0.05 … a10, coin` (as `obq_b.py`); `NaN` row = unknown.
- Info: `coin, h, st (ok / no snapshot / missing / error: …), gaps, bytes`.
- Walk: the lot (`file cell phase job coin pos lot sd rung t_in_ms p_in t_out_ms p_out how notional_usd`), `status` (walked / maker / no_answer / no_book / frozen), `age, real_px, real_net_bps, real_net_usd, net_bps, net_usd, solo_real_usd` (the lot walked alone), `mfe_bps, mae_bps`.

## Store format (`<store>/<COIN>/<YYYY-MM-DD-HH>.bk`, version 2; `.missing` = HTTP 404)

Only the 15 minutes around the asked moments are kept (whole hours do not fit srv): the file lists its covered spans; a moment outside them refetches the hour and the spans are joined. Integer ticks and lots (exact decimals), message times as ms deltas, side in a bit, snapshot clears, chain-break times; segments of ≥ 8 192 rows (and ≥ 4 × book levels) with the full book as checkpoint, each block zstd-1; CRC of the head and of every segment; file length in the head; written under a temporary name, then renamed; read by mmap.

## Conventions and limits

- Moments of engine fills: the stored `t_out_ms` (the print that filled the order; the engine's 100 ms is inside). `--exit-add-ms` shifts it.
- Lot size = the size column of the fills file (`size_usd` / `lot_usd` / `notional_usd`) when it has one; else `net_usd / net_bps` (500 $ for a full lot, less for a part lot of the fill cap); 500 $ when the net is 0. Owner: «если у нас 5% стоп у нас должна быть сниженная позиция …».
- `book read`: cells file `cell, name, base (`,` between several), twin` (`-` = none); grid sets `0+500` and `all`, $ = sum of the grids / their number; sets `one500` (one 500 $ deposit, first lot of a position; positions stand at once while their sizes fit into 500 $), `one500_d13` (fills with another coin's limit resting struck out), `ladder`; 3-day blocks from 1 Oct 2026 UTC, 4 000 draws; way back = $ of trades beyond −5 % minus the same lots (coin, side, fill time, grid, rung) in the twin; a trade with no twin is counted and named. Not computed: seconds in minus (no price path in the fills). % is of a trade's own money; win share, mean win / loss % and their ratio by side and month. Owner: «соответствующий риску профит должен быть …».
- Maker exits (`how` 0, 21) are not walked. Frozen book = last message older than 2 000 ms.
- Real price of a book moment is the book of the vendor at that ms: no queue, no own impact on later levels.
- `book read` without `--orders`: a fill holds the deposit.

## Taker entries and the size from the risk (item 8)

- `book moments --entry taker`: a moment at every fill `t_in_ms` beside the taker exits. `book walk --entry taker`: the entry walks the depth of the side it takes with the lots' size (lots of one position filled at one moment are one order), 3.5 bps at both ends (1.4 on a maker exit, which keeps `p_out`); both sets of moments are answered in one pass over the hours. An unknown book at either end: no real price, the model's kept, counted. Added columns: `entry_status, entry_age, real_in_px` (`real_px` stays the exit), `entry_cost_usd, exit_cost_usd` ($ lost to the book against the engine's prices).
- `book walk --risk 5 --stop-pct 2` (or `--stops T`, a table with `cell` and `stop_pct`, so one call does all stops): every lot sized to risk / (stop % + both fees), at most 500 $ and never more than was filled; the model's $ follow; column `r` = the result / the planned loss of the lot (size used × (stop + fees): 2.85 $ for a 0.5 % stop at 5 $); the summary prints longs and shorts apart ($, R, R a position). `book read` takes these walks unchanged.
- With taker entries a lot closed by an opposite fill (`how` 21) walks the book at `t_out` and pays 3.5 bps; its zero leg is `zero_leg`, 0 $, and `book read` does not offer it to the deposit.
- `book walk --exit-deeper 500`: beside the normal exit, one whose order stands 500 $ deeper in the book (`deep_px, deep_net_bps, deep_net_usd, deep_solo_usd`); `book read --deeper` reads that row. The entry stays as it is; a maker exit and a zero leg keep their price.
- `book read --sup-t`: the widened factor = the 97.5 % quantile over the draws of the largest (draw − sum) / SE over the cells given, longs and shorts apart, per grid set and set, same blocks (printed; the protocol's 216 cells need them all in the call, else pass the factor with `--wide-se`; default 2.93). Upward deviations only (97.5 %), over the levels; the differences (`diff_wide_*`) take the same factor.
- Without the flags every output is what it was.
- `book read` also prints `win_loss_ratio_usd` (mean win $ / mean loss $) in `levels` and `months`, and the widened band (point ± 2.93 SE) of every level and difference (`wide_lo, wide_hi, diff_wide_lo, diff_wide_hi`). The reading in `read/` had the twin keyed without the rung (way back about half); the corrected one is `read2/`.

## Gates (22.12, srv 8 cores, 6 threads, others running)

| gate | result |
|---|---|
| a: `book quotes` against the Python reader's stored answers | 200 hours, then all 2 361: 417 733 rows, 32 columns, 0 differing rows, largest relative $ difference 0 |
| b: all stored lists from the store | 34 s wall, 136 s CPU on the final binary (load 5); Python 2 101 s for the first list alone; target 10 s not reached: the replay of the stored messages is the cost |
| b: a fresh hour | 0.27 s wall, 1.1 s CPU an hour (1 850 hours, load 6 - 18); Python about 0.9 s wall; target 0.1 s CPU not reached: decode and encode are the cost |
| streams | 8 / 16 / 32 / 64: 4.3 / 4.7 / 3.3 / 3.4 hours a second, no 429 or 5xx; 16 is the default, the CPU is the limit |
| store size | 2 361 hours: 13.6 GB (limit 15), 29 GB free |
| c: `book walk` against the Python arithmetic (`bookpx.px`), cell 4034 grid 0 | 4 767 lots, 4 746 priced by both, largest lot difference 0 |
| `book read` against the critic's stored trades (D1, D6 − D0, one order) | every point equal to the dollar; band widths within 5 % except D6 − D0 shorts (5.3 %; other random stream, blocks from 1 Oct UTC instead of GMT+4) |
| distance run, cells 6100 - 6113 (PS-1465), gate (d) | 177 960 lots, unknown books about 0.3 % (all frozen feeds), 17 s; twins 6117 - 6121 walked |
| item 8: walk without the flags | the distance walk's table byte-equal to the earlier one; wall 6.0 s before, 6.0 s after (store filled, load 5 - 6) |
| new flags and the five fixes | verifier's own count over the bands, 36 734 lots of the distance twins: 0 differences; without the flags walk, moments and reading byte-equal |
| item 9: `read2/` | way back on grids 0+500, one order, equals the critic's count for D0, D1, D6 by side; `levels, months, hold, tails, beyond, worst` equal to `read/` in every earlier column |

Limits to say with a number from this reader:
- Chain breaks: 0 in 6 674 hour records, so the rule is proven by tests only; `book walk` prints the count of walked lots priced after a break when there is one.
- A 404 is kept for ever (`.missing`): an hour asked before the vendor has published it stays missing until that file is removed.
- `--entry taker` on a ladder of resting limits is not a real price of those fills: only for cells that enter at market.

## The distance run's reading (PS-1465)

Tables: srv `/data/tk1125/keep-distance/read/` (cells file `cells.tsv`, walks `walk.tsv`, `walk-twins.tsv`). The first file with dollars through the real book of the run's cells, `walk.tsv`, was written 22.12 05:36:55 UTC; the first table of sums, `levels.tsv`, 05:53:20 UTC. Amendments 1 and 2 are dated by their commits on `t3/tk1125-blow-amend`. No dollar of the run is written here.

## State / next

Items 1 - 7 are built. Left over: the 10 s target of gate b (34 s; a sorted vector instead of the overlay map was measured slower, 72 against 55 CPU s on 52 218 moments, and dropped); the 0.1 s CPU target of a fresh hour. Build: `BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/book-rust/alpha-wickentry build`. Key: `set -a; . /root/.chft.env`.
