// П-42 TK-770: клик-тест «Эквити» по прогонам (data/equity/runs.json). София (node18, playwright-core), НЕ на ПК владельца; живая :8090.
// PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk770_check.js <url> <каталог выхода> <ширина>
// Два прогона на одном графике проверяются подменой ответов runs.json / runs/d60x.json в браузере (живые данные не трогаются).
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, widthArg] = process.argv.slice(2);
const W = +(widthArg || 1280), H = W <= 640 ? 800 : 900, base = url.split('#')[0];
fs.mkdirSync(out, {recursive: true});
let fail = 0;
const ok = (name, cond, info) => { if (!cond) fail++; console.log((cond ? 'PASS ' : 'FAIL ') + name + (info != null ? ' — ' + JSON.stringify(info) : '')); };
const rows = pg => pg.$$eval('#eq-view table[data-vtable] tbody tr', a => a.map(r => ({line: r.dataset.line, name: r.cells[0].textContent, f: Object.fromEntries([...r.cells].slice(1).map(c => [c.dataset.f, c.textContent]))})));
(async () => {
  const b = await chromium.launch(process.env.CHROME ? {executablePath: process.env.CHROME, args: ['--no-sandbox']} : {});
  const pg = await b.newPage({viewport: {width: W, height: H}});
  const errs = [];
  pg.on('pageerror', e => errs.push(String(e)));
  pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
  await pg.goto(base + '#equity', {waitUntil: 'networkidle'});
  await pg.waitForSelector('#eq-view table[data-vtable]', {timeout: 15000});
  let r = await rows(pg);
  ok('одна линия d60', r.length === 1 && r[0].line === 'd60', r);
  ok('сделок 73, сумма +14,08 $', r[0].f.n === '73' && r[0].f.sum === '+14,08', r[0].f);
  const hd = await pg.$$eval('#eq-view thead th', a => a.map(x => x.textContent));
  ok('столбцы: Линия + 9 метрик', hd.join('|') === 'Линия|Сделок|Сумма, $|На сделку, $|Шарп (год)|Просадка, $|Просадка, % маржи|Перехай, сут.|R:R|Худшая сделка, $', hd);
  const sub = await pg.textContent('#eq-sub');
  ok('подпись периода 25.09–24.11, без 01.07–13.11', /25\.09–24\.11/.test(sub) && !/01\.07|13\.11/.test(sub), sub);
  const old = await pg.evaluate(() => ({views: !!document.getElementById('eq-views'), tabs: !!document.getElementById('eq-tabs'), fan: [...document.querySelectorAll('#pane-equity button')].some(b => /Веер|Лонг|Шорт|Варианты/.test(b.textContent)), pick: document.querySelectorAll('#eq-view .vr-pick').length, cards: document.querySelectorAll('#eq-view .eq-card').length, blocks: [...document.querySelectorAll('#eq-blocks .eqb')].map(x => x.dataset.block)}));
  ok('старого нет: переключатели, веер, выбор Шорт / Лонг', !old.views && !old.tabs && !old.fan && old.pick === 0 && old.cards === 1, old);
  ok('блок «Резкость подхода» на месте, блоков d60-eq / d60-sum нет', old.blocks.length === 1 && old.blocks[0] === 'tk761-approach', old.blocks);
  const geo = await pg.evaluate(() => { const s = document.querySelector('svg[data-chart="var"]').getBoundingClientRect(), v = document.getElementById('eq-view').getBoundingClientRect(); const p = document.querySelector('[data-chart="var.d60"]'); return {sw: s.width, vw: v.width, fin: +p.getAttribute('data-final')}; });
  ok('график на всю ширину карточки', geo.sw >= geo.vw - 60, geo);
  ok('итог линии == +14,075 $', Math.abs(geo.fin - 14.075018) < 1e-6, geo.fin);
  // подсказка под курсором
  const bb = await (await pg.$('[data-chart="var.hover"]')).boundingBox();
  await pg.mouse.move(bb.x + bb.width * 0.8, bb.y + bb.height / 2); await pg.waitForTimeout(200);
  const tipT = await pg.evaluate(() => { const t = document.getElementById('tip'); return t.style.display === 'block' ? t.textContent : ''; });
  ok('подсказка с числом $', /UTC/.test(tipT) && /\$/.test(tipT), tipT);
  await pg.mouse.move(2, 2);
  await pg.screenshot({path: `${out}/eq-main-${W}.png`, fullPage: true});
  // старые хеши — открывают первый прогон
  for (const h of ['#equity/short/-/san', '#equity/fan/short/', '#equity/both/L-x/S-y']) {
    await pg.goto(base + h); await pg.reload({waitUntil: 'networkidle'}); await pg.waitForSelector('#eq-view table[data-vtable]');
    const rr = await rows(pg); ok('старый хеш ' + h + ' → d60', rr.length === 1 && rr[0].line === 'd60' && rr[0].f.n === '73', rr.map(x => x.line));
  }
  // два прогона: подмена
  const d60 = await (await pg.request.get(base + 'data/equity/runs/d60.json')).json();
  const x2 = Object.assign({}, d60, {tag: 'd60x', v: d60.v.map(v => v * 0.5)});
  await pg.route('**/data/equity/runs.json*', route => route.fulfill({contentType: 'application/json', body: JSON.stringify([{tag: 'd60', name: '«Сделки» сейчас'}, {tag: 'd60x', name: 'вдвое меньше'}])}));
  await pg.route('**/data/equity/runs/d60x.json*', route => route.fulfill({contentType: 'application/json', body: JSON.stringify(x2)}));
  await pg.goto(base + '#equity'); await pg.reload({waitUntil: 'networkidle'}); await pg.waitForSelector('#eq-view .vr-pick');
  r = await rows(pg);
  ok('два прогона в выборе, выбран первый (по умолчанию)', r.length === 1 && r[0].line === 'd60' && (await pg.$$('#eq-view .vr-pick button')).length === 2);
  await pg.click('#eq-view .vr-pick button[data-var="d60x"]'); await pg.waitForSelector('#eq-view tr[data-line="d60x"]');
  r = await rows(pg);
  const paths = await pg.$$eval('#eq-view svg path[data-chart^="var."]', a => a.map(p => [p.dataset.chart, +p.dataset.final, p.getAttribute('stroke')]));
  ok('две линии на одном графике, свои цвета, две строки таблицы', r.length === 2 && paths.length === 2 && paths[0][2] !== paths[1][2] && r[1].f.n === '73' && r[1].f.sum === '+7,04', {r: r.map(x => x.f.sum), paths});
  ok('хеш держит оба прогона', /#equity\/d60\.d60x$/.test(await pg.evaluate(() => location.hash)), await pg.evaluate(() => location.hash));
  await pg.screenshot({path: `${out}/eq-two-${W}.png`, fullPage: true});
  await pg.click('#eq-view .vr-pick button[data-var="d60x"]'); await pg.waitForTimeout(200);
  await pg.click('#eq-view .vr-pick button[data-var="d60"]'); await pg.waitForTimeout(200);
  ok('последний выбранный прогон не снимается', (await rows(pg)).length === 1);
  await pg.unroute('**/data/equity/runs.json*'); await pg.unroute('**/data/equity/runs/d60x.json*');
  const ov = await pg.evaluate(() => ({sw: document.documentElement.scrollWidth, iw: innerWidth}));
  ok('нет горизонтального перелива страницы', ov.sw <= ov.iw + 1, ov);
  await pg.goto(base + '#equity'); await pg.reload({waitUntil: 'networkidle'});
  for (const k of ['trades', 'funnel', 'features', 'config', 'equity']) {
    await pg.click(`[data-tab="${k}"]`); await pg.waitForTimeout(3000);
    const vis = await pg.evaluate(k => { const s = [...document.querySelectorAll('[role=tab]')].find(b => b.dataset.tab === k); return {sel: s && s.getAttribute('aria-selected'), h: document.body.innerText.length}; }, k);
    ok('вкладка «' + k + '» жива', vis.sel === 'true' && vis.h > 300, vis);
    await pg.screenshot({path: `${out}/tab-${k}-${W}.png`, fullPage: false});
  }
  ok('ошибок консоли 0', errs.length === 0, errs.slice(0, 5));
  await b.close();
  console.log(fail ? 'FAILED ' + fail : 'ALL PASS');
  process.exit(fail ? 1 : 0);
})();
