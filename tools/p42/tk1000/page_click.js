// TK-1000 (copy of tk999/page_click.js: position = deposit, LEV env, headline / table with the 100 % reinvest, month buttons with the year on «Сделки» and «Эквити»: one button per calendar month, each month alone / two non-adjacent / links ?m=2026-12 and ?m=12): click test of the run pages (#trades/tk999-base, tk999-sk1, tk999-s10-sk, tk999-s10f-sk) and their equity lines on :8090 — Sofia only:
//   PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node page_click.js <page url> <out dir> [width=1280] [tags=tk999-base,tk999-s10-sk,tk999-s10f-sk,tk999-sk1]
// «Сделки» (run mode: label «прогон <tag>», no tab bar): rows = index.json, $ = engine × 5, % = $ / 500, МПП ≥ P&L ≥ МПУ, totals (n, Σ, %, win rate, Sharpe, drawdown, stops) = data = table, colours,
//   a normal row / an `sb` row / a re-entry row (same coin and level as an earlier trade) / the first and the last row open their charts (tiles = row, fills = P&L), every chart file exists and is consistent.
// «Эквити» (#equity/<tag>, then both lines on one chart): n and Σ = the equity file = index.json, compounding (100 % reinvest by entry day, whole period) recomputed independently, dashed = Σ, solid = compounded,
//   right % axis, subtitle with the 2 500 $ position and «компаундинг 100 %», every line alone. No JS errors / failed requests / HTTP ≥ 400. Tick files (data/book) are NOT checked: built for 116 of 615 / 711 trades only.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, widthArg, tagsArg] = process.argv.slice(2);
const W = +(widthArg || 1280), H = W <= 640 ? 800 : 900, TAGS = (tagsArg || 'tk999-base,tk999-s10-sk,tk999-s10f-sk,tk999-sk1').split(',');
fs.mkdirSync(out, {recursive: true});
const base = url.split('#')[0];
let checks = 0; const fails = [], errs = [];
const ok = (c, m) => { checks++; if (!c) { fails.push(m); console.error('FAIL ' + m); } else console.log('ok ' + m); };
const val = s => +String(s).replace(/\s/g, '').replace('−', '-').replace(',', '.').replace(/[^0-9.+-]/g, '');
const COLS = ['Время (GMT+4)', 'Монета', 'Вход', 'Выход (ср.)', 'Как вышли', '$', '% маржи', 'МПП', 'МПУ', 'Удержание', '2-я часть'];
const BSUM = ['Сделок', 'P&L, $', '% маржи', 'Шарп', 'Винрейт', 'Ср. плюс, $', 'Ср. минус, $', 'R:R', 'Макс. просадка', 'Стопов'];
const LEV = +(process.env.LEV || 1), POSL = String(500 * LEV).replace(/\B(?=(\d{3})+(?!\d))/g, ' ');      // TK-1000 (В-274): position = deposit = lev 1

