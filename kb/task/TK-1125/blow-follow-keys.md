# TK-1125: the entry WITH the blow (`bs=f`), Rust

Branch `t3/tk1125-blow-follow` (from `t3/tk1125-blow-entry` @ 30b433c36). Owner 22.12: «выходить должны были на сломе тренда красной зоны» · «короче покрути по всякому необязательно заходить прям на сведующей свече где все уже кончилось можно на этой заходить когда откат пошел» · «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «либо где огромный винрейт типа 90%+». Keys and the blow itself: `blow-entry-keys.md`. No run of the cells here: code, tests, gates.

## Keys

| key | meaning |
|---|---|
| `bs=f` | the order is on the side of the move (default `a`: against, as before). Same blows: `be`, `bw`, `bq`, coin choice |
| `bg=n` | a taker order sent at the blow print |
| `bg=x` | a taker order sent at the first print beyond the extreme AFTER a print `bb` % back from it; before that bounce a deeper print only moves the extreme. The life (`bl=w`: the 6 / 52 / 21 wave of the last extreme, or `bl` ms) ends the waiting |
| `bf` | flight, ms (50): the order fills at the first print from then on of its own aggressor side (the side is read only with `fc` / `fs`) |
| `bt` | ms (1000): the order lives this long from the time it is in the book; no such print = `no print` |
| `bk` | ms (0), `bg=x`: the break counts only at least this long after the print of the extreme; an earlier one only moves the extreme, and the bounce starts anew |
| `bo` | %, `bg=x`: after the bounce the order goes at the first print at or past `bo` beyond the extreme of the bounce; prints short of it do not move the extreme. With `bk` the age is that of this print |
| `pa=1` | `mr=P`: a lot that enters when the last closed bar is already in its favourable colour is armed at once; the first later bar lower than the bar before it fires, as rule P does after its cross. The fill's own bar is never a signal bar. Off = as before |

The wait of `bg=x` ends with the wave or the clock itself, no flight added (nothing rests in the book).

Entry price = that print `mt` ticks worse; entry fee 3.5 bps (taker) in place of 1.4 (maker). The volume cap `fc` reads the taker side. Exits are the cell's MACD rule with the side reversed; the stop is `ihs` with `sr=a`.

Refused with `bs=f`: no `bg`; `bg=x` without `bb`; `bg=n` with `bb` or `bl=w`; `b2`, `bd`; `bo` or `bk` without `bg=x`; `bt` without `bs=f`; the risk exits (`rt` …); `mx` other than 1; `hs=1` (its «in plus» test charges a maker entry); `ihs` without `sr=a`. `bg` without `bs=f`. `pa=1` without `mr=P`, or with `hs`, a second set or the risk exits.

## Output

As for the entry against (`blow-entry-keys.md`). In `fills.tsv` and `blow-orders.tsv` `sd` is the ORDER's side, so the two join as before; the blow's side is `-sd`. `lad_*` reads the ladder on the blow's side.

A plan with a `bs=f` cell adds columns; other plans keep their files byte for byte:

- `blow-orders.tsv`: `bounce_break_ms`; `fill_ext_pct` = how far beyond the extreme the fill stands, % (behind it = minus).
- `fills.tsv`: `t_m1_ms`, `t_p1_ms`, `t_p2_ms`, `t_p3_ms` = the first time of -1 / +1 / +2 / +3 % from the fill price at the prints after the fill, within 1 h (our limit), whatever the lot's own exit; 0 = not there.

## As coded

- A blow at which nothing is sent is written `not sent`; `wave` / `clock` = the bounce came and the life ended before the break.
- Netting (`np=1`) closes a lot on an opposite-side entry, which here is a taker order: both fees of that round trip are taker.

## Against the real book and rule P (verifier, on the cells of 85586bfd8: no `bt`, no `pa`)

**Against the real book.** I asked the vendor's book already in the store (`book quotes`, no download) for the moment each order goes live; book not older than 2 s, LYN out, grid 500:

| | `bg=n` | `bg=x` 1 % |
|---|---|---|
| orders with a known book | 1 543 of 1 635 | 1 219 of 1 265 |
| best price dearer than the model's fill, mean | **4.5 bps** (error 1.0) | **6.1 bps** (error 1.3) |
| 5 / 50 / 95 % | −40 / 0 / +57 | −39 / +0.5 / +61 |
| buys / sells | 7.1 / 1.9 | 9.2 / 3.2 |
| October / November / December | 5.5 / 3.8 / 3.8 | 5.7 / 5.9 / 6.9 |
| walking 500 $ beyond the best price adds | 6 – 13 bps | 6 – 13 bps |
| **whole entry dearer than the model** | **10.5 – 17.6 bps** | **12.0 – 19.1 bps** |

So the fill is optimistic, by a known and modest amount: the direction is not false because of it, but a few dollars a trade decide here. 10.5 – 19 bps are 0.5 – 1 $ on 500 $: 860 – 1 440 $ a grid for `bg=n`, 760 – 1 210 $ for `bg=x`, if every lot is a full 500 $.
**`book walk` does not see this:** it takes `p_in` as given and charges a maker entry (`src/wickentry/book/walk.rs`, line 307, `t3/tk1125-book-rust`). For `bs=f` it must walk the entry too and charge 3.5 bps. That is a gate before any reading.

`book walk` takes `p_in` as given and charges a maker entry: for `bs=f` it must walk the entry too and charge 3.5 bps. That is a gate before any reading.

