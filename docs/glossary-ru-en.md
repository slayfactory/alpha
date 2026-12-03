# Glossary RU → EN (TK-836, В-248)

One English term per project term. Used by every translator and reviewer of `TK-836`; a term in a translated document must be the one from this table. Source of the English form: `code` — identifiers in `src/**`; `repo` — English text already in the repository (`.claude/skills/poteto-mode/**`, `AGENTS.md`, thread names, briefs); `new` — chosen here. All terms confirmed by the coordinator (02.12).

Do not translate: identifiers (`TK-…`, `В-…`, `S-…`, `П-…`, `PS-…`, `L-…`, `Г-…`, `п. N`), paths, commands, engine keys, `[[links]]`, code spans; the letters «В», «П», «Г», «Т», «Н» in ids stay Cyrillic. Owner's words stay verbatim in Russian inside «…». Enum values that tools match (`работает`, `не работает`, `не ясно`, `описательно` in `chron.py`; `## ` headings in `kb/**`: they are translated, no tool matches them — grep of 02.12, see the card, section «Tools that match Russian»).

## Strategy and market

| RU | EN | Source | Note |
|---|---|---|---|
| уровень | level | code (`Level`, `levels.rs`) | a price level built from pivots |
| основной уровень | main level | code (`pk`, `lm`) | |
| сетап | setup | code (`funnel.rs`: «уровень (сетап: кластер пивотов с ценой)») | a cluster of pivots with a price = the level |
| пивот | pivot | code (`PIV`, `pivots`) | a reversal point of candles |
| каскад | cascade | code (`kc`, cascade steps) | a setup of ≥ 3 pivots |
| ступень каскада | cascade step | code | |
| закол / заколоть | zakol / to zakol / zakoled | code (`ZAKOL`, `"zakol"`) | a new pivot beyond the earlier one in the breakout direction (a stab through the level). Kept as the code identifier; gloss at first use: «zakol (a stab through the level)» |
| прокол | pierce | code (`noapp_pierce`) | a candle / tick goes through the level and does not close beyond it |
| пробой | breakout | code (`src/breakout`) | |
| ложный пробой | false breakout | new | |
| слабый пробой | weak breakout | new (key `kc`, `ov` group) | |
| перепробой | re-breakout | new | breakout again after a zakol (В-246); no English usage in the repository |
| проторговка | consolidation | code (`consolidation`, 2 hits) | price trading in a narrow band at the level before the breakout |
| касание | touch | code (`touch`) | |
| подход | approach | code (`approach`) | |
| свежесть | freshness | code (`fresh`) | age of the pivot / setup |
| зона входа | entry zone | new (key `e`, `ev`) | |
| допуск | tolerance | new | |
| монета | coin | new | contract / symbol of the exchange; `symbol` in code |
| плотность / стена | density / wall | new | order-book density; a wall = a large resting order |
| стакан | order book | code (`book`) | |

## Trade

| RU | EN | Source | Note |
|---|---|---|---|
| сделка | trade | code | a whole trade = entry + exits |
| вход / выход | entry / exit | code (`exit.*`) | parts of a trade (п. 41); never «buy» / «sell» |
| покупка / продажа | buy order / sell order | new (п. 41) | the **side of an order** only, never a part of a trade |
| сторона (лонг / шорт) | side (long / short) | code | |
| сторона ордера | order side | new (п. 41) | |
| по аску / по биду | at the ask / at the bid | new (п. 41) | fill prices |
| тейк | take (take-profit) | code (`TakeForm`, `NextTake`, `n_tp`) | |
| лесенка | ladder | code (`ladder`) | a series of takes / entry steps |
| трейл | trail (trailing stop) | code (`trp`, `tl`) | |
| стоп | stop | code | |
| безубыток | breakeven | code (`breakeven`) | |
| возврат к уровню | return to level | code (`rt`) | exit by return through the level |
| пачка / лот | lot | code (`lot`, `lot1`, `lot2`) | «первая пачка» = first lot |
| заявка | order | new | an exchange order; «ордер» = order as well |
| маржа | margin | new | |
| плечо | leverage | new | |
| позиция | position | new | |
| мейкер / тейкер | maker / taker | new | |
| комиссия | fee | new | |
| проскальзывание | slippage | code (`slip_bps`) | |
| задержка | latency | code (`lat_ms`) | |