async function check(p, tag) {
  const dir = `data/runs/${tag}/trades`;
  const idx = await p.evaluate(u => fetch(u + '/index.json', {cache: 'no-cache'}).then(r => r.json()), dir);
  const I = k => idx.cols.indexOf(k), T = idx.trades, byI = new Map(T.map(t => [t[0], t]));
  ok((await p.getAttribute('#tr-run', 'data-run')) === tag && (await p.$('#tr-per')) === null, `${tag}: run mode (label «прогон ${tag}», no tab bar)`);
  ok(idx.lev === LEV, `${tag}: index lev ${idx.lev}`);
  const sub = await p.textContent('#tr-sub');
  ok(sub.includes(`позиция ${POSL} $ (маржа 500 $ × плечо ${LEV})`), `${tag}: subtitle «${sub}»`);
  const mb = await p.$$eval('[data-flt="m"] button[data-v]', bs => bs.map(b => [b.dataset.v, b.childNodes[0].textContent.trim(), +((b.querySelector('span') || {}).innerText || 0)]));      // TK-1000: month buttons with the year
  const ym = new Map(); T.forEach(t => { const d = new Date(t[idx.cols.indexOf('entry_ms')] + 4 * 3600e3); const k = d.getUTCFullYear() * 100 + d.getUTCMonth() + 1; ym.set(k, (ym.get(k) || 0) + 1); });
  const mbm = mb.filter(x => x[0] !== '0');
  ok(mbm.length === ym.size && mbm.every(([v, t, c]) => /^[а-я]+ 20\d\d$/.test(t) && t.endsWith(' ' + Math.floor(+v / 100)) && ym.get(+v) === c), `${tag}: month buttons carry the year and their counts (${mbm.map(x => x[1] + ' ' + x[2]).join(' | ')}) = the ${ym.size} year-months of the trades`);
  const heads = await p.$$eval('[data-trt] thead th', ths => ths.map(t => t.innerText.replace(/ [↑↓]$/, '')));
  ok(JSON.stringify(heads) === JSON.stringify(COLS), `${tag}: columns ${heads.join(' | ')}`);
  const sh = await p.$$eval('[data-trs] thead th', ths => ths.map(t => t.innerText));
  ok(JSON.stringify(sh) === JSON.stringify(BSUM), `${tag}: totals headers`);
  const rows = await p.$$eval('[data-trt] tbody tr', trs => trs.map(tr => { const g = f => tr.querySelector(`[data-f="${f}"]`); return {i: +tr.dataset.i, pnl: g('pnl').innerText, pnlC: g('pnl').className, pctC: g('pct').className, pct: g('pct').innerText, kC: g('kind').className, kind: g('kind').innerText, mfeT: g('mfe').innerText, maeT: g('mae').innerText}; }));
  ok(rows.length === T.length, `${tag}: rows ${rows.length} = index.json ${T.length}`);
  const badV = rows.filter(r => !byI.has(r.i) || Math.abs(val(r.pnl) - byI.get(r.i)[I('pnl')] * LEV) > 0.006 || Math.abs(val(r.pct) - byI.get(r.i)[I('pnl')] * LEV / 5) > 0.006).length;
  ok(badV === 0, `${tag}: every row $ = engine × ${LEV}, % = $ / 500 (bad ${badV})`);
  const badD = T.filter(t => !(t[I('mfe')] >= t[I('pnl')] && t[I('pnl')] >= t[I('mae')])).length, badC = rows.filter(r => !(val(r.mfeT) >= val(r.pnl) && val(r.pnl) >= val(r.maeT))).length;
  ok(badD === 0 && badC === 0, `${tag}: МПП ≥ P&L ≥ МПУ (data ${badD}, cells ${badC} bad)`);
  const sm = await p.$eval('[data-trs] tbody tr', tr => Object.fromEntries([...tr.querySelectorAll('[data-f]')].map(td => [td.dataset.f, td.innerText])));
  const tsum = rows.reduce((z, r) => z + val(r.pnl), 0), isum = T.reduce((z, t) => z + t[I('pnl')], 0) * LEV;
  ok(val(sm.n) === rows.length && Math.abs(val(sm.sum) - isum) <= 0.01 && Math.abs(val(sm.sum) - tsum) <= 0.005 * rows.length, `${tag}: totals n ${sm.n}, Σ ${sm.sum} = data ${isum.toFixed(2)} = table ${tsum.toFixed(2)}`);
  ok(Math.abs(val(sm.sump) - isum / 500 * 100) <= 0.05, `${tag}: % margin ${sm.sump} = Σ / 500`);
  const st = T.filter(t => t[I('kind')] === 'stop'), w = T.filter(t => t[I('pnl')] > 0 && t[I('kind')] !== 'stop').length, st$ = st.reduce((z, t) => z + t[I('pnl')], 0) * LEV;
  ok(sm.win.replace(/\s/g, '').endsWith(`${w}из${rows.length}`), `${tag}: win rate ${sm.win}`);
  ok(st.length === 0 ? sm.stops.trim() === '0' : (sm.stops.startsWith(st.length + ' ') && Math.abs(val(sm.stops.split('·')[1]) - st$) <= 0.01), `${tag}: stops ${sm.stops} = ${st.length}, ${st$.toFixed(2)} $`);   // a cell with the 10 % stop and the rule has no stop at all: the page prints «0»
  const d0 = Math.floor(Date.parse(idx.lo + 'T00:00:00Z') / 864e5), ex = T.map(t => [Math.floor(t[I('exit_ms')] / 864e5) - d0, t[I('pnl')] * LEV]), nd = Math.max(...ex.map(e => e[0])) + 1, S = new Array(nd).fill(0);
  ex.forEach(([d, v]) => { S[d] += v; }); const mu = S.reduce((a, b) => a + b, 0) / nd, sdv = Math.sqrt(S.reduce((a, b) => a + (b - mu) ** 2, 0) / (nd - 1)), shr = mu / sdv * Math.sqrt(365);
  ok(Math.abs(val(sm.sh) - shr) <= 0.006, `${tag}: Sharpe ${sm.sh} = ${shr.toFixed(3)}`);
  let eq = 500, pk = 500, dd = 0; T.slice().sort((a, b) => a[I('exit_ms')] - b[I('exit_ms')]).forEach(t => { eq += t[I('pnl')] * LEV; pk = Math.max(pk, eq); dd = Math.max(dd, pk - eq); });
  ok(Math.abs(Math.abs(val(sm.dd.split('$')[0])) - dd) <= 0.01, `${tag}: max drawdown ${sm.dd} = ${dd.toFixed(2)} $`);
  const col = rows.filter(r => { const v = val(r.pnl); return (v > 0 && !/green/.test(r.pnlC)) || (v < 0 && !/red/.test(r.pnlC)) || (v > 0 && !/green/.test(r.pctC)) || (r.kind === 'стоп') !== /red/.test(r.kC); }).length;
  ok(col === 0, `${tag}: colours (bad rows ${col})`);
  return {idx, I, rows, sm, T};
}

