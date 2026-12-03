// TK-856: click test of «Сделки» · «База (бот)» on :8090 (Sofia, 1920): node tk856_click.js <page url> <png>; PW = playwright-core path, CHROME = browser.
// Checks: the default tab of «Сделки» is the base (label «База (бот) · 01.01 – <D> · N»), the table has N rows = index.json, totals of the summary
// (count, Σ $, wins, stops, МПП / МПУ averages of wins and losses) = sums over the table cells, МПП ≥ P&L ≥ МПУ in every row (cells, $ and %),
// sorting by МПП works, the old periods stay selectable and open their own sets, the «Бот» tab still exists, no JS errors.
const pw = require(process.env.PW);
const ok = (c, m) => { if (!c) { console.error('FAIL ' + m); process.exitCode = 1; } else console.log('ok ' + m); };
const val = s => +String(s).split('\n')[0].replace(/\s/g, '').replace('−', '-').replace(',', '.').replace(/[^0-9.+-]/g, '');
(async () => {
  const b = await pw.chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const p = await b.newPage({viewport: {width: 1920, height: 1080}});
  const errs = []; p.on('pageerror', e => errs.push(String(e)));
  await p.goto(process.argv[2] + '#trades', {waitUntil: 'networkidle'});
  await p.waitForSelector('[data-trt] tbody tr', {timeout: 30000});
  const idx = await p.evaluate(() => fetch('data/trades-base/index.json', {cache: 'no-cache'}).then(r => r.json()));
  const scale = await p.evaluate(() => window.P42_POS.scale), margin = await p.evaluate(() => window.P42_POS.margin);
  const tab = (await p.textContent('#tr-per [data-state="active"]')).trim();
  console.log('tab: ' + tab);
  ok(/^База \(бот\) · 01\.01 – \d\d\.\d\d · \d+$/.test(tab) && tab.endsWith('· ' + idx.trades.length), 'default tab = «База (бот) · 01.01 – D · N»');
  if (!idx.live_hi) ok(tab.includes(idx.hi.slice(8, 10) + '.' + idx.hi.slice(5, 7)), 'tab ends at the last archive day ' + idx.hi);
  const rows = await p.$$eval('[data-trt] tbody tr', trs => trs.map(tr => { const g = f => tr.querySelector(`[data-f="${f}"]`); return {pnl: +g('pnl').dataset.v, mfe: +g('mfe').dataset.v, mae: +g('mae').dataset.v, pnlT: g('pnl').innerText, mfeT: g('mfe').innerText, maeT: g('mae').innerText, pct: g('pct').innerText, kind: g('kind').innerText}; }));
  ok(rows.length === idx.trades.length, `table rows ${rows.length} = index.json ${idx.trades.length}`);
  const bad = rows.filter(r => !(r.mfe >= r.pnl - 1e-9 && r.pnl >= r.mae - 1e-9) || !(val(r.mfeT) >= val(r.pnlT) && val(r.pnlT) >= val(r.maeT)));
  ok(bad.length === 0, `МПП ≥ P&L ≥ МПУ in all ${rows.length} rows (values and shown cells; violations ${bad.length})`);
  const c = idx.cols, I = k => c.indexOf(k);
  const sum = a => a.reduce((x, y) => x + y, 0), r2 = x => Math.round(x * 100) / 100;
  const tsum = sum(rows.map(r => val(r.pnlT))), isum = sum(idx.trades.map(t => t[I('pnl')])) * scale;
  const sm = await p.$eval('[data-trs] tbody tr', tr => Object.fromEntries([...tr.querySelectorAll('[data-f]')].map(td => [td.dataset.f, td.innerText])));
  console.log('summary: ' + JSON.stringify(sm));
  ok(val(sm.n) === rows.length, 'summary count = rows');
  ok(Math.abs(val(sm.sum) - tsum) <= 0.005 * rows.length + 0.01 && Math.abs(val(sm.sum) - r2(isum)) <= 0.01, `summary Σ ${sm.sum} = table Σ ${tsum.toFixed(2)} (cell rounding) = data Σ ${isum.toFixed(2)}`);
  const w = rows.filter(r => r.pnl > 0), l = rows.filter(r => r.pnl < 0), avg = (a, k) => sum(a.map(r => r[k])) / a.length;
  ok(sm.win.replace(/\s/g, '') === `${w.length}из${rows.length}`, `wins ${sm.win} = rows with P&L > 0 (${w.length})`);
  ok(val(sm.stops) === rows.filter(r => r.kind === 'стоп').length, `stops ${sm.stops} = stop rows`);
  for (const [f, a, k] of [['mfew', w, 'mfe'], ['mfel', l, 'mfe'], ['maew', w, 'mae'], ['mael', l, 'mae']])
    ok(Math.abs(val(sm[f]) - r2(avg(a, k))) <= 0.011, `summary ${f} ${sm[f].split('\n')[0]} = mean of table ${k} over ${a.length} rows (${avg(a, k).toFixed(2)})`);
  const pc = rows.slice(0, 50).every(r => Math.abs(val(r.pct) - r2(r.pnl / margin * 100)) <= 0.011);
  ok(pc, '% маржи = $ / margin × 100 (first 50 rows)');
  const nl = idx.trades.filter(t => t[I('live')]).length, lv = await p.$$eval('[data-trt] tbody [data-f="time"][data-live]', tds => tds.map(td => td.title));
  ok(lv.length === nl && lv.every(t => t === 'день без архива, заменится архивом ~11:00 GMT+4'), `live-day rows marked with the tooltip: ${lv.length} = index ${nl}`);
  if (idx.live_hi) ok(tab.includes(idx.live_hi.slice(8, 10) + '.' + idx.live_hi.slice(5, 7)), 'tab ends at the bot snapshot day ' + idx.live_hi);
  await p.screenshot({path: process.argv[3], fullPage: false});
  await p.click('[data-trt] thead [data-sort="mfe"]');
  const s1 = await p.$$eval('[data-trt] tbody tr [data-f="mfe"]', tds => tds.map(td => +td.dataset.v));
  ok(s1.every((v, k) => k === 0 || s1[k - 1] >= v), 'sort by МПП (descending)');
  const th = await p.getAttribute('[data-trt] thead [data-sort="mfe"]', 'title');
  ok(th && th.includes('после комиссий'), 'МПП header tooltip (after fees)');
  await p.click('#tr-per [data-per="d30"]');
  await p.waitForFunction(() => document.querySelector('#tr-per [data-state="active"]')?.getAttribute('data-per') === 'd30' && document.querySelectorAll('[data-trt] tbody tr').length > 0, null, {timeout: 20000});
  ok((await p.$$('[data-trt] tbody tr')).length > 0 && !(await p.$('[data-trt] thead [data-sort="mfe"]')), 'old period 25.09–24.11 still opens its own set');
  await p.click('#tr-per [data-per="q3"]');
  await p.waitForFunction(() => document.querySelector('#tr-per [data-state="active"]')?.getAttribute('data-per') === 'q3' && document.querySelectorAll('[data-trt] tbody tr').length > 0, null, {timeout: 20000});
  ok(true, 'old period 01.07–30.09 opens');
  ok(await p.$('[data-tab="bot"], button:has-text("Бот")') != null, '«Бот» tab still on the page');
  ok(errs.length === 0, 'no JS errors ' + errs.join(' | '));
  await b.close();
})().catch(e => { console.error('FAIL ' + e); process.exit(1); });