## Results and risk

| RU | EN | Source | Note |
|---|---|---|---|
| просадка (счёта, $ и % маржи) | drawdown | code / new | equity drawdown in reports (п. 35) |
| просадка (рынка, режим) | market dip | new | routine intraday market drop (В-86); never «flash crash» |
| пролив | flash crash | repo (owner: «флеш-креш») | a real market crash only (В-86) |
| перехай | re-high | new | days between new equity highs (longest, mean, p90, open tail) = time under water; keep the word «перехай» in owner quotes |
| эквити / кривая счёта | equity curve | new | |
| компаундинг | compounding | new | 100 % reinvestment (п. 39) |
| Шарп | Sharpe | new | |
| Σ $ | Σ $ | — | unchanged |
| стоп-убыток, R:R | stop loss, R:R | new | |
| bps | bps | — | unchanged; distances in bps |

## Research

| RU | EN | Source | Note |
|---|---|---|---|
| протокол (до счёта) | protocol (before the run) | repo (`protocol.md`) | `--prereg` = registered before the run, then immutable |
| предрегистрация | pre-registration | new | |
| поправка | amendment | new | an addition to an immutable record |
| раздел протокола | protocol section | new (`PS-N`) | |
| вердикт | verdict | repo | |
| работает / не работает / не ясно / описательно | works / does not work / unclear / descriptive | new | chron.py enum values — the tool keeps the Russian values until it is changed |
| «не увидели» | «not seen» | new | the check could see an effect of plausible size and saw none |
| «опровергнут» | «refuted» | new | |
| «проверка слепа» | «the check is blind» | new | underpowered: the minimal detectable effect exceeds the plausible effect |
| подбор / подтверждение | selection / confirmation | repo (`selection_bias.py`) | parameters chosen on one part / checked on another |
| «найдено на этих данных» | «found on this data» | new | owner-ordered label (п. 9) |
| измерено / модель / догадка | measured / model / guess | new | labels of numbers (п. 9) |
| шум | noise | new | |
| вселенная | universe | code (`universe`) | the set of coins |
| окно | window | code | period of a run |
| клетка (бэктеста) | cell (of a backtest) | new | side × cell × universe × window |
| летопись (Летопись) | Chronicle | repo (`CHRONICLE.md`, `chron.py`) | the DB on srv; entries `L-N`, sections `PS-N` |
| запись (Летописи) | entry | new | |
| карточка | card | repo (`kb/` cards) | a file of `kb/**` |
| база знаний | knowledge base (kb) | repo (`kb/`) | |
| гипотеза | hypothesis | new | |

## Roles and process

| RU | EN | Source | Note |
|---|---|---|---|
| владелец | owner | repo | |
| координатор (коорд) | coordinator | repo (`coord-handoff.md`) | main thread |
| исполнитель (исп) | executor | repo (brief: «executor thread») | `poteto-mode/SKILL.md` says «worker» — same role |
| проверяющий (пров) | verifier | repo (`poteto-mode`) | a different model from the executor |
| читатель (чит) | reader | repo (`reader` helper) | |
| критик (крит) | critic | repo | |
| палач | executioner | repo (thread names `executioner-*`) | the audit mode that attacks every result (В-240, В-247, п. 45) |
| суд координатора | coordinator's ruling | new | the coordinator's decision on a pass |
| приказ (приказы владельца) | standing order | repo (`preferences.md`) | owner's standing orders, numbered `п. N` |
| бриф | brief | repo | the task text given to a child thread |
| передача дел | handoff | repo (`coord-handoff.md`) | |
| клир | clear (`/clear`) | repo | |
| дочерний тред | child thread | repo | |
| проход | pass | new | one round of work / audit |
| слияние / ветка / тег | merge / branch / tag | — | |
| гейт | gate | repo | a check before merge |
| холд | hold | code (`HOLD`) | a pause |
| «Слабые места» | «Weak points» | new | card section demanded by п. 45; keep the heading as a new English one: `## Weak points` |

