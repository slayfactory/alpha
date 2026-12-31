# TK-1129 M8 executor: state (written at 276k context, 31.12)

Branch `t3/tk1129-tape` (in the coordinator thread's worktree `t3-48c26e2a-...`). `sim.rs` pushed (9cbf31ccd); `bot/replay` committed (23a1741cb) and `origin/t3/tk1129-loop` @ 5ecf46eef merged (97b57ac7b). 12 sim + 6 replay tests pass on srv.

Running: nothing. Binary (stub core) on srv `/root/tk1129-tape/alpha-bot-replay-r2`; build with `BIN_NAME=alpha-bot-replay BIN_OUT=/root/tk1129-tape/alpha-bot-replay CHECK_HOST=srv bash tools/vps-check.sh "$PWD" bin` (a direct `ssh ... cargo` is refused by a hook).

## Next
1. `bot/replay`: drop my `Core` for `alpha_bot::main_loop::Core`; `Bot` a coin (id 0), `silence_ms: None`, `sticks: false`, x1; `Rules`: tick = step80, lot from prints, min 5 $; clock while `deadline() <= now` (many at one time); warm-up from 261 min before midnight.
2. `Depth` for 8.3: `Stored::bound_usd` at send - 1 ms, extreme x (1 +- 1e-9) and stop, over 10 % = none (as `looks/src/riskset/books.rs`); book dirs, several: 14.04 `/data/tk1125/ramout/tk1125-po/fj/books`; 04.12 `.../oct/books`, `/data/tk1125/week1225/bstore`, `/data/tk1125/book-store`; 28.12 `/data/tk1125/print-by-print/p/dec/books`, `/dev/shm/tk1125-day30/rows/dd/dec/books`.
3. Rows get a `usd` column (engine: the lot's $; bot: sum of `Note::Closed`); report a table per kind; the bot's `nosend` reason printed beside an engine-only send; name (5) = `NotTraded` without D-1.
4. Run `compare.sh` (engine tables from `/root/tk1129-tape/engine/`), 28.12 first, then 14.04, 04.12 (stores: 28.12 in `/dev/shm/tk1125-day30/store`, else `/data/p42-tk599/tick-store`). Grids 250 / 500 / 750 = bar offsets 187 / 0 / 62: lots in `sfv/ref/v4-*.tsv`; no stored sends table found for them yet.
5. `market` subcommand: all coins of one day merged by time, one `Bot`, one thread; time it and the busiest tape second.
6. Page `kb/task/TK-1129/replay.md`; CI (GC, Quality) on the head SHA; `cargo test` of the workspace not yet run whole.

Tried and known: the engine's side reads `sfv/ref/sends0.tsv` + `lots0.tsv` (grid 0 only) joined to cell 7101 of `blow-orders.tsv` by arrival ms; refused lists are keyed by arrival ms (send = arrive - 4).