async function openRow(p, name, i) {      // click the table row of trade index i (the table is sorted by time desc: find by data-i)
  const sel = `[data-trt] tbody tr[data-i="${i}"]`;
  await p.$eval(sel, e => e.scrollIntoView({block: 'center'}));
  const r = await p.$eval(sel, tr => ({i: tr.dataset.i, pnl: tr.querySelector('[data-f="pnl"]').innerText, mfe: tr.querySelector('[data-f="mfe"]').innerText, mae: tr.querySelector('[data-f="mae"]').innerText, kind: tr.querySelector('[data-f="kind"]').innerText}));
  await p.click(sel);
  await p.waitForFunction(n => document.querySelector(`#tr-detail[data-i="${n}"] canvas`) && document.querySelector('#tr-detail [data-f="fills"]'), r.i, {timeout: 20000});
  const t = await p.$$eval('#tr-detail [data-f="pnl"] [data-v="1"], #tr-detail [data-f="mpp"] [data-v="1"], #tr-detail [data-f="mpu"] [data-v="1"]', e => e.map(z => z.innerText));
  const f = await p.$eval('#tr-detail [data-f="fills"]', e => [e.dataset.ok, e.dataset.sum]);
  ok(t.length === 3 && val(t[0]) === val(r.pnl) && val(t[1]) === val(r.mfe) && val(t[2]) === val(r.mae), `${name}: row ${r.i} (${r.kind}) chart opens, tiles P&L / МПП / МПУ ${t.join(' / ')} = row ${r.pnl} / ${r.mfe} / ${r.mae}`);
  ok(f[0] === '1', `${name}: row ${r.i} fills sum ${f[1]} = P&L ${r.pnl} at lev ${LEV}`);
  return r;
}

const geom = p => p.evaluate(() => ({over: document.documentElement.scrollWidth - document.documentElement.clientWidth, tbl: Math.round(document.querySelector('[data-trt]')?.getBoundingClientRect().width || 0)}));

