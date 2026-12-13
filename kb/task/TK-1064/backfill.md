# TK-1064 backfill: undeclared replacements found in decision text

Found by `kb.py check` (`undeclared-replacement`); declared once with a script (front-matter line `amends: [...]` added to the newer card; no card body text changed, no status changed).
All 50 relations are partial / amendments (the newer card's own words say «в части», «only the part», «Partially», «правка», «модельную часть», a table of «part amended»): `amends:` only, `supersedes:` and the old card status untouched. Full replacements found: 0. By form: 24 section of the newer card, 2 same relation as the older card's «Частично заменена» line, 9 «Partially superseded by» in the older card, 15 inline phrase. Verifier RETURN (TK-1064, 14.12): В-185 and S-82 rows removed (the В-282 table says «unchanged»); В-101, В-115, S-116, S-163, В-238 added (last five rows).

| older id (amended) | newer id (declares `amends:`) | full / partial | where the text says it | quoted phrase |
|---|---|---|---|---|
| S-60 | S-130 | partial | inline phrase (in S-130) | «отменяет В-60 в части «вердикт с одних суток» (кластер «час» — для описания).» |
| S-139 | S-153 | partial | inline phrase (in S-153) | «Заменяет модельную часть В-139 («все роли опус 55»).» |
| S-161 | S-162 | partial | inline phrase (in S-162) | «Правка В-161» |
| S-160 | S-163 | partial | inline phrase (in S-163) | «Правка В-160» |
| S-153 | S-164 | partial | inline phrase (in S-164) | «заменяет «xhigh всем» из В-153, модели прежние); Судья — только исследования с выводом владельцу,» |
| S-163 | S-165 | partial | inline phrase (in S-165) | «правка В-163» |
| S-168 | S-171 | partial | inline phrase (in S-171) | «Отменяет толкование CEO в В-168 (надмножество за весь период) и перебор правил TK-036.» |
| S-120 | S-208 | partial | inline phrase (in S-208) | «Заменяет порог KPI из В-120/В-122 (дополнение 04:35) как условие; как цель наблюдения» |
| S-122 | S-208 | partial | inline phrase (in S-208) | «Заменяет порог KPI из В-120/В-122 (дополнение 04:35) как условие; как цель наблюдения» |
| S-194 | S-230 | partial | inline phrase (in S-230) | «правка В-194» |
| S-51 | В-260 | partial | «Partially superseded by» in the older card (in S-51) | «Partially superseded by [[В-260]] (TK-1010, 12.12): liquidations are an ordinary hypothesis again (Binance data); the refusal of the two Bybit collector streams is not touched.» |
| S-52 | В-56 | partial | «Partially superseded by» in the older card (in S-52) | «Partially superseded by [[В-56]] (TK-1010, 12.12): the practical part (density / bounce / wall-hold features) fell with the walls; the principle «the setup comes from what practitioners trade by hand,» |
| В-147 | В-100 | partial | section «Заменяет / Amends» (in В-100) | «В-147 (в части места сборки)» |
| В-148 | В-149 | partial | «Partially superseded by» in the older card (in В-148) | «Частично заменена [[В-149]]: В-148 (в части «Rust по умолчанию» — теперь решено)» |
| В-148 | В-150 | partial | «Partially superseded by» in the older card (in В-148) | «Частично заменена [[В-149]]: В-148 (в части «Rust по умолчанию» — теперь решено)» |
| В-151 | В-248 | partial | «Partially superseded by» in the older card (in В-151) | «Частично заменена [[В-248]] (02.12.2026): язык документов репозитория — английский.» |
| В-158 | В-159 | partial | «Partially superseded by» in the older card (in В-158) | «Частично заменена [[В-159]]: порог 220 тыс. из В-158» |
| В-159 | В-161 | partial | «Partially superseded by» in the older card (in В-159) | «Частично заменена [[В-161]]: передачу дел при ~245 тыс. из В-159» |
| В-159 | В-280 | partial | «Partially superseded by» in the older card (in В-159) | «Частично заменена [[В-161]]: передачу дел при ~245 тыс. из В-159» |
| В-161 | В-280 | partial | «Partially superseded by» in the older card (in В-161) | «Partially superseded by В-280: one threshold, the handoff at 265 тыс.; the separate 260 / 265 pair is gone ([[В-280]]).» |
| S-150 | В-170 | partial | section «Заменяет / Amends» (in В-170) | «— (S-150 «Январь–июнь не считаем» относилась к другой задаче, сентябрь 2026; для П-42 январь–июнь разрешён этим решением как отложенная выборка после поиска.)» |
| В-170 | В-183 | partial | «Partially superseded by» in the older card (in В-170) | «Частично заменена В-183 (январь–июнь — эксперимент TK-692, не отложенная проверка).» |
| В-171 | В-173 | partial | section «Заменяет / Amends» (in В-173) | «— (уточняет В-171: «стоп 5% нигде не может быть» — теперь и в базе; замороженные 20.11 линии проверки вперёд со стопом 5 % остаются справочными.)» |
| В-174 | В-180 | partial | section «Заменяет / Amends» (in В-180) | «— (дополняет В-174).» |
| В-170 | В-181 | partial | section «Заменяет / Amends» (in В-181) | «— (снимает оговорку В-170 «январь–июнь пока не качать» в части закачки; чтение по-прежнему закрыто).» |
| В-195 | В-234 | partial | «Partially superseded by» in the older card (in В-195) | «Partially superseded by [[В-234]] (TK-1014, 12.12): the form of the freshness test. The card's (б) — a measured consolidation near the level (`fm` / `fk` / `fb`) — was replaced by the window from the » |
| В-233 | В-234 | partial | «Partially superseded by» in the older card (in В-233) | «Partially superseded by [[В-234]] (TK-1008, 12.12): the freshness rule `fw` (continuous trading ≥ 30 min, the 2 % band, the range variant) is replaced by the window from the pivot, 30 min … 5 h; the p» |
| В-234 | В-236 | partial | «Partially superseded by» in the older card (in В-234) | «Partially superseded by [[В-236]] (TK-1008, 12.12): the window `fw` / `fx` is counted from the minute of the pivot extreme, not from its confirmation.» |
| В-238 | В-274 | partial | «Partially superseded by» in the older card (in В-238) | «Partially superseded by [[В-274]] (TK-1013, 12.12): since 10.12 the headline is the month % of the whole deposit, no leverage; the $1,500 = $500 × 3 line of this card is a row on request. The page lev» |
| В-239 | В-269 | partial | «Partially superseded by» in the older card (in В-239) | «Partially superseded by [[В-269]] (TK-1008, 12.12): the fee line (maker 1,26 / taker 3,15 bps) is replaced by Bybit VIP 3 (maker 1,4 / taker 3,5 bps); Binance as the П-42 venue stands.» |
| В-248 | В-249 | partial | «Partially superseded by» in the older card (in В-248) | «Частично заменена [[В-249]] (02.12): перевод идёт первым и охватывает всё, включая архив, код и страницы.» |
| В-249 | В-250 | partial | section «Заменяет / Amends» (in В-250) | «In part [[В-249]]: «everything there is» is replaced by «everything that is actively used»; the phases [[TK-837]] … TK-841 are not run as written — the scope is the measured list.» |
| В-254 | В-255 | partial | section «Заменяет / Amends» (in В-255) | «The 4 % stop of В-254 (the rest of В-254 stays).» |
| S-100 | В-260 | partial | section «Заменяет / Amends» (in В-260) | «S-100 only in the part «ликвидации — нежелательная»; the rest of S-100 stays.» |
| В-268 | В-271 | partial | «Partially superseded by» in the older card (in В-268) | «Partially superseded by [[В-271]] (TK-1008, 12.12): the working bar «≥ 3 %/month every month» is replaced by the ladder 2→3→4→5 %; the goal (steady monthly growth, no yearly benchmark) stands.» |
| В-264 | В-282 | partial | section «Заменяет / Amends» (in В-282) | «\| В-264 (4 cells) \| the cells are labels of a reading and the checklist of the critic, never a closure; «true negative» = no money at the tested size and definition, with the not-checked list and the » |
| В-267 | В-282 | partial | section «Заменяет / Amends» (in В-282) | «\| В-267 («работает» for an action) \| the bar is for ADOPTING an action; below it the variant stays a direction \|» |
| В-259 | В-282 | partial | section «Заменяет / Amends» (in В-282) | «\| В-259 (bank of levers, «dead (skips)», «not in the ledger») \| the ledger rule (net > 0 in both years) is the arithmetic of the sum; a lever outside it is a direction with its working part named, not» |
| В-273 | В-282 | partial | section «Заменяет / Amends» (in В-282) | «\| В-273 (event-driven direction) \| Rule rewritten to his words; the forced-participant chain and «a test whose ceiling is below the rung is not run» removed (see the corrections block in the card) \|» |
| В-276 | В-282 | partial | section «Заменяет / Amends» (in В-282) | «\| В-276 (vessels frame) \| «No row — no task» removed; the row is guidance \|» |
| В-272 | В-282 | partial | section «Заменяет / Amends» (in В-282) | «\| В-272 («no runs in the hope it hits») \| stands for what it says: a run needs a named object and data that SEE it (measurement honesty); it is not a gate on development \|» |
| В-277 | В-282 | partial | section «Заменяет / Amends» (in В-282) | «\| В-277, В-278 (main orders, digest 1–2) \| the flexible half is added (CRITICAL-THINKING.md); «the pre-registered verdict stands as written … never a flip» is restated as «a label is not changed to fi» |
| В-278 | В-282 | partial | section «Заменяет / Amends» (in В-282) | «\| В-277, В-278 (main orders, digest 1–2) \| the flexible half is added (CRITICAL-THINKING.md); «the pre-registered verdict stands as written … never a flip» is restated as «a label is not changed to fi» |
| В-23 | В-282 | partial | section «Заменяет / Amends» (in В-282) | «\| В-23 (search mode: «reject only when the narrow one shows no plateau») \| «reject» becomes «recorded as no money at this definition, the idea stays open» \|» |
| В-3 | В-134 | partial | «Partially superseded by» in the older card (in В-3) | «Partially superseded by [[В-134]] (TK-1010, 12.12): В-134 lifts В-3 only «для этой страницы» (the collector health dashboard); the alerts-only line stands everywhere else.» |
| В-182 | В-101 | partial | inline phrase (in В-101) | «частично снимает запрет счёта в Софии (В-182)» |
| В-114 | В-115 | partial | inline phrase (in В-115) | «уточняет В-114, снимает оговорку «глубже L1, если обоснует Судья»» |
| S-104 | S-116 | partial | inline phrase (in S-116) | «снимает требование В-104 «третий независимый месяц с предрегистрацией перед запуском»» (registry number = S-104) |
| S-161 | S-163 | partial | inline phrase (in S-163) | «Поправка к В-161 (04:05, TK-026 …): доставка янв–июн на деку … не 11,5 ч» (registry number = S-161) |
| В-169 | В-238 | partial | inline phrase (in the title of В-238) | «(заменяет «250 $ при плече 2» из В-169)» |