## Card and document headings

Fixed English for every standard heading, bold label and front-matter word of `kb/**` cards, `kb/_templates/**` and reports. Counts are cards in `kb/**` on 02.12 (script). A heading is translated together with its card; the heading text may carry a suffix in `( … )` (date, thread) — the suffix is translated word by word, ids and times stay. **Until the tools that match the Russian headings are changed (card TK-836, section «Tools that match Russian»), cards are translated in the body only if the tool does not read the heading; the heading text itself follows this table in the same commit as the tool fix.**

### Front matter (already English — unchanged)

Keys: `id`, `type`, `status`, `title`, `date`, `links`, `supersedes`, `source`. `type`: `decision`, `task`, `protocol`, `runbook`, `finding`, `machine`, `rule`. `status`: `open`, `running`, `done`, `superseded`, `dropped`. Only `title:` values and free text are translated; `title` keeps ids («В-N —», «TK-N:») as they are.

### Headings (level `##` unless noted)

| RU | EN | Cards |
|---|---|---|
| Слово владельца | Owner's words | 208 (every decision, template) |
| Суть | Summary | 263 |
| Заменяет | Supersedes | 48 |
| Замены | Replacements | 4 |
| Оглавление | Contents | 229 (generated in decision-registry cards) |
| Запись реестра | Registry entry | 229 |
| Состояние | State | 141 |
| Дальше | Next | 182 |
| Дальше (по порядку) / Дальше по порядку / Дальше (порядок) | Next (in order) | 3 + 2 + 2 |
| Артефакты | Artifacts | 69 |
| Файлы | Files | 36 |
| Закрыто (дата, координатор) | Closed (date, coordinator) | 20 |
| Слито (дата, координатор) | Merged (date, coordinator) | 7 |
| Посадка (дата, проверяющий `thr_…`) | Landing (date, verifier `thr_…`) | 17 + 2 |
| Отступления | Deviations | 20 |
| Отклонения | Deviations | 11 |
| Сделано / Что сделано | Done / What was done | 12 + 5 + 2 |
| Проверяющий | Verifier | 12 |
| Проверки / Проверка | Checks / Check | 11 + 2 |
| Дополнение | Addendum | 10 |
| Повторено | Repeated | 8 |
| Итог | Result | 8 + 6 |
| Счётчик испытаний | Trial counter | 7 |
| Суд | Ruling | 5 |
| Передача дел … | Handoff … | ≈ 25 |
| Гейт | Gate | 4 + 2 |
| Причины | Causes | 4 |
| Что это | What this is | 3 |
| Находки | Findings | 3 |
| Заказ исполнителю | Order to the executor | 3 |
| Команды | Commands | 2 |
| Решение | Decision | 2 |
| Детали | Details | 2 |
| Связано | Related | 2 |
| Грабли | Pitfalls | 2 |
| Устройство | Design | 2 |
| Правка | Fix | 2 |
| Как делалось | How it was done | 2 |
| Метод | Method | 2 |
| vN — ход | vN — progress | 2 |
| Слабые места (п. 45) | Weak points | new, required in every executor report card |
| Опись | Inventory | TK-836 |

### Bold labels in card bodies

| RU | EN |
|---|---|
| Ответ плана. | Plan answer. |
| Возражение. | Objection. |
| Дальше: / Дальше (по порядку): | Next: / Next (in order): |
| Идёт на srv: | Running on srv: |
| Сделано: / Сделано. / Готово: | Done: / Done. / Ready: |
| Решено: | Decided: |
| Отступления: | Deviations: |
| Алгоритм: варианты — …; замер — …; выбран — … потому что … | Algorithm: variants — …; measurement — …; chosen — … because … (п. 6; the report line the verifier checks) |
| Состояние: | State: |
| Итог. | Result. |
| Шум (`selection_bias.py`, модель): | Noise (`selection_bias.py`, model): |
| Грабли: | Pitfalls: |
| Правка: | Fix: |
| Находка: | Finding: |
| Код / Данные / Движок / Кластеры | Code / Data / Engine / Clusters |

