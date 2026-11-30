// П-42 TK-796: клик-тест полосы итогов «Конструктора» — эквити двумя линиями, Δ, ось %, компаундинг 100 %. VPS София (node18, playwright-core), НЕ на ПК владельца.
// Запуск: PW=… CHROME=/usr/bin/google-chrome node tk796_check.js http://5.231.25.224:8090/ <каталог: ctor.js ctor.css main.json run.json> <метка варианта> <ширина>
// Данные — живая :8090; ctor.js/css — сборка ветки (подмена маршрутом); POST /api/ctor/run — готовый прогон run.json (движок не запускается); promote — заблокирован.
const {chromium} = require(process.env.PW);
const fs = require('fs');
const [url, dir, vtag, W] = process.argv.slice(2);
const res = [], ok = (n, c, i) => { res.push(!!c); console.log((c ? 'PASS ' : 'FAIL ') + n + (i != null ? ' — ' + JSON.stringify(i).slice(0, 400) : '')); };
const num = (v, d = 3, sign = false) => { if (v == null || v !== v) return '—'; const s = Math.abs(v).toFixed(d).replace('.', ','), z = +s.replace(',', '.') === 0; return (v < 0 && !z ? '−' : sign && !z ? '+' : '') + s; };
function eqStats(e) {
  const day = new Array(e.days).fill(0); e.d.forEach((d, i) => { day[d] += e.v[i]; });
  const m = day.reduce((a, b) => a + b, 0) / day.length, sd = Math.sqrt(day.reduce((a, b) => a + (b - m) ** 2, 0) / Math.max(1, day.length - 1));
  let cum = 0, peak = 0, dd = 0, lastHi = e.start_ms, flat = 0;
  e.t.forEach((t, i) => { cum += e.v[i]; if (cum > peak) { flat = Math.max(flat, t - lastHi); peak = cum; lastHi = t; } dd = Math.max(dd, peak - cum); });
  flat = Math.max(flat, e.start_ms + e.days * 864e5 - lastHi);
  let c = 0; return {sharpe: sd > 0 ? (m / sd) * Math.sqrt(365) : null, dd, flat: flat / 864e5, curve: day.map(x => (c += x))};
}
(async () => {
  const mainEq = JSON.parse(fs.readFileSync(dir + '/main.json')), runJ = fs.readFileSync(dir + '/run.json', 'utf8'), run = JSON.parse(runJ);
  const b = await chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const pg = await b.newPage({viewport: {width: +W, height: 1000}});
  const errs = [];
  pg.on('pageerror', e => errs.push(String(e))); pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); }); pg.on('dialog', d => d.accept());
  await pg.route('**/trades-app/ctor.js*', r => r.fulfill({path: dir + '/ctor.js', contentType: 'application/javascript'}));
  await pg.route('**/trades-app/ctor.css*', r => r.fulfill({path: dir + '/ctor.css', contentType: 'text/css'}));
  await pg.route(`**/data/equity/runs/${mainEq.tag}.json*`, r => r.fulfill({body: JSON.stringify(mainEq), contentType: 'application/json'}));
  await pg.route('**/api/ctor/promote*', r => r.abort());
  await pg.route('**/api/ctor/run*', r => (r.request().method() === 'POST' ? r.fulfill({body: runJ, contentType: 'application/json'}) : r.continue()));
  await pg.goto(url + '#ctor', {waitUntil: 'networkidle'});
  await pg.waitForSelector('#ctor-root .eqc svg path.ln', {timeout: 30e3});
  const ms = eqStats(mainEq), vEq = await (await pg.request.get(url + `data/equity/runs/${vtag}.json`)).json(), vs = eqStats(vEq);
  const A = s => pg.locator(s);
  ok('base: only Основной line', await A('#ctor-root .eqc').getAttribute('data-eq') === 'm' && await A('#ctor-root .eqc path.ln').count() === 1);
  ok('base: daily points = days', +(await A('#ctor-root path[data-line=m]').getAttribute('data-pts')) === mainEq.days, {pts: await A('#ctor-root path[data-line=m]').getAttribute('data-pts'), days: mainEq.days});
  const box = await A('#ctor-root .eqc svg').boundingBox();
  ok('chart height ≥ 120 px', box.height >= 120, box);
  const hov = async p => { const L = 64, pw = box.width - 64 - 56, n = mainEq.days; await pg.mouse.move(box.x + L + (p / (n - 1)) * pw, box.y + 50); await pg.waitForSelector('#ctor-root .eqc .tip'); return A('#ctor-root .eqc .tip').innerText(); };
  let tip = await hov(30);
  ok('base hover: date + $ of Основной', tip.includes(num(ms.curve[30], 2, true) + ' $ · ' + num(ms.curve[30] / 250 * 100, 1, true) + ' %') && /\d\d\.\d\d/.test(tip), {tip, exp: num(ms.curve[30], 2, true)});
  ok('base cells: Шарп/просадка = eqStats', (await A('#ctor-root [data-cell=sharpe] .v').innerText()) === num(ms.sharpe, 2) && (await A('#ctor-root [data-cell=dd] .v').innerText()) .startsWith(num(ms.dd, 2) + ' $ '), {sh: await A('#ctor-root [data-cell=sharpe] .v').innerText(), exp: num(ms.sharpe, 2)});
  await pg.screenshot({path: `${dir}/strip-base-${W}.png`, clip: {x: 0, y: 0, width: +W, height: 440}});
  await pg.mouse.move(5, 900);
  await A('#ctor-root .runb').click();
  await pg.waitForSelector('#ctor-root .eqc[data-eq=mv]', {timeout: 15e3}).catch(() => {});
  ok('variant: two lines', await A('#ctor-root .eqc path.ln').count() === 2 && +(await A('#ctor-root path[data-line=v]').getAttribute('data-pts')) === vEq.days);
  ok('variant accent 2px, main grey 1.4px', await pg.evaluate(() => { const s = q => getComputedStyle(document.querySelector(q)); return s('#ctor-root path[data-line=v]').strokeWidth === '2px' && s('#ctor-root path[data-line=m]').strokeWidth === '1.4px'; }));
  const cv = async k => [await A(`#ctor-root [data-cell=${k}] .v`).innerText(), await A(`#ctor-root [data-cell=${k}] .b`).innerText(), await A(`#ctor-root [data-cell=${k}] .dl`).getAttribute('class').catch(() => '')];
  const cells = {n: await cv('n'), sum: await cv('sum'), sharpe: await cv('sharpe'), dd: await cv('dd'), flat: await cv('flat')};
  console.log(JSON.stringify(cells));
  ok('variant Шарп/просадка/перехай = server eq_stats', cells.sharpe[0] === num(run.sharpe, 2) && cells.dd[0] === num(run.dd, 2) + ' $ ' + num(run.dd / 2.5, 1) + ' %' && cells.flat[0] === num(run.flat_days, 1) + ' дн', [cells.sharpe[0], num(run.sharpe, 2), cells.dd[0], num(run.dd, 2), cells.flat[0], num(run.flat_days, 1)]);
  ok('Δ Шарп text', cells.sharpe[1].includes('Δ ' + num(vs.sharpe - ms.sharpe, 2, true)), cells.sharpe[1]);
  ok('Δ Сделок/Σ colour: ↑ good', (run.n > mainEq.n ? /good/ : /bad/).test(cells.n[2]) && (vs.curve.at(-1) > ms.curve.at(-1) ? /good/ : /bad/).test(cells.sum[2]), [cells.n, cells.sum]);
  ok('Δ Просадка/Перехай colour: ↑ bad', (vs.dd > ms.dd ? /bad/ : /good/).test(cells.dd[2]) && (vs.flat > ms.flat ? /bad/ : /good/).test(cells.flat[2]), [cells.dd, cells.flat]);
  { const cl = await pg.evaluate(() => [...document.querySelectorAll('#ctor-root .strip > div')].filter(e => e.scrollWidth > e.clientWidth + 1).map(e => e.dataset.cell + ' ' + e.scrollWidth + '/' + e.clientWidth)); ok('strip cells not clipped', !cl.length, cl); }
  tip = await hov(45);
  ok('Σ cell: $ and %', cells.sum[0] === num(run.sum, 2, true) + ' $ ' + num(run.sum / 2.5, 1, true) + ' %', cells.sum);
  ok('variant hover: both $', tip.includes(num(ms.curve[45], 2, true) + ' $') && tip.includes(num(vs.curve[45], 2, true) + ' $'), {tip});
  await pg.screenshot({path: `${dir}/strip-variant-${W}.png`, clip: {x: 0, y: 0, width: +W, height: 440}});
  ok('right % axis shown', await A('#ctor-root .eqc text.pr').count() >= 2, await A('#ctor-root .eqc text.pr').allInnerTexts());
  // компаундинг 100 %: acc_{d+1} = acc_d (1 + pnl_d / 250), независимо от страницы
  const cmpEnd = e => { const day = new Array(e.days).fill(0); e.d.forEach((d, i) => { day[d] += e.v[i]; }); let acc = 250; for (const x of day) acc *= 1 + x / 250; return acc - 250; };
  await A('#ctor-root [data-act=compound]').check(); await pg.waitForTimeout(300);
  const em = +(await A('#ctor-root path[data-line=m]').getAttribute('data-end')), ev = +(await A('#ctor-root path[data-line=v]').getAttribute('data-end'));
  ok('compound: line ends = acc_end − 250', Math.abs(em - cmpEnd(mainEq)) < 1e-6 && Math.abs(ev - cmpEnd(vEq)) < 1e-6, {em, exp: cmpEnd(mainEq), ev, expv: cmpEnd(vEq)});
  const csum = await A('#ctor-root [data-cell=sum] .v').innerText(), cb = await A('#ctor-root [data-cell=sum] .b').innerText();
  ok('compound: Σ cells follow (variant + осн.)', csum.startsWith(num(cmpEnd(vEq), 2, true) + ' $') && cb.includes('осн. ' + num(cmpEnd(mainEq), 2, true) + ' $'), {csum, cb, m: cmpEnd(mainEq), v: cmpEnd(vEq)});
  await hov(45);
  await pg.screenshot({path: `${dir}/strip-compound-${W}.png`, clip: {x: 0, y: 0, width: +W, height: 440}});
  await A('#ctor-root [data-act=compound]').uncheck(); await pg.waitForTimeout(300);
  ok('compound off: back to simple', Math.abs(+(await A('#ctor-root path[data-line=m]').getAttribute('data-end')) - ms.curve.at(-1)) < 1e-6);
  await pg.mouse.move(5, 900);
  await A('#ctor-root .kv .val').first().click();
  const inp = A('#ctor-root .vin'); const old = await inp.inputValue(); await inp.fill(String(+old.replace(',', '.') + 1).replace('.', ',')); await inp.press('Enter');
  await pg.waitForTimeout(300);
  ok('edit after run: variant blanked', await A('#ctor-root .eqc').getAttribute('data-eq') === 'm' && (await A('#ctor-root [data-cell=sum] .v').innerText()) === '—' && (await A('#ctor-root .dl').count()) === 0 && (await A('#ctor-root .chip.done').count()) === 0);
  await A('#ctor-root [data-act=undo]').click(); await pg.waitForTimeout(300);
  ok('undo → variant back (same graph as run)', await A('#ctor-root .eqc').getAttribute('data-eq') === 'mv' && (await A('#ctor-root .chip.done').count()) === 1);
  await A('#ctor-root [data-act=redo]').click(); await pg.waitForTimeout(300);
  await pg.screenshot({path: `${dir}/strip-edited-${W}.png`, clip: {x: 0, y: 0, width: +W, height: 440}});
  ok('no horizontal scroll', await pg.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  ok('console clean', !errs.length, errs);
  await b.close();
  console.log(res.every(Boolean) ? 'ALL PASS' : 'FAILED');
})();
