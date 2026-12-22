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
| `book read --walk W --out DIR [--control CELL] [--block 3day\|day\|coin-day] [--orders blow-orders.tsv]` | `cells.tsv`, `months.tsv`, `reinvest.tsv`, `read.md` |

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
- `book read`: % is of a 500 $ deposit; the deposit set lets positions stand at once while their sizes stay within 500 $; win share, mean win / loss % and their ratio by side and month. Owner: «соответствующий риску профит должен быть …».
- Maker exits (`how` 0, 21) are not walked. Frozen book = last message older than 2 000 ms.
- Real price of a book moment is the book of the vendor at that ms: no queue, no own impact on later levels.
- `book read` without `--orders`: a fill holds the deposit (the protocol wants the sent order to hold it).

## Gates (22.12, srv 8 cores, 6 threads, others running)

| gate | result |
|---|---|
| a: `book quotes` against the Python reader's stored answers | 200 hours, then all 2 361: 417 733 rows, 32 columns, 0 differing rows, largest relative $ difference 0 |
| b: all stored lists from the store | 35 s the pass, 43 s with the output (load 13 - 15); Python 2 101 s for the first list alone; target 10 s not reached (before the sorted-vector replay) |
| b: a fresh hour | 0.27 s wall, 1.1 s CPU an hour (1 850 hours, load 6 - 18); Python about 0.9 s wall; target 0.1 s CPU not reached: decode and encode are the cost |
| streams | 8 / 16 / 32 / 64: 4.3 / 4.7 / 3.3 / 3.4 hours a second, no 429 or 5xx; 16 is the default, the CPU is the limit |
| store size | 2 361 hours: 13.6 GB (limit 15), 29 GB free |
| c, 6 | not run yet |

## State / next

Items 1 - 5 and the store are built and pushed; `book read` (item 6) is written and not yet run on data. Next, in the coordinator's order (22.12):

1. `book walk` over `/data/tk1125/keep-distance/prereg/p{0,250,500,750}/fills.tsv` (cells 6100 - 6113 = D0 - D12, D14; LYN already out); unknown books at most 5 %. Keep the store under 15 GB.
2. `book read` rewritten to print § 3 of `macd-exit/distance-prereg.md` (branch `t3/tk1125-blow-amend`), pairs (cell - base) from a small file, input = a table of trades; output `/data/tk1125/keep-distance/read/`. No run dollars in a card or message.
3. Gate of `book read`: the critic's stored trades (`/data/tk1125/critic-dist/r2.py`, `r4.py`, `dist.pkl` + `fills.pkl`): D1 - D0 +746 [501..1 002], D6 - D0 +557 [362..750] on grids 0 and 500, points to the dollar, bands within 5 %.
4. Gate c: `gatec.py` in `/data/tk1125/book-rust/` (moments `m-4034.tsv`, answers `q-4034.tsv` are there; run `book walk --fills .../two-set/p0/fills.tsv --cells 4034 --books q-4034.tsv`).

Build: `BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/book-rust/alpha-wickentry build`. Key: `set -a; . /root/.chft.env`.
