# TK-1125: the entry WITH the blow (`bs=f`), Rust

Branch `t3/tk1125-blow-follow` (from `t3/tk1125-blow-entry` @ 30b433c36). Owner 22.12: «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «либо где огромный винрейт типа 90%+». Keys and the blow itself: `blow-entry-keys.md`. No run of the cells here: code, tests, gates.

## Keys

| key | meaning |
|---|---|
| `bs=f` | the order is on the side of the move (default `a`: against, as before). Same blows: `be`, `bw`, `bq`, coin choice |
| `bg=n` | a taker order sent at the blow print |
| `bg=x` | a taker order sent at the first print beyond the extreme AFTER a print `bb` % back from it; before that bounce a deeper print only moves the extreme. The life (`bl=w`: the 6 / 52 / 21 wave of the last extreme, or `bl` ms) ends the waiting |
| `bf` | flight, ms (50): the order fills at the first print from then on of its own aggressor side (the side is read only with `fc` / `fs`) |

Entry price = that print `mt` ticks worse; entry fee 3.5 bps (taker) in place of 1.4 (maker). The volume cap `fc` reads the taker side. Exits are the cell's MACD rule with the side reversed; the stop is `ihs` with `sr=a`.

Refused with `bs=f`: no `bg`; `bg=x` without `bb`; `bg=n` with `bb` or `bl=w`; `b2`, `bo`, `bd`; `mx` other than 1; `hs=1` (its «in plus» test charges a maker entry); `ihs` without `sr=a`. `bg` without `bs=f`.

## Output

As for the entry against (`blow-entry-keys.md`). In `fills.tsv` and `blow-orders.tsv` `sd` is the ORDER's side, so the two join as before; the blow's side is `-sd`. `lad_*` reads the ladder on the blow's side.

## As coded

- A blow at which nothing is sent is written `not sent`; `wave` / `clock` = the bounce came and the life ended before the break.
- Netting (`np=1`) closes a lot on an opposite-side entry, which here is a taker order: both fees of that round trip are taker.

## Items 17 and 18 (verifier of the entry against)

- **17: `b2` with `np=1` is refused** with a loud error. Taking the second order back and the netted lot out of the average needs the netting inside the pass (the ledger entry closed there, the surviving second lot walked again), not a small change of the pass order. A retune cell needs `np=1`, so `b2` is not available in the engine until that is built.
- **18:** one print (2 350, 92.9) added to the bounce tape (no fill with the rule); a sell-side tape at engine level: fill, the average stop, the exit at the centre.

## Gates

PENDING

## Cells, NOT started

`/data/tk1125/blow-follow/`: `mk3.py` writes `cells-follow-p{0,500}.tsv`, 128 cells a grid (blow 3 / 4 / 6 / 8 % x bounce 0.5 / 1 / 2 % or `n` x stop 0.5 / 1 / 1.5 / 2 % x exit 6/52/21 or 12/104/42), `cells-follow.names`, `run-follow.sh`. Base = the site ladder cell 4030 of each grid (cap `fc=100`, `mt=2`, `ml=100`).

## Tests

`src/wickentry/blow_tests.rs`: both sides mirrored for `bg=n` and `bg=x`; the same list of blows; the stop and the fees of a lot with the move; keys. No mutation checks were run on item 16.
