# TK-1125: August and September 2026, the inputs for one pass (В-389)

Owner: «и че за хуйня с августа по октябрь сделок нет?» · «а ты просто месяцы не грузил эти. догрузи» · «нужна максимальная правдоподобность движка».

The pass (one, on the repaired engine, after the rules are frozen and the reading marks are written) is ordered later. Here only its inputs: no engine pass, no lot, no $, no trade result read.

## The inputs stand (27.12, srv `/data/tk1125/augsep/`, 11 MB)

- **Ticks:** 31 983 contract-days of Binance's archive (532 crypto names) in the range, 0 missing from the tick store; the engine's list read all of them (`engine_read_verdict pass`).
- **The list and the step by day:** `list/` (the engine's `blow-list`, the frozen engine `1ac79503`); `ctx-db/` gives each day the step of the day before, 1 August takes 31 July's (rows of their own day: 2 in August, 3 in September, new coins' first days).
- **The still line:** minute bars are already in `/data/bars/m42` (August 533 coins, September 536).
- **Warm-up** before 1 August comes from the tick store's July days, read by the engine itself; nothing to prepare.
- **Funding:** neither the counter nor the page reads it.
- **The pass's live cell** as text: `run/p{0,500,250,750}/cells.in`; an empty `warm-store/`.
- **Vendor books** (one byte of each file asked, hour 12 UTC; 40 coins every day and every coin on 15.08 and 15.09): August 1 730 of 1 762 present (mean 1.0 MB an hour), September 1 685 of 1 721 (1.5 MB). About 2 % of the hours have no file. Nothing was kept.

| stage of `tools/p42/tk1125/aug-sep/prep.sh` | wall |
|---|---|
| `cover` | 142 s |
| `list` (under the engine lock, then contexts) | 261 + 262 s |
| `books` | 357 s |

## The commands of the one pass, when ordered

1. Before it: the rules frozen and the reading marks written and pushed; the counter's days (`looks/src/fastturn/mod.rs`, `allowed`) get 1.08 - 30.09; the page's month list gets 8 and 9 and drops «без августа и сентября», `holds()` stops mapping month 8 to July.
2. Engine, four grids under the lock, then `book stop-news`: the form of `assembly/srv.sh engine` with `N=/data/tk1125/augsep`, blocks `2026-08:2026-08-01:2026-08-31,2026-09:2026-09-01:2026-09-30`, the repaired engine of `t3/tk1125-post-only`; no stored fills exist to gate cell 1504 on these days, so the engine is gated on a seen range first.
3. Books: `book warm` for the exits and the sends (the key from `/root/.chft.env`), then `alpha-look assembly --range /data/tk1125/augsep 2026-08-01 2026-09-30 <work> 0 0 0 --gaps`, then `book walk` as in `assembly/srv.sh walk`.
4. The site: `site-sets/srv.sh feed` with these dirs beside the others.

Wall of the pass, scaled by days from the measured February - July walls of `/data/tk1125/assembly/wall.tsv` (181 days; not measured on these): engine 265 s, books 440 s, walk 270 s, about 17 min, plus the site's feed about 26 min.

## 27.12: the pass, sealed (В-389)

**Technical break before the first engine grid (reason written before the rerun).** `prep.sh list` removed its `ctx-src` links after
`ctx_db.py` had linked `rank.tsv`, `tk.tsv`, `windows.tsv` of `ctx-db/2026-08|09` into it: six dangling links. The engine stopped on
reading `windows.tsv` (16:10 UTC, grid 0; no lot, no order written). Repair: the six links point at `list/ctx/<month>/`, where the
files stand; `ticks.tsv` (the step of the day before) is a real file and is not touched. Script: `tools/p42/tk1125/exam/srv.sh`.

**Sealed 27.12 16:57 UTC.** Hashes of the 66 lot and walk files: `kb/task/TK-1125/aug-sep-sealed.sha256` (the same file on srv
`/data/tk1125/augsep/sealed.sha256`). Files: `/data/tk1125/augsep/sealed/` (47 MB: `run/`, `run2/` the engine; `crossed/`; `sn/` the
lots after stop news; `in/` the gaps; `walk.tsv`; `exits.tsv`, `sends.tsv`). The book store of the walk (136 MB, vendor data) stays in
`/tmp/tk1125-exam/B/new/store`; `book warm` over `exits.tsv` and `sends.tsv` rebuilds it. No price, lot, count of trades or $ of these
days was read. Read after it, as counts only: every one of the walk's 17 330 rows carries a print of the tape at its exit (`tape_px`).

**Commands:** `tools/p42/tk1125/exam/srv.sh build`, then `srv.sh chain B` (engine, crossed list, second engine pass with the list, stop
news, books, walk, seal). Days opened in the reader by `build`: 1.08 - 30.09 and 19 - 25.12 (two date lists).

| sha256 | binary |
|---|---|
| `89666e392ec120586b871df7150d080aec029ddb5697f363296b1900f760280c` | engine (`t3/tk1125-post-only`, gated on the seen ranges) |
| `6691c6649469ba97795e275135341cbc8e6b8ccdf5ca910af7fdb9f4e72a356f` | `alpha-look` (the same source, the two date lists) |
| `493146eca16e467727087a172b4774bb0de5c97a7d08efcad558866fe0b8fb5d` | `book stop-news / warm / walk` |

Walls (s): engine 425, crossed list with its books 936, second engine pass 327, stop news 13, books of exits and sends 481, walk 424
(43 min of stages; the plan's scaled 17 min did not hold: books are the long part). The walk's last-day guard (18.12,
`t3/tk1125-tape-day`) does not reach these days.

## The second seal: the final crossed list (18:36 UTC). Read this one

**Why.** The first seal's `alpha-look` held `b84abe823`'s list code (built 16:09 UTC, before `804eb8ba5` of 16:32 UTC): the best quote
alone, no `seen` (a later taker's print on the other side at or past our price), no coin in the list. Confirmed by the source of the
binary, not by its output.

**Run.** `tools/p42/tk1125/exam/srv.sh final B`, H-621's `post-only/final.sh` rule: list 1 from the first engine pass (reused, with the
stored books), a pass with it, its new sends judged; they were more than a tenth of list 1, so a third pass with both lists; then stop
news, books, walk (the fixed walk of `t3/tk1125-tape-day`). Engine: the `tk1125-po-final` binary `9e097ddd`. Reader: rebuilt from the
same source (`804eb8ba5`, what that unit's binaries were built from; later commits change only visibility for the list) with the two
date lists, because its own `alpha-look` refuses these days.

**Sends refused (counts):** first seal's list 2; final list 1 24, after the second pass's 3 new sends the list of the third pass 27;
the third pass's own list shows 2 sends not in it (no further pass, by the rule). **Gate:** 17 270 walked rows, 17 270 with `tape_px`.
Hashes: `aug-sep-sealed.sha256`, second block; files `/data/tk1125/augsep/sealed-final/` (60 MB), book store
`/tmp/tk1125-exam2/B/new/store`.

**One slip, to be known by the reader:** checking the first seal's list format, one line of its `crossed.tsv` was printed (a send's
ms, side and price; the file held no coin). Nothing else of August - September was printed or read.
