# TK-1125 verifier: spec v11 with section «C», `launch.md` «What C needs beyond version 4»

Branch `t3/tk1125-spec-c` @ `45e0197c2df3bea5b74327cf33c8e8fc7895d5cd`, base master `df90f4e31`. 30.12.2026.

**Verdict: LAND, with ten texts.** No number and no rule on the pages is wrong. One sentence is false as written and hides a look-ahead (text 1), one sentence reads as an order the owner has not given (text 2). Both change words only; they should go in before anybody builds from the page.

Scope vs owner words: «не забывай проверять себя в спеке на хуйню» · «пока собираешь параллельно спеку провалидируй» · «нужна максимальная правдоподобность движка» - the branch writes C down against the code and lists what it knows only afterwards; no more than asked, no engine or reader changed.
Speed first: n/a - five text files and one glue script, no run; my checks were replays of stored lots and order lists, no engine pass.

Heads: origin at the SHA above; GC and Quality green on it; merges clean with master; `kb.py check` 0 errors; linked files exist. Figures are $ a grid (mean of four), «February - July | 1 October - 18 December», unless said.

## 1. «What differs from version 4» against the code
All 13 rows are right, and every file:line points at the code it names.
- **Size order:** `measure.rs:46-58` takes the ceiling after the brake's factor, on a size the thin book has already scaled. As the page says.
- **One lot a coin and side:** `deal.rs:167-172` - a stick is refused by any lot that is out, version 4 by a stick only, version 4 against itself unchanged. As the page says.
- **Same ms:** the sort is (send, stream, coin, fill) with version 4's stream first. As the page says.
- **Still coins without the third:** `rows.rs:352-430` gives the take to list lots only; still lots have neither the third nor the thin book. As the page says.
- **Under 5 % at the send:** `blow.rs:1228` keeps the extreme of the order sent, so `sticks.rs:334` reads nothing later.

Two rows would be read wrongly by a builder (texts 3, 4):
- **Life, «Not the wave».** True for the order at the exchange. The signal still lives by 12.1: 26 | 24 % of stick sends go more than 1 s after the blow, 4 | 4 % more than 5 s, the longest 38 | 21 s.
- **Brake, «at a half the order is min(300, 0.5 x 8.1)».** The thin book is missing, and at a half the ceiling cannot act (0.5 x 500 = 250).

