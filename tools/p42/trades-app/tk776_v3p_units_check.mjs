// TK-776 V3-P (arch-776v3 §7 V3-P, §4.4): у каждого гнезда выхода — свой источник. «По умолчанию» → + NATR (окно 15) и ATR Wilder 30 из палитры →
// провод NATR 30 → «Лестница · единица» снят, протяжка NATR 15 → «Лестница»; NATR 30 → «Трейл» снят, протяжка ATR Wilder 30 → «Трейл» → красных нет, ▶ открыт,
// подписи по своему источнику: «Лестница» — «… × NATR 15», «Трейл» — «× ATR Wilder 30», «Живость» — «NATR 30 ≥»; граф v2 → units.graph.json
// (строку ключей даёт движок: `alpha breakout graph lower --print-keys units.graph.json` — отдельным шагом на srv, бинарь V3).
// София (node18, playwright-core), своя песочница (статический сервер этого скрипта: dist/ctor.js, ctor.css; поддельные /api/ctor/live, data/*), :8090 не трогается.
//   PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk776_v3p_units_check.mjs <dist> <live-graph.json> <выход> [<ширина>]
import {createRequire} from 'module';
import http from 'http';
import fs from 'fs';
import path from 'path';
const require = createRequire(import.meta.url);
const {chromium} = require(process.env.PW || 'playwright-core');
const [dist, liveG, out, wArg] = process.argv.slice(2);
const W = +(wArg || 1920);
fs.mkdirSync(out, {recursive: true});
let bad = 0;
const ok = (n, c, info) => { console.log((c ? 'PASS ' : 'FAIL ') + n + (info !== undefined ? ' — ' + JSON.stringify(info).slice(0, 1500) : '')); if (!c) bad++; };
const LIVE = {tag: 'fx300rk', engine: true, busy: [], meta: {lo: '2026-09-25', hi: '2026-11-24'}, summary: {n: 18, sum: 17.09, kinds: {stop: 5}}, graph: JSON.parse(fs.readFileSync(liveG, 'utf8'))};
const HTML = `<!doctype html><html><head><meta charset="utf-8"><link rel="stylesheet" href="ctor.css"><style>
:root{--fg:#e5e7eb;--bg:#0b0d10;--card:#13161b;--muted:#1d2128;--mfg:#9aa3ad;--border:#2a2f37;--accent:#60a5fa;--hi:#1e2a3b;--hover:#1a1e24;--z400:#7b8490;--grid:#1b1f25;--tabsel:#2a2f37;--sh2:rgba(0,0,0,.5)}
body{margin:0;background:var(--bg);font-family:system-ui,sans-serif}#ctor-root{padding:0 16px}</style></head><body><div style="height:54px;border-bottom:1px solid var(--border)"></div><div id="ctor-root"></div><script src="ctor.js"></script><script>P42Ctor.mount(document.getElementById('ctor-root'))</script></body></html>`;
const srv = http.createServer((q, r) => {
  const u = q.url.split('?')[0].split('#')[0];
  const js = o => { r.writeHead(200, {'Content-Type': 'application/json'}); r.end(JSON.stringify(o)); };
  if (u === '/' || u === '/index.html') { r.writeHead(200, {'Content-Type': 'text/html; charset=utf-8'}); return r.end(HTML); }
  if (u === '/favicon.ico') { r.writeHead(204); return r.end(); }
  if (u === '/api/ctor/live') return js(LIVE);
  if (u === '/data/config/run.json') return js({rows: []});
  if (u === '/data/trades/index.json') return js({margin: 250});
  if (u.startsWith('/data/')) return js(null);
  const f = path.join(dist, path.basename(u));
  if (!fs.existsSync(f)) { r.writeHead(404); return r.end(); }
  r.writeHead(200, {'Content-Type': f.endsWith('.js') ? 'text/javascript' : 'text/css'}); r.end(fs.readFileSync(f));
});
await new Promise(res => srv.listen(0, '127.0.0.1', res));
const b = await chromium.launch(process.env.CHROME ? {executablePath: process.env.CHROME, args: ['--no-sandbox']} : {});
const pg = await (await b.newContext({viewport: {width: W, height: +(process.env.VH || 2600)}})).newPage();
const errs = [];
pg.on('pageerror', e => errs.push(String(e)));
pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
await pg.goto(`http://127.0.0.1:${srv.address().port}/`, {waitUntil: 'networkidle'});
await pg.waitForSelector('#ctor-root .runb', {timeout: 15000}).catch(() => { console.log('FAIL страница не поднялась', errs.slice(0, 5)); process.exit(1); });
const R = '#ctor-root ';
const shot = async n => pg.screenshot({path: `${out}/v3p-${W}-${n}.png`, fullPage: true}).catch(e => console.log('shot ' + n + ': ' + e.message.split('\n')[0]));
const G = () => pg.evaluate(() => window.P42CtorGraph());
const nRed = () => pg.locator(R + '.sk.red').count();
const runOff = () => pg.locator(R + '.runb').isDisabled();
const idOf = (gr, kind) => gr.blocks.find(x => x.kind === kind)?.id;
const kvs = async kind => (await pg.locator(R + `[data-b="${idOf(await G(), kind)}"] .kvs`).textContent()) || '';
const dragW = async (from, to) => {
  const a = await pg.locator(R + `[data-out="${from}"]`).boundingBox({timeout: 3000}).catch(() => null), c = await pg.locator(R + `[data-in="${to}"]`).boundingBox({timeout: 3000}).catch(() => null);
  if (!a || !c) return false;
  await pg.mouse.move(a.x + a.width / 2, a.y + a.height / 2); await pg.mouse.down();
  await pg.mouse.move((a.x + c.x) / 2, (a.y + c.y) / 2, {steps: 4});
  await pg.mouse.move(c.x + c.width / 2, c.y + c.height / 2, {steps: 4});
  await pg.mouse.up();
  return true;
};
const unwire = async w => {
  await pg.locator(`${R}path.hit[data-wire="${w[0]}>${w[1]}"]`).dispatchEvent('click');
  if (!(await pg.locator(`${R}[data-selw="${w[0]}>${w[1]}"]`).count())) return false;
  await pg.keyboard.press('Delete');
  return true;
};
const palAdd = async (q, kind) => {
  await pg.click(R + '[data-act="palette"]');
  await pg.fill(R + '[data-pal-q]', q);
  await pg.click(R + `[data-pal-add="${kind}"]`);
};

