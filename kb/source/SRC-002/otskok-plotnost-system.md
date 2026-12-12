# SRC-002, sheet «Отскок от плотности»: his rules, cleaned

Source: `ТС Виктор Витальевич.xlsx`, sheet «Отскок от плотности» (range B2:D6, no images, read cell by cell). One setup, longs: **buy a bounce off a large resting bid («плотность» = density = a wall in the book)**. Mirror key for our short: bid ↔ ask, bounce up ↔ bounce down. «Плечо» = his size / risk unit (see the sibling file `perestavlyash-system.md`).

## Entry grounds («Основания для входа», C3)

Must («Обязательно»):
- O01. «1. Плотность должна быть достаточно крупной, сильно выделяться в стакане.»
- O02. «2. Плотность должна стоять давно.»

Wanted («Желательно»):
- O03. «1. Плотность на круглом числе.»
- O04. «2. Плотность уже касались (но не более 2-3х раз).»
- O05. «3. Если к плотности подошли резко.»

## Position («Набор позиции», C4)

- O06. «Лимитками в пределах 0,1%-0,2% от плотности от 1 до 5 плечей.» — limit orders within 0.1-0.2 % of the density, 1 to 5 «плеча».

## Exit, positive (D5)

- O07. «Риски (плечи) скидывать на 0,5-0,7%.» — drop the risk units (take profit) at 0.5-0.7 %.
- O08. «При возвращении к плотности опять добирать. И так по кругу.» — when price returns to the density, buy again; and so in a circle.
- O09. «Плечо, которое остаётся, крыть после 1% или, если есть потенциал, потянуть.» — the unit that is left is closed after 1 %, or ridden if there is potential.

## Exit, negative (D6)

- O10. «1. Стоп-лосс сразу за плотностью.»
- O11. «2. Если появляется сильная активность в ленте перед плотностью.»
- O12. «3. Если плотность начинают активно разъедать.»
- O13. «4. Если отскок не происходит и начинаем поджиматься к плотности и проторговываться под ней.» — no bounce, price squeezes against the density and trades under it.

## Not in this sheet

- No numbers for «достаточно крупная» (how many times the normal size, how many $), «давно» (minutes, hours), «резко» (speed of approach). No stop distance beyond «сразу за плотностью». No instrument list, no sample of trades, no win rate.
- The wanted points O03-O05 are listed without weights; whether they are filters (skip when absent) or size modifiers is not said **[guess: size modifiers, since they are «желательно», not «обязательно»]**.
- Neighbouring sheets (not read for rules here): «Сбор волы» → «Пружинка» has the same positive exit (O07-O08 wording: «Риски (плечи) скидывать на 0,5-0,7%. При возвращении к плотности опять добирать») and «Пробой плотности в обратное направление» is the entry beside it.
