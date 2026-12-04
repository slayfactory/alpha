// TK-861 (В-255): click test of «Сделки» and «Бот» on :8090 (Sofia, 1920): node tk861_click.js <page url> <png prefix>; PW = playwright-core path, CHROME = browser.
// «Сделки»: default tab = «База 2,5 % · плечо 5 · 01.01–D · N» (data/trades-b25); rows = index.json; money at lev 5 (2 500 $ position, % of 500 $);
// totals = table / data recomputed (n, Σ, %, win rate, Sharpe, drawdown, stops); МПП ≥ P&L ≥ МПУ; colours; every row has a consistent chart file;
// a row opens its chart, the chart tiles P&L / МПП / МПУ = the row, fills sum = P&L at lev 5 (data-ok); layout = «База (бот)» (same columns and totals headers);
// «База (бот)» 4 % stays selectable with lev 3 money (1 500 $), its row opens with lev 3 fills; the old run 25.09–24.11 keeps the pre-branch columns.
// «Бот»: frame bot.html, leverage select = 5, strategy «стоп 2,5 %», status green «Работает», P&L tile = closed-trades table sum. No JS errors.
const pw = require(process.env.PW);
const ok = (c, m) => { if (!c) { console.error('FAIL ' + m); process.exitCode = 1; } else console.log('ok ' + m); };
const val = s => +String(s).replace(/\s/g, '').replace('−', '-').replace(',', '.').replace(/[^0-9.+-]/g, '');
const COLS = ['Время (GMT+4)', 'Монета', 'Вход', 'Выход (ср.)', 'Как вышли', '$', '% маржи', 'МПП', 'МПУ', 'Удержание', '2-я часть'];
const PRE = ['Время (GMT+4)', 'Монета', 'Вход', 'Выход (ср.)', 'Как вышли', '$', 'Кластер'];
const BSUM = ['Сделок', 'P&L, $', '% маржи', 'Шарп', 'Винрейт', 'Ср. плюс, $', 'Ср. минус, $', 'R:R', 'Макс. просадка', 'Стопов'];

