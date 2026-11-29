// П-42 TK-776b: клик-тест вкладки «Конструктор» (живая :8090). VPS София (node18, playwright-core), НЕ на ПК владельца.
// Запуск: PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk776_ctor_check.js <url> <каталог выхода> <ширина>
// Проверки: вкладка открывается (#ctor); три колонки, блоки по графу (живой граф или граф из data/config/run.json); значения ключей блоков = run.json; провода нарисованы;
// клик по блоку → редактор с полями ключей (единицы); правка числа → «Применить» → отметка «изменено»; перечень — кнопками; «Сбросить» возвращает; раскладка горизонтально / вертикально;
// «Прогнать» → ответ сервера (ждёт движок / занято / считает) показан; нет перелива вправо, нет ошибок консоли.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, widthArg] = process.argv.slice(2);
const W = +(widthArg || 1280), H = 900;
fs.mkdirSync(out, {recursive: true});
const res = [];
const ok = (name, cond, info) => { res.push({name, ok: !!cond, info}); console.log((cond ? 'PASS ' : 'FAIL ') + name + (info != null ? ' — ' + JSON.stringify(info).slice(0, 300) : '')); };
(async () => {
  const b = await chromium.launch(process.env.CHROME ? {executablePath: process.env.CHROME, args: ['--no-sandbox']} : {});
  const ctx = await b.newContext({viewport: {width: W, height: H}});
  const pg = await ctx.newPage();
  const errs = [];
  pg.on('pageerror', e => errs.push(String(e)));
  pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
  const base = url.split('#')[0];
  const doc = await (await ctx.request.get(base + 'data/config/run.json')).json();
  const live = await (await ctx.request.get(base + 'api/ctor/live')).json();
  const cfg = {};
  for (const r of doc.rows) if ((r.kind === 'param' || r.kind === 'avail') && !(r.key in cfg)) cfg[r.key] = r.val;
  await pg.goto(base + '#equity', {waitUntil: 'networkidle'});
  await pg.evaluate(() => document.documentElement.classList.add('dark'));
  const tabBtn = pg.locator('#toptabs button', {hasText: 'Конструктор'});
  ok('кнопка вкладки «Конструктор»', await tabBtn.count() === 1);
  await tabBtn.click();
  await pg.waitForSelector('#ctor-root .blk', {timeout: 20000});
  ok('адрес #ctor', (await pg.evaluate(() => location.hash)) === '#ctor');
  const lanes = await pg.$$eval('#ctor-root .lane', ls => ls.map(l => [l.querySelector('h2').textContent, l.querySelectorAll('.blk:not(.and)').length]));
  ok('три колонки: Индикаторы | Сенсоры | Действия', lanes.length === 3 && /Индикаторы/.test(lanes[0][0]) && /Сенсоры/.test(lanes[1][0]) && /Действия/.test(lanes[2][0]), lanes);
  const want = live.graph ? [live.graph.ind.length, live.graph.sens.length, live.graph.act.length] : [3, 8, 9];
  ok('блоков по графу ' + want.join('/'), lanes.map(l => l[1]).join() === want.join(), lanes.map(l => l[1]));
  ok('имя прогона на «Сделках»', (await pg.textContent('#ctor-root .bar h1')).trim() === live.tag, live.tag);
  const paths = await pg.$$eval('#ctor-root svg.wires path', ps => ps.length);
  ok('провода нарисованы', paths >= 10, paths);
  const tiles = await pg.$$eval('#ctor-root .res > div', ds => ds.map(d => d.textContent));
  ok('сводка: сделок и Σ', tiles[0].includes(String(live.summary.n)) && tiles[1].includes(String(live.summary.sum.toFixed(2)).replace('.', ',')), tiles.slice(0, 4));
  if (live.busy.length) ok('занято показано', await pg.locator('#ctor-root [data-busy]').count() === 1, live.busy);
  await pg.screenshot({path: out + '/ctor-' + W + '.png', fullPage: true});
  // редактор: блок «Выход от уровня и по времени» (ключ rf)
  await pg.click('#ctor-root [data-b="exit"]');
  await pg.waitForSelector('#ctor-root [data-editor="exit"]');
  const inp = pg.locator('#ctor-root [data-editor="exit"] input[data-key="rf"]');
  ok('поле rf = run.json', (await inp.inputValue()) === String(cfg.rf).replace('.', ','), [await inp.inputValue(), cfg.rf]);
  const unit = await pg.textContent('#ctor-root [data-editor="exit"] .f:has(input[data-key="rf"]) .u');
  ok('единица rf — %', unit.trim() === '%', unit);
  await inp.fill('0,3');
  await pg.click('#ctor-root [data-editor="exit"] [data-apply]');
  ok('«изменено: rf»', (await pg.textContent('#ctor-root [data-changed]')).includes('rf'));
  ok('блок отмечен изменённым', await pg.locator('#ctor-root [data-b="exit"] .chg').count() === 1);
  const seg = pg.locator('#ctor-root [data-editor="exit"] .seg button');
  ok('rk — перечень кнопками', await seg.count() >= 2, await seg.count());
  await pg.screenshot({path: out + '/ctor-' + W + '-edit.png', fullPage: false});
  await pg.click('#ctor-root [data-editor="exit"] .ft .btn:first-child');
  ok('«Сбросить» — правок нет', await pg.locator('#ctor-root [data-changed]').count() === 0);
  // раскладка
  await pg.click('#ctor-root .bar .seg button:nth-child(2)');
  ok('горизонтально', await pg.locator('#ctor-root > div.h').count() === 1);
  await pg.screenshot({path: out + '/ctor-' + W + '-h.png', fullPage: true});
  await pg.click('#ctor-root .bar .seg button:nth-child(1)');
  // «Прогнать»: движок без графа → «ждёт движок TK-776a», занято → «занято»; ничего не считается без графа
  await pg.click('#ctor-root [data-run]');
  await pg.waitForSelector('#ctor-root [data-run-state]:not([data-run-state="running"])', {timeout: 20000}).catch(() => null);
  const rs = await pg.getAttribute('#ctor-root [data-run-state]', 'data-run-state');
  ok('«Прогнать» — ответ сервера', live.engine ? ['running', 'busy', 'done'].includes(rs) : rs === 'wait_engine', [rs, live.engine]);
  const sw = await pg.evaluate(() => document.documentElement.scrollWidth - innerWidth);
  ok('нет перелива вправо', sw <= 0, sw);
  ok('нет ошибок консоли', errs.length === 0, errs);
  fs.writeFileSync(out + '/result-' + W + '.json', JSON.stringify(res, null, 1));
  await b.close();
  const bad = res.filter(r => !r.ok).length;
  console.log(bad ? `FAIL ${bad} из ${res.length}` : `PASS все ${res.length}`);
  process.exit(bad ? 1 : 0);
})();
