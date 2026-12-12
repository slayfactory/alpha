# SRC-002 sheet «ПУ(Импульс)»: his rules, cleaned

Sheet 1 of `data/external/SRC-002/ТС Виктор Витальевич.xlsx` (not in git). The core setup of a **discretionary tape / order-book scalper**: a break of a level that is already tested, entered with a resting limit at the level plus a second part on tape activity. Words are quoted in Russian; ambiguous slang is flagged «(unclear)». The sheet holds three hand-drawn pictures (fly-in vs normal approach; minimal shapes of a «coin in play»; the grade pyramid) and a small risk block (`L4 = J2*K4`, `L8 = J2*K8`, deposit cell 100). **No trade statistics on this sheet** (no n, win rate, avg win / loss, sum).

Mirror key for us (short at a broken level): his up-break of a resistance ↔ our down-break of a support; density «в поддержку» ↔ bid density under the price; prints into resistance ↔ buy prints against our short.

Gloss: «подлёт» = fly-in, a fast run into the level; «отложка» = resting limit at the level; «активность» = tape activity; «лента» = tape; «плотность» = a standing wall in the book; «вкат / всадка» = a large aggressive market order hitting the book (with or against by context; unclear); «п» = a size unit, not exchange leverage.

## Rules

Frame and size
- IM-R01. Deposit cell = 100; **risk per day up to 1 %** («DAY / B / До 0.01»), **drawdown up to 5 %** («ПРОСАДКА / 0.05»).
- IM-R02. Size in «п» per setup: «Заточка - 1п, Нож - 1/4п, Альта - 2п, BTCETH - 10п, Отбой от сайза - 3п».
- IM-R03. Grade pyramid (picture): «C - можно луданить; B - уже неплохо но не на повышенный объём; A - отличный сетап который удовлетворяет всем минимальным условиям; AA - супер сетап который удовлетворяет условиям сверх нормы; AAA - полный сок который бывает оч редко и туда я буду лить всю маржу».

Reasons to enter, chart («Основания для входа / График»)
- IM-R04. «Уровень с часовика с 2+ касаниями (расстояние не больше 1%)» (distance of what: unclear).
- IM-R05. «Flat Breakout движение на объёмах 10%+ и проторговка >6 часов».
- IM-R06. «Уровень с 1Н + проторговка 2+ часа».
- IM-R07. Minimal pack table: timeframe **15m+**, distance **< 0.15 %**, level time **8 h+**, approach **15m+** (column meanings unclear).
- IM-R08. Coin in play: no entry if **(1) «Тухлая лента»** (dead tape) or **(2) the fly-in to the level on 5-min is > 3 × 5-min ATR%** («Подлёт - 3х5М NATR»). Picture: «Подлёт» = one big candle into the level, «Норм» = small candles.
- IM-R09. Minimal shapes (picture «Минималка на монете в игре»): a 5-min level with **2 touches**; or **1 touch** at a level with a density on a round number; all drawn «Не подлёт».
- IM-R10. Tape: before the level (within **0.5 %**) it **accelerates and becomes dense**; big prints in support; prints in the move direction outnumber those against.
- IM-R11. Extra: spoofing in support; a standing-out density in the book; **round number in the level range** (00, 50, 10, 25, 75); the coin broke its levels with an impulse in the past.

Entry («Набор позиции», «Заранее», «Отложка в уровень»)
- IM-R12. On market activity; from spoofing in the break direction; **if stopped out twice on activity, do not try to enter on activity again**; may throw a limit at the fly-in when the tape is active.

Exit, negative («Негатив»)
- IM-R13. **First batch (the one taken on activity): exit at once if it does not draw green** («выход сразу если не рисует зеленку»).
- IM-R14. **Whole position out** on: a density into the resistance; the tape died; a strong «всадка»; «если просквизило» (price squeezed through).

Exit, positive («Позитив»)
- IM-R15. Take **50-100 % of the position by limits** by instrument and market phase. In 2-3 parts: at tape stop, at «всадка», at a density into resistance. Fully: «Лента затухла» or «Подзатухла + подвсадила».
- IM-R16. Note: «На локальных ситуациях на боковом рынке нету смысла крыться частями есть смысл просто закрываться на вкате». «Каждая ситуация индивидуальна».

## Counts

16 rules (IM-R01-IM-R16); no trade statistics on the sheet.
