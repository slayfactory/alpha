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

## Store format (`<store>/<COIN>/<YYYY-MM-DD-HH>.bk`, version 1; `.missing` = HTTP 404)

Integer ticks and lots (exact decimals), message times as ms deltas, side in a bit, snapshot clears, chain-break times; segments of ≥ 8 192 rows (and ≥ 4 × book levels) with the full book as checkpoint, each block zstd-1; CRC of the head and of every segment; file length in the head; written under a temporary name, then renamed; read by mmap.

## Conventions and limits

- Moments of engine fills: the stored `t_out_ms` (the print that filled the order; the engine's 100 ms is inside). `--exit-add-ms` shifts it.
- Lot size = the size column of the fills file (`size_usd` / `lot_usd` / `notional_usd`) when it has one; else `net_usd / net_bps` (500 $ for a full lot, less for a part lot of the fill cap); 500 $ when the net is 0. Owner: «если у нас 5% стоп у нас должна быть сниженная позиция …».
- `book read`: % is of a 500 $ deposit; the deposit set lets positions stand at once while their sizes stay within 500 $; win share, mean win / loss % and their ratio by side and month. Owner: «соответствующий риску профит должен быть …».
- Maker exits (`how` 0, 21) are not walked. Frozen book = last message older than 2 000 ms.
- Real price of a book moment is the book of the vendor at that ms: no queue, no own impact on later levels.
- `book read` without `--orders`: a fill holds the deposit (the protocol wants the sent order to hold it).

## Gates

Not measured yet.

## State / next

Code of items 1–6 and the store (item 7) is written; compile on srv and GitHub CI in progress. Next: fix CI, gate a (stored answers), store timings and size (50 hours first), streams 8 / 16 / 32 / 64, gate c, item 6 gate.