// 0 «по умолчанию»: одна NATR 30 на «Живости», «Лестнице», «Трейле»
if (!(await pg.locator(R + '[data-act="restore-default"]').isDisabled())) await pg.click(R + '[data-act="restore-default"]');
let g = await G();
const natr = idOf(g, 'vol.natr'), lad = idOf(g, 'take.ladder'), trl = idOf(g, 'mng.trail');
ok('0 по умолчанию: NATR 30 → Живость, Лестница, Трейл', ['live.mera', `${lad}.unit`, `${trl}.unit`].every(s => g.wires.some(w => w[0] === `${natr}.vol` && w[1] === s)));

// 1 второй NATR (окно 15 — кнопкой инспектора) и ATR Wilder 30 из палитры
await palAdd('natr', 'vol.natr');
g = await G();
const n15 = g.blocks.filter(x => x.kind === 'vol.natr').map(x => x.id).find(x => x !== natr);
ok('1 второй блок NATR на холсте (вид multi)', !!n15, g.blocks.map(x => x.id));
await pg.locator(R + `[data-b="${n15}"] .hd .t`).click();
await pg.locator(R + `[data-insp="${n15}"] [data-f="p"] button`, {hasText: /^15$/}).click();
if (await pg.locator(R + '.insp.open .itabs .x').isVisible()) await pg.click(R + '.insp.open .itabs .x');
g = await G();
ok('1 окно второго NATR = 15', String(g.blocks.find(x => x.id === n15)?.p?.p) === '15', g.blocks.find(x => x.id === n15));
await palAdd('atr', 'vol.atrw');
g = await G();
const atr = idOf(g, 'vol.atrw');
ok('1 ATR Wilder на холсте, «подключить вместо» нет (ничего не удалено)', !!atr && (await pg.locator(R + '[data-rewire]').count()) === 0);

// 2 Лестница ← NATR 15, Трейл ← ATR Wilder 30 (снять провод клик + Del, протяжка)
ok('2 снят NATR 30 → Лестница', await unwire([`${natr}.vol`, `${lad}.unit`]));
ok('2 без единицы: «Лестница · единица» красная, ▶ закрыт', (await nRed()) > 0 && (await runOff()));
ok('2 протяжка NATR 15 → Лестница', await dragW(`${n15}.vol`, `${lad}.unit`));
ok('2 снят NATR 30 → Трейл', await unwire([`${natr}.vol`, `${trl}.unit`]));
ok('2 протяжка ATR Wilder 30 → Трейл', await dragW(`${atr}.vol`, `${trl}.unit`));
g = await G();
const has = (f, t) => g.wires.some(w => w[0] === f && w[1] === t);
ok('2 провода: Живость ← NATR 30, Лестница ← NATR 15, Трейл ← ATR Wilder 30', has(`${natr}.vol`, 'live.mera') && has(`${n15}.vol`, `${lad}.unit`) && has(`${atr}.vol`, `${trl}.unit`)
  && !has(`${natr}.vol`, `${lad}.unit`) && !has(`${natr}.vol`, `${trl}.unit`), g.wires.filter(w => /\.vol$/.test(w[0])));

// 3 каждое гнездо — своя единица: красных нет, ▶ открыт, подписи по источнику
ok('3 красных нет, ▶ открыт (разные единицы у выходов допустимы)', (await nRed()) === 0 && !(await runOff()), await pg.locator(R + '.chip.err').getAttribute('title').catch(() => null));
const tl = await kvs('take.ladder'), tt = await kvs('mng.trail'), tv = await kvs('sens.live');
ok('3 «Лестница» подписана NATR 15', /× NATR 15/.test(tl) && !/NATR 30|ATR Wilder/.test(tl), tl);
ok('3 «Трейл» подписан ATR Wilder 30', /× ATR Wilder 30/.test(tt) && !/NATR/.test(tt), tt);
ok('3 «Живость» подписана NATR 30', /NATR 30 ≥/.test(tv), tv);
fs.writeFileSync(`${out}/units.graph.json`, JSON.stringify(g, null, 1));
await shot('3-units');

// 4 ↶ возвращает провод, ↷ — снова раздельно
await pg.keyboard.press('Control+z');
g = await G();
ok('4 ↶: Трейл без ATR (последняя протяжка снята)', !g.wires.some(w => w[0] === `${atr}.vol` && w[1] === `${trl}.unit`));
await pg.keyboard.press('Control+y').catch(() => {});
g = await G();
if (!g.wires.some(w => w[0] === `${atr}.vol` && w[1] === `${trl}.unit`)) { await pg.keyboard.press('Control+Shift+z'); g = await G(); }
ok('4 ↷: Трейл ← ATR Wilder 30', g.wires.some(w => w[0] === `${atr}.vol` && w[1] === `${trl}.unit`));
ok('нет ошибок консоли', !errs.length, errs.slice(0, 5));
await b.close(); srv.close();
console.log(bad ? `FAIL ${bad}` : 'ALL PASS');
process.exit(bad ? 1 : 0);
