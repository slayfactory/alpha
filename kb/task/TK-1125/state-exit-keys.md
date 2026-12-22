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
- **A lot filled after the handover** (`mx_hs_joined` = 1): joins the handed position; at its fill bar's close the state is read on the new average, at or below zero all leave; above zero it leaves with the second exit. Older lots are not otherwise restarted; the stop's grace window restarts at every fill (`sp`), as today.
- A fill before an open lot's decision: the engine walks that lot again (`engine.rs`), so a decision uses only lots filled before its bar's end.
- Stop and end of tape stay. `hs` works with `fc` under `mx=1` (no maker exit, so the cap sizes the entries only); it refuses `fc` under `mx=2` and refuses `fs`.
- The aggressor side is in the tape (`slice_usd_bm`: $ and buyer-was-maker per print) but is loaded only for `fc` / `fs` cells; a flow cell now loads it too. Cost: two more columns decoded, see timing.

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

`src/wickentry/macd_state_tests.rs`: count off by one, flow sign flipped, flow without the side, memo keeps price and flow apart, state and strict against a reference, `hh=0` = P bit for bit, the average weighted by the filled $ (unit case and engine under the fill cap, where the equal weight reads some states the other way), engine handover checked from the fills, key round trip and refusals.
