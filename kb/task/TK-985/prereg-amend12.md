# TK-985 amendment 12 — В-271 ladder rows in the event spec and the business-plan sheet — written 11.12.2026 BEFORE any number of it is computed

Owner 11.12 (В-271, verbatim): «нужно не 5 а по уровням бенчмарки если достигаем 2, ставим 3, если достигаем 3, ставим 4, если достигли 4, ставим 5 думаю что больше 5 пока нет смысла». Arithmetic on stored rows only (no engine, no tape); amends PS-1349 (amendment 11) and amendment 7 (c) (findings §8).

## 1. Measured level per line × deposit (not recomputed)

Source: TK-984 Part B card (critic PASS rounds 7–8, branch `bb/tk-984-v1-thr_gqx2gg6x8x`, `kb/task/TK-984.md` «Ladder В-271»): L1 month %, position = deposit, engine fills + the order-book depth cost of the size on the CHFT L2 book (primary line PS-1345).

| deposit | K0N + e Aug–Dec 2025 | K0N + e 2026 | K5N + e Aug–Dec 2025 | K5N + e 2026 |
|---|---|---|---|---|
| 500 $ | +3,26 | +3,25 | +3,85 | +3,90 |
| 2 500 $ | +2,20 | +2,18 | +2,87 | +2,99 |
| 5 000 $ | +1,18 | +1,17 | +1,92 | +2,14 |

Rung reached = floor(level) for level ≥ 2, «below 2» otherwise; target T = the next rung (below 2 → 2; 2 → 3; 3 → 4; 4 → 5; nothing above 5). Higher rungs are printed as context only.

## 2. Required numbers for the target (evspec.py, the PS-1349 model unchanged)

The event-spec model runs on the engine rows of the 2 500 $ position (month_now = engine month). The depth cost at deposit D is carried as a constant month shift d(D) = level(D) − month_now(engine, same line-period) — so the engine-scale requirement is month_after ≥ T − d(D). Labelled approximation: a rule's exit also pays a market exit on the book (TK-984: rt / trail exits carry most of the size cost) and the shift does not move with the number of exits; d(D) for 500 $ is ≈ 0 by construction (TK-984 base).

Per line × period × deposit, pool «overall» and «P», x = 0,3 % (the PS-1349 headline exit):
1. **Required hit rate**: the smallest precision p (of 100 firings N future stops) that reaches month_after ≥ T − d at recall r = 0,25 / 0,5 / 0,75 / 1,0 (`min_p`, grid 1–100).
2. **Stops to remove**: the smallest recall r (grid 0,01) at p = 1 (no false alarm) that reaches the target → caught stops a month = r · stops ÷ months, and the same at p = p_min(r 0,5) is not printed (one route only); «not reachable» if r = 1 at p = 1 does not reach it.
3. **R:R** at the point of item 2 (p = 1, r_min) and at p_min for r 0,5 (both from `after`).
4. Beside each row: the break-even p* and the MDE «shown to pay» of PS-1349 (unchanged), so the required p is read against what the sample can prove.

## 3. Output

`tools/p42/tk985/evspec.py` → [data/evspec.md](data/evspec.md) new section «Ladder В-271»; findings §8 (business-plan sheet) gets one row per line × deposit: level → target rung → required p at r 0,5 / 1,0 → stops to remove a month → R:R → gap to what is measured. No outcome is read beyond these arithmetic rows; no new rule is chosen from them.
