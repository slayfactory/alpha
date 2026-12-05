// TK-891 (В-257): click test of «Сделки» (new default period «База + ночь + перегретая · 2,5 % · плечо 5», c5n) and «Эквити» (line c5n, the whole year; k0n and the older runs stay) on :8090 — Sofia only:
//   PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk891_click.js <page url> <out dir> [width=1280] [full=1]
// «Сделки»: default tab = c5n, label «База + ночь + перегретая · 2,5 % · плечо 5 · 01.01–<last day> · N» (N = index), rows = index.json, $ = engine × 5, % = $ / 500, МПП ≥ P&L ≥ МПУ, totals = data = table (n, Σ, %, win rate,
// Sharpe, drawdown, stops), colours; same columns / totals headers / widths as the b25 tab (layout unchanged); a row, a stop row and the live rows open their charts, fills = P&L; full=1: every chart file
// and every tick file of the run exists; old tabs (b25, base, d30, q3) stay selectable and unchanged; «Эквити»: opens on c5n, the table row = index (n, Σ $, % of margin, compounding recomputed
// independently from the trade file), dashed and solid line = Σ $ / compounded $, right % axis, subtitle with the 2 500 $ position; every other run of runs.json opens alone with its own n and Σ.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, widthArg, fullArg] = process.argv.slice(2);
const W = +(widthArg || 1280), FULL = (fullArg || '1') === '1', H = W <= 640 ? 800 : 900;
fs.mkdirSync(out, {recursive: true});
const base = url.split('#')[0];
let checks = 0; const fails = [], errs = [];
const ok = (c, m) => { checks++; if (!c) { fails.push(m); console.error('FAIL ' + m); } else console.log('ok ' + m); };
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


const tabOn = (p, id) => p.waitForFunction(i => document.querySelector('#tr-per [data-state="active"]')?.getAttribute('data-per') === i && document.querySelectorAll('[data-trt] tbody tr[data-i]').length > 0 && document.querySelector('[data-trs][data-base]'), id, {timeout: 30000});
const geom = p => p.evaluate(() => ({heads: [...document.querySelectorAll('[data-trt] thead th')].map(t => Math.round(t.getBoundingClientRect().width)), sheads: [...document.querySelectorAll('[data-trs] thead th')].map(t => Math.round(t.getBoundingClientRect().width)),
  tbl: Math.round(document.querySelector('[data-trt]').getBoundingClientRect().width), over: document.documentElement.scrollWidth - document.documentElement.clientWidth}));