(async () => {
  const b = await chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const ctx = await b.newContext({viewport: {width: W, height: H}, hasTouch: W <= 640});
  const p = await ctx.newPage();
  p.on('pageerror', e => errs.push('pageerror: ' + e.message));
  p.on('console', m => { if (m.type() === 'error') errs.push('console: ' + m.text()); });
  p.on('requestfailed', r => errs.push('requestfailed: ' + r.url()));
  p.on('response', r => { if (r.status() >= 400) errs.push(`HTTP ${r.status()}: ${r.url()}`); });
  const get = async u => { const r = await ctx.request.get(base + u); return r.status() === 200 ? r.json() : null; };
  const runsJ = await get('data/equity/runs.json');
  const data = {};
  for (const tag of TAGS) {
    await p.goto(`${base}#trades/${tag}`, {waitUntil: 'networkidle'});
    await p.waitForSelector('[data-trt] tbody tr[data-i]', {timeout: 40000});
    const A = data[tag] = await check(p, tag);
    ok((await geom(p)).over <= 1, `${tag}: W${W}: no horizontal page overflow`);
    await p.screenshot({path: `${out}/tk999-trades-${tag}-${W}.png`});
    console.log(`${tag}: ${A.T.length} trades, Σ ${A.sm.sum}, dd ${A.sm.dd}, sharpe ${A.sm.sh}, stops ${A.sm.stops}`);
    // every chart file of the run exists and is consistent
    const bad = [];
    for (const t of A.T) {
      const j = await get(`data/runs/${tag}/trades/${t[0]}.json?v=${A.idx.v}`);
      if (!j || j.n !== t[A.I('c_n')] || j.t0 !== t[A.I('c_t0')] || !(j.sg >= 0 && j.sg < j.n) || j.o.length !== j.n || !(j.ord || []).length) bad.push(t[0]);
    }
    ok(bad.length === 0, `${tag}: chart files ${A.T.length - bad.length} of ${A.T.length} consistent ${bad.slice(0, 5)}`);
    // rows to open: the first, a normal one, a stop, an `sb` one, a re-entry (same coin + level as an earlier trade of the run), the last
    const first = A.T.reduce((a, t) => (t[A.I('entry_ms')] < a[A.I('entry_ms')] ? t : a));
    const last = A.T.reduce((a, t) => (t[A.I('entry_ms')] > a[A.I('entry_ms')] ? t : a));
    const seen = new Map(); let re = null;
    for (const t of A.T.slice().sort((a, b) => a[A.I('entry_ms')] - b[A.I('entry_ms')])) {
      const k = t[A.I('sym')] + '|' + t[A.I('lvl')];
      if (seen.has(k) && seen.get(k) <= t[A.I('entry_ms')] && !re) re = t;
      seen.set(k, t[A.I('exit_ms')]);
    }
    const norm = A.T.find(t => !['stop', 'sb'].includes(t[A.I('kind')])), stop = A.T.find(t => t[A.I('kind')] === 'stop'), sb = A.T.find(t => t[A.I('kind')] === 'sb');
    console.log(`${tag}: rows to open — first ${first[0]}, normal ${norm && norm[0]}, stop ${stop && stop[0]}, sb ${sb && sb[0]}, re-entry ${re && re[0]}, last ${last[0]}`);
    await openRow(p, `${tag} first`, first[0]);
    await openRow(p, `${tag} normal`, norm[0]);
    if (stop) await openRow(p, `${tag} stop`, stop[0]);
    if (sb) await openRow(p, `${tag} sb`, sb[0]);
    if (re) await openRow(p, `${tag} re-entry`, re[0]);
    await openRow(p, `${tag} last`, last[0]);
    await p.waitForTimeout(500);
    await p.screenshot({path: `${out}/tk1000-trade-open-${tag}-${W}.png`});
    ok((await geom(p)).over <= 1, `${tag}: W${W}: no horizontal overflow with a chart open`);
  }
  // «Эквити»
  for (const tag of TAGS) {
    const e = runsJ.find(x => x.tag === tag);
    ok(!!e, `equity: ${tag} listed in runs.json («${e && e.name}»)`);
    const j = await get(`data/equity/runs/${tag}.json`), A = data[tag];
    const sumD = A.T.reduce((z, t) => z + t[A.I('pnl')] * LEV, 0);
    ok(j.n === A.T.length && Math.abs(j.sum * j.lev - sumD) <= 0.01 && j.lev === LEV, `equity file ${tag}: n ${j.n} = trade file ${A.T.length}, Σ ${(j.sum * j.lev).toFixed(2)} = ${sumD.toFixed(2)}, lev ${j.lev}`);
    const lo = Date.UTC(+j.lo.slice(0, 4), +j.lo.slice(5, 7) - 1, +j.lo.slice(8, 10)), I = A.I;
    const S = new Array(j.days).fill(0);
    A.T.forEach(t => { S[Math.floor((t[I('entry_ms')] - lo) / 864e5)] += t[I('pnl')] * LEV; });
    let acc = 500; const kk = S.map(x => { const k = acc / 500; acc *= 1 + x / 500; return k; });
    const compPct = (acc / 500 - 1) * 100;
    const compD = A.T.slice().sort((a, b) => a[I('exit_ms')] - b[I('exit_ms')]).reduce((z, t) => z + t[I('pnl')] * LEV * kk[Math.floor((t[I('entry_ms')] - lo) / 864e5)], 0);
    await p.goto(`${base}#equity/${tag}`, {waitUntil: 'networkidle'});
    await p.waitForSelector(`[data-varview="runs"] tr[data-line="${tag}"]`, {timeout: 30000});
    await p.waitForTimeout(600);
    const rows = await p.$$eval('[data-varview="runs"] tr[data-line]', trs => trs.map(tr => ({k: tr.dataset.line, f: Object.fromEntries([...tr.querySelectorAll('[data-f]')].map(td => [td.dataset.f, td.dataset.v ?? td.innerText]))})));
    ok(rows.length === 1 && rows[0].k === tag, `equity: ${tag} alone (${rows.map(r => r.k).join(',')})`);
    const r0 = rows[0].f;
    ok(+r0.n === A.T.length, `equity ${tag}: n ${r0.n} = trade file ${A.T.length}`);
    ok(Math.abs(+r0.sum - sumD) <= 0.01, `equity ${tag}: Σ $ ${(+r0.sum).toFixed(2)} = trade file ${sumD.toFixed(2)}`);
    ok(Math.abs(+r0.sump - sumD / 5) <= 0.01, `equity ${tag}: Σ % of margin ${(+r0.sump).toFixed(2)} = ${(sumD / 5).toFixed(2)}`);
    ok(Math.abs(+r0.comp - compPct) <= 0.05, `equity ${tag}: compounding ${(+r0.comp).toFixed(2)} % = recount ${compPct.toFixed(2)} % (100 % reinvest, whole period)`);
    const fin = await p.$$eval(`[data-chart="var.${tag}"], [data-chart="var.${tag}.simple"]`, e => e.map(x => [x.dataset.chart, +x.dataset.final]));
    ok(fin.length === 2 && Math.abs(fin.find(x => x[0] === `var.${tag}.simple`)[1] - sumD) <= 0.01 && Math.abs(fin.find(x => x[0] === `var.${tag}`)[1] - compD) <= 0.05, `equity ${tag}: dashed line ends at Σ ${sumD.toFixed(2)} $, solid (compounded) at ${compD.toFixed(2)} $ (page ${fin.map(x => x[1].toFixed(2)).join(' / ')})`);
    const ax = await p.$$eval('[data-varcard] svg text', t => t.map(x => x.textContent));
    ok(ax.some(x => /% маржи 500 \$/.test(x)) && ax.filter(x => /%$/.test(x.trim())).length >= 3, `equity ${tag}: right % axis present`);
    const sub = await p.textContent('#eq-sub');
    ok(sub.includes(`позиция ${POSL} $ (маржа 500 $ × плечо ${LEV})`) && sub.includes('компаундинг 100 %'), `equity ${tag}: subtitle «${sub}»`);
    const hl = await p.$eval('[data-selstats]', e => e.innerText.replace(/\s+/g, ' ')), hm = hl.match(/реинвест 100 % ([^(]+)\$ \(([^%]+)% маржи\) просадка реинвеста ([\d,]+) % счёта Σ без реинвеста ([^(]+)\$ \(([^%]+)% маржи\)/);      // TK-1000: the reinvest first
    let pk = 500, a2 = 500, ddc = 0; S.forEach(x => { a2 *= 1 + x / 500; pk = Math.max(pk, a2); ddc = Math.max(ddc, (pk - a2) / pk * 100); });
    ok(!!hm && Math.abs(val(hm[1]) - compD) <= 0.01 && Math.abs(val(hm[2]) - compPct) <= 0.05 && Math.abs(val(hm[3]) - ddc) <= 0.06 && Math.abs(val(hm[4]) - sumD) <= 0.01 && Math.abs(val(hm[5]) - sumD / 5) <= 0.05, `equity ${tag}: headline «${hl.slice(0, 200)}» = reinvest ${compD.toFixed(2)} $ (${compPct.toFixed(2)} %), drawdown ${ddc.toFixed(2)} % of the account, Σ without reinvest ${sumD.toFixed(2)} $`);
    const th = await p.$$eval('[data-vtable] thead th', t => t.map(x => x.innerText));
    ok(th[1] === 'Сделок' && th[2] === 'Реинвест 100 %, $' && th[3] === 'Реинвест 100 %, % маржи' && th[4] === 'Просадка реинвеста, % счёта' && th[5] === 'Без реинвеста, $' && Math.abs(+r0.compd - compD) <= 0.01 && Math.abs(+r0.ddc - ddc) <= 0.06, `equity ${tag}: table leads with the reinvest columns (${th.slice(1, 6).join(' | ')}), compd ${(+r0.compd).toFixed(2)}, ddc ${(+r0.ddc).toFixed(2)}`);
    ok((await geom(p)).over <= 1, `equity ${tag}: W${W}: no horizontal page overflow`);
    await p.screenshot({path: `${out}/tk1000-equity-${tag}-${W}.png`, fullPage: true});
    console.log(`equity ${tag}: Σ ${sumD.toFixed(2)} $ (${(sumD / 5).toFixed(2)} %), compounded ${compD.toFixed(2)} $ (${compPct.toFixed(2)} %), ${j.days} days ${j.lo}–${j.hi}`);
  }
  await p.goto(`${base}#equity/${TAGS.join('.')}`, {waitUntil: 'networkidle'});
  await p.waitForSelector('[data-varview="runs"] tr[data-line]', {timeout: 30000});
  await p.waitForTimeout(600);
  const two = await p.$$eval('[data-varview="runs"] tr[data-line]', t => t.map(x => x.dataset.line));
  ok(JSON.stringify(two) === JSON.stringify(TAGS) && (await p.$$eval('[data-chart^="var."]', e => e.length)) >= 4, `equity: ${TAGS.join(' + ')} on one chart (${two.join(', ')})`);
  ok((await geom(p)).over <= 1, `equity two lines: W${W}: no horizontal page overflow`);
  await p.screenshot({path: `${out}/tk1000-equity-both-${W}.png`, fullPage: true});
  // «Эквити» month buttons (TK-1000 FIX 1, critic 11.12: «Дек» joined December 2025 and 2026): one button per calendar month of the line, with its year; a button = ONE month of ONE year, several buttons never join same-named months
  {
    const tag = TAGS.includes('tk999-s10-sk') ? 'tk999-s10-sk' : TAGS[0], A = data[tag], I = A.I, j = await get(`data/equity/runs/${tag}.json`), RU = ['Янв', 'Фев', 'Мар', 'Апр', 'Май', 'Июн', 'Июл', 'Авг', 'Сен', 'Окт', 'Ноя', 'Дек'];
    const ym = (B, t) => { const d = new Date(t[B.I('entry_ms')]); return d.getUTCFullYear() + '-' + String(d.getUTCMonth() + 1).padStart(2, '0'); };      // the page's day = UTC day of the entry
    const exp = (tg, keys) => { const B = data[tg], T = B.T.filter(t => keys.includes(ym(B, t))); return {n: T.length, sum: T.reduce((z, t) => z + t[B.I('pnl')] * LEV, 0)}; };
    const months = []; for (let y = +j.lo.slice(0, 4), m = +j.lo.slice(5, 7); y * 12 + m <= +j.hi.slice(0, 4) * 12 + +j.hi.slice(5, 7); m === 12 ? (y++, m = 1) : m++) months.push(y + '-' + String(m).padStart(2, '0'));
    const wantLabels = ['Весь период', ...months.map(k => RU[+k.slice(5) - 1] + ' ' + k.slice(0, 4))];
    const stats = async () => { const t = await p.$eval('[data-selstats]', e => e.innerText.replace(/\s+/g, ' ')), n = t.match(/сделок (\d+)/), sm = t.match(/Σ без реинвеста ([^(]+)\$ \(([^%]+)% маржи\)/); return {t, n: n ? +n[1] : 0, sum: sm ? val(sm[1]) : 0, pct: sm ? val(sm[2]) : 0, empty: /сделок нет/.test(t)}; };
    const sub = async () => (await p.textContent('#eq-sub')).trim();
    const go = async h => { await p.goto(`${base}${h}`, {waitUntil: 'networkidle'}); await p.reload({waitUntil: 'networkidle'}); await p.waitForSelector('[data-selstats]', {timeout: 30000}); await p.waitForTimeout(300); };
    const click = async k => {      // wait for the re-render itself (renderEquity is async: it fetches runs.json first), not for a fixed time
      await p.evaluate(() => { window.__v = document.querySelector('[data-varview="runs"]'); });
      await p.click(`[data-pick=period] [data-sel="${k}"]`);
      await p.waitForFunction(() => { const v = document.querySelector('[data-varview="runs"]'); return v && v !== window.__v && v.querySelector('[data-selstats]'); }, null, {timeout: 20000});
      await p.waitForTimeout(80);
    };
    const sel = () => p.$$eval('[data-pick=period] .tabs button', bs => bs.filter(b => b.getAttribute('aria-selected') === 'true').map(b => b.dataset.sel));
    await go(`#equity/${tag}`);
    const labels = await p.$$eval('[data-pick=period] .tabs button', bs => bs.map(b => b.innerText.trim()));
    ok(JSON.stringify(labels) === JSON.stringify(wantLabels) && months.length === 17, `equity months: ${labels.length} buttons «${labels.join(' | ')}» = «Весь период» + one per calendar month ${months[0]}…${months[months.length - 1]}, every one with its year`);
    ok(JSON.stringify(await sel()) === '["all"]', 'equity months: «Весь период» is the one selected at the start');
    // every month alone: n and Σ = the trade file's trades of THAT year-month; the dashed line ends at it
    let bad = [];
    for (const k of months) {
      await click('m' + k); const st = await stats(), e = exp(tag, [k]), fin = await p.$eval(`[data-chart="var.${tag}.simple"]`, x => +x.dataset.final).catch(() => null), hash = await p.evaluate(() => location.hash), on = await sel();
      if (!(st.n === e.n && Math.abs(st.sum - e.sum) <= 0.011 && (e.n === 0 ? st.empty : fin !== null && Math.abs(fin - e.sum) <= 0.011) && hash.endsWith('?m=' + k) && on.length === 1 && on[0] === 'm' + k)) bad.push(`${k}: page n ${st.n} Σ ${st.sum} fin ${fin} hash ${hash} sel ${on} / file n ${e.n} Σ ${e.sum.toFixed(2)}`);
      await click('all');
    }
    ok(bad.length === 0, `equity months: each of the ${months.length} month buttons alone selects exactly its own year-month (n, Σ, dashed line end, hash ?m=YYYY-MM, one pill selected) ${bad.slice(0, 3).join(' ; ')}`);
    // «Дек 2026» on the line: its trades, its dates, not December 2025
    await click('m2026-12'); let st = await stats(), e = exp(tag, ['2026-12']), sb = await sub();
    ok(st.n === e.n && Math.abs(st.sum - e.sum) <= 0.011 && Math.abs(st.pct - e.sum / 5) <= 0.06 && /01\.12–10\.12\.2026$/.test(sb), `equity months: «Дек 2026» on ${tag}: ${st.n} trades, Σ ${st.sum} $ (${st.pct} %) = file ${e.n} / ${e.sum.toFixed(2)} $; caption «${sb.slice(-24)}»`);
    const ax = await p.$$eval('[data-varcard] svg text', t => t.map(x => x.textContent.trim()));
    const xt = ax.filter(x => /^\d\d\.\d\d(\.\d\d)?$/.test(x));
    ok(xt[0] === '01.12' && xt.every(x => /^\d\d\.12$/.test(x)), `equity months: «Дек 2026» x axis runs 01.12 … within December only (${xt.join(' ')})`);
    // two buttons: each on its own dates, not joined into one line of «all Decembers» — December 2025 + December 2026 = the sum of the two, flat between
    await click('m2025-12'); st = await stats(); e = exp(tag, ['2025-12', '2026-12']); const e1 = exp(tag, ['2025-12']); let hh = await p.evaluate(() => location.hash);
    ok(st.n === e.n && Math.abs(st.sum - e.sum) <= 0.011 && e1.n > 0 && e1.n < e.n && hh.endsWith('?m=2025-12,2026-12'), `equity months: «Дек 2025» + «Дек 2026»: ${st.n} = ${e1.n} + ${e.n - e1.n} trades, Σ ${st.sum} = ${e.sum.toFixed(2)} (each month on its own dates), hash ${hh}`);
    await click('m2026-12'); st = await stats(); ok(st.n === e1.n && Math.abs(st.sum - e1.sum) <= 0.011, `equity months: «Дек 2025» alone (December 2026 switched off) ${st.n} trades, Σ ${st.sum}`);
    // links: ?m=2026-12 reopens it; the old ?m=12 means the latest December of the line and is rewritten with the year
    await go(`#equity/${tag}?m=2026-12`); st = await stats(); e = exp(tag, ['2026-12']);
    ok(st.n === e.n && Math.abs(st.sum - e.sum) <= 0.011 && JSON.stringify(await sel()) === '["m2026-12"]', `equity months: link ?m=2026-12 reopens «Дек 2026» (${st.n} trades, Σ ${st.sum})`);
    await go(`#equity/${tag}?m=12`); st = await stats(); hh = await p.evaluate(() => location.hash);
    ok(st.n === e.n && Math.abs(st.sum - e.sum) <= 0.011 && JSON.stringify(await sel()) === '["m2026-12"]' && hh.endsWith('?m=2026-12'), `equity months: old link ?m=12 = «Дек 2026» only (${st.n} trades), hash rewritten ${hh}`);
    await go(`#equity/${tag}?from=2026-12-01&to=2026-12-10`); st = await stats(); ok(st.n === e.n && Math.abs(st.sum - e.sum) <= 0.011, `equity months: fields «с / по» 01.12–10.12.2026 give the same ${st.n} trades, Σ ${st.sum}`);
    await go(`#equity/${tag}`); await click('m2026-12'); await click('all'); st = await stats(); const all = exp(tag, months);
    ok(st.n === all.n && Math.abs(st.sum - all.sum) <= 0.011 && JSON.stringify(await sel()) === '["all"]', `equity months: «Весь период» returns the whole line (${st.n} trades, Σ ${st.sum})`);
    // all the lines on one chart: December 2026 in every row of the table
    await go(`#equity/${TAGS.join('.')}?m=2026-12`);
    const rr = await p.$$eval('[data-varview="runs"] tr[data-line]', trs => trs.map(tr => ({k: tr.dataset.line, n: +tr.querySelector('[data-f="n"]').dataset.v, sum: +tr.querySelector('[data-f="sum"]').dataset.v})));
    ok(rr.length === TAGS.length && rr.every(r => { const x = exp(r.k, ['2026-12']); return r.n === x.n && Math.abs(r.sum - x.sum) <= 0.011; }), `equity months: «Дек 2026» on the four lines: ${rr.map(r => r.k.replace('tk999-', '') + ' ' + r.n + ' / ' + r.sum.toFixed(2)).join(' · ')}`);
    ok((await geom(p)).over <= 1, `equity months: W${W}: no horizontal page overflow with ${labels.length} month buttons`);
    await p.screenshot({path: `${out}/tk1000-equity-dec2026-${W}.png`, fullPage: true});
  }
  // the old runs stay: c5n opens alone from the bare #equity
  await p.goto(`${base}#equity`, {waitUntil: 'networkidle'});
  await p.waitForSelector('[data-varview="runs"] tr[data-line]', {timeout: 30000});
  ok(runsJ[0].tag === 'c5n' && !TAGS.includes(runsJ[0].tag), `equity: default line stays ${runsJ[0].tag} (runs.json first), ours appended`);
  ok(errs.length === 0, 'no JS errors / failed requests / HTTP ≥ 400 ' + errs.slice(0, 5).join(' | '));
  console.log(`W${W}: checks ${checks}, fails ${fails.length}`);
  await b.close();
  process.exitCode = fails.length ? 1 : 0;
})().catch(e => { console.error('FAIL ' + e); process.exit(1); });
