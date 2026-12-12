# The «Толстый хвост» (Fat Tail) system of the IMG_6842 trader: his rules, cleaned

Source: the transcript `data/external/SRC-001/IMG_6842.shots.md` (slides in `IMG_6842.shots/`) (voice-to-text, garbled) read together with the 77 slides; where the voice and the slide differ, the slide wins. It is a presentation of a rule set for the signals of the bot «Longoliers» («Зарождение» and «Разгон»), **longs only, every number in R**. Subtitle on the title slide: «вход › доборы у точки отмены › удержание › выход». Idea in his words: «Дёшево проигрываем в обычных случаях, забираем максимум в редких больших». Last slide: «Стартовые цифры — гипотеза. Меняем их только по журналу, после серии из 30 сделок. Это не гарантия прибыли.»

Mirror key for our work (we short the break of a level): base top → base bottom (the level), higher low → lower high, bought-back pullback → sold-back bounce, retest = price returns to the broken level from the far side, «above SMA20» → «below».

Transcript garbles fixed from the slides: «ИС-1…6» = **X1…X6** (exit kinds); «У1/У2/У3» = hold variants (the voice said «вариант в 1 / в 2 / в 3»); «3,5х максимума» = **1.5R from the maximum**; «Е3» (market) and «Е2» (breakout) are named as on the slide; «доборы» = adds (A1, A2); «0,3х» = 0.3R; «винрейт 20%» = win rate 20 %.

## 1. Units

- R01. **1R = the distance from the first entry to the first stop.** «Все цифры дальше — в R.» (slide: «1R — расстояние от первого входа до первого стопа»).
- R02. Cost of the first stop is −1R; the whole position, adds included, is measured in the same R of the first entry.

## 2. Setup

- R03. **Base («База (сжатие)»).** The coin stands in a base: price squeezed in a narrow range, volume low. The top of the base is the level the market has not yet broken. Until the signal nothing is done («Ждём сигнал бота. До сигнала ничего не делаем»). Reason on the slide: «В базе копится энергия: чем дольше и уже сжатие, тем сильнее выход.»
- R04. **Signal (point 1).** The candle leaves the base with volume, open interest grows, buying dominates. «Это только триггер, а не вход» («Триггер — ещё не вход»): filters first.
- R05. Two signal classes of the bot: **«Зарождение»** (early stage, break out of a base; main entry E1, time exit 12 candles) and **«Разгон»** (acceleration; main entry E2, time exit 6 candles).

## 3. Skip filters (all four checked before any entry)

- R06. BTC fell **1 % or more in 15 minutes**. Reason: «Длинных пампов против падающего рынка почти не бывает. Пропущенный плохой сигнал — сэкономленный −1R.»
- R07. **Open interest is already falling.**
- R08. Price has already gone **more than 1 ATR** from the level.
- R09. Important **news in under 15 minutes** (slide: «новость < 15 мин»).

## 4. Entry (three variants, stop is level − 1 ATR in all)

- R10. **E1, retest of the level («Зарождение», main).** Limit order at the top of the base, **lives 3 candles**; stop = base level − 1 ATR. Reason: «Вход у самой точки отмены даёт самый короткий стоп и самую большую позицию при том же риске. Догонять нельзя.»
- R11. **E3, at market.** On the close of the signal candle, **only if price is no more than +0.5 % from the close** and the **stop is no wider than 1.2 ATR**.
- R12. **E2, break of the signal-candle high («Разгон», main).** Stop-order at the high **+1 tick, lives 2 candles**.
- R13. **Stop of the first entry = base level − 1 ATR** (this is the 1R, R01). The stop is not moved down and not «outsat» (R37).

## 5. Position before any add

- R14. **Point 5, pullback after +1R.** A pullback of **≥ 0.2R on low volume, the low above the entry price, OI not falling** is a pause, not a reversal («продают слабо»).
- R15. **Without an add the stop is not touched; breakeven only at +2R** («Без добора стоп не трогаем: безубыток — только на +2R. Откат на 1R после первого импульса — норма.»).

## 6. Adds (pyramiding)

- R16. **A1 (point 6).** The pullback was bought back: **buy on the close** of the candle that closed higher.
- R17. After A1 the **stop of the WHOLE position goes under the pullback low − 0.3R**, and only upward.
- R18. **A1 size is computed.** If price instantly reaches the new common stop, the whole trade must be **no worse than −0.5R**. Try ×2 of the initial size → ×1 → no add. Slide example: 1×0.70 + 2×(0.70 − 1.22) = **−0.34R**, volume ×3, worst case better than the initial −1R.
- R19. **A2 (point 7).** Only after A1 and after **+3R**, on the next bought-back pullback. **Size ×1**, smaller than A1 («1 к 1 с начальным объёмом»). Stricter condition: if the common stop hits at once, the trade stays **no worse than +1R** (slide: here +3.3R). Common stop → under the new low − 0.3R.
- R20. **At most two adds** («Больше двух доборов — нет»; the voice says each next add costs more and the common stop takes more of what is earned).
- R21. **Never add in minus or below the entry price — that is averaging.**