## 2. «Known only afterwards, C»: the list is not complete
In hand at the send, checked: the reference, the extreme, the list's step, the 240 closed minutes (they end before the blow's minute), the brake (pieces closed by the send), the book (stamped at least 1 ms before the send; stamped, not received - version 4's list says so).

**Missed: the whole ms of the bounce** (4.2, `whole_ms`). The send at ms t has read every print of ms t. A robot knows that ms is over only from a later print or a wait. `launch.md` section 4 row 9 has it as «not known»; the spec says the opposite («Every input ... is in hand»), and version 4's own list lacks it too.
- Ceiling of its worth, from the stored roads of C (3 / 4 / 6 ms: 9 199 | 2 243, 8 170 | 1 701, 6 514 | 868): one whole ms is at most about 830 - 1 030 | 420 - 540 $.
- The true cost is smaller: in a blow the next print usually comes sooner than 1 ms, and part of it is already in the measured road, which starts at the trade's whole ms. Not measured on the tape.

**Missed, small:**
- The room holds the size **after** the cut by the second after the fill (8.2). «Cuts only» is right for a lot, but in the room it is for us: 0 | 13 $ for C (version 4 alone 0 | 14). Lots cut: sticks 80 of 2 156 | 32 of 584.
- The section does not say that version 4's list holds for the sticks too (exits without a book, fills in the first ms and the rest).

## 3. «3 | 22 $» for the room
Worded truthfully: it is called a lower bound, the still coins' orders are named as left out, and the 72 days are named as not counted. I counted what it leaves out, from the engine's order lists (unfilled and refused orders hold room at their own size):

| who holds room | $ for us |
|---|---|
| list coins (the page) | 3 \| 22 |
| list coins, the order's own size | -11 \| 24 (the February - July sign turns) |
| + off-list longs at the share that is still among filled ones (a model, six draws) | about **19 \| 42** (0 - 30 \| 30 - 49) |
| + every off-list long, still or not (a ceiling) | **52 \| 100** (0.6 \| 5.9 %) |

The fall does not move (7.17 | 5.88 %). Version 4 alone at the same ceiling: 52 | 90 $, so this is hardly the sticks' own fault. The late-cancel row is right to the dollar (1 / 2 / 4 ms: +10.7 / +14.8 / +28.4 | 0 / 0 / +0.9; August - September -2.6 / +8.8 / +15.1; 19 - 29 December 0).

## 4. PIEVERSEUSDT, 20 April
Equal to the stored lot and order list in every ms, price and size: 1.4522, .525, .530, .534, .535 at 1.5202, extreme 1.5209 (4.731 %), 405.9 → 300 $, -2.85 % at .543, out at .765 at -10.384 % = -31.15 $. Version 4 alone: 127.5 $, -5.0 $. It is C's worst lot over 1 February - 29 December, the 72 days included; the next is TACUSDT, -28.8 $.
Small: the send at .569 is version 4's **third**; those at .553 and .561 were refused post-only (text 8).

## 5. `launch.md`
- **Sends:** recounted from the order lists: sticks 72.8 | 61.6 sends and 55.5 | 51.3 cancels a day, version 4 28.3 | 28.9. Equal.
- **Limits row:** 63 / 95 | 188 / 418, one coin 20 | 27. Equal.
- **Smallest order:** 385 x 0.25 = 96, right. What the page leaves uncounted, on filled sticks: after the thin book the smallest is 14.6 | 37.0 $, so none is under 5 $ without the brake; at a quarter 4 | 0 a grid are (text 7).
- **«takes none»** contradicts the spec's own row (August - September -3 $ at 1 ms) (text 6).
- **Ladder:** «C may join at (d) at the earliest» reads as a permission with a date. The owner has given none (text 2). The rest of the row, and «No new step, order or purchase», are fine.

## Texts, in the order of weight
1. Spec, «Known only afterwards, C», first sentence: «Every input of a stick's send is in hand at the send:» → "Every input of a stick's send but one (the first row) is in hand at the send:". New first row: "**the whole ms of the bounce** (4.2; version 4 the same): the send reads every print of its ms; a robot knows the ms is over only from a later print or a wait | for us; not counted. At most one ms of road, about 830 - 1 030 \| 420 - 540 $; `launch.md` section 4 row 9". The same row, without the $, belongs in version 4's list.
2. `launch.md`, «Ladder»: "C may join **at (d)** at the earliest; (b) and (c) count version 4 alone, the sticks off." → "whether and when C joins is the owner's word; none is given. Ours before asking: not before (d), since (b) and (c) count version 4 alone, the sticks off."
3. Spec, row «life»: → "the order at the exchange: **40 ms from arrival** (a resent order: from its own). How long a bounce or a resend may still send: 12.1, as version 4".
4. Spec, row «brake»: "at a half the order is min(300, 0.5 x 8.1)" → "at a half the order is 0.5 x 8.1 x 8.3 (193 - 250 $ with a full book), so the ceiling does not act".
5. Spec, row «the room counts only orders that later fill»: → "**for us: 3 \| 22 $** on list coins; with the still coins' orders (a model) and the order's own size about 19 \| 42, at most 52 \| 100; fall unchanged; the 72 days not counted (`tk1125-verifier-2026-12-30-spec-c.md`)". The card's line «3 | 22 $ ... a lower bound» follows it.
6. `launch.md`, «40 ms ...»: "(+28 | +1 $ at 4 ms late), takes none" → "(+28 | +1 $ at 4 ms late; August - September -3 at 1 ms)".
7. `launch.md`, «Smallest order»: "then no order (not counted how often)" → "then no order (filled sticks: none without the brake, the smallest 15 | 37 $; at the quarter 4 | 0 a grid)".
8. Spec, the example, .569: "version 4 sends its own sell" → "version 4 sends its own sell (its third; two before were refused post-only)".
9. Spec, row «the size cut by the prints of the second after the fill»: "cuts only; not counted for C" → "a lot: cuts only, 80 of 2 156 \| 32 of 584 sticks; in the room, which holds the cut size: for us, 0 \| 13 $".
10. Spec, one sentence under the table: "Everything in version 4's list below holds for the sticks too; its $ are not counted for C."

## Not checked
The engine passes themselves; which off-list orders were still, by their bars (a share stands in); the whole ms on the tape; the room on the 72 days; figures of roads other than those above. Nothing of 2025 was read.

LAND t3/tk1125-spec-c 45e0197c2df3bea5b74327cf33c8e8fc7895d5cd
