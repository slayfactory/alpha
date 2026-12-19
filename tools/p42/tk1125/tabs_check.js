// TK-1125 (В-341): the three tabs of «Сделки» for a wick layer (default wk-pa): «Все сделки» · «По монетам» · «Эквити», one chart per position episode, no explanatory texts.
//   PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tabs_check.js <page url> <out dir> [layer=wk-pa]
// A fresh browser context = an empty cache. Checks: rows = episodes (index.json `episodes`), tab counters = episodes, filter count = rows, coin tab Σ trades = rows of the filter, equity cards = coins,
// an episode of ≥ 3 fills opens ONE chart (one #tr-detail, one canvas set), its fills are only plain rows of the expanded row, no #tr-sub / flt-sum / caption texts, 0 console errors, one screenshot per tab.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, layerArg] = process.argv.slice(2);
const LAYER = layerArg || 'wk-pa';
fs.mkdirSync(out, {recursive: true});
const base = url.split('#')[0];
let checks = 0; const fails = [], errs = [];
const ok = (c, m) => { checks++; if (!c) { fails.push(m); console.error('FAIL ' + m); } else console.log('ok ' + m); };
(async () => {
  const b = await chromium.launch({executablePath: process.env.CHROME || '/usr/bin/google-chrome', args: ['--no-sandbox']});
  const ctx = await b.newContext({viewport: {width: 1400, height: 1000}, serviceWorkers: 'block'});
  const p = await ctx.newPage();
  p.on('console', m => { if (m.type() === 'error') errs.push('console: ' + m.text().slice(0, 200)); });
  p.on('pageerror', e => errs.push('pageerror: ' + String(e).slice(0, 200)));
  p.on('requestfailed', r => errs.push('requestfailed: ' + r.url()));
  p.on('response', r => { if (r.status() >= 400) errs.push(r.status() + ' ' + r.url()); });
  const idx = await (await ctx.request.get(`${base}data/runs/${LAYER}/trades/index.json`)).json();
  const nEp = idx.episodes.rows.length, nFill = idx.trades.length, syms = new Set(idx.episodes.rows.map(r => r[idx.episodes.cols.indexOf('sym')]));
  console.log(`index: ${nFill} fills → ${nEp} episodes, ${syms.size} coins`);
  // default: no hash → the current strategy wk-pa
  await p.goto(layerArg ? `${base}#trades/${LAYER}` : `${base}#trades`, {waitUntil: 'networkidle'});
  await p.waitForSelector('tr[data-ep-row]', {timeout: 60000});
  ok(await p.$eval('#tr-strategy', s => s.value) === LAYER, `default strategy = ${LAYER}`);
  const rows = async () => p.$$eval('tr[data-ep-row]', t => t.length);
  ok(await rows() === nEp && nEp !== nFill, `rows = ${nEp} episodes (not ${nFill} fills)`);
  ok(await p.$eval('[data-tab=all]', e => e.dataset.n) === String(nEp), 'tab «Все сделки» counter = episodes');
  ok((await p.$$eval('#tr-tabs [data-tab]', t => t.map(x => x.dataset.tab))).join() === 'all,coins,eq', 'tabs in order all, coins, eq');
  ok((await p.$$eval('#tr-tabs [data-tab]', t => t.map(x => x.textContent.replace(/\d+$/, '').trim()))).join('|') === 'Все сделки|По монетам|Эквити', 'tab names');
  const txt = await p.evaluate(() => document.body.innerText);
  for (const bad of ['#tr-sub', '[data-f=flt-sum]', '#tr-cnt']) ok((await p.$(bad)) === null, `no ${bad}`);
  for (const bad of ['сделок (позиций)', 'нарастающий чистый результат', 'часть W10', 'месяц A (входы', 'маржа 500']) ok(!txt.includes(bad), `no text «${bad}»`);
  ok((await p.$('#tr-eq')) === null, 'equity is not on the first tab');
  await p.screenshot({path: `${out}/tab-all.png`});
  // filters: one coin, one side
  const coinsInRows = await p.$$eval('tr[data-ep-row]', t => [...new Set(t.map(r => r.querySelector('[data-f=sym]').textContent))]);
  ok(coinsInRows.length === syms.size, `coins in rows = ${syms.size}`);
  const coin = coinsInRows.includes('IDOL') ? 'IDOL' : coinsInRows[0];
  await p.click('[data-flt=coins] button'); await p.fill('[data-flt=coin-q]', coin); await p.click(`label[data-coin="${coin}USDT"] input`);
  await p.keyboard.press('Escape'); await p.mouse.click(5, 5);
  const nc = await rows(), expC = idx.episodes.rows.filter(r => r[idx.episodes.cols.indexOf('sym')] === coin + 'USDT').length;
  ok(nc === expC && nc > 0, `coin ${coin}: rows ${nc} = episodes ${expC}`);
  ok(await p.$eval('[data-tab=all]', e => e.dataset.n) === String(nc), 'tab counter follows the filter');
  await p.click('[data-flt=reset]');
  ok(await rows() === nEp, 'reset → all episodes');
  await p.click('[data-flt=side] [data-v=l]');
  const nl = await rows(), expL = idx.episodes.rows.filter(r => r[idx.episodes.cols.indexOf('lg')] === 1).length;
  ok(nl === expL, `side long: rows ${nl} = episodes ${expL}`);
  await p.click('[data-flt=reset]');
  // an episode of ≥ 3 fills: ONE chart, the fills are plain rows of the expanded row
  const big = await p.$$eval('tr[data-ep-row]', t => t.filter(r => +r.dataset.nf >= 3).slice(0, 1).map(r => ({ep: r.dataset.epRow, nf: +r.dataset.nf})));
  ok(big.length === 1, 'an episode with ≥ 3 fills exists');
  if (big.length) {
    const {ep, nf} = big[0];
    await p.click(`tr[data-ep-row="${ep}"] [data-f=sym]`);
    await p.waitForSelector('#tr-detail canvas', {timeout: 60000});
    await p.waitForTimeout(2500);
    ok(await p.$$eval('#tr-detail', t => t.length) === 1, 'one chart card for the position');
    ok((await p.$$eval('tr[data-fill]', t => t.length)) === nf, `expanded row shows ${nf} fills as plain rows`);
    ok((await p.$$eval('tr[data-fill]', t => t.every(r => getComputedStyle(r).cursor !== 'pointer'))), 'fill rows are not clickable');
    ok((await p.$eval('#tr-detail [data-f=nf]', e => e.textContent)).includes(String(nf)), `chart title says ${nf} заявок`);
    console.log('legend: ' + (await p.$eval('#tr-detail [data-f=strip]', e => e.innerText.replace(/\s+/g, ' ').slice(0, 300))));
    await p.$eval('#tr-detail', e => e.scrollIntoView({block: 'start'}));
    await p.waitForTimeout(500);
    await p.screenshot({path: `${out}/episode-open.png`});
    await p.click('#tr-detail button[aria-label="закрыть"]');
  }
  // per coin
  await p.click('[data-tab=coins]'); await p.waitForSelector('table[data-coins] tbody tr');
  const cr = async () => p.$$eval('table[data-coins] tbody tr', t => t.length);
  ok(await cr() === syms.size, `coins tab: ${syms.size} coin rows`);
  const sumN = async () => p.$$eval('table[data-coins] tbody tr [data-f=n]', t => t.reduce((z, e) => z + Number(e.textContent.replace(/\s| /g, '')), 0));
  ok(await sumN() === nEp, `coins tab: Σ «Сделок» = ${nEp} episodes`);
  ok(await p.$eval('[data-tab=coins]', e => e.dataset.n) === String(syms.size), 'coins tab counter = coins');
  await p.click('[data-flt=side] [data-v=s]');
  const expS = idx.episodes.rows.filter(r => r[idx.episodes.cols.indexOf('lg')] !== 1).length;
  ok(await sumN() === expS, `coins tab, side short: Σ «Сделок» = ${expS}`);
  await p.click('[data-flt=reset]');
  await p.click('table[data-coins] th[data-sort=usd]');
  await p.screenshot({path: `${out}/tab-coins.png`});
  // equity
  await p.click('[data-tab=eq]'); await p.waitForSelector('#tr-eq-grid [data-sym]', {timeout: 60000});
  ok(await p.$$eval('#tr-eq-grid [data-sym]', t => t.length) === syms.size, `equity tab: ${syms.size} coin cards`);
  ok((await p.$('table[data-coins]')) === null && (await p.$('tr[data-ep-row]')) === null, 'equity tab holds only the cards');
  ok((await p.$$eval('#tr-eq-grid [data-sym]', t => t.reduce((z, e) => z + Number(((e.querySelector('span.text-xs')||{}).textContent || '').replace(/\D+/g, ' ').trim().split(' ')[0] || 0), 0))) === nEp, `equity cards: Σ «N сделок» = ${nEp} episodes`);
  await p.waitForTimeout(800);
  await p.screenshot({path: `${out}/tab-equity.png`});
  // hash with the layer keeps working
  const E = idx.episodes, fl = E.cols.indexOf('fills'), mid = E.rows.find(r => r[fl].length >= 3)[fl][1];      // a middle fill of an episode: the deep link must open the chart of its position
  await p.goto(`${base}#trades/${LAYER}/0/${mid}`); await p.reload({waitUntil: 'networkidle'});
  await p.waitForSelector('tr[data-ep-row]', {timeout: 60000});
  ok(await rows() === nEp, `#trades/${LAYER}/0/${mid} opens the table (${nEp})`);
  await p.waitForSelector('#tr-detail canvas', {timeout: 60000});
  ok(await p.$$eval('#tr-detail', t => t.length) === 1, 'the deep link to a middle fill opens the ONE chart of its position');
  ok(+(await p.$eval('#tr-detail [data-f=nf]', e => e.textContent.replace(/\D+/g, ''))) >= 3, 'the opened position has ≥ 3 fills');
  ok(errs.length === 0, `0 console errors / failed requests (${errs.length}) ${errs.slice(0, 4).join(' ; ')}`);
  await b.close();
  console.log(`${checks - fails.length}/${checks} ok`);
  process.exit(fails.length ? 1 : 0);
})().catch(e => { console.error('FAIL Error: ' + e.stack); process.exit(1); });
