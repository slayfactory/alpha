# Blind look at order-book pictures (TK-935)

You look at 40 pictures of the real Binance futures L2 order book ±60 s around an event, and write what the book did. You do NOT know the outcome — do not guess it, describe the book.

Context: a short-breakout bot. A support level L (dashed black line at 0 %) sits below the price. The bot shorts at the entry (green dash-dot line, usually 10–30 bps above L) expecting the price to fall through the bids at L to the first take (green dotted line, ~24 bps below L). Some events are touches where time 0 = the lowest trade at L.

Picture legend: x = seconds from the event (0 = event time; dotted vertical = first trade at L ± 2 ticks). y = price vs L in %. Blue = resting bids, orange = resting asks; colour intensity = $ at that price level ÷ the coin's normal $ per level (log scale 0.25…16; dark = a wall, white = empty). Dots = trades (black = seller hits the bid, purple = buyer lifts the ask; dot size ~ $). Bottom panel = taker buys (purple up) / taker sells (black down) in k$ per second.

For EACH picture Read the file `<dir>/blind/Xnnn.png` (every one, no skipping) and write ONE line (≤ 45 words) covering:
1. bids between the price and L (thick / thin / wall at what %), at L, under L down to the take (wall / gap);
2. asks above the price: stacking (growing, moving down onto the price), pulling, a wall that caps the price;
3. who hit whom in the last ~10 s before 0 (taker sells vs buys, bursts) and right after 0;
4. where the price stopped (lowest / turning point) and what stood there (bid wall, ask wall);
5. anything else that pressures: blinking / flickering levels (size appearing and vanishing repeatedly), iceberg-like refills (a level being eaten but staying coloured), ladders of walls, walls being pulled as the price approaches, bids vanishing under L at the break.
Also use the numeric line for that id in `<dir>/blind-desc-<g>.txt` (computed from the same data; "×k" = $ ÷ normal) — check it against the picture; say if they disagree.

Then after the 40 lines, list every RECURRING SHAPE you saw (a shape = a book pattern seen in ≥ 3 pictures): a short name, a precise description (what, where vs price / L / entry, when vs 0), and the ids that show it. Include shapes of pressure (direct and indirect, e.g. blinking) if you see them.

Write everything to `<dir>/look-<g>.md` (format: `Xnnn: <line>` one per line, then `## Shapes`). Your final reply: only «done, N lines, M shapes». English only.
