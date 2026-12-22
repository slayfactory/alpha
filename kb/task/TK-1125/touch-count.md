# TK-1125: dip or avalanche at the -1 % touch - the count (`book touch`, `book touch-read`)

Protocol `macd-exit/touch-prereg.md` (PS-1474, amended: the touch counts from the fill's own print, 0 ms). Branch `t3/tk1125-touch`.

## State
- Code written: `src/wickentry/book/touch/{mod,count,marks,world,gates,read}.rs`, two subcommands in `book/mod.rs`.
- Not yet: tests (`touch/tests.rs`), CI, srv build, gates, the count into `/data/tk1125/touch/`.

## Next
1. `touch/tests.rs` (hand tape and book; leak test; mutants). 2. `cargo fmt --check`, push, CI. 3. Build on srv (`BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/touch/alpha-wickentry build`), run `book touch`, read `gates.txt` and `hand.txt` only. `touch-read` is NOT run on real data until the coordinator says.
