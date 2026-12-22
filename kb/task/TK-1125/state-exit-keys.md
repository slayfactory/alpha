# TK-1125: state exit keys of the MACD exit (Rust)

Branch `t3/tk1125-state-exit`. Owner: «таймер мне совсем не нравится. лучше макди покрути или еще какие такие идеи индикаторные, или какую нибудь синтетику сам умную придумай … в том числе микроструктурных» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · «что угодно кроме можешь юзать как взлом системы но не просадку».
Critic of the protocol (keys changed by its items 2 and FIX 1-4): `docs/research/reviews/tk1125-critic-2026-12-22-state-exit-prereg.md` on `t3/tk1125-state-exit-critic`. No registered comparison was run and no dollar result was read.

## Keys (all off by default; `mx=1|2`, `mr=P`, closed bars)

| key | meaning |
|---|---|
| `hs=1` | state handover at the first set's break: the position in minus or zero leaves there (rule P), in plus it goes to the second exit |
| `zf` `zs` `zg` `zx` | with `hs=1`: the second exit is this set, from the break bar on (first lower bar, any colour; `zx=1`: back at zero) |
| `zn=N` | the second set needs N weaker bars in a row, counted from the entry (with `hs=1`) |
| `zq=f` | the second set reads the flow MACD |
| `hh=ms` | second exit = a fixed extra hold (control only); `hh=0` = leave at once |
| `pn=N` | plain rule: P fires on the N-th weaker bar in a row (`pn=1` = P) |
| `mq=f` | the first set reads the flow MACD (cumulative signed taker $: buy +, sell -); periods by `mf` / `ms` / `mg` |
| `hx=1` | strict: a handed position leaves at the first bar close in minus |
| `hl=1` | the state is each lot's own (no average, no joining): one-order reading |

## The rules as coded

- **State**: all open lots of the coin and side filled before the end of the break bar, mean of their results if all left at that close, each weighted by the dollars really filled (the share `fc` granted; an entry with nothing filled is refused and is no lot), maker entry fee, taker exit fee and 2 ticks: the result against the size-weighted average entry. Above zero = plus.
- The break is read at each lot's own P break. Lots armed by one cross break on one bar and read one average. **Deviation from «all leave»**: a lot not yet armed when a sibling breaks keeps its own P and reads the state at its own break; the gate «leave at once = P lot for lot» needs this.
- **A lot filled after the handover** (`mx_hs_joined` = 1): joins the handed position; at its fill bar's close the state is read on the new average, at or below zero all leave; above zero it leaves with the second exit. A lot filled in the handover's own bar was filled before it: it is not joined. Older lots are not otherwise restarted; the stop's grace window restarts at every fill (`sp`), as today.
- A fill before an open lot's decision: the engine walks that lot again (`engine.rs`), so a decision uses only lots filled before its bar's end.
- **Counting**: `zn` counts from the lot's own entry, so the break bar can be the first of the three; `hh` counts from the break, for a joined lot from its join bar.
- Stop and end of tape stay. `hs` works with `fc` under `mx=1` (no maker exit, so the cap sizes the entries only); it refuses `fc` under `mx=2` and refuses `fs`.
- The aggressor side is in the tape (`slice_usd_bm`: $ and buyer-was-maker per print) but is loaded only for `fc` / `fs` cells; a flow cell now loads it too. Cost: two more columns decoded, see timing.

## Verifier return (branch e33a9025b), each reproduced by a tape on the unfixed engine, then fixed

1. A later fill rewrote a past read (the ledger dropped siblings that had left): yes, the hand lot read -26.9 bps instead of its plus. Fix: closed lots stay in the ledger while an open lot's walk can read them (`prune_keeping`); `same_side` / `deepest` skip them.
2. A sent stop order was taken back by a later fill: yes, the lot left at 35.41 s instead of 35.11 s. Fix: a lot whose order (stop trigger or signal) is sent by the fill's time is left alone, in the grace restart and in the re-walk.
3. One pass of re-walks can read a sibling's exit that the pass moves afterwards: yes: on the random tapes a second pass moved exits (46 logged re-walks with a later-pass move, never a third pass). Fix: passes until no exit moves.
4. `joined` = 0 in CI was the scene, not the engine: on the random tapes the 12/104/42 histogram falls with the price, so the second exit fired before a deeper rung could fill. Hold-variant runs and a hand tape (deeper rung filled while held: new average in minus, all leave at that bar's close; in plus, it goes on) cover it.
5. Counting of `zn` / `hh`: above.

Also found: a fill that restarts the stop's grace window inside its own bar did not join the held lot (its stop would have filled before the bar's end without this fill); fixed, with a tape.