async function check(p, dir, name, lev, re) {      // the active base-like tab against its index.json at leverage lev
  const idx = await p.evaluate(u => fetch(u + '/index.json', {cache: 'no-cache'}).then(r => r.json()), dir);
  const tab = (await p.textContent('#tr-per [data-state="active"]')).trim();
  ok(re.test(tab) && tab.endsWith('· ' + idx.trades.length), `${name}: tab label «${tab}»`);
  ok((idx.lev || 3) === lev, `${name}: index lev ${idx.lev || '(page) 3'}`);
  const sub = await p.textContent('#tr-sub');
  ok(sub.includes(`позиция ${lev === 5 ? '2 500' : '1 500'} $ (маржа 500 $ × плечо ${lev})`), `${name}: subtitle «${sub}»`);
  const heads = await p.$$eval('[data-trt] thead th', ths => ths.map(t => t.innerText.replace(/ [↑↓]$/, '')));
  ok(JSON.stringify(heads) === JSON.stringify(COLS), `${name}: columns ${heads.join(' | ')}`);
  const sh = await p.$$eval('[data-trs] thead th', ths => ths.map(t => t.innerText));
  ok(JSON.stringify(sh) === JSON.stringify(BSUM), `${name}: totals headers`);
  const rows = await p.$$eval('[data-trt] tbody tr', trs => trs.map(tr => { const g = f => tr.querySelector(`[data-f="${f}"]`); return {i: +tr.dataset.i, pnl: g('pnl').innerText, pnlC: g('pnl').className, pctC: g('pct').className, pct: g('pct').innerText, kC: g('kind').className, kind: g('kind').innerText, mfeT: g('mfe').innerText, maeT: g('mae').innerText}; }));
  ok(rows.length === idx.trades.length, `${name}: rows ${rows.length} = index.json ${idx.trades.length}`);
  const I = k => idx.cols.indexOf(k), scale = lev, byI = new Map(idx.trades.map(t => [t[0], t]));
  const badV = rows.filter(r => Math.abs(val(r.pnl) - byI.get(r.i)[I('pnl')] * scale) > 0.006 || Math.abs(val(r.pct) - byI.get(r.i)[I('pnl')] * scale / 5) > 0.006).length;
  ok(badV === 0, `${name}: every row $ = engine × ${scale}, % = $ / 500 (bad ${badV})`);
  const badD = idx.trades.filter(t => !(t[I('mfe')] >= t[I('pnl')] && t[I('pnl')] >= t[I('mae')])).length, badC = rows.filter(r => !(val(r.mfeT) >= val(r.pnl) && val(r.pnl) >= val(r.maeT))).length;
  ok(badD === 0 && badC === 0, `${name}: МПП ≥ P&L ≥ МПУ (data ${badD}, cells ${badC} bad)`);
  const sm = await p.$eval('[data-trs] tbody tr', tr => Object.fromEntries([...tr.querySelectorAll('[data-f]')].map(td => [td.dataset.f, td.innerText])));
  const tsum = rows.reduce((z, r) => z + val(r.pnl), 0), isum = idx.trades.reduce((z, t) => z + t[I('pnl')], 0) * scale;
  ok(val(sm.n) === rows.length && Math.abs(val(sm.sum) - isum) <= 0.01 && Math.abs(val(sm.sum) - tsum) <= 0.005 * rows.length, `${name}: totals n ${sm.n}, Σ ${sm.sum} = data ${isum.toFixed(2)} = table ${tsum.toFixed(2)}`);
  ok(Math.abs(val(sm.sump) - isum / 500 * 100) <= 0.05, `${name}: % margin ${sm.sump} = Σ / 500`);
  const st = idx.trades.filter(t => t[I('kind')] === 'stop'), w = idx.trades.filter(t => t[I('pnl')] > 0 && t[I('kind')] !== 'stop').length, st$ = st.reduce((z, t) => z + t[I('pnl')], 0) * scale;
  ok(sm.win.replace(/\s/g, '').endsWith(`${w}из${rows.length}`), `${name}: win rate ${sm.win}`);
  ok(sm.stops.startsWith(st.length + ' ') && Math.abs(val(sm.stops.split('·')[1]) - st$) <= 0.01, `${name}: stops ${sm.stops} = ${st.length}, ${st$.toFixed(2)} $`);
  const d0 = Math.floor(Date.parse(idx.lo + 'T00:00:00Z') / 864e5), ex = idx.trades.map(t => [Math.floor(t[I('exit_ms')] / 864e5) - d0, t[I('pnl')] * scale]), nd = Math.max(...ex.map(e => e[0])) + 1, S = new Array(nd).fill(0);
  ex.forEach(([d, v]) => { S[d] += v; }); const mu = S.reduce((a, b) => a + b, 0) / nd, sdv = Math.sqrt(S.reduce((a, b) => a + (b - mu) ** 2, 0) / (nd - 1)), shr = mu / sdv * Math.sqrt(365);
  ok(Math.abs(val(sm.sh) - shr) <= 0.006, `${name}: Sharpe ${sm.sh} = ${shr.toFixed(3)}`);
  let eq = 500, pk = 500, dd = 0; idx.trades.slice().sort((a, b) => a[I('exit_ms')] - b[I('exit_ms')]).forEach(t => { eq += t[I('pnl')] * scale; pk = Math.max(pk, eq); dd = Math.max(dd, pk - eq); });
  ok(Math.abs(Math.abs(val(sm.dd.split('$')[0])) - dd) <= 0.01, `${name}: max drawdown ${sm.dd} = ${dd.toFixed(2)} $`);
  const col = rows.filter(r => { const v = val(r.pnl); return (v > 0 && !/green/.test(r.pnlC)) || (v < 0 && !/red/.test(r.pnlC)) || (v > 0 && !/green/.test(r.pctC)) || (r.kind === 'стоп') !== /red/.test(r.kC); }).length;
  ok(col === 0, `${name}: colours (bad rows ${col})`);
  return {idx, I, rows, sm};
}