### Labels of numbers and statuses in reports

| RU | EN |
|---|---|
| измерено / модель, на допущении … / догадка | measured / model, on the assumption … / guess |
| найдено на этих данных | found on this data |
| подбор / подтверждение | selection / confirmation |
| не проверено | not checked |
| считается / на проверке | being computed / under check |
| оценка (срок) | estimate |
| «не увидели» / «проверка слепа» / «опровергнут» | «not seen» / «the check is blind» / «refuted» |
| работает / не работает / не ясно / описательно / — (не размечено) | works / does not work / unclear / descriptive / — (not labelled); Chronicle enum values stay Russian in the DB and the CLI until the tool is changed |
| лонг / шорт | long / short |
| READY / BLOCKED / PASS / FIX / RETURN | unchanged (already English) |
| сделано, идёт, срок | done, running, deadline |
| приказ (п. N) | standing order (п. N): the numbering `п. N` is kept; «п.» is a Russian abbreviation inside an id — never rewritten as «item» |

### Units and recurring words

| RU | EN |
|---|---|
| тыс. / млн / млрд | k / M / bn |
| мин / ч / сут / мс / с | min / h / d / ms / s |
| шт / раз / знаков | pcs / times / characters |
| ГБ / МБ / КБ | GB / MB / KB (Latin letters in the unit only) |
| ГГГГ-ММ-ДД | YYYY-MM-DD |
| GMT+4, UTC | unchanged |
| ≈, ≥, ≤, Σ, →, — | unchanged |
| «до счёта» / «после счёта» | «before the run» / «after the run» |
| «в бою» / «боевой» | in production / production (binary, page) |
| «живая страница» | live page |
| «потолок» / «пол» | cap / floor |
| «база» (вариант) | base (variant) |

## Terms added by TK-843 (В-250)

Chosen by the translators of the active set, used consistently in the files translated by `TK-843`. `МПП` / `МПУ` (abbreviations nobody decoded) stay as written.

### Names of the owner's pages (UI)

| RU | EN |
|---|---|
| «Сделки» | Trades |
| «Воронка» | Funnel |
| «Эквити» | Equity |
| «Признаки» | Features |
| «Конфиг» | Config |
| «Конфиг прогона» | Run Config |
| «Конструктор» | Constructor |
| «Пересчитать движком» | Recalculate with the engine |
| «30 дней» | 30 days |

### Engine

| RU | EN |
|---|---|
| минутка | minute bar |
| дыра | hole |
| гэп | gap |
| ступень | step |
| отпечаток | fingerprint |
| постановка | setting |
| шаг цены | price tick |
| рама | frame |
| допускающий пивот | admitting pivot |
| пробитый пивот | broken pivot |
| мёртвая зона | dead zone |
| заход | attempt |
| заход за дальний член | an excursion beyond the far member |
| лента | tape |
| гнездо | slot |
| лимитка | limit order |
| боковик | sideways range |
| перебор | grid search |
| свежий уровень | fresh level |
| свежесть по владельцу | owner freshness |
| наклонная линия / наклонка | sloped line |
| отрыв | drift |
| пул | pool |
| живость | liveness |
| запрет | ban |
| отсев | rejection |
| цена-заменитель | proxy price |
| опора | anchor |
| место (портфеля) | place (of the portfolio) |
| перекос | skew |
| обвал | collapse |
| выброс | spike |
| запас | cushion |

### Research

| RU | EN |
|---|---|
| витрина | showcase |
| зачёт | scoring |
| опись | inventory |
| ворота | gate |
| светофор | traffic light |
| веер | fan |
| вилка | bracket |
| МДЭ | MDE |
| ДИ | CI |
| допуск входа | entry permission |
| обрезка | truncation |
| пост-хок | post-hoc |
| Срез | Slice |
| Винрейт | Win rate |
| «Найдено:» | «Finding:» |
| задание | job |
| НОД | GCD |
| мкУЕ | micro-USD |
| сжатие NATR | NATR squeeze |