Second return (c0c974c2f), fixed: a fill that moved a lot's stop left the lot's old trigger time in the ledger of handed lots, so a third fill after that time read the order as sent. With `hs=1;hh=0` on three rungs the first lot left at 39.31 s, plain P at 41.61 s; now both at 41.61 s, with a tape (`a_stop_moved_by_a_fill_is_not_read_as_sent_by_the_next_one`). The 19 cells x 4 phases already run do not contain the case: 0 stops inside a later fill's window (verifier).

## Per-lot output (`macd-shape.tsv`, only in a pass with an `hs` cell)

`mx_hs_t_ms` (bar end of the first read) · `mx_hs_net_bps` (the position there) · `mx_hs_hand_ms` (handover; empty = left at the read) · `mx_hs_minus_s` (bar closes in minus after it, s) · `mx_hs_new_low` (price beyond the position's worst after it) · `mx_hs_joined`. MFE / MAE stay in the existing dumps (of the lot).
`mx_kind`: 8 = left by P, 9 = left by the second exit.

## Example cell tails (after the base's own keys)

- P: `;mx=1;mr=P;mf=6;ms=52;mg=21`
- state to flow: `...;hs=1;zf=16;zs=64;zg=21;zq=f` (strict: `;hx=1`; own price: `;hl=1`)
- state to three weaker bars: `...;hs=1;zn=3;zf=6;zs=52;zg=21`
- state to 12/104/42: `...;hs=1;zf=12;zs=104;zg=42`
- control: `...;hs=1;hh=4000` · plain three bars: `...;pn=3` · plain flow: `;mx=1;mr=P;mf=16;ms=64;mg=32;mq=f`

## Tests

`src/wickentry/macd_state_tests.rs`: count off by one, flow sign flipped, flow without the side, memo keeps price and flow apart, state and strict against a reference, `hh=0` = P bit for bit, the average weighted by the filled $ (unit case and engine under the fill cap, where the equal weight reads some states the other way), engine handover checked from the fills, key round trip and refusals, one tape per verifier item, and a property run on random tapes: fills after a time T change no decision sent before T.

## Gates (measured, srv; binary `/data/tk1125/state-exit/bin/new` = `new.9fe5f2e3`, code of `1f9c5c586`; base = master `28a3c6d68`, its `src/` unchanged up to `ad4493251`)

- **Keys off = master**: Equiv record `e0a7da6ad02e9841421a2d126e6c6292` (`equiv.log` beside the binary), probes j stop macd macd2 macd3 macd4 (stop with grace, P / T / Z, 4 phases): 8 of 8 files byte-equal in each.
- **`hs=1;hh=0`, fc=100, phase 0 = stored 4000 and 4030**: `fills.tsv`, `positions.tsv`, `fills-cap.tsv` 0 rows differ (4000: 3 427 / 1 523 rows; 4030: 3 908 / 1 713), for the plain cell run by the new binary too.
- **Joined lots, phase 0** (stored 4000 / 4030 + `hs=1` and a second exit): wide 12/104/42 - 3 of 3 427 / 3 of 3 908 (handed 2 118 / 2 431); flow 16/64/32 - 4 of 3 427 / 5 of 3 900 (handed 2 118 / 2 423).
- **Speed** (site dump, 4 cells, 8 threads, loaded srv, load 17 - 24): round 2 base 14.3 s, new 13.6 s; round 1 40.5 / 32.7 s; 16 of 16 tsv byte-equal. 10 new-key cells on 12 coins: 7.2 s.

