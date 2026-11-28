// П-42 TK-749: клик-тест вкладки «Воронка» — VPS София (node18, playwright-core 1.48.2), НЕ на ПК владельца.
// Запуск: PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk749_check.js <url страницы> <каталог выхода> [ширина]
// Делает (ширина 1280 или 390): открыть #funnel → разделы на месте → числа таблиц = data/funnel.json (строки воронки в сумме = число сетапов; лестница = прогонам; «один выкл.» Δ = n − n(C)) →
// клик по примеру: подпись, график (свечи, линия уровня) → переключение на «Сделки» и обратно не ломает вкладку → нет горизонтальной прокрутки страницы → скриншоты (тёмная и светлая тема).
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, widthArg] = process.argv.slice(2);
const W = +(widthArg || 1280);
fs.mkdirSync(out, {recursive: true});
const base = url.split('#')[0];
const bad = [];
const ok = (c, m) => { if (!c) { bad.push(m); console.log('✗ ' + m); } else console.log('✓ ' + m); };
const num = s => +String(s).replace(/\(.*\)/, '').replace('−', '-').replace(/\s/g, '').replace(',', '.').replace('$', '').replace('+', '') || 0;

(async () => {
  const br = await chromium.launch({executablePath: process.env.CHROME || '/usr/bin/google-chrome', args: ['--no-sandbox']});
  const ctx = await br.newContext({viewport: {width: W, height: 900}, colorScheme: 'dark'});
  const pg = await ctx.newPage();
  const errs = [];
  pg.on('pageerror', e => errs.push(String(e)));
  pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
  await pg.goto(base + '#funnel', {waitUntil: 'networkidle'});
  await pg.waitForSelector('[data-fn=root]', {timeout: 20000});
  const data = await pg.evaluate(() => fetch('data/funnel.json').then(r => r.json()));
  ok(await pg.locator('#toptabs button[aria-selected=true]').innerText() === 'Воронка', 'вкладка «Воронка» выбрана');
  for (const k of ['ladder', 'seq', 'variants', 'meaning']) ok(await pg.locator(`[data-fn=${k}]`).count() > 0, `раздел ${k}`);
  ok(await pg.locator('[data-fn=ladder]').count() === 2, 'два раздела лестницы (база и лестница)');
  ok(await pg.locator('[data-fn=variants]').count() === 3, 'три раздела «один выкл.», «один вкл.», пары');
  // воронка: строки в сумме = число сетапов периода
  const cuts = await pg.$$eval('[data-fn=seq] tbody tr[data-key]', rs => rs.map(r => ({key: r.dataset.key, cut: r.children[1].innerText})));
  const sumCuts = cuts.filter(c => /^(g_|l_)/.test(c.key)).reduce((a, c) => a + num(c.cut), 0) + cuts.filter(c => !/^(g_|l_)/.test(c.key)).reduce((a, c) => a + num(c.cut), 0);
  ok(sumCuts === data.n_setups, `строки воронки в сумме = сетапов в периоде (${sumCuts} из ${data.n_setups})`);
  ok(cuts.length === data.seq.length, `строк воронки ${cuts.length}`);
  // лестница: сделок и Σ $ в таблице = данные
  const lad = await pg.$$eval('[data-fn=ladder] tbody tr[data-id]', rs => rs.map(r => ({id: r.dataset.id, n: r.children[1].innerText, sum: r.children[3].innerText})));
  for (const r of lad) {
    const src = [...data.base, ...data.ladder].find(x => x.id === r.id);
    ok(src && num(r.n) === src.n && Math.abs(num(r.sum) - src.sum) < 0.006, `лестница ${r.id}: сделок ${r.n}, Σ ${r.sum}`);
  }
  // «один выкл.»: Δ к C
  const offs = await pg.$$eval('[data-fn=variants] tbody tr[data-id^="off-"]', rs => rs.map(r => ({id: r.dataset.id, n: r.children[1].innerText, d: r.children[2].innerText})));
  const c0 = data.ladder.find(x => x.id === 'L7');
  for (const r of offs) ok(num(r.d) === num(r.n) - c0.n, `один выкл. ${r.id}: ${r.n} сделок, Δ ${r.d} к C (${c0.n})`);
  // пример: открыть, график
  const btn = pg.locator('[data-ex]').first();
  await btn.click();
  await pg.waitForSelector('[data-fn=chart]', {timeout: 5000});
  const bars = await pg.locator('[data-fn=chart] g[stroke] rect').count();
  ok(bars > 20, `график примера: свечей ${bars}`);
  ok(await pg.locator('[data-fn=chart] line[stroke-dasharray="5 3"]').count() === 1, 'линия уровня на графике');
  ok((await pg.locator('[data-fn=ex]').innerText()).includes('первый убийца'), 'подпись примера: первый и единственный убийца');
  // пример со сделкой: ссылка на график сделки
  const tr = data.examples.findIndex(e => e.trade && e.trade.i != null);
  if (tr >= 0) {
    await pg.locator(`[data-ex="${tr}"]`).click();
    ok(await pg.locator('[data-fn=ex] a[href^="#trades/d30/0/"]').count() === 1, 'пример-сделка: ссылка на график сделки');
  }
  // нет горизонтальной прокрутки страницы
  const over = await pg.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  ok(over <= 1, `нет горизонтальной прокрутки страницы (${over} px)`);
  await pg.screenshot({path: `${out}/funnel-${W}-dark.png`, fullPage: true});
  const errsFunnel = errs.slice();
  // «Сделки» и обратно
  await pg.locator('#toptabs button[data-tab=trades]').click();
  await pg.waitForSelector('#trades-root', {timeout: 20000});
  await pg.locator('#toptabs button[data-tab=funnel]').click();
  ok(await pg.locator('[data-fn=root]').isVisible(), 'возврат на «Воронку»: вкладка на месте');
  // светлая тема
  const tg = pg.locator('#theme, #theme-toggle, button[aria-label*="тем" i], button[title*="тем" i]').first();
  if (await tg.count()) { await tg.click(); await pg.waitForTimeout(300); await pg.screenshot({path: `${out}/funnel-${W}-light.png`, fullPage: true}); }
  ok(errsFunnel.length === 0, 'ошибок консоли на «Воронке» нет' + (errsFunnel.length ? ': ' + errsFunnel.slice(0, 3).join(' | ') : ''));      // ошибки вкладки «Сделки» на пробной копии (нет data/trades) не считаются
  await br.close();
  fs.writeFileSync(`${out}/result-${W}.json`, JSON.stringify({bad, w: W}));
  console.log(bad.length ? `ПРОВАЛ: ${bad.length}` : 'ВСЁ ЗЕЛЁНОЕ');
  process.exit(bad.length ? 1 : 0);
})().catch(e => { console.error(e); process.exit(2); });
