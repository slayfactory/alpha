// П-42 TK-753: клик-тест «Сделок» — таймфреймы 1с / 10с / тики (Binance aggTrades окна сделки), подпись «нет записей», загрузка тиков, 404. VPS София (node18, playwright-core), НЕ на ПК владельца.
// Запуск: PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk753_check.js <url страницы :8090> <каталог выхода> [ширина]
// Проверки на живой странице (приказ владельца: без стенда):
//  A. три сделки набора «30 дней» (DOSUSDT 21.11 07:54 и ещё две): на 1с и 10с свечи == пересчёт из файла data/book (число непустых бакетов, оборот Σ цена × кол-во, цена открытия / закрытия), окно при открытии — запас вокруг вход…выход;
//  B. «тики»: drawn.book.dots == числу сделок файла в видимом окне (± 3 с запаса), buy + sell == dots, buy == числу сделок с s = 0; цвета buy / sell на снимке графика (пиксели); подпись «нет записей: коллектор Binance пишет с 28.11.2026»; линий bid/ask нет (bk = null);
//  C. подсказка 1с: время с секундами; возврат на 1м: подпись и точки исчезли, график минутный;
//  D. загрузка тиков: пока файл идёт — «загрузка тиков…», график на 1м; ответ 404 (подмена маршрута) — «тиков нет», график остаётся на 1м, страница не падает;
//  E. отрисовка bid/ask: ответ файла дополнен ТЕСТОВЫМ bk (ступени по сделкам ±1 шаг — только для проверки рисования, в продукт не идёт): steps > 0, подпись «лучшие цены живого коллектора», подсказка bid × объём / ask × объём совпадает с bookAt;
//  F. шапка: 1280 — одна строка, запас > 0 у всех 37 сделок набора; 390 — не больше двух строк у всех 37; меню 1с / 10с / тики открывается внутри экрана, Esc закрывает меню, а не полный экран, нет перелива страницы вправо, график и подпись видны.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, widthArg] = process.argv.slice(2);
const W = +(widthArg || 1280), H = W <= 640 ? 800 : 900;
fs.mkdirSync(out, {recursive: true});
const base = url.split('#')[0];
const GMT4 = 14400;
const p2 = (n, w = 2) => String(n).padStart(w, '0');
const fmtMin = ms => { const d = new Date(ms + 4 * 3600e3); return `${p2(d.getUTCDate())}.${p2(d.getUTCMonth() + 1)} ${p2(d.getUTCHours())}:${p2(d.getUTCMinutes())}`; };

