# TK-1125 critic: fill realism of the four MACD books (2026-12-21)

Reviewed: branch `t3/tk1125-fill-realism-participation` @ 37ad75a32 (measure commit 2c912ecc1): `kb/task/TK-1125/fill-realism/*`, `src/wickentry/fillreal.rs`, `tools/p42/tk1125/fill_realism_cross.py`; engine pricing rule `src/wickentry/macd.rs:14-16`.
Owner words: «по лин самая большая прибыль и один из самых больших убытков. ни то ни это невозможно достичь на такой марже там просто нет такого объёма» · «ake такая же хуйня какой там объём то вообще».

**Verdict: FIX** — the core numbers hold (LYN biggest win unfillable, AKE extremes fillable); five framing fixes before it reaches the owner (§ 3).

Scope vs owner words: in scope — LYN biggest win and loss, AKE volume answered directly; the all-book extension is extra, useful, but its headline sum (+13 508 $) is the wrong object (F3).
Speed first: wall 26 s (measured) for 17 657 lots, 0 unread; no speed finding.
False positive: up to 437 of `stop`'s 557 maker lots over 100 % in the fill second are under 100 % in the 1-min window (557 − 120; the window choice, not the volume); on the taker side, the c2 / c4 over-100 % share mixes depth with the price-side defect (F1).
False negative: n/a — not measured: the queue ahead is not counted, so lots under 100 % that would not fill are not flagged (this pushes towards the owner).
Drop basis: n/a — a measure; nothing is dropped from a book, no condition acts as a filter.

## 1. What holds (checked)

- **Denominator for maker fills is right.** `matches` (`fillreal.rs:108`): maker buy ← seller-aggressor prints (`is_buyer_maker`), maker sell ← buyer-aggressor prints, price ours or better (buy ≤, sell ≥). A print through our level would have hit our resting order first, so "price or better" is the correct set. Ours $ is grouped by book × coin × side × role, so a short's maker entry and a long's maker exit (both maker sells) compete for the same buyer prints — the Hall condition is applied correctly.
- **Lot $ is notional, not margin.** Entry event = 500 $ (`events`, `lot_usd`), exit = 500 × p_out / p_in; net $ = 500 × bps / 1e4. Leverage does not enter a volume comparison; «на такой марже» reads correctly as "at this size".
- **Windows.** All windows are relative to the fill's tape event time `t` (no wall clock); `fill` = [t, t + 1 s), `1m` = [t − 30 s, t + 30 s). A measure, not a decision, so look-ahead is not a concern; the 1m / 5m windows include prints before our order existed (generous to us), the queue ahead is ignored (generous to us). Both biases favour the book, i.e. lean against the owner, and the LYN result still stands.
- **LYN biggest win is robust to the window.** Entry 500 $ vs 45.2 $ matching in the ms, the second and the whole minute (all prints of the minute, both sides: 715 $). Its maker exit (how 0) of 1 323 – 1 962 $ vs 0 $ in the second, 84 $ in the minute; all prints of that minute: 723 $. Our exit alone is 1.8 – 2.7 × everything that traded that minute. The owner is right on the win.
- **AKE**: extremes at 7 – 50 % of the second, ≤ 3.2 % of the minute; median 36 088 $ / min. Fillable; the owner's «такая же» holds only for 25 – 29 % of `off` / `stop` lots in the second, 0 – 4 % in the minute.
- **Recount** (22 lots, raw aggTrades): agrees to ≤ 1e-9. It checks the store and the arithmetic, not the convention (the same author coded the same side / price rule twice). The convention itself is supported by the fill print matching in 99.4 – 99.6 % of entries.

## 2. Consistency: «owner right on the LYN loss» vs «loss could be filled»

