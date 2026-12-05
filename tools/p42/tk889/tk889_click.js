// TK-889 (В-257): click test of the second bot tab «Бот · база + ночь + перегретая» of :8090 next to the old «Бот» — Sofia only:
//   PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk889_click.js <page url> <out dir> [width=1280]
// Checks: both tabs in the top bar (old label unchanged), the old tab still reads data/bot/bot.json (frame src `bot.html`), the new one data/bot/bot-c.json (`bot.html?line=c`);
// layout of the two frames identical (same section headings, same table headers, same boxes of the status row / controls / tiles / tables, same frame height rule), only the
// strategy caption differs; data fresh; status green; closed-trades table and tiles recomputed (tiles = table sums at two position / leverage settings); МПП / МПУ cells;
// a closed row and a watched row open a chart; no inner scroll; no horizontal page overflow; no JS errors; the other tabs of the top bar unchanged.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, widthArg] = process.argv.slice(2);
const W = +(widthArg || 1280), H = W <= 640 ? 800 : 900;
fs.mkdirSync(out, {recursive: true});
const base = url.split('#')[0];
let checks = 0; const fails = [], errs = [];
const ok = (c, m) => { checks++; if (!c) { fails.push(m); console.error('FAIL ' + m); } else console.log('ok ' + m); };
const num = q => parseFloat(String(q).replace(/\s/g, '').replace('−', '-').replace(',', '.').replace(/[^0-9.+-]/g, ''));
const OLD_TABS = ['Эквити', 'Сделки', 'Бот', 'Воронка', 'Признаки', 'Конфиг', 'Конструктор'];
const NEW_LABEL = 'Бот · база + ночь + перегретая';

async function shape(fr) {      // layout fingerprint of a bot frame (no data in it)
  return fr.evaluate(() => {
    const box = q => { const e = document.querySelector(q); if (!e) return null; const r = e.getBoundingClientRect(); return [Math.round(r.x), Math.round(r.width)]; };
    return {
      h: [...document.querySelectorAll('.card-h b')].map(e => e.textContent),
      th: ['#tbWatch', '#tbClosed', '#tbOpen'].map(t => [...document.querySelectorAll(t + ' thead th')].map(e => e.textContent)),
      tiles: [...document.querySelectorAll('.tiles .tile .l')].map(e => e.textContent),
      boxes: ['.status', '.ctl', '.tiles', '#tbWatch', '#tbClosed', '#tbOpen'].map(box),
      tileBoxes: [...document.querySelectorAll('.tiles .tile')].map(e => { const r = e.getBoundingClientRect(); return [Math.round(r.x), Math.round(r.width)]; }),
      kv: [...document.querySelectorAll('.status .kv')].map(e => e.firstChild.textContent),
    };
  });
}