## 6a. Hold variants (remainder; choose ONE for a series of 30 trades)

- R22. **U2, main: structure.** Common stop under the low of the **last bought-back pullback − 0.3R**, only upward. «Пока цена делает повышающиеся лои — тренд жив.»
- R23. **U1: trail 1.5R from the maximum** (dotted line on the chart; the voice «3,5х» is garbled).
- R24. **U3, for the longest runs: after +6R hold while the 1-hour candle closes above the SMA20** on the signal mini-chart.
- R25. «Выбираем один вариант на 30 сделок и не меняем его в последней серии.»

## 7. Exits (slide «Все варианты выхода»)

- R26. **X1, first stop, −1R:** structure broke before confirmation. Not moved down, no «sitting out».
- R27. **X2, by time, ≈ 0 … −0.3R:** **12 candles («Зарождение») / 6 candles («Разгон») without +1R → close at market.**
- R28. **X3, common stop after an add, −0.5R … +1R and higher:** the worst outcome is pre-computed by the add-size rule (R18, R19).
- R29. **X4, fix 1/3 at +4R:** a third of the WHOLE position (adds included) when price reaches +4R from the first entry; **not earlier** («иначе обрежем тот самый хвост»). Reason: «Большинство пампов выдыхается на +3…+5R. Треть закрепляет нормальный результат, остаток едет почти бесплатно.»
- R30. **No take-profit.** «Тейка нет. Выходим только когда ломается структура.»
- R31. **X5, remainder by the hold variant** (R22–R24): «основной заработок».
- R32. **X6, climax (optional, decide in advance):** a candle **> 3 ATR**, volume **×5+**, **OI began to fall** → close one more third. Without OI falling: do not exit, raise the stop under each new low («Не выходим. Но стоп поднимаем под каждый новый лой»).
- R33. Point 10 example: price broke the last higher low → exit of the remainder by the stop; **+20.8R, the same trade without adds ≈ +6.5R**, risk never exceeded the initial one.

## 8. Six scenarios and the arithmetic (slides «шесть сценариев», «математика»)

| scenario | what happens | result |
|---|---|---|
| A | stop before confirmation | −1R |
| Б | did not go: time exit | ≈ −0.2R |
| В | add made, structure broke | ≈ −0.34R |
| Г | vertical, no pullback, no adds: BE at +2R, a third at +4R | ≈ +4R |
| Д | normal pump, one add | ≈ +8.6R |
| Е | fat tail, two adds | ≈ +20.8R |

- R34. **«Условные 20 сделок по правилам (иллюстрация, не прогноз)»**: 9 × A = −9.0R, 4 × Б = −0.8R, 3 × В = −1.0R (losers −10.8R); 2 × Г = +8.0R, 1 × Д = +8.6R, 1 × Е = +20.8R (winners +37.4R). Total **+26.6R ≈ +1.3R per trade, win rate 20 %** (4 of 20). Without the one tail trade: (26.6 − 20.8)/19 ≈ **0.3R per trade** («Убери одну сделку-хвост. Останется 0,3R на сделку.»). «Система живёт за счёт того, что ты не закрываешь хвост руками. Серии из 8–12 стопов подряд — нормальная работа, а не поломка.»
  **These 20 trades are a constructed illustration, not a measured sample** (slide title, and the closing slide: «гипотеза, не гарантия»).

## 9. «Никогда» (slide) and the risk frame

- R35. Never add in minus or below the entry price (R21); never more than two adds, the second smaller than the first (R20).
- R36. Never move the stop down and never «outsit» it (R13, R26).
- R37. Never place a take: exit only by the hold variant (R30).
- R38. Never re-enter the same coin right after a stop.
- R39. Never change the rules in the middle of a series of stops (start numbers are a hypothesis; change only by the journal after 30 trades).
- R40. **Not more than 2 trades at once; daily stop −3R or 3 losses in a row.**
- R41. **Journal, one line per trade:** signal · entry E1/E2/E3 · adds A1/A2 · hold variant · max R before the reversal · result in R · exit reason X1–X6.

## 10. Things this material does NOT contain (read before borrowing)

- The edge of the bot's signals themselves is not shown: the rules manage an entry that someone else (the bot) selected; we cannot see its hit rate before the filters.
- No real trade list, no dates, no coins, no fees or slippage; the 20-trade table is built from the scenario payoffs above.
- ATR, base length, «low volume» and «pullback ≥ 0.2R» have no stated period or threshold beyond the numbers quoted here.
- It is a long-side system: pumps have a fat right tail by nature; a short at a broken level has a capped win (price cannot fall below zero) and an open loss (squeeze), so the mirror is not symmetric.
