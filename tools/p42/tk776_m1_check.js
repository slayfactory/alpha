// П-42 TK-776 M1: клик-тест экрана «Конструктора» v2 (design-776v2 §11, пункты 1–4, 9, 10). VPS София (node18, playwright-core), НЕ на ПК владельца.
// Запуск: PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk776_m1_check.js <url :8090> <каталог выхода> <ширина> [<каталог сборки с ctor.js, ctor.css>]
// Каталог сборки задан — trades-app/ctor.js и ctor.css подменяются им (проверка сборки ветки без выкладки на :8090); данные и ручки — живые, только чтение («Прогнать» не нажимается).
// 1: нет перелива вправо, бренд x = холст x, ▶ и полоса итогов видны после прокрутки вниз · 2: значения в блоках = data/config/run.json (bps → %), «bps» на экране нет ·
// 3: клик по значению → поле → ввод → Enter: кольцо, зачёркнутое старое, «изменено: 1», полоса «—», «не прогнан»; Ctrl+Z возвращает · 4: выключить сенсор → свёрнут, провода к нему исчезли,
// «И N из M» −1; включить выключенный без значений → «не заполнен», ▶ закрыт · 9: провод не проходит через блок (точки путей против прямоугольников блоков), вертикально и горизонтально ·
// 10: нет ошибок консоли; светлая и тёмная тема.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const path = require('path');
const [url, out, widthArg, dist] = process.argv.slice(2);
const W = +(widthArg || 1280), H = 1000;
fs.mkdirSync(out, {recursive: true});
const res = [];
const ok = (name, cond, info) => { res.push({name, ok: !!cond, info}); console.log((cond ? 'PASS ' : 'FAIL ') + name + (info != null ? ' — ' + JSON.stringify(info).slice(0, 300) : '')); };
const fmt = v => String(v).replace('.', ',');
(async () => {
  const b = await chromium.launch(process.env.CHROME ? {executablePath: process.env.CHROME, args: ['--no-sandbox']} : {});
  const ctx = await b.newContext({viewport: {width: W, height: H}});
  if (dist) for (const f of ['ctor.js', 'ctor.css']) await ctx.route('**/trades-app/' + f, r => r.fulfill({body: fs.readFileSync(path.join(dist, f)), contentType: f.endsWith('.js') ? 'application/javascript' : 'text/css'}));
  await ctx.route('**/api/ctor/run', r => r.fulfill({status: 403, body: '{}'}));      // запуск не нужен и запрещён тестом
  const pg = await ctx.newPage();
  const errs = [];
  pg.on('pageerror', e => errs.push(String(e)));
  pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
  const base = url.split('#')[0];
  const doc = await (await ctx.request.get(base + 'data/config/run.json')).json();
  const cfg = {}, unit = {};
  for (const r of doc.rows) if ((r.kind === 'param' || r.kind === 'avail') && !(r.key in cfg)) { cfg[r.key] = r.val; unit[r.key] = r.unit; }
  await pg.goto(base + '#ctor', {waitUntil: 'networkidle'});
  await pg.evaluate(() => { document.documentElement.classList.add('dark'); localStorage.removeItem('p42ctor.layout'); });
  await pg.reload({waitUntil: 'networkidle'});
  await pg.waitForSelector('#ctor-root .blk', {timeout: 20000});
  await pg.waitForTimeout(400);
  const shot = n => pg.screenshot({path: `${out}/m1-${W}-${n}.png`});
  await shot('dark-v');

  // 1
  const geo = await pg.evaluate(() => ({sw: document.documentElement.scrollWidth, cw: document.documentElement.clientWidth, brand: document.querySelector('.brand').getBoundingClientRect().left, cv: document.querySelector('#ctor-root .canvas').getBoundingClientRect().left}));
  ok('1 нет перелива вправо', geo.sw === geo.cw, geo);
  ok('1 бренд x = холст x', Math.abs(geo.brand - geo.cv) <= 1, geo);
  // ▶ и полоса после прокрутки: окно ниже (720), чтобы страница прокручивалась на любой ширине
  await pg.setViewportSize({width: W, height: 720});
  await pg.waitForTimeout(200);
  await pg.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
  await pg.waitForTimeout(200);
  const vis = await pg.evaluate(() => { const r = s => document.querySelector(s).getBoundingClientRect(); const a = r('#ctor-root .runb'), s = r('#ctor-root .strip'); return {run: [a.top, a.bottom], strip: [s.top, s.bottom], y: scrollY, ih: innerHeight}; });
  ok('1 ▶ и полоса видны после прокрутки вниз', vis.y > 0 && vis.run[0] >= 0 && vis.run[1] <= vis.ih && vis.strip[0] >= 0 && vis.strip[1] <= vis.ih, vis);
  await pg.evaluate(() => window.scrollTo(0, 0));
  await pg.setViewportSize({width: W, height: H});
  await pg.waitForTimeout(200);
  ok('1 правая панель: ≥ 1440 рядом, ниже — выезжает', await pg.evaluate(w => { const r = document.querySelector('#ctor-root .insp').getBoundingClientRect(); return w >= 1440 ? r.right <= w && r.width >= 370 : r.left >= w - 1; }, W));

  // 2
  const kv = await pg.$$eval('#ctor-root .blk .kv[data-k]', xs => xs.map(x => ({k: x.dataset.k, v: x.querySelector('.val')?.dataset.v, u: x.querySelector('u')?.textContent.trim() || ''})));
  const bad = kv.filter(x => x.k in cfg && cfg[x.k] !== '—' && (unit[x.k] === 'bps' ? fmt(+cfg[x.k] / 100) : fmt(cfg[x.k])) !== x.v);
  ok('2 значения в блоках = run.json', kv.length >= 30 && !bad.length, {n: kv.length, bad});
  ok('2 проскальзывание в %', kv.some(x => x.k === 'slip' && x.u === '%'), kv.find(x => x.k === 'slip'));
  ok('2 «bps» на экране нет', !/bps|\bbp\b/.test(await pg.locator('#ctor-root').innerText()));
  ok('2 кодов ключей в блоках нет', !(await pg.$$eval('#ctor-root .blk', xs => xs.some(x => /\b(natr_min|n_tp|t_low|rf|rs)\b/.test(x.innerText)))));
  const st0 = await pg.$eval('#ctor-root [data-cell="sum"] .v', e => e.textContent);
  ok('полоса: Σ основного', /\d/.test(st0), st0);

  // 3
  const rf = pg.locator('#ctor-root .blk[data-b="exit"] .kv[data-k="rf"] .val');
  const rf0 = await rf.textContent();
  await rf.click();
  const inp = pg.locator('#ctor-root .blk[data-b="exit"] input.vin');
  ok('3 клик по значению → поле на месте', await inp.count() === 1);
  await inp.fill('0,3');
  await inp.press('Enter');
  await pg.waitForTimeout(150);
  const s3 = await pg.evaluate(() => { const q = s => document.querySelector(s); return {chg: q('#ctor-root .blk[data-b="exit"]').classList.contains('chg'), old: q('#ctor-root .blk[data-b="exit"] .kv[data-k="rf"] s')?.textContent, now: q('#ctor-root .blk[data-b="exit"] .kv[data-k="rf"] .val')?.textContent, n: q('#ctor-root [data-changed]')?.dataset.changed, stale: !!q('#ctor-root [data-stale]'), sum: q('#ctor-root [data-cell="sum"] .v').textContent, cnt: q('#ctor-root .blk[data-b="exit"] .cnt')?.className}; });
  ok('3 Enter: кольцо, старое зачёркнуто, «изменено: 1», «—», «не прогнан», счётчик бледный', s3.chg && s3.old === rf0 && s3.now === '0,3' && s3.n === '1' && s3.stale && s3.sum === '—' && /stale/.test(s3.cnt || 'stale'), s3);
  await shot('draft');
  await pg.locator('#ctor-root .blk[data-b="exit"]').click();
  const insp = await pg.evaluate(() => ({id: document.querySelector('#ctor-root [data-insp]')?.dataset.insp, f: document.querySelector('#ctor-root [data-insp] input[data-f="rf"]')?.value, chg: document.querySelectorAll('#ctor-root [data-insp] .lb.c').length}));
  ok('3 инспектор «Блок»: значение и отметка изменения', insp.id === 'exit' && insp.f === '0,3' && insp.chg >= 1, insp);
  await pg.waitForTimeout(300);      // выезд панели справа (< 1440)
  await shot('block');
  await pg.keyboard.press('Escape');
  await pg.locator('#ctor-root .canvas').click({position: {x: 5, y: 5}});
  await pg.keyboard.press('Control+z');
  await pg.waitForTimeout(150);
  const s3b = await pg.evaluate(() => ({n: document.querySelector('#ctor-root [data-changed]')?.dataset.changed || '0', v: document.querySelector('#ctor-root .blk[data-b="exit"] .kv[data-k="rf"] .val')?.textContent}));
  ok('3 Ctrl+Z: значение назад, «изменено» −1', s3b.n === '0' && s3b.v === rf0, s3b);
  // Tab — следующее значение блока
  await pg.locator('#ctor-root .blk[data-b="entry"] .kv[data-k="ew"] .val').click();
  await pg.keyboard.press('Tab');
  ok('3 Tab → следующее значение блока', await pg.locator('#ctor-root .blk[data-b="entry"] .kv[data-k="lat"] input.vin').count() === 1);
  await pg.keyboard.press('Escape');

  // 4
  const gate0 = await pg.$eval('#ctor-root .gate', e => e.dataset.gate);
  const fresh = '#ctor-root .blk[data-b="fresh"]';
  const paths = () => pg.$$eval('#ctor-root svg.wires path', xs => xs.length);
  const p0 = await paths();
  await pg.locator(fresh + ' .tg').click();
  await pg.waitForTimeout(200);
  const s4 = await pg.evaluate(f => { const e = document.querySelector(f); return {on: e.dataset.on, kvs: !!e.querySelector('.kvs'), chg: e.classList.contains('chg'), gate: document.querySelector('#ctor-root .gate').dataset.gate}; }, fresh);
  const p1 = await paths();
  const [n0, m0] = gate0.split('/').map(Number), [n1] = s4.gate.split('/').map(Number);
  ok('4 выключить «Окно от пивота»: свёрнут, кольцо (в основном включён), «И» −1, проводов меньше', s4.on === '0' && !s4.kvs && s4.chg && n1 === n0 - 1 && p1 < p0, {s4, gate0, p0, p1, m0});
  await shot('off');
  await pg.keyboard.press('Control+z');
  await pg.locator('#ctor-root .blk[data-b="squeeze"] .tg').click();
  await pg.waitForTimeout(150);
  const s4b = await pg.evaluate(() => ({bad: document.querySelector('#ctor-root [data-bad]')?.dataset.bad, run: document.querySelector('#ctor-root .runb').disabled}));
  ok('4 включить выключенный без значений → «не заполнен», ▶ закрыт', s4b.bad === '1' && s4b.run, s4b);
  await pg.keyboard.press('Control+z');
  await pg.waitForTimeout(150);
  ok('4 Ctrl+Z → всё как у основного', !(await pg.$('#ctor-root [data-changed]')) && (await pg.$eval('#ctor-root .gate', e => e.dataset.gate)) === gate0);

  // 9
  const cross = () => pg.evaluate(() => {
    const cv = document.querySelector('#ctor-root .canvas'), R = cv.getBoundingClientRect();
    const rs = [...cv.querySelectorAll('.blk')].map(e => { const q = e.getBoundingClientRect(); return {id: e.dataset.b, l: q.left - R.left + 3, r: q.right - R.left - 3, t: q.top - R.top + 3, b: q.bottom - R.top - 3}; });
    const hits = [];
    let n = 0;
    for (const p of cv.querySelectorAll('svg.wires path')) {
      const L = p.getTotalLength();
      for (let s = 0; s <= L; s += 3) { const pt = p.getPointAtLength(s); n++; const h = rs.find(r => pt.x > r.l && pt.x < r.r && pt.y > r.t && pt.y < r.b); if (h) { hits.push({blk: h.id, x: Math.round(pt.x), y: Math.round(pt.y)}); break; } }
    }
    return {paths: cv.querySelectorAll('svg.wires path').length, pts: n, hits};
  });
  const cv9 = await cross();
  ok('9 вертикально: провод не проходит через блок', cv9.paths > 0 && !cv9.hits.length, cv9);
  await pg.locator('#ctor-root [data-layout="h"]').click();
  await pg.waitForTimeout(400);
  const ch9 = await cross();
  ok('9 горизонтально: провод не проходит через блок', ch9.paths > 0 && !ch9.hits.length, ch9);
  const gh = await pg.evaluate(() => ({sw: document.documentElement.scrollWidth, cw: document.documentElement.clientWidth}));
  ok('1 горизонтально: нет перелива вправо', gh.sw === gh.cw, gh);
  await shot('dark-h');
  await pg.reload({waitUntil: 'networkidle'});
  await pg.waitForSelector('#ctor-root .blk');
  ok('раскладка запомнена (горизонтально после перезагрузки)', await pg.$eval('#ctor-root .ctor2', e => e.classList.contains('H')));
  await pg.locator('#ctor-root [data-layout="v"]').click();

  // 10
  await pg.evaluate(() => document.documentElement.classList.remove('dark'));
  await pg.waitForTimeout(300);
  await shot('light-v');
  ok('10 нет ошибок консоли', !errs.length, errs.slice(0, 5));
  fs.writeFileSync(`${out}/m1-${W}.json`, JSON.stringify(res, null, 1));
  console.log(`итого ${res.filter(x => x.ok).length} / ${res.length}`);
  await b.close();
  process.exit(res.every(x => x.ok) ? 0 : 1);
})().catch(e => { console.error(e); process.exit(2); });
