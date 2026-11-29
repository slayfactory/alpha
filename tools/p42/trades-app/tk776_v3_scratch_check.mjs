// TK-776 V2-P, гейт G-B (arch-776v3 §6): «с нуля» — пустой холст → блоки из палитры и провода (протяжкой) в порядке Минутки, Лента, Уровни, NATR, Оборот, сенсоры, И, Вход, Позиция,
// Стоп от входа, Лестница, Безубыток, Трейл, Возврат, Портфель, Исполнение; значения как у fx300rk (инспектор) → выгрузка графа v2 (scratch.graph.json) = «по умолчанию» (default.graph.json)
// по видам, значениям и проводам; ключи сверяет движок: `alpha breakout graph lower --print-keys` обоих файлов (srv, бинарь V2-E) — отдельным шагом.
// Плюс: провод снять (клик + Del) и ↶ возвращает его; удалить NATR → красные гнёзда, ▶ закрыт; + ATR Wilder → «подключить вместо NATR» → красных нет (atr.graph.json).
// София (node18, playwright-core), не ПК владельца и не :8090: своя песочница — статический сервер этого скрипта (dist/ctor.js, ctor.css) и поддельные /api/ctor/live, data/*.
//   PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk776_v3_scratch_check.mjs <dist> <live-graph-v1.json> <выход> [<ширина>]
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
const ok = (n, c, info) => { console.log((c ? 'PASS ' : 'FAIL ') + n + (info !== undefined ? ' — ' + JSON.stringify(info).slice(0, 2500) : '')); if (!c) bad++; };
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
  if (u.startsWith('/data/')) return js(null);      // «Эквити» основного нет — страница без линии
  const f = path.join(dist, path.basename(u));
  if (!fs.existsSync(f)) { r.writeHead(404); return r.end(); }
  r.writeHead(200, {'Content-Type': f.endsWith('.js') ? 'text/javascript' : 'text/css'}); r.end(fs.readFileSync(f));
});
await new Promise(res => srv.listen(0, '127.0.0.1', res));
const URL0 = `http://127.0.0.1:${srv.address().port}/`;
const b = await chromium.launch(process.env.CHROME ? {executablePath: process.env.CHROME, args: ['--no-sandbox']} : {});
const pg = await (await b.newContext({viewport: {width: W, height: +(process.env.VH || 2600)}})).newPage();
const errs = [];
pg.on('pageerror', e => errs.push(String(e)));
pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
await pg.goto(URL0, {waitUntil: 'networkidle'});
await pg.waitForSelector('#ctor-root .runb', {timeout: 15000}).catch(async e => { console.log('FAIL страница не поднялась —', errs.slice(0, 5), (await pg.locator('#ctor-root').textContent()).slice(0, 300)); process.exit(1); });
const R = '#ctor-root ';
const shot = async n => pg.screenshot({path: `${out}/v2p-${W}-${n}.png`, fullPage: true}).catch(e => console.log('shot ' + n + ': ' + e.message.split('\n')[0]));
const G = () => pg.evaluate(() => window.P42CtorGraph());
const nRed = () => pg.locator(R + '.sk.red').count();
const runOff = () => pg.locator(R + '.runb').isDisabled();

// 0 основной (v1 fx300rk → v2) = «по умолчанию» (файл движка default.graph.json): виды, значения, провода; затем «по умолчанию» на холсте
const sig = gr => { const k = id => gr.blocks.find(x => x.id === id)?.kind; return {b: gr.blocks.map(x => x.kind + JSON.stringify(Object.entries(x.p).sort())).sort(), w: gr.wires.map(w => w.map(e => k(e.slice(0, e.lastIndexOf('.'))) + e.slice(e.lastIndexOf('.'))).join('>')).sort()}; };
const lv = sig(await G());
if (!(await pg.locator(R + '[data-act="restore-default"]').isDisabled())) await pg.click(R + '[data-act="restore-default"]');
const def = await G(), dv = sig(def);
const dd = {b: [lv.b.filter(x => !dv.b.includes(x)), dv.b.filter(x => !lv.b.includes(x))], w: [lv.w.filter(x => !dv.w.includes(x)), dv.w.filter(x => !lv.w.includes(x))]};
ok('0 основной (v1 → v2) = «по умолчанию» движка', !dd.b[0].length && !dd.b[1].length && !dd.w[0].length && !dd.w[1].length, dd);
fs.writeFileSync(`${out}/default.graph.json`, JSON.stringify(def, null, 1));
ok('0 по умолчанию: чип «по умолчанию»', (await pg.locator(R + '[data-preset="default"]').count()) === 1);
ok('0 по умолчанию: красных гнёзд нет, ▶ открыт', (await nRed()) === 0 && !(await runOff()), await pg.locator(R + '.chip.err').getAttribute('title').catch(() => null));
const liveTxt = async () => (await pg.locator(R + '[data-kind="sens.live"] .kvs').textContent()) || '';
ok('0 «Живость» подписана источником: «NATR 30 ≥»', /NATR 30 ≥/.test(await liveTxt()), await liveTxt());
await shot('0-default');