(async () => {
  const b = await chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const ctx = await b.newContext({viewport: {width: W, height: H}, hasTouch: W <= 640});
  const p = await ctx.newPage();
  p.on('pageerror', e => errs.push('pageerror: ' + e.message));
  p.on('console', m => { if (m.type() === 'error') errs.push('console: ' + m.text()); });
  p.on('requestfailed', r => errs.push('requestfailed: ' + r.url()));
  p.on('response', r => { if (r.status() >= 400) errs.push(`HTTP ${r.status()}: ${r.url()}`); });
  const get = async u => { const r = await ctx.request.get(base + u); return r.status() === 200 ? r.json() : null; };
  await p.goto(base + '#trades', {waitUntil: 'networkidle'});
  await p.waitForSelector('[data-trt] tbody tr', {timeout: 30000});
  ok((await p.getAttribute('#tr-per [data-state="active"]', 'data-per')) === 'c5n', `W${W}: default tab = c5n`);
  const tabs = await p.$$eval('#tr-per [data-per]', e => e.map(x => x.dataset.per));
  ok(JSON.stringify(tabs) === JSON.stringify(['c5n', 'k0n', 'b25', 'base', 'd30', 'q3']), 'tabs: ' + tabs.join(' | '));
  const A = await check(p, 'data/trades-c5n', 'c5n', 5, /^База \+ ночь \+ перегретая · 2,5 % · плечо 5 · 01\.01–\d\d\.\d\d · \d+$/);
  const gK = await geom(p);
  ok(gK.over <= 1, `W${W}: no horizontal page overflow (${gK.over})`);
  await p.screenshot({path: `${out}/tk891-trades-${W}.png`});
  console.log(`c5n: ${A.idx.trades.length} trades, Σ ${A.sm.sum}, dd ${A.sm.dd}, ${A.sm.sh}`);
  if (FULL) {
    const fails2 = [], nb = [];
    for (const t of A.idx.trades) {
      const j = await get(`data/trades-c5n/${t[0]}.json?v=${A.idx.v}`);
      if (!j || (j.n !== t[A.I('c_n')] && !t[A.I('live')]) || j.t0 !== t[A.I('c_t0')] || !(j.sg >= 0 && j.sg < j.n) || j.o.length !== j.n || !(j.ord || []).length) fails2.push(t[0]);
      const r = await ctx.request.head(`${base}data/book/${t[A.I('sym')]}-${t[A.I('entry_ms')]}.json`);
      if (r.status() !== 200) nb.push(t[0]);
    }
    ok(fails2.length === 0, `c5n: chart files ${A.idx.trades.length - fails2.length} of ${A.idx.trades.length} consistent ${fails2.slice(0, 5)}`);
    ok(nb.length === 0, `c5n: tick files ${A.idx.trades.length - nb.length} of ${A.idx.trades.length} exist ${nb.slice(0, 5)}`);
  }
  await openRow(p, 'c5n', 3, 5);
  const stopRow = A.rows.findIndex(r => r.kind === 'стоп') + 1;
  await openRow(p, 'c5n stop', stopRow, 5);
  await p.waitForTimeout(600);
  await p.screenshot({path: `${out}/tk891-trade-open-${W}.png`});
  const gO = await geom(p);
  ok(JSON.stringify(gO.heads) === JSON.stringify(gK.heads), 'c5n: columns do not move when a row opens');
  for (const t of A.idx.trades.filter(t => t[A.I('live')]).slice(0, 3)) {
    await p.click(`[data-trt] tbody tr[data-i="${t[0]}"]`);
    await p.waitForFunction(n => document.querySelector(`#tr-detail[data-i="${n}"] canvas`), t[0], {timeout: 20000});
    ok(true, `c5n: live-day trade ${t[0]} opens its chart`);
  }
  // old tabs stay selectable and unchanged; layout (columns, totals headers) of the new tab = b25's
  await p.evaluate(() => window.scrollTo(0, 0));
  await p.click('#tr-per [data-per="k0n"]'); await tabOn(p, 'k0n');
  const K = await check(p, 'data/trades-k0n', 'k0n (TK-887 snapshot)', 5, /^База \+ ночь · 2,5 % · плечо 5 · 01\.01–05\.12 · 401$/);
  ok(K.idx.trades.length === 401 && Math.abs(K.idx.trades.reduce((z, t) => z + t[K.I('pnl')], 0) * 5 - 817.82) <= 0.01, `k0n unchanged: 401 trades, Σ ${K.sm.sum}`);
  await openRow(p, 'k0n', 3, 5);
  await p.evaluate(() => window.scrollTo(0, 0));
  await p.click('#tr-per [data-per="b25"]'); await tabOn(p, 'b25');
  const B = await check(p, 'data/trades-b25', 'b25', 5, /^База 2,5 % · плечо 5 · 01\.01–\d\d\.\d\d · \d+$/);
  const gB = await geom(p);
  const near = (x, y) => x.length === y.length && x.every((v, i) => Math.abs(v - y[i]) <= 25);      // auto table layout: widths follow the cell contents (≤ 25 px), the structure is the same
  ok(near(gB.heads, gK.heads) && near(gB.sheads, gK.sheads) && Math.abs(gB.tbl - gK.tbl) <= 2, `layout c5n = b25: columns c5n ${gK.heads.join(',')} | b25 ${gB.heads.join(',')}; totals c5n ${gK.sheads.join(',')} | b25 ${gB.sheads.join(',')}; table ${gK.tbl} | ${gB.tbl}`);
  await openRow(p, 'b25', 3, 5);
  await p.evaluate(() => window.scrollTo(0, 0));
  await p.click('#tr-per [data-per="base"]'); await tabOn(p, 'base');
  await check(p, 'data/trades-base', 'base 4 %', 3, /^База \(бот\) · 01\.01–\d\d\.\d\d · \d+$/);
  await openRow(p, 'base 4 %', 3, 3);
  await p.evaluate(() => window.scrollTo(0, 0));
  await p.click('#tr-per [data-per="d30"]');
  await p.waitForFunction(() => document.querySelector('#tr-per [data-state="active"]')?.getAttribute('data-per') === 'd30' && document.querySelectorAll('[data-trt] tbody tr').length > 0, null, {timeout: 20000});
  const h2 = await p.$$eval('[data-trt] thead th', ths => ths.map(t => t.innerText.replace(/ [↑↓]$/, '')));
  ok(JSON.stringify(h2.slice(0, 7)) === JSON.stringify(PRE) && !h2.includes('МПП'), 'old run 25.09–24.11: pre-branch columns');
  await p.click('[data-trt] tbody tr:nth-child(2)'); await p.waitForSelector('#tr-detail canvas', {timeout: 20000});
  ok(await p.$eval('#tr-detail [data-f="fills"]', e => e.dataset.ok) === '1', 'old run 25.09–24.11: row opens, fills = P&L at lev 3');
  await p.evaluate(() => window.scrollTo(0, 0));
  await p.click('#tr-per [data-per="q3"]');
  await p.waitForFunction(() => document.querySelector('#tr-per [data-state="active"]')?.getAttribute('data-per') === 'q3' && document.querySelectorAll('[data-trt] tbody tr').length > 0, null, {timeout: 20000});
  await p.click('[data-trt] tbody tr:nth-child(2)'); await p.waitForSelector('#tr-detail canvas', {timeout: 20000});
  ok(true, 'old run 01.07–30.09: row opens its chart');
  await p.evaluate(() => window.scrollTo(0, 0));
  await p.click('#tr-per [data-per="c5n"]'); await tabOn(p, 'c5n');
  const sm2 = await p.$eval('[data-trs] tbody tr [data-f="sum"]', e => e.innerText);
  ok(sm2 === A.sm.sum, `back to c5n: Σ ${sm2} again`);
  // «Эквити»
  const runsJ = await get('data/equity/runs.json');
  const eqJ = await get('data/equity/runs/c5n.json'), eqHi = eqJ.hi.slice(5).split('-').reverse().join('.');
  ok(runsJ[0].name.endsWith('01.01–' + eqHi), `equity: runs.json name «${runsJ[0].name}» ends on the last day ${eqHi}`);
  ok(eqJ.hi === (A.idx.live_hi || A.idx.hi) || eqJ.hi >= A.idx.hi, `equity: run hi ${eqJ.hi} covers the trade file (hi ${A.idx.hi}, live ${A.idx.live_hi})`);
  const k0 = A.idx, I = A.I, lo = Date.UTC(2026, 0, 1);
  const S = new Array(Math.round((Math.max(...k0.trades.map(t => t[I('exit_ms')])) - lo) / 864e5) + 1).fill(0);
  k0.trades.forEach(t => { S[Math.floor((t[I('entry_ms')] - lo) / 864e5)] += t[I('pnl')] * 5; });
  let acc = 500; const kk = S.map(x => { const k = acc / 500; acc *= 1 + x / 500; return k; });
  const compPct = (acc / 500 - 1) * 100, sumD = k0.trades.reduce((z, t) => z + t[I('pnl')] * 5, 0);
  const compD = k0.trades.slice().sort((a, b) => a[I('exit_ms')] - b[I('exit_ms')]).reduce((z, t) => z + t[I('pnl')] * 5 * kk[Math.floor((t[I('entry_ms')] - lo) / 864e5)], 0);
  await p.goto(base + '#equity', {waitUntil: 'networkidle'});
  await p.waitForSelector('[data-varview="runs"] tr[data-line]', {timeout: 30000});
  await p.waitForTimeout(500);
  ok(runsJ[0].tag === 'c5n' && (await p.getAttribute('[data-var="c5n"]', 'aria-selected')) === 'true', 'equity: opens on c5n (first of runs.json, selected)');
  const rows = await p.$$eval('[data-varview="runs"] tr[data-line]', trs => trs.map(tr => ({k: tr.dataset.line, f: Object.fromEntries([...tr.querySelectorAll('[data-f]')].map(td => [td.dataset.f, td.dataset.v ?? td.innerText]))})));
  ok(rows.length === 1 && rows[0].k === 'c5n', 'equity: one line c5n on open');
  const r0 = rows[0].f;
  ok(+r0.n === k0.trades.length, `equity: n ${r0.n} = trade file ${k0.trades.length}`);
  ok(Math.abs(+r0.sum - sumD) <= 0.01, `equity: Σ $ ${(+r0.sum).toFixed(2)} = trade file ${sumD.toFixed(2)}`);
  ok(Math.abs(+r0.sump - sumD / 5) <= 0.01, `equity: Σ % of margin ${(+r0.sump).toFixed(2)} = ${(sumD / 5).toFixed(2)}`);
  ok(Math.abs(+r0.comp - compPct) <= 0.05, `equity: compounding ${(+r0.comp).toFixed(2)} % = recount ${compPct.toFixed(2)} %`);
  const fin = await p.$$eval('[data-chart="var.c5n"], [data-chart="var.c5n.simple"]', e => e.map(x => [x.dataset.chart, +x.dataset.final]));
  ok(fin.length === 2 && Math.abs(fin.find(x => x[0] === 'var.c5n.simple')[1] - sumD) <= 0.01 && Math.abs(fin.find(x => x[0] === 'var.c5n')[1] - compD) <= 0.05, `equity: dashed line ends at Σ ${sumD.toFixed(2)} $, solid (compounded) at ${compD.toFixed(2)} $ (page ${fin.map(x => x[1].toFixed(2)).join(' / ')})`);
  const ax = await p.$$eval('[data-varcard] svg text', t => t.map(x => x.textContent));
  ok(ax.some(x => /% маржи 500 \$/.test(x)) && ax.filter(x => /%$/.test(x.trim())).length >= 3, 'equity: right % axis present');
  const sub = await p.textContent('#eq-sub');
  ok(sub.includes('позиция 2 500 $ (маржа 500 $ × плечо 5)') && sub.includes('01.01–' + eqHi + '.2026') && sub.includes('компаундинг 100 %'), `equity: subtitle «${sub}»`);
  ok((await geom(p)).over <= 1, `W${W}: equity: no horizontal page overflow`);
  await p.screenshot({path: `${out}/tk891-equity-${W}.png`, fullPage: true});
  // existing lines stay: R2 added next to c5n, then c5n off → R2 alone at lev 3
  const tabsE = await p.$$eval('[data-pick="runs"] [data-var]', e => e.map(x => x.dataset.var));
  ok(JSON.stringify(tabsE) === JSON.stringify(runsJ.map(x => x.tag)) && tabsE.length === 9, `equity: pickers = runs.json (${tabsE.join(' ')})`);
  await p.click('[data-var="r2-L050"]'); await p.waitForTimeout(500);
  const two = await p.$$eval('[data-varview="runs"] tr[data-line]', t => t.map(x => x.dataset.line));
  ok(two.length === 2 && (await p.$$eval('[data-chart^="var."]', e => e.length)) >= 4, `equity: c5n + r2-L050 on one chart (${two.join(', ')})`);
  ok((await p.textContent('#eq-sub')).includes('по плечу линии'), 'equity: two leverages → subtitle says position follows the line leverage');
  await p.screenshot({path: `${out}/tk891-equity-2lines-${W}.png`, fullPage: true});
  for (const e of runsJ) {      // every run alone: own n and Σ at its leverage
    await p.goto(`${base}#equity/${e.tag}`, {waitUntil: 'networkidle'});
    await p.waitForSelector(`[data-varview="runs"] tr[data-line="${e.tag}"]`, {timeout: 30000});
    await p.waitForTimeout(300);
    const j = await get(`data/equity/runs/${e.tag}.json`), lev = j.lev || 3;
    const f = await p.$eval(`tr[data-line="${e.tag}"]`, tr => Object.fromEntries([...tr.querySelectorAll('[data-f]')].map(td => [td.dataset.f, td.dataset.v ?? td.innerText])));
    ok(+f.n === j.n && Math.abs(+f.sum - j.sum * lev) <= 0.01, `equity: ${e.tag} alone: n ${f.n} = ${j.n}, Σ ${(+f.sum).toFixed(2)} = ${(j.sum * lev).toFixed(2)} (lev ${lev})`);
    ok((await p.textContent('#eq-sub')).includes(`плечо ${lev})`), `equity: ${e.tag} alone: subtitle position at lev ${lev}`);
  }
  ok(errs.length === 0, 'no JS errors / failed requests / HTTP ≥ 400 ' + errs.slice(0, 5).join(' | '));
  console.log(`W${W}: checks ${checks}, fails ${fails.length}`);
  await b.close();
  process.exitCode = fails.length ? 1 : 0;
})().catch(e => { console.error('FAIL ' + e); process.exit(1); });
