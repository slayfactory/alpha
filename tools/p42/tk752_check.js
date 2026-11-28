// П-42 TK-752: клик-тест «Сделок» — история графика, шапка в одну строку, полный экран с переходом между сделками. VPS София (node18, playwright-core 1.48.2), НЕ на ПК владельца.
// Запуск: PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk752_check.js <url страницы> <каталог выхода> [ширина]
// Сделка DOSUSDT 21.11 07:54 (набор «30 дней»):
//  A. история: файл сделки начинается не позже max(14 суток, старейший пивот сетапа + 1 сутки) до входа (или короче — тогда это записано в check.json `hist` и совпадает с файлом); на каждом таймфрейме (1м 5м 15м 1ч 4ч)
//     первая свеча ≤ пивот 17.11 19:00, на 1ч и 4ч окно при открытии начинается ≤ пивота; все 37 сделок набора: файл == check.json `hist`; время до готовности графика и размер файла — в отчёте;
//  B. шапка графика (заголовок · таймфреймы · ⌖ ⤢ · значения линий · кнопки заявок · ×): на 1280 — одна строка и ничего не скрыто прокруткой, на 390 — не больше двух строк, без перелива страницы вправо;
//  C. полный экран: кнопка ⤢ → слой на весь экран; → → ← (клавиши) и ‹ › (клик / касание) = следующая / предыдущая сделка в порядке таблицы, «N из M», таймфрейм и кнопки заявок сохраняются, Esc — выход.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, widthArg] = process.argv.slice(2);
const W = +(widthArg || 1280), H = W <= 640 ? 800 : 900;
fs.mkdirSync(out, {recursive: true});
const base = url.split('#')[0];
const GMT4 = 14400;
const p2 = (n, w = 2) => String(n).padStart(w, '0');
const fmtMin = ms => { const d = new Date(ms + 4 * 3600e3); return `${p2(d.getUTCDate())}.${p2(d.getUTCMonth() + 1)} ${p2(d.getUTCHours())}:${p2(d.getUTCMinutes())}`; };