## Terms added by TK-838 (chronicle translations, В-249)

A term the glossary lacked when the 43 records in use were translated. An existing line above wins over a line here; where one Russian word has two real senses, the second sense is a row in «Sense notes» with an example.

| RU | EN | Note |
|---|---|---|
| состав | composition | the composition of a coin set |
| подгонка / переподгонка | fitting / overfitting | |
| охрана | guard | |
| подсадка | plant | a planted known effect, a test of the pipeline |
| усиление | strengthening | |
| сожжённость | burn | |
| средний плюс / средний минус | average win / average loss | always the two numbers with counts, never one mixed mean |
| двойник | twin | a cell with the same signals |
| разгон | warm-up | |
| недобор | shortfall | |
| ряд | series | a daily series |
| признак | feature | |
| прогон | run | |
| хвост | tail | |
| защита | protection | |
| разрыв | break | |
| равновесный | equal-weight | |
| четвёрка / тройка | quad / triple | |
| плато | plateau | |
| граф | graph | the graph of regions |
| тариф | tariff | the owner's fee tariff |
| склейка | concatenation | |
| повтор | rerun | |
| пометка | mark | |
| урезан | truncated | |
| нуль | null | the null distribution, e.g. «нуль перестановок» → permutation null |
| рождённый уровень | born level | one rendering (not «newborn level»): L-651, PS-1136 |
| свипы-вспышки | sweep bursts | |
| кругооборот | round-trip flow | |
| опорные ряды | anchor series | |
| «Здорово» (verdict label) | «Sound» | |
| «по вчера» | «through yesterday» | |
| «назначено» | «assigned» | |
| Записи (section of a card) | Notes | |
| суд (in a body text) | court | the instance that rules: «закажет суд» → the court orders; «поправка суда» → amendment of the court (PS-1121, PS-1122, PS-1138). The existing lines «суд координатора» → coordinator's ruling and the card heading «Суд» → Ruling stay |
| держится на … | rests on … | a dependence (a check that «the effect does not rest on …»); not «holds» |
| держится / не держится | holds / does not hold | a result stays true; not «rests on» |
| R2 | R2 | the frozen candidate; a name, never glossed («the reference») |

Section names for `--section` (English forms): Level, Signal and filters, Entry, Exit, Portfolio, Execution and costs.

### Two senses of one word

| RU | EN | When |
|---|---|---|
| корзина | basket | a group of coins: «корзина похожих монет» → a basket of similar coins (PS-1073) |
| корзина | bucket | a statistical bin or category: «шесть четырёхчасовых корзин» → six four-hour buckets; «отдельная корзина «без истории»» → a separate bucket «no history» |

### Sense notes (the English word is the same as an existing line; the original's sense differs)

| RU | EN | Existing line | Sense and example |
|---|---|---|---|
| запас | inventory | запас → cushion | open levels of a quoting grid: «наклон котировок по запасу» → a tilt of quotes by inventory (PS-1062); a safety margin stays «cushion»: «охват с запасом ×2» → coverage with a ×2 cushion |
| допуск | admission | допуск → tolerance | admission to a step: «Допуск в шаг 8» → Admission to step 8; a numeric match limit stays «tolerance»: «допуск 1e-9» → tolerance 1e-9 |
| поправка | correction | поправка → amendment | a statistical correction: «поправка Холма» → Holm correction; an addition to an immutable record stays «amendment» |
| настройка | setting | постановка → setting | a parameter set of a procedure: «решающая настройка L40» → the deciding setting L40; «постановка» is the formulation of a problem |
| отбор | selection | подбор → selection | picking cells from a pool by a criterion: «отобрано по Σ > 1 $» → selected by Σ > 1 $; «подбор» is the choice of a parameter value |
| шлюз | gate | ворота / гейт → gate | a check that stops the next step: «шлюз «байт в байт» пройден» → the «byte for byte» gate passed (L-428); the same sense as «гейт» |
| якорь | anchor | опора → anchor | the reference cell of a family: «якорь s4» → the anchor s4; «опора» is a support of a line |