async function openRow(p, name, n, lev) {
  const r = await p.$eval(`[data-trt] tbody tr:nth-child(${n})`, tr => ({i: tr.dataset.i, pnl: tr.querySelector('[data-f="pnl"]').innerText, mfe: tr.querySelector('[data-f="mfe"]').innerText, mae: tr.querySelector('[data-f="mae"]').innerText}));
  await p.click(`[data-trt] tbody tr:nth-child(${n})`);
  await p.waitForFunction(i => document.querySelector(`#tr-detail[data-i="${i}"] canvas`) && document.querySelector('#tr-detail [data-f="fills"]'), r.i, {timeout: 20000});
  const t = await p.$$eval('#tr-detail [data-f="pnl"] [data-v="1"], #tr-detail [data-f="mpp"] [data-v="1"], #tr-detail [data-f="mpu"] [data-v="1"]', e => e.map(z => z.innerText));
  const f = await p.$eval('#tr-detail [data-f="fills"]', e => [e.dataset.ok, e.dataset.sum]);
  ok(t.length === 3 && val(t[0]) === val(r.pnl) && val(t[1]) === val(r.mfe) && val(t[2]) === val(r.mae), `${name}: row ${r.i} chart opens, tiles P&L / МПП / МПУ ${t.join(' / ')} = row ${r.pnl} / ${r.mfe} / ${r.mae}`);
  ok(f[0] === '1', `${name}: fills sum ${f[1]} = P&L ${r.pnl} at lev ${lev}`);
  return r;
}

