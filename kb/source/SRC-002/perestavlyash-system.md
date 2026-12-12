# SRC-002, sheet «Переставляш | Покупаш»: his rules, cleaned

Source: `ТС Виктор Витальевич.xlsx`, sheet «Переставляш | Покупаш» (range B2:K14, no images, read cell by cell). A scalper's notes on **order-book and tape setups, longs, in his own slang**. Where a reading is a guess it is marked **[guess]**. Our side shorts a broken level (П-42 breakout engine); mirror key: bid ↔ ask, buyer ↔ seller, green prints ↔ red prints, stop below ↔ stop above.

Slang (read from the sheet and its neighbours, not from a glossary): **«сайз»** = a big resting order (size) in the book; **«подставляш» / «переставляш»** = a player who keeps placing («подставляет») or re-placing («переставляет») a size under / ahead of the price so that the price is pushed along; **«покупаш»** = a buyer that shows up on the tape as identical lots in a short time; **«плечо» (п)** = his unit of position size / risk (the neighbouring sheet ПУ(Импульс) I17 lists «Нож 1/4п, Заточка 1п, Альта 2п, BTCETH 10п, Отбой от сайза 3п», which is not this sheet); **«всадка»** = a sharp dip against the move, a shake-out; **«прокидки»** = big prints thrown against us **[guess]**; **«зелёнка»** = green (up) prints / the rising price.

The sheet has three blocks: A. «ПОДСТАВЛЯШЬ» (left, B2:B10, title in capitals, no «Основания для входа» header), B. «Покупаш» (H3:K9), C. «Отключение продаж» (H10:J14).

## A. «Подставляшь»: the book pushes the price with a size (B5-B10)

His title line: «В стакане цену начинают толкать сайзом» (the trigger, B5: a size in the book starts to push the price). Five numbered rules, written as the management of the trade:

- P01. **Trigger.** «В стакане цену начинают толкать сайзом» — a size in the book moves with / pushes the price.
- P02. **Clip.** «1) пачку не больше 1.5 плеча от сайза» — one clip no larger than 1.5 «плеча», placed at the size **[guess: «от сайза» = at / next to the size; it may also mean «relative to the size», the sheet does not say]**.
- P03. **Stop.** «2) стоп переносить за сайз» — the stop is moved behind the size (as the size moves, the stop follows it).
- P04. **Add.** «3) если сайз вяло съедают, можно докинуть пачку в зелёнку» — if the size is eaten only slowly, one more clip may be thrown in (into the green).
- P05. **Exit.** «4) выход после съедания, снятия сайза» — leave after the size is eaten or pulled.
- P06. **Several sizes.** «5) если подставляют несколько сайзов, стоп за последний» — stop behind the last size.

## B. «Покупаш»: a buyer on the tape (I4-K9)

- P07. **Trigger («Основания для входа»).** «1. Одинаковые лоты в одинаковый короткий промежуток времени» — identical lots repeated in a short interval of time.
- P08. **Entry («Набор позиции»).** «1. Как только покупаш начинает влиять на цену на фьюче» — as soon as the buyer starts to move the futures price.
- P09. **Adds.** «2. Добавление по мере продолжения работы до 3 плечей (желательно на всадках фьюча)» — add while the buyer keeps working, up to 3 «плеча», better on dips of the futures.
- P10. **Spot variant (K5).** «Если на споте, то 2 частями и сиди пока не вырубится» — if it is on spot, two parts and hold until it switches off.
- P11. **Exit, positive.** «1. 70% на первом импульсе. 2. Остальную часть тянем на трейлинг стопе». (The same two lines stand on the sheet «Сбор волы» under «Пружинка» and «Подбор»; it is his standard exit.)
- P12. **Exit, negative.** «1. Сильные прокидки против нас».
- P13. **Note (I8).** «Обычно в конце, если покупаш сильный, вырубаются продажи, в фьюч сводят со спотом» — usually at the end, when the buyer is strong, selling switches off and futures are pulled to spot **[guess: «сводят» = the futures price is brought to the spot price; the sheet does not say that this is a signal to leave]**.

## C. «Отключение продаж» (sales switch off) (H10-J14)

- P14. **Trigger.** «1. Отключение продаж. Только зелёные принты» — the sell side switches off; only green prints on the tape.
- P15. **Entry.** «Тыкать пока не включатся продажи 0.5 плеча макс» — poke in clips while sales stay off; at most 0.5 «плеча» in total.
- P16. **Exit, positive.** «Сидим сильного отката или осования» — sit until a strong pullback or «осование» **[guess: a typo for «основания» = until there is a reason to leave; the sheet does not define it]**.
- P17. **Exit, negative.** «Бу» — breakeven.

## Not in this sheet

- No size of the wall in numbers (what counts as a «сайз»), no time numbers for «короткий промежуток», no stop distance, no instrument list, no sample of trades. Everything is qualitative except 1.5 / 3 / 0.5 «плеча» and 70 %.
- The same words appear on other sheets (owned by other executors, not read here for rules): «Нож» uses «переставляш» as an entry point («2. Переставляш») and as an exit signal («Переставляш против нас»); «Психология» says «точка на нож только после разрыва или появления переставляша и на четверть плеча». These show that «переставляш» is also a trigger for the knife setup; they are not copied into this file.
