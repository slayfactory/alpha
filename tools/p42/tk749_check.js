// П-42 TK-749: клик-тест вкладки «Воронка» — VPS София (node18, playwright-core 1.48.2), НЕ на ПК владельца.
// Запуск: PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk749_check.js <url страницы> <каталог выхода> [ширина]
// Делает (ширина 1280 или 390): открыть #funnel → разделы на месте, лестниц и пар нет → ширина контента = ширина шапки → сумма разбиения = число сетапов → видимы только ненулевые правила → NATR: все сетапы, страница 50, значение и порог в строке,
// «только это правило», график среза (свечи + NATR, отметка входа), «шире» → «снять правило» = данным → ссылка на сделку → нет горизонтальной прокрутки страницы → переключение на «Сделки» и обратно → скриншоты.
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
  await pg.waitForSelector('[data-fn=cut] [data-rule]', {timeout: 20000});
  const data = await pg.evaluate(() => fetch('data/funnel.json').then(r => r.json()));
  const setups = await pg.evaluate(() => fetch('data/funnel-setups.json').then(r => r.json()));
  ok(await pg.locator('#toptabs button[aria-selected=true]').innerText() === 'Воронка', 'вкладка «Воронка» выбрана');
  for (const k of ['head', 'seq', 'cut', 'off', 'more']) ok(await pg.locator(`[data-fn=${k}]`).count() > 0, `раздел ${k}`);
  ok(await pg.locator('[data-fn=ladder], [data-fn=variants], [data-fn=meaning]').count() === 0, 'лестницы, «один вкл.», пар и списка «что значит выкл.» на вкладке нет');
  // ширина контента = ширина шапки (тот же контейнер)
  const wd = await pg.evaluate(() => { const a = document.querySelector('.toptabs-in').getBoundingClientRect(), c = document.querySelector('[data-fn=root]').getBoundingClientRect(); return {hl: Math.round(a.left), hr: Math.round(a.right), cl: Math.round(c.left), cr: Math.round(c.right)}; });
  ok(Math.abs(wd.cl - wd.hl) <= 40 && Math.abs(wd.hr - wd.cr) <= 40, `ширина контента равна ширине шапки: шапка ${wd.hl}–${wd.hr}, контент ${wd.cl}–${wd.cr}`);
  // сумма разбиения = сетапов; в списке правил нет строк с нулём (они свёрнуты)
  const P = data.parts, tot = P.only + P.multi + P.dead_zone + P.dead_before + P.cand;
  ok(tot === data.head.setups && setups.length === data.head.setups, `разбиение: ${tot} = ${data.head.setups} сетапов = ${setups.length} строк`);
  const vis = await pg.$$eval('[data-fn=rules] [data-rule]', rs => rs.map(r => ({k: r.dataset.rule, n: +r.children[1].innerText.replace(/\s/g, '')})));
  ok(vis.length > 0 && vis.every(r => r.n > 0), `видимые строки правил — только ненулевые (${vis.length})`);
  ok(await pg.locator('[data-fn=zero]:not([open]) > div').first().isHidden(), 'нулевые правила свёрнуты');
  // числа списка = данным
  for (const r of vis) { const src = data.rules.find(x => x.key === r.k); ok(src && src.n === r.n, `правило ${r.k}: ${r.n}`); }
  // NATR: все срезанные сетапы, страница 50, значение против порога, график с отметкой входа
  await pg.locator('[data-rule=natr]').click();
  const nat = data.rules.find(x => x.key === 'natr');
  ok((await pg.locator('[data-fn=list] h3').innerText()).includes(String(nat.n).replace(/\B(?=(\d{3})+(?!\d))/g, ' ')), `в списке NATR все ${nat.n} сетапов`);
  ok(await pg.locator('[data-fn=list] tbody tr[data-i]').count() === 50, 'на странице 50 строк');
  const txt = await pg.locator('[data-fn=list] tbody tr[data-i]').first().innerText();
  ok(/NATR \d+,\d\d % < \d+,\d\d %/.test(txt), 'в строке значение и порог NATR: ' + txt.replace(/\s+/g, ' ').slice(0, 90));
  await pg.locator('[data-fn=pager] button').nth(1).click();
  ok((await pg.locator('[data-fn=pager] span').first().innerText()).startsWith('51–100'), 'страница 2: 51–100');
  await pg.locator('[data-fn=only] button').nth(1).click();
  const onlyN = setups.filter(x => x.c === 's_natr').length;
  ok(await pg.locator('[data-fn=list] tbody tr[data-i]').count() === Math.min(50, onlyN), `«только это правило»: ${onlyN} сетапов`);
  await pg.locator('[data-fn=only] button').nth(0).click();
  await pg.locator('[data-fn=list] tbody tr[data-i]').first().click();
  await pg.waitForSelector('[data-fn=chart] canvas', {timeout: 8000});
  await pg.waitForTimeout(800);
  ok(await pg.locator('[data-fn=chart] canvas').count() >= 2, 'график среза нарисован (свечи и NATR)');
  const ex = await pg.locator('[data-fn=ex]').innerText();
  ok(/минута среза/.test(ex) && /NATR \d+,\d\d % < \d+,\d\d %/.test(ex), 'подпись графика: минута среза, значение и порог');
  await pg.screenshot({path: `${out}/funnel-${W}-chart.png`, fullPage: false});
  await pg.locator('[data-fn=wide]').click();
  await pg.waitForTimeout(500);
  ok(await pg.locator('[data-fn=chart] canvas').count() >= 2, '«шире — сутки, 5 мин»: график перерисован');
  // убитые проколом: список есть
  const dz = vis.find(r => r.k === 'd_pp');
  if (dz) { await pg.locator('[data-rule=d_pp]').click(); ok(await pg.locator('[data-fn=list] tbody tr[data-i]').count() > 0, 'список «убит проколом в зоне» не пуст'); }
  // таблица «снять правило»
  const offs = await pg.$$eval('[data-fn=off] tbody tr[data-off]', rs => rs.map(r => ({k: r.dataset.off, n: r.children[1].innerText.replace(/\s/g, ''), d: r.children[3].innerText})));
  ok(offs.length === data.off.length, `таблица «снять правило»: ${offs.length} строк`);
  for (const r of offs) { const src = data.off.find(x => x.key === r.k); ok(src && +r.n === src.n && +r.d.replace('−', '-').replace('+', '') === src.dn, `снять ${r.k}: ${r.n} сделок, к базе ${r.d}`); }
  // сделка: ссылка на график сделки
  const trd = setups.find(x => x.tr && x.tr.i != null);
  if (trd) {
    await pg.locator('[data-rule=trade]').click();
    await pg.locator('[data-fn=list] tbody tr[data-i]').first().click();
    ok(await pg.locator('[data-fn=ex] a[href^="#trades/d30/0/"]').count() >= 1, 'сделка: ссылка на график сделки');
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