// 1 пустой холст: Минутки, Лента, Исполнение; список «собрать», ▶ закрыт
await pg.click(R + '[data-act="empty"]');
let g = await G();
ok('1 пустой холст: src.bars, src.tape, exec', JSON.stringify(g.blocks.map(x => x.kind).sort()) === JSON.stringify(['exec', 'src.bars', 'src.tape']), g.blocks.map(x => x.kind));
ok('1 пустой холст: «собрать» Уровни → Зона входа → И → Вход → Позиция → Стоп от входа → ✓ Исполнение (need каталога)', (await pg.locator(R + '.need [data-step]').allTextContents()).join(' → ') === 'Уровни → Зона входа → И → Вход → Позиция → Стоп от входа → ✓ Исполнение', await pg.locator(R + '.need [data-step]').allTextContents());
ok('1 пустой холст: ▶ закрыт', await runOff());
ok('1 «по умолчанию» не тронут: ⟲ открыт', !(await pg.locator(R + '[data-act="restore-default"]').isDisabled()));
await shot('1-empty');

// 2 блоки из палитры (поиск по имени) в порядке §6 G-B
const RANK = ['src.', 'lvl.', 'vol.', 'src.turnover', 'sens.', 'sens.and', 'ent.tape', 'ent.', 'pos.hub', 'stop.entry', 'stop.', 'take.', 'mng.breakeven', 'mng.', 'exit.', 'port.', 'exec'];
const rank = k => RANK.reduce((a, p, i) => (k === p || (p.endsWith('.') && k.startsWith(p)) ? i : a), 99);
const kinds = [...new Set(def.blocks.map(x => x.kind))].sort((a, c) => rank(a) - rank(c));
const titles = await pg.evaluate(() => null);
void titles;
for (const k of kinds) {
  g = await G();
  if (g.blocks.some(x => x.kind === k)) continue;
  await pg.click(R + '[data-act="palette"]');
  const t = (await pg.locator(R + `[data-pal-add="${k}"] .pn`).textContent()) || k;
  await pg.fill(R + '[data-pal-q]', t.slice(0, 12));
  await pg.click(R + `[data-pal-add="${k}"]`);
}
g = await G();
ok('2 все виды «по умолчанию» на холсте', kinds.every(k => g.blocks.some(x => x.kind === k)), kinds.filter(k => !g.blocks.some(x => x.kind === k)));

// 3 провода: id по виду; лишние — клик по проводу + Del; недостающие — протяжкой от выхода к гнезду; vol-провода снимаются и тянутся заново (протяжка), ↶ проверяется
const idOf = (gr, kind) => gr.blocks.find(x => x.kind === kind)?.id;
const kOf = (gr, id) => gr.blocks.find(x => x.id === id)?.kind;
const mapW = (gr, w) => w.map(e => { const i = e.lastIndexOf('.'); return kOf(gr, e.slice(0, i)) + e.slice(i); }).join('>');
const want = new Set(def.wires.map(w => mapW(def, w)));
const ref = (gr, kw) => { const [a, c] = kw.split('>'); const i = a.lastIndexOf('.'), j = c.lastIndexOf('.'); return [idOf(gr, a.slice(0, i)) + a.slice(i), idOf(gr, c.slice(0, j)) + c.slice(j)]; };
const dragW = async (from, to) => {
  const a = await pg.locator(R + `[data-out="${from}"]`).boundingBox({timeout: 3000}).catch(() => null), c = await pg.locator(R + `[data-in="${to}"]`).boundingBox({timeout: 3000}).catch(() => null);
  if (!a || !c) console.log("no dot", from, to, !!a, !!c);
  if (!a || !c) return false;
  await pg.mouse.move(a.x + a.width / 2, a.y + a.height / 2); await pg.mouse.down();
  await pg.mouse.move((a.x + c.x) / 2, (a.y + c.y) / 2, {steps: 4});
  await pg.mouse.move(c.x + c.width / 2, c.y + c.height / 2, {steps: 4});
  return true;
};
// снять провод: клик по нему (событие на самой линии — соседние не перехватывают) → чип выбранного провода → Del
const unwire = async w => {
  await pg.locator(`${R}path.hit[data-wire="${w[0]}>${w[1]}"]`).dispatchEvent('click');
  const ch = pg.locator(`${R}[data-selw="${w[0]}>${w[1]}"]`);
  if (!(await ch.count())) { ok('3 провод выбран кликом ' + w.join('>'), false); return; }
  await pg.keyboard.press('Delete');
};
g = await G();
for (const w of g.wires) if (!want.has(mapW(g, w))) await unwire(w);
g = await G();
const volW = g.wires.filter(w => mapW(g, w).startsWith('vol.natr.vol>'));
let nUndo = -1;
if (volW.length) {
  const n0 = (await G()).wires.length;
  await unwire(volW[0]);
  const n1 = (await G()).wires.length;
  await pg.keyboard.press('Control+z');
  nUndo = (await G()).wires.length;
  ok('3 провод снят (клик + Del) и ↶ вернул', n1 === n0 - 1 && nUndo === n0, {n0, n1, nUndo});
}
for (const w of volW) await unwire(w);
let shotDrag = false;
g = await G();
for (const kw of want) {
  g = await G();
  if (g.wires.some(w => mapW(g, w) === kw)) continue;
  const [from, to] = ref(g, kw);
  if (!(await dragW(from, to))) { ok('3 протяжка ' + kw, false); continue; }
  if (!shotDrag) {
    const can = await pg.locator(R + '.sk.can').count(), no = await pg.locator(R + '.sk.no').count();
    ok('3 протяжка vol: подходящие гнёзда подсвечены, прочие притушены', can > 0 && no > 0 && (await pg.locator(R + '.sk.can[data-ty="vol"]').count()) === can, {can, no});
    await shot('3-drag'); shotDrag = true;
  }
  await pg.mouse.up();
}
// тип не тот: протяжка выхода vol в гнездо позиции — провода нет
g = await G();
const nw = g.wires.length, natr = idOf(g, 'vol.natr'), stp = idOf(g, 'stop.entry');
if (natr && stp && await dragW(`${natr}.vol`, `${stp}.pos`)) { await pg.mouse.up(); ok('3 тип не тот (vol → позиция): провода нет', (await G()).wires.length === nw); }
g = await G();
const have = new Set(g.wires.map(w => mapW(g, w)));
ok('3 провода = «по умолчанию»', [...want].every(x => have.has(x)) && [...have].every(x => want.has(x)), {missing: [...want].filter(x => !have.has(x)), extra: [...have].filter(x => !want.has(x))});

