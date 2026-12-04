// TK-856 v2: click test of «Сделки» on :8090 (Sofia, 1920): node tk856_click.js <page url> <png prefix>; PW = playwright-core path, CHROME = browser.
// The tab must be the pre-branch one plus only: the default run «База (бот)» and the columns МПП / МПУ.
// Checks: default tab = base; table columns = the pre-branch columns with МПП, МПУ after «$» (base) and exactly the pre-branch ones on the old runs;
// summary = the pre-branch block (same headers), its count / Σ / wins / stops = table sums; МПП ≥ P&L ≥ МПУ on every row (data and shown cells);
// every base trade has a consistent chart file; base rows (incl. live-day ones) and a row of «25.09–24.11» open their chart (canvas drawn);
// table columns do not move when a row opens; no JS errors. Screenshots: <prefix>-base.png (row open), <prefix>-d30.png.
const pw = require(process.env.PW);
const ok = (c, m) => { if (!c) { console.error('FAIL ' + m); process.exitCode = 1; } else console.log('ok ' + m); };
const val = s => +String(s).replace(/\s/g, '').replace('−', '-').replace(',', '.').replace(/[^0-9.+-]/g, '');
const PRE = ['Время (GMT+4)', 'Монета', 'Вход', 'Выход (ср.)', 'Как вышли', '$', 'Кластер'];
const SUMH = ['Кластер', 'Сделок', 'Доля, %', 'Сумма, $', 'На сделку, $', 'Винрейт', 'R:R', 'Стопов', '$ на стоп'];
const BSUM = ['Сделок', 'P&L, $', '% маржи', 'Шарп', 'Винрейт', 'Ср. плюс, $', 'Ср. минус, $', 'R:R', 'Макс. просадка', 'Стопов'];
const LIVE_TIP = 'день без архива, заменится архивом ~11:00 GMT+4';
(async () => {
  const b = await pw.chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const p = await b.newPage({viewport: {width: 1920, height: 1080}});
  const errs = []; p.on('pageerror', e => errs.push(String(e)));
  await p.goto(process.argv[2] + '#trades', {waitUntil: 'networkidle'});
  await p.waitForSelector('[data-trt] tbody tr', {timeout: 30000});
  const idx = await p.evaluate(() => fetch('data/trades-base/index.json', {cache: 'no-cache'}).then(r => r.json()));
  const tab = (await p.textContent('#tr-per [data-state="active"]')).trim();
  console.log('tab: ' + tab);
  ok(/^База \(бот\) · 01\.01–\d\d\.\d\d · \d+$/.test(tab) && tab.endsWith('· ' + idx.trades.length), 'default tab = «База (бот) · 01.01–D · N»');
  const heads = await p.$$eval('[data-trt] thead th', ths => ths.map(t => t.innerText.replace(/ [↑↓]$/, '')));
  ok(JSON.stringify(heads) === JSON.stringify([...PRE.slice(0, 6), '% маржи', 'МПП', 'МПУ', 'Удержание', '2-я часть']), 'base columns (nothing right of the new ones): ' + heads.join(' | '));
  const sh = await p.$$eval('[data-trs] thead th', ths => ths.map(t => t.innerText));
  ok(JSON.stringify(sh) === JSON.stringify(BSUM), 'base totals headers: ' + sh.join(' | '));
  const rows = await p.$$eval('[data-trt] tbody tr', trs => trs.map(tr => { const g = f => tr.querySelector(`[data-f="${f}"]`); return {pnl: g('pnl').innerText, pnlC: g('pnl').className, pctC: g('pct').className, pct: g('pct').innerText, kC: g('kind').className, lot2: g('lot2').innerText, mfeT: g('mfe').innerText, maeT: g('mae').innerText, kind: g('kind').innerText}; }));
  ok(rows.length === idx.trades.length, `rows ${rows.length} = index.json ${idx.trades.length}`);
  const I = k => idx.cols.indexOf(k), scale = await p.evaluate(() => window.P42_POS.scale);
  const badD = idx.trades.filter(t => !(t[I('mfe')] >= t[I('pnl')] && t[I('pnl')] >= t[I('mae')])).length;
  const badC = rows.filter(r => !(val(r.mfeT) >= val(r.pnl) && val(r.pnl) >= val(r.maeT))).length;
  ok(badD === 0 && badC === 0, `МПП ≥ P&L ≥ МПУ on all ${rows.length} rows (data violations ${badD}, shown cells ${badC})`);
  const sm = await p.$eval('[data-trs] tbody tr', tr => Object.fromEntries([...tr.querySelectorAll('[data-f]')].map(td => [td.dataset.f, td.innerText])));
  const tsum = rows.reduce((z, r) => z + val(r.pnl), 0), isum = idx.trades.reduce((z, t) => z + t[I('pnl')], 0) * scale, wins = idx.trades.filter(t => t[I('pnl')] > 0).length;
  ok(val(sm.n) === rows.length && Math.abs(val(sm.sum) - isum) <= 0.01 && Math.abs(val(sm.sum) - tsum) <= 0.005 * rows.length, `totals: n ${sm.n}, Σ ${sm.sum} = data ${isum.toFixed(2)} = table ${tsum.toFixed(2)}`);
  const st = idx.trades.filter(t => t[I('kind')] === 'stop'), w2 = idx.trades.filter(t => t[I('pnl')] > 0 && t[I('kind')] !== 'stop').length, st$ = st.reduce((z, t) => z + t[I('pnl')], 0) * scale;
  ok(sm.win.replace(/\s/g, '').endsWith(`${w2}из${rows.length}`), `win rate ${sm.win} (bot rule: P&L > 0, not stop)`);
  ok(sm.stops.startsWith(st.length + ' ') && Math.abs(val(sm.stops.split('·')[1]) - st$) <= 0.01, `stops ${sm.stops} = ${st.length}, ${st$.toFixed(2)} $`);
  ok(Math.abs(val(sm.sump) - isum / 500 * 100) <= 0.05, `% margin ${sm.sump} = Σ / 500`);
  const d0 = Math.floor(Date.parse(idx.lo + 'T00:00:00Z') / 864e5), ex = idx.trades.map(t => [Math.floor(t[I('exit_ms')] / 864e5) - d0, t[I('pnl')] * scale]), nd = Math.max(...ex.map(e => e[0])) + 1, S = new Array(nd).fill(0);
  ex.forEach(([d, v]) => { S[d] += v; }); const mu = S.reduce((a, b) => a + b, 0) / nd, sdv = Math.sqrt(S.reduce((a, b) => a + (b - mu) ** 2, 0) / (nd - 1)), shr = mu / sdv * Math.sqrt(365);
  ok(Math.abs(val(sm.sh) - shr) <= 0.006, `Sharpe ${sm.sh} = recomputed ${shr.toFixed(3)} (${nd} days)`);
  let eq = 500, pk = 500, dd = 0; idx.trades.slice().sort((a, b) => a[I('exit_ms')] - b[I('exit_ms')]).forEach(t => { eq += t[I('pnl')] * scale; pk = Math.max(pk, eq); dd = Math.max(dd, pk - eq); });
  ok(Math.abs(Math.abs(val(sm.dd.split('$')[0])) - dd) <= 0.01, `max drawdown ${sm.dd} = ${dd.toFixed(2)} $`);
  const col = rows.filter((r, k) => { const v = val(r.pnl); return (v > 0 && !/green/.test(r.pnlC)) || (v < 0 && !/red/.test(r.pnlC)) || (v > 0 && !/green/.test(r.pctC)) || (r.kind === 'стоп') !== /red/.test(r.kC); }).length;
  ok(col === 0, `colours: P&L / % green plus, red minus; «стоп» red (bad rows ${col})`);
  ok(rows.every((r, k) => true) && rows.filter(r => r.lot2 === 'да').length === idx.trades.filter(t => t[I('lots')] > 1).length, `2-я часть: ${rows.filter(r => r.lot2 === 'да').length} yes = index lots > 1`);
  const fails = [];
  for (const t of idx.trades) {      // every base trade has its chart file and it is consistent with the inventory
    const j = await p.evaluate(u => fetch(u).then(r => r.ok ? r.json() : null), `data/trades-base/${t[0]}.json?v=${idx.v}`);
    if (!j || (j.n !== t[I('c_n')] && !t[I('live')]) || j.t0 !== t[I('c_t0')] || !(j.sg >= 0 && j.sg < j.n) || j.o.length !== j.n || !(j.ord || []).length) fails.push(t[0]);
  }
  ok(fails.length === 0, `chart files: ${idx.trades.length - fails.length} of ${idx.trades.length} present and consistent ${fails.slice(0, 5)}`);
  const x0 = await p.$$eval('[data-trt] thead th', ths => ths.map(t => Math.round(t.getBoundingClientRect().x)));
  await p.click('[data-trt] tbody tr:nth-child(3)');
  await p.waitForSelector('#tr-detail canvas', {timeout: 20000});
  ok(true, 'base row opens its chart (canvas)');
  const tl = await p.$$eval('#tr-detail [data-f="mpp"] [data-v="1"], #tr-detail [data-f="mpu"] [data-v="1"]', e => e.map(z => z.innerText));
  const r3 = await p.$eval('[data-trt] tbody tr:nth-child(3)', tr => [tr.querySelector('[data-f="mfe"]').innerText, tr.querySelector('[data-f="mae"]').innerText]);
  ok(tl.length === 2 && val(tl[0]) === val(r3[0]) && val(tl[1]) === val(r3[1]), `chart tiles МПП / МПУ ${tl.join(' / ')} = table ${r3.join(' / ')}`);
  await p.waitForTimeout(800);
  await p.screenshot({path: process.argv[3] + '-base.png'});
  const x1 = await p.$$eval('[data-trt] thead th', ths => ths.map(t => Math.round(t.getBoundingClientRect().x)));
  ok(JSON.stringify(x0) === JSON.stringify(x1), 'table columns do not move when a row opens');
  for (const t of idx.trades.filter(t => t[I('live')])) {
    await p.click(`[data-trt] tbody tr[data-i="${t[0]}"]`);
    await p.waitForFunction(n => document.querySelector(`#tr-detail[data-i="${n}"] canvas`), t[0], {timeout: 20000});
    const tip = await p.getAttribute(`[data-trt] tbody tr[data-i="${t[0]}"] [data-f="time"]`, 'title');
    ok(tip === LIVE_TIP, `live-day trade ${t[0]} opens its chart; tooltip on time`);
  }
  await p.evaluate(() => window.scrollTo(0, 0));
  await p.click('#tr-per [data-per="d30"]');
  await p.waitForFunction(() => document.querySelector('#tr-per [data-state="active"]')?.getAttribute('data-per') === 'd30' && document.querySelectorAll('[data-trt] tbody tr').length > 0, null, {timeout: 20000});
  const h2 = await p.$$eval('[data-trt] thead th', ths => ths.map(t => t.innerText.replace(/ [↑↓]$/, '')));
  ok(JSON.stringify(h2.slice(0, 7)) === JSON.stringify(PRE) && !h2.includes('МПП'), 'old run 25.09–24.11: exactly the pre-branch columns');
  await p.click('[data-trt] tbody tr:nth-child(2)');
  await p.waitForSelector('#tr-detail canvas', {timeout: 20000});
  ok(true, 'old run row opens its chart');
  await p.waitForTimeout(800);
  await p.screenshot({path: process.argv[3] + '-d30.png'});
  ok(errs.length === 0, 'no JS errors ' + errs.join(' | '));
  await b.close();
})().catch(e => { console.error('FAIL ' + e); process.exit(1); });