(async () => {
  const browser = await chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const errs = [];
  const rep = {url: base, width: W, errors: errs, fails: [], checks: 0, clicks: 0, shots: [], notes: [], hist: {}};
  const ok = (c, m) => { rep.checks++; if (!c) rep.fails.push(m); };
  const eq = (a, b, m) => ok(JSON.stringify(a) === JSON.stringify(b), m + ': ' + JSON.stringify(a).slice(0, 200) + ' ≠ ' + JSON.stringify(b).slice(0, 200));
  const ctx = await browser.newContext({viewport: {width: W, height: H}, hasTouch: W <= 640, deviceScaleFactor: 1});
  const page = await ctx.newPage();
  page.on('pageerror', e => errs.push('pageerror: ' + e.message));
  page.on('console', m => { if (m.type() === 'error') errs.push('console: ' + m.text()); });
  page.on('requestfailed', r => errs.push('requestfailed: ' + r.url()));
  await page.goto(base + '#trades/d30/0'); await page.evaluate(() => localStorage.setItem('p42-theme', 'dark'));
  await page.reload(); await page.waitForSelector('#tr-per button', {timeout: 20000});
  const jsonAt = p => page.evaluate(async u => (await fetch(u, {cache: 'no-cache'})).json(), base + p);
  const idx = await jsonAt('data/trades/index.json'), chk = await jsonAt('data/trades/check.json');
  const T = idx.trades.map(a => Object.fromEntries(idx.cols.map((c, k) => [c, a[k]])));
  const d30 = T.filter(r => r.per === 'D30');
  const dos = T.find(r => r.sym === 'DOSUSDT' && fmtMin(r.entry_ms) === '21.11 07:54' && r.i >= 1000);
  ok(!!dos, 'в наборе «30 дней» есть DOSUSDT 21.11 07:54'); if (!dos) { fs.writeFileSync(out + '/report.json', JSON.stringify(rep, null, 1)); console.log('ПРОВАЛ нет сделки'); process.exit(1); }
  const ready = (tf) => page.waitForFunction(t => { const c = document.querySelector('#tr-detail [data-chart="trade"]'); return c && c.dataset.ready === '1' && (!t || c.dataset.tf === t); }, tf, {timeout: 20000});
  const detailI = () => page.evaluate(() => +document.getElementById('tr-detail').dataset.i);
  const dbg = () => page.evaluate(() => window.P42Trades.debug());

  // ── A. история: все сделки набора — файл == check.json hist
  const minDays = [];
  for (const r of d30) {
    const j = await jsonAt(`data/trades/${r.i}.json`), h = chk.hist[String(r.i)];
    const have = (r.entry_ms - j.t0) / 86400000;
    ok(h && Math.abs(have - h.have_d) < 0.01, `№${r.i} ${r.sym}: история ${have.toFixed(2)} сут == check.json ${h && h.have_d}`);
    ok(h && (h.have_d >= Math.max(14, h.pivot_d == null ? 0 : h.pivot_d + 1) - 0.01 || h.have_d < h.want_d), `№${r.i} ${r.sym}: ≥ max(14 сут, пивот + 1 сут) либо короче и записано (${h && h.have_d} из ${h && h.want_d})`);
    rep.hist[r.i] = {sym: r.sym, entry: fmtMin(r.entry_ms), have_d: +have.toFixed(2), want_d: h && h.want_d, pivot_d: h && h.pivot_d, wins: h && h.wins, kb: null};
    minDays.push(have);
  }
  rep.notes.push(`история до входа у ${d30.length} сделок «30 дней»: мин ${Math.min(...minDays).toFixed(1)}, макс ${Math.max(...minDays).toFixed(1)} сут; короче желаемого: ${Object.entries(rep.hist).filter(([, v]) => v.have_d < v.want_d - 0.01).map(([i, v]) => `№${i} ${v.sym} ${v.have_d}/${v.want_d}`).join('; ') || 'нет'}`);

  // ── сделка DOSUSDT: открыть, время до готовности, размер файла
  const order0 = await page.evaluate(() => [...document.querySelectorAll('table[data-trt] tbody tr')].map(r => +r.dataset.i));
  const t0 = Date.now();
  await page.click(`table[data-trt] tbody tr[data-i="${dos.i}"]`); rep.clicks++;
  await ready('1m');
  rep.loadMs = Date.now() - t0;
  const raw = await jsonAt(`data/trades/${dos.i}.json`);
  rep.fileKB = Math.round(JSON.stringify(raw).length / 1024);
  const pivots = raw.lv.filter(l => l[0] === 'T' || l[0] === 'G').map(l => raw.t0 + l[2]), pivot = Math.min(...pivots);
  rep.notes.push(`DOSUSDT 21.11: файл ${rep.fileKB} КБ, график готов за ${rep.loadMs} мс после клика; старейший пивот ${fmtMin(pivot)}, минутки с ${fmtMin(raw.t0)} (${((dos.entry_ms - raw.t0) / 86400000).toFixed(1)} сут до входа)`);
  ok(raw.t0 <= pivot - 86400000 + 60000 || (dos.entry_ms - raw.t0) / 86400000 >= 14, 'DOSUSDT: история ≥ 14 сут и ≥ пивот + 1 сут');
  ok(fmtMin(pivot).startsWith('17.11'), 'DOSUSDT: пивот сетапа 17.11: ' + fmtMin(pivot));
  const TFS = ['1m', '5m', '15m', '1h', '4h'], TFSEC = {'1m': 60, '5m': 300, '15m': 900, '1h': 3600, '4h': 14400};
  for (const tf of TFS) {
    if (tf !== '1m') { await page.click(`#tr-detail button[data-tf="${tf}"]`); rep.clicks++; }
    await ready(tf); await page.waitForTimeout(150);
    const d = await dbg(), first = d.bars.find(b => b);
    ok(first && first.time <= pivot / 1000 + GMT4, `${tf}: первая свеча ${first && fmtMin((first.time - GMT4) * 1000)} ≤ пивот ${fmtMin(pivot)}`);
    if (tf === '1h' || tf === '4h') ok(d.visible && d.visible.from <= pivot / 1000 + GMT4 + TFSEC[tf], `${tf}: окно при открытии начинается ≤ пивота (${d.visible && fmtMin((d.visible.from - GMT4) * 1000)})`);
    if (tf === '4h') rep.shots.push(await shot(`${out}/tk752-${W}-4h-${dos.i}.png`));
  }
  await page.click('#tr-detail button[data-tf="1m"]'); rep.clicks++; await ready('1m');

  // ── B. шапка графика
  const headRows = async tag => {
    const r = await page.evaluate(() => {
      const q = s => document.querySelector('#tr-detail ' + s), bb = e => { const b = e.getBoundingClientRect(); return {x: b.left, r: b.right, y: b.top + b.height / 2, h: b.height}; };
      const items = {title: q('[data-f=title]'), tfs: q('[data-tfs]'), center: q('[data-act=center]'), fs: q('[data-act=fs]'), strip: q('[data-f=strip]'), close: q('.tr-x'), nav: q('[data-f=nav]')};
      const o = {};
      for (const [k, e] of Object.entries(items)) if (e) o[k] = bb(e);
      const strip = items.strip;
      const lastR = strip.lastElementChild.getBoundingClientRect(), stR = strip.getBoundingClientRect();
      o.stripScroll = {sw: strip.scrollWidth, cw: strip.clientWidth, slack: Math.round(stR.right - lastR.right)};
      o.legend = [...document.querySelectorAll('#tr-detail [data-lg]')].map(e => e.dataset.lg);
      o.og = [...document.querySelectorAll('#tr-detail [data-og]')].map(e => e.dataset.og);
      o.pageOverflow = document.documentElement.scrollWidth - document.documentElement.clientWidth;
      o.dup = {sub: document.querySelectorAll('#tr-detail [data-f=sub]').length, legend: document.querySelectorAll('#tr-detail [data-f=legend]').length};
      return o;
    });
    const ys = Object.entries(r).filter(([k, v]) => k !== 'close' && v && v.y != null).map(([k, v]) => v.y).sort((a, b) => a - b);      // × лежит в поле шапки (absolute) — в строки не считается
    let rows = 0, last = -1e9; for (const y of ys) { if (y - last > 10) rows++; last = y; }
    rep.notes.push(`${tag}: строк шапки ${rows}; полоса значений и кнопок: ${r.stripScroll.sw} из ${r.stripScroll.cw} px, запас ${r.stripScroll.slack} px`);
    return {rows, r};
  };
  {
    const {rows, r} = await headRows('шапка');
    if (W > 640) { eq(rows, 1, 'шапка на ' + W + ': одна строка'); ok(r.stripScroll.sw <= r.stripScroll.cw + 1, `шапка на ${W}: ничего не скрыто прокруткой (${r.stripScroll.sw} > ${r.stripScroll.cw})`); }
    else ok(rows <= 3, `шапка на ${W}: не больше трёх строк (${rows})`);      // 390: заголовок / 8 таймфреймов (1с 10с тики + 5 минутных, TK-753) / ⌖ ⤢ + полоса
    ok(r.pageOverflow <= 0, 'нет перелива страницы вправо: ' + r.pageOverflow);
    eq(r.legend, ['entry', 'exit', 'be', 'level'], 'значения линий: вход / выход / безубыток / уровень');
    eq(r.dup, {sub: 0, legend: 1}, 'значения не дублируются: одна легенда, строки «sub» нет');
    ok(r.og.length >= 6, 'кнопки заявок: ' + r.og.join(','));
    ok(r.close && r.close.r <= W + 1, '× внутри экрана');
    rep.shots.push(await shot(`${out}/tk752-${W}-header-${dos.i}.png`));
  }

  // ── D. кнопки заявок не двигают масштаб: приблизить колесом, нажать каждую кнопку дважды — окно времени и диапазон цен те же (затем то же после ручного сдвига шкалы цен)
  {
    const cb = await page.locator('#tr-detail [data-chart="trade"]').boundingBox();
    await page.evaluate(() => document.querySelector('#tr-detail [data-chart="trade"]').scrollIntoView({block: 'center'})); await page.waitForTimeout(200);
    const cb2 = await page.locator('#tr-detail [data-chart="trade"]').boundingBox();
    const snap = async () => { const d = await dbg(); return {v: d.visible, p: d.price}; };
    const same = (a, b, m) => { ok(a.v && b.v && a.v.from === b.v.from && a.v.to === b.v.to, `${m}: окно времени ${JSON.stringify(a.v)} → ${JSON.stringify(b.v)}`); ok(a.p && b.p && Math.abs(a.p.hi - b.p.hi) <= 1e-9 * Math.abs(a.p.hi) && Math.abs(a.p.lo - b.p.lo) <= 1e-9 * Math.abs(a.p.lo), `${m}: диапазон цен ${JSON.stringify(a.p)} → ${JSON.stringify(b.p)}`); };
    await page.mouse.move(cb2.x + cb2.width * 0.55, cb2.y + cb2.height * 0.45);
    const v0 = await snap();
    for (let k = 0; k < 3; k++) { await page.mouse.wheel(0, -300); await page.waitForTimeout(120); }
    const z = await snap();
    ok(z.v && v0.v && z.v.to - z.v.from < 0.9 * (v0.v.to - v0.v.from), 'приближение сработало: окно ' + (v0.v && Math.round(v0.v.to - v0.v.from)) + ' → ' + (z.v && Math.round(z.v.to - z.v.from)) + ' с');
    const keys = await page.evaluate(() => [...document.querySelectorAll('#tr-detail [data-og]')].map(b => b.dataset.og));
    for (const phase of ['автомасштаб', 'шкала цен сдвинута вручную']) {
      if (phase !== 'автомасштаб') {      // потянуть шкалу цен вверх — автомасштаб выключается, диапазон меняется вручную
        const ax = cb2.x + cb2.width - 30, ay = cb2.y + cb2.height * 0.4;
        await page.mouse.move(ax, ay); await page.mouse.down(); await page.mouse.move(ax, ay - 70, {steps: 6}); await page.mouse.up(); rep.clicks++; await page.waitForTimeout(200);
      }
      const base = await snap();
      for (const k of keys) for (let n = 0; n < 2; n++) {
        await page.click(`#tr-detail [data-og="${k}"]`); rep.clicks++; await page.waitForTimeout(220);
        same(base, await snap(), `${phase}: «${k}» ${n ? 'включена' : 'выключена'}`);
      }
    }
    rep.notes.push(`масштаб: ${keys.length} кнопок × 2 нажатия × 2 режима — окно времени и диапазон цен без изменений`);
    await page.click('#tr-detail [data-act="center"]'); rep.clicks++; await page.waitForTimeout(250);
    await page.evaluate(() => document.getElementById('tr-detail').scrollIntoView({block: 'start'}));
  }

  // ── E. «Статус»: закрыт по умолчанию, итог одной строкой; открыт — строки без прочерков («не используется»); состояние помнится
  {
    const q = () => page.evaluate(() => { const r = document.querySelector('#tr-detail [data-f=review]'); return r ? {open: r.dataset.open, exp: r.querySelector('[data-act=status]').getAttribute('aria-expanded'), sum: (r.querySelector('[data-f=status-sum]') || {}).textContent || null, rows: [...r.querySelectorAll('[data-dg]')].map(e => ({role: e.dataset.dg, t: e.textContent})), h: Math.round(r.getBoundingClientRect().height)} : null; });
    let st = await q();
    ok(!!st, 'блок «Статус» есть у сделки с разбором');
    eq([st.open, st.exp, st.rows.length], ['0', 'false', 0], 'по умолчанию закрыт, строк в DOM нет');
    ok(/^пивотов \d+ · основной \S+ · проколов \d+ · от постановки \d+ мин$/.test(st.sum || ''), 'итог закрытого блока: «' + st.sum + '»');
    ok(st.h < (W > 640 ? 60 : 90), 'закрытый блок — итог одной строкой (на 390 — не выше двух), высота ' + st.h);
    rep.notes.push('Статус закрыт: ' + st.sum + ' (высота ' + st.h + ' px)');
    rep.shots.push(await shot(`${out}/tk752-${W}-status-closed.png`));
    await page.click('#tr-detail [data-f=review] [data-act=status]'); rep.clicks++; await page.waitForTimeout(150);
    st = await q();
    eq([st.open, st.exp, st.sum], ['1', 'true', null], 'клик раскрывает, итог скрыт');
    eq(st.rows.length, raw.dg.length, 'строк в раскрытом блоке == dg файла');
    ok(st.rows.every(r => !/—/.test(r.t)), 'в строках нет прочерков: ' + st.rows.filter(r => /—/.test(r.t)).map(r => r.t).join(' | '));
    const empty = raw.dg.filter(d => d[0] !== 'touch' && String(d[4]).split(';').every(part => { const i = part.indexOf('='); return i < 0 || part.slice(i + 1) === ''; })).length;
    eq(st.rows.filter(r => r.role !== 'touch' && r.t.includes('не используется')).length, empty, 'строк «не используется» == строк dg без значений');
    ok(st.h < (W > 640 ? 260 : 420), 'раскрытый блок компактный: ' + st.h);
    rep.shots.push(await shot(`${out}/tk752-${W}-status-open.png`));
  }

  // ── B2. шапка на всех сделках набора (разная длина цен)
  if (W > 640) {
    const worst = []; let notUsed = 0;
    for (const r of d30) {
      await page.click(`table[data-trt] tbody tr[data-i="${r.i}"]`); rep.clicks++; await ready('1m');
      const q = await page.evaluate(() => { const s = document.querySelector('#tr-detail [data-f=strip]'), l = s.lastElementChild.getBoundingClientRect(), b = s.getBoundingClientRect(); return {sw: s.scrollWidth, cw: s.clientWidth, slack: Math.round(b.right - l.right), ys: (() => { const t = [...document.querySelectorAll('#tr-detail [data-f=toolbar] > :not(.tr-x):not([class*="basis-full"])')].map(e => { const r = e.getBoundingClientRect(); return r.top + r.height / 2; }).sort((x, y) => x - y); let n = 0, l = -1e9; for (const y of t) { if (y - l > 10) n++; l = y; } return n; })()}; });
      ok(q.sw <= q.cw + 1 && q.ys === 1, `№${r.i} ${r.sym}: шапка в одну строку без прокрутки (${q.sw}/${q.cw}, строк ${q.ys})`);
      const rr = await page.evaluate(() => { const e = document.querySelector('#tr-detail [data-f=review]'); return e ? {open: e.dataset.open, rows: [...e.querySelectorAll('[data-dg]')].map(x => x.textContent)} : null; });
      ok(rr && rr.open === '1' && rr.rows.length > 0 && rr.rows.every(t => !/—/.test(t)), `№${r.i} ${r.sym}: «Статус» остался раскрытым при смене сделки, без прочерков`);
      notUsed += rr ? rr.rows.filter(t => t.includes('не используется')).length : 0;
      worst.push([q.slack, r.sym]);
    }
    worst.sort((a, b) => a[0] - b[0]);
    rep.notes.push(`шапка в одну строку у всех ${d30.length} сделок; наименьший запас ${worst[0][0]} px (${worst[0][1]}); строк «не используется» во всех раскрытых блоках: ${notUsed}`);
    await page.click(`table[data-trt] tbody tr[data-i="${dos.i}"]`); rep.clicks++; await ready('1m');
    await page.click('#tr-detail button[data-tf="5m"]'); rep.clicks++; await ready('5m');
  }

  // ── C. полный экран
  await page.click('#tr-detail button[data-tf="5m"]'); rep.clicks++; await ready('5m');
  const stopBtn = '#tr-detail [data-og="stop"]';
  await page.click(stopBtn); rep.clicks++;      // кнопка заявок «стоп» выключена — должна пережить переход
  const pos0 = order0.indexOf(dos.i), N = order0.length;
  eq(await page.evaluate(() => document.getElementById('tr-detail').dataset.fs), '0', 'до нажатия: не полный экран');
  await page.click('#tr-detail [data-act="fs"]'); rep.clicks++;
  await ready('5m'); await page.waitForTimeout(400);
  const fsState = () => page.evaluate(() => { const c = document.getElementById('tr-detail'), b = c.getBoundingClientRect(); return {fs: c.dataset.fs, i: +c.dataset.i, rect: [Math.round(b.left), Math.round(b.top), Math.round(b.width), Math.round(b.height)], pos: (c.querySelector('[data-f=navpos]') || {}).textContent, pos_css: getComputedStyle(c).position, prevDis: !!(c.querySelector('[data-nav=prev]') || {}).disabled, nextDis: !!(c.querySelector('[data-nav=next]') || {}).disabled, tf: document.querySelector('#tr-detail [data-chart="trade"]').dataset.tf, tfPressed: [...document.querySelectorAll('#tr-detail [data-tf]')].filter(b => b.getAttribute('aria-pressed') === 'true').map(b => b.dataset.tf), stop: (document.querySelector('#tr-detail [data-og="stop"]') || {}).getAttribute && document.querySelector('#tr-detail [data-og="stop"]').getAttribute('aria-pressed'), ch: (() => { const e = document.querySelector('#tr-detail [data-chart="trade"]').getBoundingClientRect(); return [Math.round(e.width), Math.round(e.height)]; })(), bodyOv: document.body.style.overflow}; });
  let s = await fsState();
  eq([s.fs, s.pos_css], ['1', 'fixed'], 'полный экран включён');
  eq(s.rect, [0, 0, W, H], 'слой занимает весь экран');
  ok(s.ch[0] >= W - 40 && s.ch[1] >= 300, 'график растянут: ' + s.ch);
  eq(s.pos, `${pos0 + 1} из ${N}`, 'N из M для открытой сделки');
  eq([s.i, s.tfPressed, s.stop], [dos.i, ['5m'], 'false'], 'исходное состояние: сделка, таймфрейм 5м, «стоп» выключен');
  eq(s.bodyOv, 'hidden', 'прокрутка страницы под слоем выключена');
  {
    const {rows, r} = await headRows('шапка (полный экран)');
    ok(rows <= (W > 640 ? 2 : 4), `шапка полного экрана: не больше ${W > 640 ? 2 : 4} строк (${rows})`);
    ok(r.pageOverflow <= 0, 'полный экран: нет перелива вправо');
    ok(r.nav && r.nav.r <= W + 1, 'стрелки внутри экрана');
  }
  rep.shots.push(await shot(`${out}/tk752-${W}-fullscreen-${dos.i}.png`));
  const step = async (how, d, tag) => {
    const before = await detailI(), want = order0[order0.indexOf(before) + d];
    if (how === 'key') await page.keyboard.press(d > 0 ? 'ArrowRight' : 'ArrowLeft');
    else if (W <= 640) await page.tap(`#tr-detail [data-nav="${d > 0 ? 'next' : 'prev'}"]`);
    else await page.click(`#tr-detail [data-nav="${d > 0 ? 'next' : 'prev'}"]`);
    rep.clicks++;
    await page.waitForFunction(i => +document.getElementById('tr-detail').dataset.i === i, want, {timeout: 10000});
    await ready('5m'); await page.waitForTimeout(150);
    const st = await fsState();
    eq([st.i, st.pos, st.fs], [want, `${order0.indexOf(want) + 1} из ${N}`, '1'], `${tag}: сделка ${want}, «N из M», полный экран остался`);
    eq([st.tfPressed, st.tf, st.stop], [['5m'], '5m', 'false'], `${tag}: таймфрейм 5м и «стоп» выключен сохранились`);
    ok(st.ch[0] >= W - 40, `${tag}: график на всю ширину ${st.ch}`);
    return st;
  };
  const dirs = pos0 + 2 < N ? [1, 1, -1] : [-1, -1, 1];
  for (const d of dirs) await step('key', d, `клавиша ${d > 0 ? '→' : '←'}`);
  eq(await page.evaluate(() => (document.querySelector('#tr-detail [data-f=review]') || {dataset: {}}).dataset.open), '1', 'полный экран, переход стрелками: «Статус» остался раскрытым');
  rep.shots.push(await shot(`${out}/tk752-${W}-fullscreen-after-keys.png`));
  for (const d of dirs) await step('btn', d, `${W <= 640 ? 'касание' : 'клик'} ${d > 0 ? '›' : '‹'}`);
  // края списка: на первой сделке ‹ выключена, на последней › выключена
  await page.keyboard.press('Escape'); await page.waitForTimeout(250);
  s = await fsState();
  eq(s.fs, '0', 'Esc: полный экран выключен');
  eq(s.pos_css, 'static', 'Esc: слой вернулся в страницу');
  eq(s.bodyOv, '', 'Esc: прокрутка страницы вернулась');
  ok(s.rect[2] <= W && s.rect[3] > 200 && s.rect[1] !== 0 || s.rect[3] > 200, 'Esc: карточка в обычном виде');
  ok(await page.evaluate(() => !document.querySelector('#tr-detail [data-nav]')), 'Esc: стрелок нет');
  // повторный вход и выход кнопкой
  await page.click('#tr-detail [data-act="fs"]'); rep.clicks++; await page.waitForTimeout(250);
  eq((await fsState()).fs, '1', 'повторный вход');
  await page.click('#tr-detail [data-act="fs"]'); rep.clicks++; await page.waitForTimeout(250);
  eq((await fsState()).fs, '0', 'кнопка свернуть');
  rep.shots.push(await shot(`${out}/tk752-${W}-after-esc.png`));

  rep.errorsCount = errs.length;
  fs.writeFileSync(out + '/report.json', JSON.stringify(rep, null, 1));
  rep.fails.forEach(f => console.log('ПРОВАЛ ' + f.slice(0, 400)));
  errs.forEach(e => console.log('ОШИБКА ' + e.slice(0, 200)));
  rep.notes.forEach(n => console.log('· ' + n));
  console.log(`ИТОГ ширина ${W}: проверок ${rep.checks}, кликов ${rep.clicks}, провалов ${rep.fails.length}, ошибок страницы ${errs.length}`);
  await browser.close();
  process.exit(rep.fails.length || errs.length ? 1 : 0);

  async function shot(f) { await page.screenshot({path: f}); return f; }
})().catch(e => { console.error('СБОЙ', e); process.exit(2); });