// 4 значения как у «по умолчанию» — полями инспектора
const pvOf = (gr, kind) => gr.blocks.find(x => x.kind === kind)?.p || {};
for (const k of kinds) {
  const dp = pvOf(def, k);
  g = await G();
  const cur = pvOf(g, k), id = idOf(g, k), todo = Object.keys(dp).filter(x => String(cur[x]) !== String(dp[x]));
  if (!todo.length) continue;
  if (await pg.locator(R + '.insp.open .itabs .x').isVisible()) await pg.click(R + '.insp.open .itabs .x');      // узкий экран: инспектор — выдвижная панель поверх холста, закрыть перед следующим блоком
  await pg.locator(R + `[data-b="${id}"] .hd .t`).click();
  for (const key of todo) {
    const f = pg.locator(R + `[data-insp="${id}"] input[data-f="${key}"]`);
    if (!(await f.count())) { ok(`4 поле ${k}.${key}`, false); continue; }
    await f.fill(String(dp[key]).replace('.', ',')); await f.press('Enter');
  }
}
g = await G();
const valDiff = kinds.flatMap(k => Object.keys(pvOf(def, k)).filter(x => String(pvOf(g, k)[x]) !== String(pvOf(def, k)[x])).map(x => `${k}.${x}=${pvOf(g, k)[x]}≠${pvOf(def, k)[x]}`));
ok('4 значения = «по умолчанию»', !valDiff.length, valDiff);
ok('4 «собрать» скрыт, красных нет, ▶ открыт', (await pg.locator(R + '.need').count()) === 0 && (await nRed()) === 0 && !(await runOff()), await pg.locator(R + '.chip.err').getAttribute('title').catch(() => null));
ok('4 чип «по умолчанию» (граф совпал)', (await pg.locator(R + '[data-preset="default"]').count()) === 1);
fs.writeFileSync(`${out}/scratch.graph.json`, JSON.stringify(g, null, 1));
await shot('4-scratch');

// 5 удалить NATR → красные; + ATR Wilder → «подключить вместо NATR» → красных нет; ▶ открыт
await pg.click(R + '[data-act="restore-default"]').catch(() => {});
g = await G();
await pg.click(R + `[data-del="${idOf(g, 'vol.natr')}"]`);
const red5 = await nRed();
ok('5 без NATR: красные гнёзда, ▶ закрыт', red5 > 0 && (await runOff()), {red5});
await shot('5-natr-deleted');
await pg.click(R + '[data-act="palette"]');
await pg.fill(R + '[data-pal-q]', 'atr');
await pg.click(R + '[data-pal-add="vol.atrw"]');
const rw = pg.locator(R + '[data-rewire]');
ok('5 у ATR Wilder — «подключить вместо NATR»', (await rw.count()) === 1 && /NATR/.test((await rw.textContent()) || ''), await rw.allTextContents());
await rw.click();
g = await G();
ok('5 после «подключить вместо»: красных нет, ▶ открыт, подписи — ATR', (await nRed()) === 0 && !(await runOff()) && /ATR/.test((await pg.locator(R + `[data-b="${idOf(g, 'take.ladder')}"] .kvs`).textContent()) || ''));
ok('5 «Живость» подписана новым источником: «ATR Wilder 30 ≥»', /ATR Wilder 30 ≥/.test(await liveTxt()), await liveTxt());
fs.writeFileSync(`${out}/atr.graph.json`, JSON.stringify(g, null, 1));
await shot('5-atr');
ok('нет ошибок консоли', !errs.length, errs.slice(0, 5));
await b.close(); srv.close();
console.log(bad ? `FAIL ${bad}` : 'ALL PASS');
process.exit(bad ? 1 : 0);