// независимая расшифровка файла data/book (формат — шапка tk753_book.py)
function decode(j) {
  const n = j.tr.n, t = new Float64Array(n), p = new Float64Array(n), q = new Float64Array(n), s = new Uint8Array(n), g = j.tr.g, qk = Math.pow(10, j.tr.qd);
  let tt = j.lo, pp = j.tr.px0;
  for (let i = 0; i < n; i++) { tt += j.tr.t[i]; pp += j.tr.p[i] * g; t[i] = tt; p[i] = pp / 1e8; q[i] = j.tr.q[i] / qk; s[i] = j.tr.s.charCodeAt(i) - 48; }
  return {n, t, p, q, s};
}
function bars(T, tf) {
  const bk = ms => Math.floor((ms / 1000 + GMT4) / tf) * tf, m = new Map();
  for (let i = 0; i < T.n; i++) { const k = bk(T.t[i]), a = m.get(k), px = T.p[i]; if (!a) m.set(k, {open: px, close: px, q: px * T.q[i]}); else { a.close = px; a.q += px * T.q[i]; } }
  return m;
}
const hexRgb = c => { c = c.trim(); let m = /^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(c); if (m) return [parseInt(m[1], 16), parseInt(m[2], 16), parseInt(m[3], 16)]; m = /rgba?\((\d+)[ ,]+(\d+)[ ,]+(\d+)/.exec(c); return m ? [+m[1], +m[2], +m[3]] : null; };
const mix = (c, bg, a) => c.map((v, i) => Math.round(a * v + (1 - a) * bg[i]));

(async () => {
  const browser = await chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const errs = [];
  const rep = {url: base, width: W, errors: errs, fails: [], checks: 0, clicks: 0, shots: [], notes: []};
  const ok = (c, m) => { rep.checks++; if (!c) rep.fails.push(m); };
  const eq = (a, b, m) => ok(JSON.stringify(a) === JSON.stringify(b), m + ': ' + JSON.stringify(a).slice(0, 200) + ' ≠ ' + JSON.stringify(b).slice(0, 200));
  const ctx = await browser.newContext({viewport: {width: W, height: H}, hasTouch: W <= 640, deviceScaleFactor: 1});
  const page = await ctx.newPage();
  page.on('pageerror', e => errs.push('pageerror: ' + e.message));
  page.on('console', m => { if (m.type() === 'error' && !/404/.test(m.text())) errs.push('console: ' + m.text()); });
  page.on('requestfailed', r => errs.push('requestfailed: ' + r.url()));
  const synth = new Set(), gone = new Set();      // файлы, подменённые маршрутом: E — тестовый bk, D — 404
  await page.route('**/data/book/*.json*', async route => {
    const u = route.request().url(), name = decodeURIComponent(u.split('/').pop().split('?')[0]);
    if (gone.has(name)) return route.fulfill({status: 404, body: 'нет'});
    if (synth.has(name)) {
      const r = await route.fetch(), j = await r.json(), T = decode(j), t = [], b = [], bs = [], a = [], as = [];
      let last = -1e9;
      for (let i = 0; i < T.n; i += 7) { const tick = T.p[i] * 1e-4; t.push(T.t[i] - j.lo); b.push(+(T.p[i] - tick).toPrecision(9)); bs.push(1000 + i % 50); a.push(+(T.p[i] + tick).toPrecision(9)); as.push(2000 + i % 70); last = T.t[i]; }
      j.bk = {t, b, bs, a, as};
      return route.fulfill({response: r, json: j});
    }
    return route.continue();
  });
  await page.goto(base + '#trades/d30/0'); await page.evaluate(() => localStorage.setItem('p42-theme', 'dark'));
  await page.reload(); await page.waitForSelector('#tr-per button', {timeout: 20000});
  const jsonAt = p => page.evaluate(async u => (await fetch(u, {cache: 'no-cache'})).json(), base + p);
  const idx = await jsonAt('data/trades/index.json');
  const T = idx.trades.map(a => Object.fromEntries(idx.cols.map((c, k) => [c, a[k]])));
  const d30 = T.filter(r => r.per === 'D30');
  const dos = T.find(r => r.sym === 'DOSUSDT' && fmtMin(r.entry_ms) === '21.11 07:54' && r.i >= 1000);
  ok(!!dos, 'в наборе «30 дней» есть DOSUSDT 21.11 07:54'); if (!dos) { fs.writeFileSync(out + '/report.json', JSON.stringify(rep, null, 1)); console.log('ПРОВАЛ нет сделки'); process.exit(1); }
  const others = d30.filter(r => r.i !== dos.i && r.sym !== 'DOSUSDT');
  const A = [dos, others[0], others[Math.floor(others.length / 3)]], Dg = others[Math.floor(others.length / 2)], Eg = others[Math.floor(others.length * 2 / 3)];
  const fname = r => `${r.sym}-${r.entry_ms}.json`;
  const ready = (tf) => page.waitForFunction(t => { const c = document.querySelector('#tr-detail [data-chart="trade"]'); return c && c.dataset.ready === '1' && (!t || c.dataset.tf === t); }, tf, {timeout: 30000});
  const dbg = () => page.evaluate(() => window.P42Trades.debug());
  const click = sel => W <= 640 ? page.tap(sel) : page.click(sel);
  const open = async r => { await click(`table[data-trt] tbody tr[data-i="${r.i}"]`); rep.clicks++; await ready('1m'); };
  const TICK = ['1s', '10s', 'tk'];
  const tfClick = async tf => {      // 1с / 10с / тики — через кнопку-меню (одна кнопка вместо трёх, чтобы шапка не росла)
    if (TICK.includes(tf)) { await click('#tr-detail button[data-tf-group]'); rep.clicks++; await page.waitForSelector('#tr-detail [data-f="tfmenu"]', {timeout: 5000}); }
    await click(`#tr-detail button[data-tf="${tf}"]`); rep.clicks++;
    if (TICK.includes(tf)) ok(await page.evaluate(() => !document.querySelector('#tr-detail [data-f="tfmenu"]')), `меню закрылось после выбора ${tf}`);
  };
  const card = hexRgb(await page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue('--card'))) || [0, 0, 0];
  async function shot(f) { await page.screenshot({path: f}); return f; }
  const chartBox = () => page.locator('#tr-detail [data-chart="trade"]').boundingBox();

  // ── A, B, C: три сделки
  for (const r of A) {
    const tag = `№${r.i} ${r.sym} ${fmtMin(r.entry_ms)}`;
    const res = await page.evaluate(async u => { const x = await fetch(u); return {st: x.status, j: x.status === 200 ? await x.json() : null}; }, base + 'data/book/' + encodeURIComponent(fname(r)));
    ok(res.st === 200, `${tag}: файл data/book/${fname(r)} отдаётся (HTTP ${res.st})`); if (res.st !== 200) continue;
    const Tk = decode(res.j), sig = res.j.signal_ms;
    ok(Tk.n > 0 && Tk.t[0] >= res.j.lo && Tk.t[Tk.n - 1] <= res.j.hi, `${tag}: сделки ленты ${Tk.n} внутри окна файла`);
    await open(r);
    // 1с и 10с
    for (const [tf, sec] of [['1s', 1], ['10s', 10]]) {
      const t0 = Date.now();
      await tfClick(tf); await ready(tf); await page.waitForTimeout(250);
      const d = await dbg(), have = d.bars.filter(b => b), exp = bars(Tk, sec);
      eq(d.tf, tf, `${tag} ${tf}: таймфрейм на графике`);
      eq(have.length, exp.size, `${tag} ${tf}: число непустых свечей == бакетов из файла`);
      const sumQ = have.reduce((a, b) => a + b.q, 0), expQ = [...exp.values()].reduce((a, b) => a + b.q, 0);
      ok(Math.abs(sumQ - expQ) <= 1e-6 * Math.max(1, expQ), `${tag} ${tf}: оборот Σ ${sumQ.toFixed(0)} == ${expQ.toFixed(0)} $`);
      const b0 = have[0], k0 = exp.get(b0.time);
      ok(k0 && Math.abs(b0.open - k0.open) < 1e-9 * k0.open && Math.abs(have[have.length - 1].close - Tk.p[Tk.n - 1]) < 1e-9 * Tk.p[Tk.n - 1], `${tag} ${tf}: цена открытия первой и закрытия последней свечи == лента`);
      const pad = tf === '1s' ? 90 : 600, vis = d.visible;
      ok(vis && vis.from <= r.entry_ms / 1000 + GMT4 - pad + sec && vis.to >= r.exit_ms / 1000 + GMT4 + pad - sec, `${tag} ${tf}: окно при открытии покрывает вход − ${pad} с … выход + ${pad} с (${vis && fmtMin((vis.from - GMT4) * 1000)} … ${vis && fmtMin((vis.to - GMT4) * 1000)})`);
      eq([d.book.tick, d.book.n, d.book.bk], [true, Tk.n, false], `${tag} ${tf}: book.tick, число сделок, bk нет`);
      eq(d.drawn.book.dots, 0, `${tag} ${tf}: точек нет (точки — только режим «тики»)`);
      eq(d.drawn.book.steps, 0, `${tag} ${tf}: линий bid/ask нет (bk = null)`);
      const note = await page.evaluate(() => (document.querySelector('#tr-detail [data-f="book-note"]') || {}).textContent || null);
      ok(note && note.includes('нет записей') && note.includes('28.11.2026') && note.includes('aggTrades'), `${tag} ${tf}: подпись «нет записей… 28.11.2026»: ${note}`);
      if (r === dos) rep.notes.push(`${tag} ${tf}: готов за ${Date.now() - t0} мс после клика (файл тиков ${Tk.n} сделок), свечей ${have.length}`);
      if (r === dos && tf === '1s') {      // C. подсказка с секундами
        const cb = await chartBox(); await page.evaluate(() => document.querySelector('#tr-detail [data-chart="trade"]').scrollIntoView({block: 'center'})); await page.waitForTimeout(150);
        const cb2 = await chartBox();
        await page.mouse.move(cb2.x + cb2.width * 0.5, cb2.y + cb2.height * 0.5); await page.waitForTimeout(200);
        const tip = await page.evaluate(() => { const t = document.querySelector('#tr-detail [data-chart="trade.tip"]'); return t && t.style.display !== 'none' ? (t.querySelector('[data-k=time]') || {}).textContent : null; });
        ok(tip && /^\d\d\.\d\d \d\d:\d\d:\d\d GMT\+4$/.test(tip), `${tag} 1с: время в подсказке с секундами: «${tip}»`);
        rep.shots.push(await shot(`${out}/tk753-${W}-1s-${r.i}.png`));
        await page.evaluate(() => document.getElementById('tr-detail').scrollIntoView({block: 'start'}));
      }
      if (r === dos && tf === '10s') rep.shots.push(await shot(`${out}/tk753-${W}-10s-${r.i}.png`));
    }
    // тики
    await tfClick('tk'); await ready('tk'); await page.waitForTimeout(300);
    {
      const d = await dbg(), vis = d.visible, pad = 3000, a = (vis.from - GMT4) * 1000 - pad, b = (vis.to - GMT4) * 1000 + pad;
      let exp = 0, expBuy = 0; for (let i = 0; i < Tk.n; i++) if (Tk.t[i] >= a && Tk.t[i] < b) { exp++; if (!Tk.s[i]) expBuy++; }
      eq(d.tf, 'tk', `${tag} тики: таймфрейм`);
      ok(exp > 0, `${tag} тики: в видимом окне есть сделки (${exp})`);
      eq(d.drawn.book.dots, exp, `${tag} тики: точек == сделок файла в видимом окне`);
      eq([d.drawn.book.buy, d.drawn.book.sell], [expBuy, exp - expBuy], `${tag} тики: buy / sell == s = 0 / 1 файла`);
      eq(d.drawn.book.steps, 0, `${tag} тики: линий bid/ask нет`);
      const note = await page.evaluate(() => (document.querySelector('#tr-detail [data-f="book-note"]') || {}).textContent || null);
      ok(note && note.includes('нет записей'), `${tag} тики: подпись «нет записей»`);
      // цвета по пикселям: точки — rgba(цвет агрессора, 0.6) на фоне графика
      const cb = await chartBox(), dark = true, buy = mix(hexRgb('#4ade80'), card, 0.6), sell = mix(hexRgb('#f87171'), card, 0.6);
      const nb = await page.evaluate(([w, h, c]) => window.P42Trades.pix(0, 0, w, h - 26, c, 22), [Math.round(cb.width - 80), Math.round(cb.height), buy]);
      const ns = await page.evaluate(([w, h, c]) => window.P42Trades.pix(0, 0, w, h - 26, c, 22), [Math.round(cb.width - 80), Math.round(cb.height), sell]);
      if (expBuy > 5) ok(nb > 5, `${tag} тики: зелёных точек на снимке ${nb} (buy ${expBuy})`);
      if (exp - expBuy > 5) ok(ns > 5, `${tag} тики: красных точек на снимке ${ns} (sell ${exp - expBuy})`);
      const dots = await page.evaluate(() => window.P42Trades.pix(0, 0, 1000, 500, null, 12));
      ok(dots > 20, `${tag} тики: на снимке есть что рисовать (${dots} точек, не фон)`);
      if (r === dos) { rep.notes.push(`${tag} тики: сделок в окне ${exp} (buy ${expBuy} / sell ${exp - expBuy}); пикселей buy ${nb}, sell ${ns}`); rep.shots.push(await shot(`${out}/tk753-${W}-tk-${r.i}.png`)); }
    }
    // «К сделке» на тиках возвращает окно; назад на 1м
    await click('#tr-detail [data-act="center"]'); rep.clicks++; await page.waitForTimeout(250);
    await tfClick('1m'); await ready('1m'); await page.waitForTimeout(250);
    {
      const d = await dbg();
      eq([d.tf, d.drawn.book.dots, d.book.tick], ['1m', 0, false], `${tag} 1м: минутный график, точек нет`);
      ok(await page.evaluate(() => !document.querySelector('#tr-detail [data-f="book-note"]')), `${tag} 1м: подписи про ленту нет`);
    }
  }

  // ── D. загрузка и 404
  gone.add(fname(Dg));
  await open(Dg);
  await tfClick('10s'); await page.waitForSelector('#tr-detail [data-f="book-status"]', {timeout: 10000});
  await page.waitForFunction(() => /тиков нет/.test((document.querySelector('#tr-detail [data-f="book-status"]') || {}).textContent || ''), null, {timeout: 10000});
  {
    const st = await page.evaluate(() => (document.querySelector('#tr-detail [data-f="book-status"]') || {}).textContent), d = await dbg();
    ok(/тиков нет/.test(st), `404 №${Dg.i} ${Dg.sym}: «${st}»`);
    eq(d.tf, '1m', '404: график остался на 1м');
    ok(await page.evaluate(() => { const g = document.querySelector('#tr-detail button[data-tf-group]'); return g.getAttribute('aria-pressed') === 'true' && g.textContent.includes('10с'); }), '404: кнопка-меню показывает выбор 10с');
    rep.shots.push(await shot(`${out}/tk753-${W}-404.png`));
  }
  await tfClick('1m'); await ready('1m');

  // ── E. bid/ask: тестовый bk
  synth.add(fname(Eg));
  {
    await open(Eg);
    await tfClick('1s'); await ready('1s'); await page.waitForTimeout(350);
    const d = await dbg(), j = await jsonAt('data/book/' + encodeURIComponent(fname(Eg)));
    ok(d.book.bk === true, `bk №${Eg.i}: файл с bk загружен (тестовый)`);
    ok(d.drawn.book.steps > 10, `bk №${Eg.i} 1с: ступеней bid/ask нарисовано ${d.drawn.book.steps}`);
    const note = await page.evaluate(() => (document.querySelector('#tr-detail [data-f="book-note"]') || {}).textContent || '');
    ok(note.includes('лучшие цены живого коллектора') && !note.includes('нет записей'), `bk 1с: подпись про bid/ask коллектора: ${note}`);
    const cb = await chartBox(); await page.evaluate(() => document.querySelector('#tr-detail [data-chart="trade"]').scrollIntoView({block: 'center'})); await page.waitForTimeout(150);
    const cb2 = await chartBox();
    // наведение на середину окна: bid / ask в подсказке == bookAt на конец секундной свечи
    await page.mouse.move(cb2.x + cb2.width * 0.5, cb2.y + cb2.height * 0.5); await page.waitForTimeout(250);
    const tip = await page.evaluate(() => { const t = document.querySelector('#tr-detail [data-chart="trade.tip"]'); return t && t.style.display !== 'none' ? {time: t.querySelector('[data-k=time]').textContent, bid: t.querySelector('[data-k=bid]').textContent, ask: t.querySelector('[data-k=ask]').textContent, bkHidden: t.querySelector('[data-bk]').hasAttribute('hidden')} : null; });
    ok(tip && !tip.bkHidden && /×/.test(tip.bid) && /×/.test(tip.ask), `bk: bid / ask в подсказке: ${JSON.stringify(tip)}`);
    if (tip) {
      const m = /(\d\d)\.(\d\d) (\d\d):(\d\d):(\d\d)/.exec(tip.time), day0 = new Date(Eg.entry_ms + 4 * 3600e3);
      const ms = Date.UTC(day0.getUTCFullYear(), +m[2] - 1, +m[1], +m[3] - 4, +m[4], +m[5]) + 1000 - 1;
      const q = await page.evaluate(t => window.P42Trades.bookAt(t), ms);
      const pv = t => parseFloat(t.split('×')[0].replace(/\s/g, '').replace(',', '.')), near = (x, y) => Math.abs(x - y) <= 2e-3 * Math.abs(y);
      ok(q && near(pv(tip.bid), q.bid) && near(pv(tip.ask), q.ask), `bk: подсказка == bookAt(${ms}): ${tip.bid} / ${tip.ask} vs ${JSON.stringify(q)}`);
      ok(q && q.bid < q.ask, 'bk: bid < ask');
    }
    rep.shots.push(await shot(`${out}/tk753-${W}-bk-${Eg.i}.png`));
    await tfClick('tk'); await ready('tk'); await page.waitForTimeout(300);
    const d2 = await dbg();
    ok(d2.drawn.book.steps > 10 && d2.drawn.book.dots > 0, `bk тики: ступени ${d2.drawn.book.steps} и точки ${d2.drawn.book.dots} вместе`);
    rep.notes.push('bid/ask: проверена ОТРИСОВКА на тестовом bk (подмена файла в браузере теста); реальные bid/ask у сделок набора появятся с 28.11.2026');
    await page.evaluate(() => document.getElementById('tr-detail').scrollIntoView({block: 'start'}));
  }

  // ── F. шапка и перелив
  {
    const r = await page.evaluate(() => {
      const q = s => document.querySelector('#tr-detail ' + s), ys = [...document.querySelectorAll('#tr-detail [data-f=toolbar] > :not(.tr-x):not([class*="basis-full"])')].map(e => { const b = e.getBoundingClientRect(); return b.top + b.height / 2; }).sort((a, b) => a - b);
      let rows = 0, last = -1e9; for (const y of ys) { if (y - last > 10) rows++; last = y; }
      const tf = [...document.querySelectorAll('#tr-detail button[data-tf]')].map(b => b.dataset.tf), strip = q('[data-f=strip]');
      return {group: !!q('button[data-tf-group]'), rows, tf, over: document.documentElement.scrollWidth - document.documentElement.clientWidth, sw: strip.scrollWidth, cw: strip.clientWidth, closeR: q('.tr-x').getBoundingClientRect().right};
    });
    eq(r.tf, ['1m', '5m', '15m', '1h', '4h'], 'кнопки таймфреймов (1с / 10с / тики — в меню)');
    ok(r.group, 'кнопка-меню «тики ▾» есть');
    ok(W > 640 ? r.rows === 1 && r.sw <= r.cw + 1 : r.rows <= 2, `шапка на ${W}: строк ${r.rows}, полоса ${r.sw}/${r.cw}`);
    ok(r.over <= 0, 'нет перелива страницы вправо: ' + r.over);
    ok(r.closeR <= W + 1, '× внутри экрана');
    rep.notes.push(`шапка на ${W}: строк ${r.rows}, полоса значений ${r.sw}/${r.cw} px`);
    rep.shots.push(await shot(`${out}/tk753-${W}-header.png`));
  }

  // ── F2. шапка у всех сделок набора: 1280 — одна строка и запас > 0, 390 — не больше двух строк; меню внутри экрана; Esc закрывает меню, а не полный экран
  {
    await tfClick('1m'); await ready('1m');
    const worst = [];
    for (const r of d30) {
      await open(r);
      const q = await page.evaluate(() => {
        const st = document.querySelector('#tr-detail [data-f=strip]'), l = st.lastElementChild.getBoundingClientRect(), b = st.getBoundingClientRect();
        const ys = [...document.querySelectorAll('#tr-detail [data-f=toolbar] > :not(.tr-x):not([class*="basis-full"])')].map(e => { const t = e.getBoundingClientRect(); return t.top + t.height / 2; }).sort((x, y) => x - y);
        let n = 0, last = -1e9; for (const y of ys) { if (y - last > 10) n++; last = y; }
        return {sw: st.scrollWidth, cw: st.clientWidth, slack: Math.round(b.right - l.right), rows: n, over: document.documentElement.scrollWidth - document.documentElement.clientWidth};
      });
      if (W > 640) ok(q.rows === 1 && q.sw <= q.cw + 1 && q.slack > 0, `№${r.i} ${r.sym}: шапка 1280 — одна строка, запас > 0 (строк ${q.rows}, ${q.sw}/${q.cw}, запас ${q.slack})`);
      else ok(q.rows <= 2 && q.over <= 0, `№${r.i} ${r.sym}: шапка 390 — не больше двух строк, без перелива (строк ${q.rows}, перелив ${q.over})`);
      worst.push([q.slack, q.rows, r.sym]);
    }
    worst.sort((a, b) => a[0] - b[0]);
    rep.notes.push(`шапка у всех ${d30.length} сделок на ${W}: строк макс ${Math.max(...worst.map(w => w[1]))}, наименьший запас полосы ${worst[0][0]} px (${worst[0][2]})`);
    await open(dos);
    await click('#tr-detail button[data-tf-group]'); rep.clicks++; await page.waitForSelector('#tr-detail [data-f="tfmenu"]');
    const m = await page.evaluate(() => { const e = document.querySelector('#tr-detail [data-f=tfmenu]').getBoundingClientRect(); return {x: e.left, r: e.right, y: e.top, b: e.bottom, items: [...document.querySelectorAll('#tr-detail [data-f=tfmenu] [data-tf]')].map(b => b.dataset.tf), vh: innerHeight}; });
    ok(m.x >= 0 && m.r <= W && m.y >= 0 && m.b <= m.vh + 400, `меню внутри экрана: ${JSON.stringify(m)}`);
    eq(m.items, ['1s', '10s', 'tk'], 'в меню: 1с, 10с, тики');
    await page.mouse.click(5, 5); await page.waitForTimeout(150);
    ok(await page.evaluate(() => !document.querySelector('#tr-detail [data-f="tfmenu"]')), 'клик мимо закрывает меню');
    await click('#tr-detail [data-act="fs"]'); rep.clicks++; await page.waitForTimeout(300);
    await click('#tr-detail button[data-tf-group]'); rep.clicks++; await page.waitForSelector('#tr-detail [data-f="tfmenu"]');
    await page.keyboard.press('Escape'); await page.waitForTimeout(200);
    eq(await page.evaluate(() => [!!document.querySelector('#tr-detail [data-f="tfmenu"]'), document.getElementById('tr-detail').dataset.fs]), [false, '1'], 'Esc в полном экране: меню закрыто, полный экран остался');
    await page.keyboard.press('Escape'); await page.waitForTimeout(250);
    eq(await page.evaluate(() => document.getElementById('tr-detail').dataset.fs), '0', 'второй Esc выходит из полного экрана');
  }

  rep.errorsCount = errs.length;
  fs.writeFileSync(out + '/report.json', JSON.stringify(rep, null, 1));
  rep.fails.forEach(f => console.log('ПРОВАЛ ' + f.slice(0, 400)));
  errs.forEach(e => console.log('ОШИБКА ' + e.slice(0, 200)));
  rep.notes.forEach(n => console.log('· ' + n));
  console.log(`ИТОГ ширина ${W}: проверок ${rep.checks}, кликов ${rep.clicks}, провалов ${rep.fails.length}, ошибок страницы ${errs.length}`);
  await browser.close();
  process.exit(rep.fails.length || errs.length ? 1 : 0);
})().catch(e => { console.error('СБОЙ', e); process.exit(2); });
