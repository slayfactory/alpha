// TK-1125: the entry / exit markers of a position stand at the ms of their own fill in the tick views (owner: «у нас вход по секундным агрегатам? или че»).
//   PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node marker_shot.js <page url> <out png> [layer=wk-pa] [fill i=1357] [sec before the fill's second to zoom to = 1]
// Opens the position of fill <i> (deep link), switches to «тики», zooms with the wheel at the first fill until a second is ≥ 500 px wide, then checks per fill of the position:
//   x of the entry / exit mark (P42Trades.ovX) = the tape's own x of its ms: centre of its second + (fraction of the second − 0.5) × candle width (±1.5 px), not the centre of the second;
//   the circle colour of «вход» (#22d3ee) stands at that x; the entry arrow is in the debug markers at the ms of the first fill. Minute candles: the mark stays at the centre of its candle (the same ±1 px).
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs'), path = require('path');
const [url, out, layerArg, fillArg] = process.argv.slice(2);
const LAYER = layerArg || 'wk-pa', FILL = +(fillArg || 1357);
fs.mkdirSync(path.dirname(out), {recursive: true});
const base = url.split('#')[0];
let checks = 0; const fails = [], errs = [];
const ok = (c, m) => { checks++; if (!c) { fails.push(m); console.error('FAIL ' + m); } else console.log('ok ' + m); };
(async () => {
  const b = await chromium.launch({executablePath: process.env.CHROME || '/usr/bin/google-chrome', args: ['--no-sandbox']});
  const ctx = await b.newContext({viewport: {width: 1400, height: 1000}, serviceWorkers: 'block'});
  const p = await ctx.newPage();
  p.on('console', m => { if (m.type() === 'error') errs.push('console: ' + m.text().slice(0, 200)); });
  p.on('pageerror', e => errs.push('pageerror: ' + String(e).slice(0, 200)));
  p.on('response', r => { if (r.status() >= 400) errs.push(r.status() + ' ' + r.url()); });
  const idx = await (await ctx.request.get(`${base}data/runs/${LAYER}/trades/index.json`)).json();
  const E = idx.episodes, ci = k => E.cols.indexOf(k);
  const ep = E.rows.find(r => r[ci('fills')].includes(FILL));
  const fills = ep[ci('fills')], lg = ep[ci('lg')] === 1;
  const raws = [];
  for (const f of fills) raws.push(await (await ctx.request.get(`${base}data/runs/${LAYER}/trades/${f}.json`)).json());
  // per fill: the ms of its entry and of its exit (the ord rows: [role, lot, type, pm, kind, end, endPx, …], t0 + end)
  const marks = [];
  raws.forEach((raw, k) => raw.ord.forEach(o => { if (o[4] === 'f') marks.push({fill: fills[k], role: o[0], ms: raw.t0 + o[5], px: o[6] / 1e8}); }));
  const entries = marks.filter(m => m.role === 'e1' || m.role === 'e2');
  console.log(`position ${ep[ci('ep')]} ${ep[ci('sym')]} ${lg ? 'long' : 'short'}, ${fills.length} fills; entries at ms: ${entries.map(m => m.ms).join(', ')}`);
  await p.goto(`${base}#trades/${LAYER}/0/${FILL}`, {waitUntil: 'networkidle'});
  await p.reload({waitUntil: 'networkidle'});
  await p.waitForSelector('#tr-detail canvas', {timeout: 60000});
  await p.waitForFunction(() => { const d = window.P42Trades.debug(); return d && d.ready; }, null, {timeout: 30000});
  // minute candles first: the marks stay at the centre of their candle
  await p.click('#tr-detail button[data-tf="1m"]');
  await p.waitForFunction(() => { const d = window.P42Trades.debug(); return d && d.tf === '1m' && d.ready; }, null, {timeout: 20000});
  await p.waitForTimeout(500);
  const m1 = await p.evaluate(({marks}) => marks.map(m => { const x = window.P42Trades.ovX(m.ms), c = window.P42Trades.ovCoord(Math.floor((m.ms / 1000 + 14400) / 60) * 60, m.px); return {x, cx: c ? c.x : null}; }), {marks});
  ok(m1.every(r => r.x != null && r.cx != null && Math.abs(r.x - r.cx) <= 1), `1m: all ${m1.length} marks at the centre of their candle`);
  // the tick view
  await p.click('#tr-detail [data-tf-group="tick"]'); await p.click('#tr-detail [data-tf="tk"]');
  await p.waitForFunction(() => { const d = window.P42Trades.debug(); return d && d.tf === 'tk' && d.ready && d.book.tick; }, null, {timeout: 60000});
  await p.waitForTimeout(800);
  const box = await p.locator('#tr-detail [data-chart="trade"]').boundingBox();
  const t0 = Math.min(...entries.map(m => m.ms));
  const here = () => p.evaluate(ms => { const d = window.P42Trades.debug(), v = d.visible; return {from: v.from, to: v.to, x: window.P42Trades.ovX(ms)}; }, t0);
  for (let q = 0; q < 60; q++) {
    const s = await here(); if (s.to - s.from < 2.2) break;
    await p.mouse.move(box.x + (s.x == null || s.x < 0 || s.x > box.width ? box.width / 2 : s.x), box.y + box.height / 2); await p.mouse.wheel(0, -300); await p.waitForTimeout(60);
  }
  await p.waitForTimeout(600);
  const z = await p.evaluate(ms => { const d = window.P42Trades.debug(), sec = Math.floor((ms / 1000 + 14400)), a = window.P42Trades.ovCoord(sec, d.lines[1].price), c = window.P42Trades.ovCoord(sec + 1, d.lines[1].price); return {k: c.x - a.x, vis: d.visible}; }, t0);
  console.log(`tick view: second = ${z.k.toFixed(0)} px, visible ${(z.vis.to - z.vis.from).toFixed(2)} s`);
  ok(z.k >= 300, `zoomed to ticks: one second is ${z.k.toFixed(0)} px wide`);
  const res = await p.evaluate(({marks}) => marks.map(m => {
    const sec = Math.floor(m.ms / 1000) + 14400, fr = (m.ms % 1000 + 1000) % 1000 / 1000, a = window.P42Trades.ovCoord(sec, m.px), c = window.P42Trades.ovCoord(sec + 1, m.px), x = window.P42Trades.ovX(m.ms);
    return {fill: m.fill, role: m.role, ms: m.ms, x, want: a.x + (fr - 0.5) * (c.x - a.x), centre: a.x, y: a.y};
  }), {marks});
  for (const r of res) ok(r.x != null && Math.abs(r.x - r.want) <= 1.5, `tick view: ${r.role} of fill ${r.fill} at ms ${r.ms % 60000} → x ${r.x && r.x.toFixed(1)} (tape x ${r.want.toFixed(1)}, centre of its second ${r.centre.toFixed(1)})`);
  const far = res.filter(r => Math.abs(r.x - r.centre) > 5);
  ok(far.length > 0, `at this zoom the marks are away from the centre of their second (${far.length} of ${res.length} by > 5 px): the old snapping would have moved them`);
  for (const r of res.filter(r => r.role === 'e1' || r.role === 'e2')) {
    const n = await p.evaluate(({x, y}) => window.P42Trades.pix(x - 9, y - 9, 19, 19, [0x22, 0xd3, 0xee], 40), r);
    ok(n >= 20, `entry circle (#22d3ee) of fill ${r.fill} stands at its ms: ${n} points`);
  }
  const mk = await p.evaluate(() => window.P42Trades.debug().markers);
  const arrow = mk.find(m => m.shape === (lg ? 'arrowUp' : 'arrowDown'));
  ok(!!arrow && Math.abs(arrow.time - (t0 / 1000 + 14400)) < 0.002, `entry arrow at the ms of the first fill (${arrow && arrow.time})`);
  ok(errs.length === 0, `0 console errors / failed requests (${errs.length}) ${errs.slice(0, 3).join(' ; ')}`);
  await p.mouse.move(2, 2); await p.waitForTimeout(400);      // the pointer off the chart: no crosshair tip in the picture
  await p.locator('#tr-detail [data-chart="trade"]').screenshot({path: out});
  await b.close();
  console.log(`${checks - fails.length}/${checks} ok`);
  process.exit(fails.length ? 1 : 0);
})().catch(e => { console.error('FAIL Error: ' + e.stack); process.exit(1); });