(async () => {
  const b = await pw.chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const p = await b.newPage({viewport: {width: 1920, height: 1080}});
  const errs = []; p.on('pageerror', e => errs.push(String(e)));
  await p.goto(process.argv[2] + '#trades', {waitUntil: 'networkidle'});
  await p.waitForSelector('[data-trt] tbody tr', {timeout: 30000});
  ok((await p.getAttribute('#tr-per [data-state="active"]', 'data-per')) === 'b25', 'default tab = b25');
  const tabs = await p.$$eval('#tr-per [data-per]', e => e.map(x => x.dataset.per));
  ok(JSON.stringify(tabs) === JSON.stringify(['b25', 'base', 'd30', 'q3']), 'tabs: ' + tabs.join(' | '));
  const A = await check(p, 'data/trades-b25', 'b25', 5, /^База 2,5 % · плечо 5 · 01\.01–\d\d\.\d\d · \d+$/);
  const x0 = await p.$$eval('[data-trt] thead th', ths => ths.map(t => Math.round(t.getBoundingClientRect().x)));
  const fails = [];
  for (const t of A.idx.trades) {
    const j = await p.evaluate(u => fetch(u).then(r => r.ok ? r.json() : null), `data/trades-b25/${t[0]}.json?v=${A.idx.v}`);
    if (!j || (j.n !== t[A.I('c_n')] && !t[A.I('live')]) || j.t0 !== t[A.I('c_t0')] || !(j.sg >= 0 && j.sg < j.n) || j.o.length !== j.n || !(j.ord || []).length) fails.push(t[0]);
  }
  ok(fails.length === 0, `b25: chart files ${A.idx.trades.length - fails.length} of ${A.idx.trades.length} consistent ${fails.slice(0, 5)}`);
  await openRow(p, 'b25', 3, 5);
  const stopRow = A.rows.findIndex(r => r.kind === 'стоп') + 1;
  await openRow(p, 'b25 stop', stopRow, 5);
  await p.waitForTimeout(800);
  await p.screenshot({path: process.argv[3] + '-b25.png'});
  const x1 = await p.$$eval('[data-trt] thead th', ths => ths.map(t => Math.round(t.getBoundingClientRect().x)));
  ok(JSON.stringify(x0) === JSON.stringify(x1), 'b25: columns do not move when a row opens');
  const live = A.idx.trades.filter(t => t[A.I('live')]);
  for (const t of live.slice(0, 3)) {
    await p.click(`[data-trt] tbody tr[data-i="${t[0]}"]`);
    await p.waitForFunction(n => document.querySelector(`#tr-detail[data-i="${n}"] canvas`), t[0], {timeout: 20000});
    ok(true, `b25: live-day trade ${t[0]} opens its chart`);
  }
  console.log(`b25 live rows: ${live.length}`);
  await p.evaluate(() => window.scrollTo(0, 0));
  await p.click('#tr-per [data-per="base"]');
  await p.waitForFunction(() => document.querySelector('#tr-per [data-state="active"]')?.getAttribute('data-per') === 'base' && document.querySelectorAll('[data-trt] tbody tr[data-i]').length > 0 && document.querySelector('[data-trs][data-base]'), null, {timeout: 20000});
  await check(p, 'data/trades-base', 'base 4 %', 3, /^База \(бот\) · 01\.01–\d\d\.\d\d · \d+$/);
  await openRow(p, 'base 4 %', 3, 3);
  await p.waitForTimeout(800);
  await p.screenshot({path: process.argv[3] + '-base.png'});
  await p.evaluate(() => window.scrollTo(0, 0));
  await p.click('#tr-per [data-per="d30"]');
  await p.waitForFunction(() => document.querySelector('#tr-per [data-state="active"]')?.getAttribute('data-per') === 'd30' && document.querySelectorAll('[data-trt] tbody tr').length > 0, null, {timeout: 20000});
  const h2 = await p.$$eval('[data-trt] thead th', ths => ths.map(t => t.innerText.replace(/ [↑↓]$/, '')));
  ok(JSON.stringify(h2.slice(0, 7)) === JSON.stringify(PRE) && !h2.includes('МПП'), 'old run 25.09–24.11: pre-branch columns');
  ok((await p.textContent('#tr-sub')).includes('позиция 1 500 $'), 'old run: lev 3 subtitle');
  await p.click('[data-trt] tbody tr:nth-child(2)');
  await p.waitForSelector('#tr-detail canvas', {timeout: 20000});
  ok(await p.$eval('#tr-detail [data-f="fills"]', e => e.dataset.ok) === '1', 'old run row opens, fills = P&L at lev 3');
  await p.evaluate(() => window.scrollTo(0, 0));
  await p.click('#tr-per [data-per="b25"]');
  await p.waitForFunction(() => document.querySelector('#tr-per [data-state="active"]')?.getAttribute('data-per') === 'b25' && document.querySelector('[data-trs][data-base]'), null, {timeout: 20000});
  const sm2 = await p.$eval('[data-trs] tbody tr [data-f="sum"]', e => e.innerText);
  ok(sm2 === A.sm.sum, `back to b25: Σ ${sm2} again at lev 5`);
  // «Бот»
  await p.goto(process.argv[2] + '#bot', {waitUntil: 'networkidle'});
  const fr = await (await p.waitForSelector('#botfr')).contentFrame();
  await fr.waitForSelector('#tbClosed tr, #tPnl', {timeout: 30000});
  await p.waitForTimeout(1500);
  const bot = await fr.evaluate(() => ({lev: document.getElementById('inL').value, st: document.querySelector('.st-main').innerText, stCol: getComputedStyle(document.querySelector('.st-main .dot')).backgroundColor,
    strat: [...document.querySelectorAll('.kv')].map(e => e.innerText).find(t => t.startsWith('Стратегия')), pnl: document.getElementById('tPnl').innerText, eff: document.getElementById('effPos').innerText}));
  console.log('bot: ' + JSON.stringify(bot));
  ok(bot.lev === '5', 'bot: leverage select = 5');
  ok(/стоп 2,5 %/.test(bot.strat || ''), 'bot: strategy shows stop 2,5 %');
  ok(/^Работает/.test(bot.st) && /\(34, 197, 94|\(22, 163, 74|\(74, 222, 128/.test(bot.stCol), `bot: status «${bot.st}» dot ${bot.stCol}`);
  ok(/2\s?500/.test(bot.eff), `bot: in trade ${bot.eff}`);
  await p.screenshot({path: process.argv[3] + '-bot.png', fullPage: false});
  ok(errs.length === 0, 'no JS errors ' + errs.join(' | '));
  await b.close();
})().catch(e => { console.error('FAIL ' + e); process.exit(1); });