The README's "partly" is consistent, but say why: `stop` −45 $ entry 1 000 $ (two lots) vs 853 $ in the second (117 %, ≈ 85 % fillable), 19 % of the minute; its stop exit 922 $ vs 841 $ (110 %). The loss was mostly fillable; the win needed 11 × the volume there was. That asymmetry is the mechanism the owner is pointing at: a touch-and-reverse in a thin second is a win in the model and a 9 % fill in reality, while a sweep through the level fills in full and loses. `c2` / `c4` −65 $ (3 500 $ vs 484 $, 724 %; 141 % of the minute): owner right. `off` −103 $: see F5.

## 3. Fixes

- **F1 — the taker-exit "upper bound" is mislabelled.** The engine fills MACD exits at the first print of **either** aggressor side (`macd.rs:16`: «a print of either side fills the exit … not modelled»). A taker sell priced at a buyer's print is priced at the ask, not the bid. In the fill's own millisecond a seller print at our price would match itself; 0 matching $ there means the fill print was the other side: taker exits with 0 $ in their ms — LYN `c2` 62 / 151, `c4` 61 / 138; AKE `c2` 118 / 259, `c4` 132 / 253 (`lots-lyn-ake.tsv`, measured). LYN `c2` +240 $ exit at 0.00077: 0 $ of sellers at ≥ that price in the whole minute (8 935 $ of all prints). This is a **price** defect (spread-optimistic exit), not a depth bound, and it inflates the c2 / c4 wins. Replace "upper bound" with: "≈ half of MACD exits are priced at the other side's print; their price is optimistic by the spread; their depth is unmeasured". Count it for all four books.
- **F2 — maker fills are side-blind too, and the README reports only entries.** The LYN biggest win's maker exit has 0 matching $ in its own ms (26 $ printed there, none a buyer at ≥ 0.0005719): the engine filled our resting sell on a print that could not trade against it. Maker exits with 0 $ in their ms on LYN: `off` 6 / 105, `stop` 2 / 46, `c4` 3 / 13; entries 5 – 6 per LYN book (≈ 4 – 5 %, vs 0.4 – 0.6 % overall). Add the maker-exit count for every book and coin.
- **F3 — drop +13 508 $ as a headline.** The four books are alternatives; the sum double-counts the same market. Per book (maker fills, fill second): `off` 4 852 of 15 338 $ = 32 %, `stop` 6 915 of 9 800 $ = 71 %, `c2` 852 of 5 964 $ = 14 %, `c4` 889 of 5 608 $ = 16 %. Give the 1-min window beside it: `stop` 2 184 $ = 22 %. The second is the strictest window; the owner's «нет такого объёма» is a claim about volume at all, so the minute must sit next to it.
- **F4 — "net of lots over 100 %" counts the whole lot.** A lot at 117 % is ≈ 85 % fillable; counting its full net as "beyond the market" overstates, while ignoring the rest understates. Add a partial-fill-scaled net (net × min(1, 1 / participation), maker fills) per book and coin. My crude scaling on `lots-lyn-ake.tsv` (модель; linear in the fill share, queue ignored): LYN `stop` +918 $ → −288 $ (second) / −8 $ (minute); LYN `off` +1 399 $ → +225 $ / +221 $; LYN `c2` +442 $ → −151 $; AKE `stop` +426 $ → +300 $ / +426 $; AKE `off` +199 $ → +180 $ / +227 $. LYN's profit is the unfillable part in every book; AKE's mostly survives. This is the direct answer to the owner and is missing.
- **F5 — `off` LYN −103 $ is an end-of-tape mark (how 3), not a realised loss.** Say so in the Answer line (the crosscheck section already excludes it for that reason).
- **Nit — recount figure.** `crosscheck.tsv` `rel_diff` max is 9.97e-11; the README and commit say 4.2e-10. Reconcile (which column).

## 4. Not checked

Whether the stop exit (how 4) uses the side-aware price (ms-zero counts 0 – 5 suggest yes); the full `lots.tsv` on srv (only the LYN / AKE file in git); the queue ahead (would raise every participation, towards the owner).