**Rule P does not close the wave the lot enters in.** It waits for a new cross (`В-354`). A lot with the move is in the favourable colour from the start in **74 %** of the lots (against the blow: 8 %). These leave only after the MACD has gone against them and come back: median hold of the MACD exits 15.5 s against 1.4 s for the others. The code does what the key says; the card should say it, for «led by the wave» is not what these cells test. Without the 1 % stop it would be waiting in a loss.

`pa=1` (above) is the answer to the second paragraph. With `pa=1` a lot whose wave turns in the fill's own bar waits for the next favourable bar followed by a lower one, as rule P does.

## Items 17 and 18 (verifier of the entry against)

- **17: `b2` with `np=1` is refused** with a loud error. Taking the second order back and the netted lot out of the average needs the netting inside the pass (the ledger entry closed there, the surviving second lot walked again), not a small change of the pass order. A retune cell needs `np=1`, so `b2` is not available in the engine until that is built.
- **18:** one print (2 350, 92.9) added to the bounce tape (no fill with the rule); a sell-side tape at engine level: fill, the average stop, the exit at the centre.

## Gates

Measured on srv, binary `/data/tk1125/blow-follow/bin/new`, code of 1c89c0186 (md5 8d25411bd67aa3190eb216761167132f).

- **New keys off = the blow-entry head:** the six probes 48 of 48 files byte-equal; the blow gate cells without the `b2` one, phase 500, 18 of 18 files byte-equal.
- **Same blows with and against:** 1 819 = 1 819 (coin, side, time), 0 on one side only, in all five follow cells of the gate.
- 5 582 of 5 582 lots with the blow join their order; the order is in the book before the fill.
- First touches of -1 / +1 / +2 / +3 % within 1 h: 5 323 / 4 896 / 4 421 / 4 010 of 5 582 lots, none before its fill.

Gate cells, grid 500 (blow 4 %, stop 1 %), counts only:

| cell | filled | no print | not sent | wave | stop | MACD | netted |
|---|---|---|---|---|---|---|---|
| `n-e12` | 1 704 | 115 | 0 | 0 | 1 219 | 430 | 54 |
| `x1-e12` | 1 294 | 21 | 66 | 438 | 975 | 289 | 30 |
| `n-r12` | 1 704 | 115 | 0 | 0 | 813 | 877 | 14 |
| `a1-r12` | 591 | 16 | 68 | 1 144 | 254 | 337 | 0 |
| `o1-r12` | 289 | 13 | 238 | 1 279 | 148 | 141 | 0 |

(`n-e12` also has 1 lot open at the end of the tape.) `be4-o1-s1-r12`: 302 orders sent, 289 filled; without LYNUSDT 276 and 272 (the critic's stored table: 227; the floor to be said was 150).

## Cells, NOT started

`/data/tk1125/blow-follow/`: `mk3.py` writes `cells-follow-p{0,500}.tsv`, 222 cells a grid, `cells-follow.names`, `run-follow.sh`. Base = the site ladder cell 4030 of each grid (cap `fc=100`, `mt=2`, `ml=100`).

- Forms: `x0.5`, `x1`, `x2` (`bg=x`, `bb`), `n` (`bg=n`), `a1` (`bb=1;bk=250`), `a2` (`bb=2;bk=250`), `o1` (`bb=2;bk=250;bo=1`), `o2` (`bb=2;bk=250;bo=2`); `bl=w` on every `bg=x` form.
- x blow 3 / 4 / 6 % x stop 0.5 / 1 / 2 % x exits `r6` (6/52/21, `pa=1`), `r12` (12/104/42, `pa=1`), `e12` (12/104/42) = 216.
- plus `bf=150` and `bf=300` for `be4-a1-s1-r12`, `be4-n-s1-r12`, `be4-o1-s1-r12` = 222. Names like `be4-o1-s1-r12-bf150`.

md5: `cells-follow-p0.tsv` 6004eb5ae2480f00395c12c0c74326cd, `cells-follow-p500.tsv` e640a5ee5a7d0f95b1c20086c31a3d84, `cells-follow.names` 0b2f2830516b82d1f79821197a2261b0.

## Tests

`src/wickentry/blow_tests.rs`: both sides mirrored for `bg=n`, `bg=x`, `bt`, `bk`, `bo`, `bk` with `bo`, the wave's end; the aggressor side and the volume cap of the taker entry; the fee in the netting pass; keys. `macd_state_tests.rs`: `pa=1` against a reference written from its definition, both sides, `pn` 1 and 3, both walks. `retune/tests.rs`: the first touches.

Mutants by hand (code of eb562fe09, each fails one test, then restored):

| mutant | the test that fails |
|---|---|
| `maker = true` in the fill check (`engine.rs`) | `the_taker_entry_takes_a_print_of_its_own_aggressor_and_is_capped_by_them` |
| `maker = true` at the volume cap (`engine.rs`) | the same |
| `bg=x` reads the clock instead of the wave (`bl=w`) | `with_the_blow_the_wait_for_the_break_ends_with_the_wave_itself` |
| `pa=1`: the fill's bar is a signal bar | `under_pa_a_lot_entered_in_its_colour_leaves_at_the_first_weaker_bar` |
| `pa=1`: the colour read one bar early | the same |
| no taker entry fee in the netting pass | `a_lot_with_the_blow_is_stopped_above_its_entry_and_pays_a_taker_entry` |
