# SRC-002, sheet «ЛП | Закол» (false breakout | pierce): his rules, cleaned

Source: `data/external/SRC-002/ТС Виктор Витальевич.xlsx`, sheet «ЛП | Закол» (B2:H9, no image). One setup, **ложный пробой** (ЛП, false breakout, a pierce of a level that fails, «закол») in two variants side by side: the left half is the **volume variant («Объёмка»)**, the right half the **tape variant**. The sheet does not say the direction: a pierce above a resistance is a short, below a support a long. Each half has the same four blocks: reasons to enter, building the position, exit positive, exit negative. A third-party lead, not a result (В-296).

Glossary: закол = pierce that returns; ЛП = false breakout; кластер = volume cluster of a bar (volume by price); VA = value area (the range holding the main share of the volume); спуф = spoof order in the book; лента = trade tape; затухание ленты = prints slow down; остановка ленты = tape stopped; пачка = a batch of orders; микролоты = tiny lots; риск = one stop distance (1 R); 5М = a 5-minute bar; перехай = new high; проторговка = a trading range.

## 1. Variant A, «Ложный пробой (Объёмка)» (volume), columns B-D

Reasons to enter («Основания для входа»), all three:
- L01. «Закол уровня» (the level is pierced).
- L02. «Повышенный объём относительно предыдущих свечей» (volume above the previous candles).
- L03. «Объём в кластере распределился близко к экстремуму» (the cluster volume sits near the extreme).

Building the position («Набор позиции»):
- L04. «Вход при закреплении свечи на ТФ появления уровня выше кластера» (enter when a candle closes, on the timeframe where the level appeared, above the cluster).
- L05. «1/2 при появлении спуфа в стакане в сторону ЛП и 1/2 на закреплении» (half when a spoof appears in the book on the side of the false breakout, half on the close).

Exit positive:
- L06. «В боковике другая граница + перехай проторговки на её размер» (in a range the opposite boundary plus an overshoot of the range size).
- L07. «По ближайшему сопротивлению больше 3к1» (by the nearest resistance, at least 3:1).

Exit negative:
- L08. «SL за ближайший экстремум кластера. Иногда если очень далеко, то стоп можно поставить за кластер на величину VA» (stop behind the nearest cluster extreme; if that is very far, behind the cluster by the VA width).

## 2. Variant B, «Ложный пробой (Объёмка)» title repeated, columns F-H: the tape variant

Reasons to enter:
- L09. «1.1 касание уровня» (the first touch; numbered 1.1 in the sheet).
- L10. «Монета в прошлом часто закалывала» (the coin pierced often in the past).
- L11. «Фаза рынка не трендовая» (market phase not trending).
- L12. «Пробой уровня + затухание ленты» (pierce plus a fading tape).
- L13. «Остановка ленты на месте» (tape stops in place).

Building the position:
- L14. «Пачка при затухании ленты» (a batch of entries while the tape fades).

Exit positive:
- L15. «Расставляемся в диапазоне от 2 рисков микролотами» (rest micro-lot exits in a band starting from 2 risks).
- L16. «После закрытия 5М закрываем 1/2» (after a 5-minute bar closes, close half).
- L17. «Трейлинг стоп 1 риск после закрытия 5М» (trailing stop of 1 risk after the 5-minute close).

Exit negative:
- L18. «По стопу за экстремум» (stop behind the extreme).
- L19. «За плотность, которую поставили перед экстремумом» (behind the density put in front of the extreme).
- L20. «По середине закола, если средняя хуйня» (at the middle of the pierce if the setup is mediocre).

## 3. Reading

- Both variants fade a pierce that returned inside; the volume variant confirms by candle close, the tape variant by a fading tape; in both the stop is tight (behind the extreme) and the profit is a range or a 3:1 target.
- Targets in R: 2 risks start of the exit ladder, 3:1 minimum on the nearest resistance, trailing 1 risk. No win rate or count is given anywhere in the sheet.