(async () => {
  const b = await chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const p = await b.newPage({viewport: {width: W, height: H}});
  p.on('pageerror', e => errs.push(String(e)));
  p.on('requestfailed', r => errs.push('requestfailed ' + r.url()));
  p.on('response', r => { if (r.status() >= 400) errs.push(r.status() + ' ' + r.url()); });
  await p.goto(base + '#bot', {waitUntil: 'networkidle'});
  const tabs = await p.$$eval('#toptabs button', bs => bs.map(x => x.textContent));
  ok(JSON.stringify(tabs) === JSON.stringify(['Эквити', 'Сделки', 'Бот', NEW_LABEL, 'Воронка', 'Признаки', 'Конфиг', 'Конструктор']), `top tabs: ${tabs.join(' | ')}`);
  ok(JSON.stringify(tabs.filter(t => t !== NEW_LABEL)) === JSON.stringify(OLD_TABS), 'old tabs unchanged (same labels, same order)');
  const strip = await p.$eval('#toptabs', e => ({sw: e.scrollWidth, cw: e.clientWidth, top: e.getBoundingClientRect().top, hs: [...e.children].map(c => Math.round(c.getBoundingClientRect().height))}));
  ok(new Set(strip.hs).size === 1, `tab buttons all one height ${strip.hs[0]} px (no wrapping)`);
  if (W >= 1000) ok(strip.sw <= strip.cw + 1, `tab strip fits at ${W}: ${strip.sw} ≤ ${strip.cw}`);
  else console.log(`tab strip at ${W}: scrollWidth ${strip.sw} / clientWidth ${strip.cw} (scrolls sideways as before)`);

  // old tab
  const src0 = await p.$eval('#botfr', e => e.getAttribute('src'));
  ok(src0 === 'bot.html', `old tab frame src «${src0}»`);
  const f0 = await (await p.waitForSelector('#botfr')).contentFrame();
  await f0.waitForFunction(() => typeof D !== 'undefined' && D && document.querySelectorAll('#tbWatch tr.row').length > 0, null, {timeout: 30000});
  const o = await f0.evaluate(() => ({snap: D.snapshot, closed: D.items.filter(x => x.state === 'closed').length, strat: document.getElementById('stratB').textContent, title: document.title,
    first: D.items.filter(x => x.state === 'closed').length ? D.items.filter(x => x.state === 'closed')[0].entry : 0}));
  ok(o.strat === 'шорт · база 190 тыс. · стоп 2,5 %', `old tab caption «${o.strat}»`);
  const shape0 = await shape(f0);
  await p.screenshot({path: `${out}/old-${W}.png`, fullPage: false});

  // new tab
  await p.click('#toptabs button[data-tab="botc"]');
  ok((await p.evaluate(() => location.hash)) === '#botc', 'hash #botc');
  ok(await p.$eval('#toptabs button[data-tab="botc"]', e => e.getAttribute('aria-selected') === 'true'), 'new tab selected');
  const src1 = await p.$eval('#botcfr', e => e.getAttribute('src'));
  ok(src1 === 'bot.html?line=c', `new tab frame src «${src1}»`);
  const f1 = await (await p.waitForSelector('#botcfr')).contentFrame();
  await f1.waitForFunction(() => typeof D !== 'undefined' && D && document.querySelectorAll('#tbWatch tr.row').length > 0, null, {timeout: 30000});
  const s = await f1.evaluate(() => ({snap: D.snapshot, closed: D.items.filter(x => x.state === 'closed').length, open: D.items.filter(x => x.state === 'open').length, watch: D.watched.length,
    strat: document.getElementById('stratB').textContent, title: document.title, coins: D.coins, zm: D.items.filter(x => x.zm !== undefined).length,
    st: document.querySelector('.st-main').textContent, red: document.querySelector('.status').classList.contains('stale'), age: document.getElementById('dataAge').textContent,
    stratTitle: document.getElementById('stratKv').title}));
  console.log(JSON.stringify(s));
  ok(Date.now() - s.snap < 10 * 60e3, `new line data fresh: snapshot ${new Date(s.snap).toISOString()}`);
  ok(/перегретая/.test(s.strat) && /ночь/.test(s.strat) && /перегретых/.test(s.stratTitle), `new tab caption «${s.strat}»`);
  ok(!s.red && /^(Работает · без ордеров|Пропущен цикл: идёт другой прогон)$/.test(s.st) && /^\d+ мин$/.test(s.age) && s.coins > 0, `status «${s.st}», age ${s.age}, coins ${s.coins}`);
  ok(s.zm === 0, `no size factor in the page data (zm items: ${s.zm}) — ×1`);
  ok(s.closed > 0, `closed trades ${s.closed}, open ${s.open}, watched ${s.watch}`);
  const shape1 = await shape(f1);
  await p.evaluate(() => window.scrollTo(0, 0));
  await p.screenshot({path: `${out}/new-top-${W}.png`});
  ok(JSON.stringify(shape0.h) === JSON.stringify(shape1.h), `same section headings: ${shape1.h.join(' | ')}`);
  ok(JSON.stringify(shape0.th) === JSON.stringify(shape1.th), 'same table headers (watch / closed / open)');
  ok(JSON.stringify(shape0.tiles) === JSON.stringify(shape1.tiles), `same tiles: ${shape1.tiles.join(' | ')}`);
  ok(JSON.stringify(shape0.kv) === JSON.stringify(shape1.kv), `same status row: ${shape1.kv.join(' | ')}`);
  ok(JSON.stringify(shape0.boxes) === JSON.stringify(shape1.boxes), `same x / width of status, controls, tiles, tables: ${JSON.stringify(shape1.boxes)}`);
  ok(JSON.stringify(shape0.tileBoxes) === JSON.stringify(shape1.tileBoxes), 'same tile boxes');
  const sc = await f1.evaluate(() => {
    const de = document.documentElement, fe = window.frameElement, bad = [];
    for (const e of document.querySelectorAll('body *')) { const o = getComputedStyle(e).overflowY; if ((o === 'auto' || o === 'scroll') && e.scrollHeight > e.clientHeight + 1) bad.push(e.className || e.tagName); }
    return {fh: fe.getBoundingClientRect().height, bh: document.body.getBoundingClientRect().height, inner: de.scrollHeight - de.clientHeight, bad};
  });
  ok(Math.abs(sc.fh - sc.bh) <= 2 && sc.inner <= 1 && sc.bad.length === 0, `no inner scroll: frame ${sc.fh} px = page ${sc.bh} px, overflow ${sc.inner}, scrolling blocks [${sc.bad}]`);
  ok(await p.evaluate(() => { const v = document.getElementById('page-version'); return !v || getComputedStyle(v).display === 'none'; }), 'no version line on the tab');
  ok(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1), `no horizontal page overflow at ${W}`);

  for (const [m, lev] of [[500, 3], [1000, 5]]) {
    const t = await f1.evaluate(async ([m, lev]) => {
      const i = document.getElementById('inM'); i.value = m; i.dispatchEvent(new Event('input'));
      const l = document.getElementById('inL'); l.value = lev; l.dispatchEvent(new Event('change'));
      const num = q => parseFloat(q.replace(/\s/g, '').replace('−', '-').replace(',', '.'));
      const rows = [...document.querySelectorAll('#tbClosed tbody tr.row')], usd = rows.map(r => num(r.children[6].textContent)), pct = rows.map(r => num(r.children[7].textContent));
      const kinds = rows.map(r => r.children[5].textContent), sm = a => a.reduce((x, y) => x + y, 0);
      const win = usd.filter((u, i) => u > 0 && kinds[i] !== 'стоп'), loss = usd.filter((u, i) => u < 0 || kinds[i] === 'стоп');
      return {sum: sm(usd), sp: sm(pct), n: rows.length, w: win.length, l: loss.length, aw: sm(win) / win.length, al: sm(loss) / loss.length,
        tPnl: num(document.getElementById('tPnl').textContent), tPnlP: num(document.getElementById('tPnlP').textContent), tWr: document.getElementById('tWrS').textContent,
        tRr: num(document.getElementById('tRr').textContent), tRrS: document.getElementById('tRrS').textContent,
        mf: rows.every(r => /\$/.test(r.children[8].textContent) && /\$/.test(r.children[9].textContent)), shv: document.getElementById('tSh').textContent};
    }, [m, lev]);
    console.log(JSON.stringify(t));
    ok(t.n === s.closed && Math.abs(t.tPnl - t.sum) < 0.015 * t.n && Math.abs(t.tPnlP - t.sp) < 0.15, `${m} $ × ${lev}: tile P&L ${t.tPnl} $ / ${t.tPnlP} % = table sum ${t.sum.toFixed(2)} $ / ${t.sp.toFixed(1)} % (${t.n} rows)`);
    ok(t.tWr.includes(`${t.w} из ${t.n}`) && (!isFinite(t.aw / Math.abs(t.al)) || Math.abs(t.tRr - t.aw / Math.abs(t.al)) < 0.02), `win rate ${t.tWr}; R:R ${t.tRr} (wins ${t.w}, losses ${t.l})`);
    ok(t.mf, `МПП / МПУ cells filled; Sharpe ${t.shv}`);
  }
  await f1.evaluate(() => { const i = document.getElementById('inM'); i.value = 500; i.dispatchEvent(new Event('input')); const l = document.getElementById('inL'); l.value = 3; l.dispatchEvent(new Event('change')); });
  await f1.click('#tbClosed tr.row >> nth=0');
  ok((await f1.$$('#tbClosed tr.det .lw canvas')).length > 0, 'a closed row opens a chart');
  await f1.click('#tbClosed tr.row >> nth=0');
  await f1.click('#tbWatch tr.row >> nth=0');
  ok((await f1.$$('#tbWatch tr.det .lw canvas')).length > 0, 'a watched row opens a chart');
  await f1.$eval('#tbWatch tr.det', e => e.scrollIntoView({block: 'center'}));
  await p.waitForTimeout(300);
  await p.screenshot({path: `${out}/new-${W}.png`});

  // back to the old tab: unchanged
  await p.click('#toptabs button[data-tab="bot"]');
  const f0b = await (await p.waitForSelector('#botfr')).contentFrame();
  const o2 = await f0b.evaluate(() => ({strat: document.getElementById('stratB').textContent, n: D.items.filter(x => x.state === 'closed').length}));
  ok(o2.strat === o.strat && o2.n >= o.closed, `old tab after switching back: caption «${o2.strat}», closed ${o2.n}`);
  // other top tabs still open
  for (const k of ['equity', 'trades', 'funnel']) {
    await p.click(`#toptabs button[data-tab="${k}"]`);
    ok(await p.$eval(`#pane-${k}`, e => !e.hidden) && await p.$eval('#pane-botc', e => e.hidden), `tab ${k} opens`);
  }
  // direct link
  await p.goto(base + '#botc', {waitUntil: 'networkidle'});
  const f2 = await (await p.waitForSelector('#botcfr')).contentFrame();
  await f2.waitForFunction(() => typeof D !== 'undefined' && D, null, {timeout: 30000});
  ok(await f2.evaluate(() => /перегретая/.test(document.getElementById('stratB').textContent)), 'direct link #botc opens the new line');
  ok(errs.length === 0, 'no JS errors / failed requests: ' + errs.join(' | '));
  console.log(`${W}: ${checks} checks, ${fails.length} failed`);
  await b.close();
  process.exit(fails.length ? 1 : 0);
})().catch(e => { console.error(e); process.exit(1); });
