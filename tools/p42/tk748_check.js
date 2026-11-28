// П-42 TK-748: клик-тест правок «Сделок» после разбора владельца — VPS София (node18, playwright-core 1.48.2), НЕ на ПК владельца.
// Запуск: PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk748_check.js <url страницы> <каталог выхода> [ширина]
// Сделка GTCUSDT 30.10 00:59 (набор «30 дней»):
//  A. отметки не между свечами: на каждом таймфрейме (1м 5м 15м 1ч 4ч) x каждого исполнения, снятия и начала отрезка заявки == центр свечи, в которую попадает его время (±1 px);
//  B. убрано: пояснение под графиком (выход — средняя, Lightweight Charts, безубыток, NATR), заголовок «Картина до сигнала», блок признаков сетапа (12 подписей);
//  C. метрики сделки [data-f=metrics]: P&L == сделке, R:R / МПП / МПУ == независимый счёт по файлу сделки (минутки и заявки, свой разбор), чистый P&L == реализованное по исполнениям − комиссии (±0,02 $), МПП ≥ 0 ≥ МПУ, границы по минутам;
//  D. набор: колонка «Винрейт» сводки == доля сделок с P&L > 0 по index.json (все кластеры и каждый);
//  E. узкий экран (390): без перелива вправо, плитки метрик внутри экрана; снимки; ошибок страницы нет.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, widthArg] = process.argv.slice(2);
const W = +(widthArg || 1280);
fs.mkdirSync(out, {recursive: true});
const base = url.split('#')[0];
const GMT4 = 14400, STAKE = 500;
const TFSEC = {'1m': 60, '5m': 300, '15m': 900, '1h': 3600, '4h': 14400};
const p2 = (n, w = 2) => String(n).padStart(w, '0');
const fmtMs = ms => { const d = new Date(ms + 4 * 3600e3); return `${p2(d.getUTCDate())}.${p2(d.getUTCMonth() + 1)} ${p2(d.getUTCHours())}:${p2(d.getUTCMinutes())}:${p2(d.getUTCSeconds())}.${p2(d.getUTCMilliseconds(), 3)}`; };
const fmtMin = ms => fmtMs(ms).slice(0, 11);
const num = (v, d, sign) => { const s = Math.abs(v).toFixed(d).replace('.', ','); const z = +s.replace(',', '.') === 0; return (v < 0 && !z ? '−' : (sign && !z ? '+' : '')) + s; };
const money = v => num(v, 2, true);
const hex = h => [1, 3, 5].map(k => parseInt(h.slice(k, k + 2), 16));

// независимый счёт метрик по файлу сделки: минуты и исполнения (по минутам, не по интервалам), шорт, простая доходность
function indepMetrics(j, pnl, fees) {
  const step = j.tick / 1e8, gap = new Set(j.g), bars = [];
  let prev = 0;
  for (let k = 0; k < j.n; k++) {
    if (gap.has(k)) { bars.push(null); continue; }
    const o = prev + j.o[k], c = o + j.c[k], hi = Math.max(o, c) + j.h[k], lo = Math.min(o, c) - j.l[k]; prev = c;
    bars.push({o: o * step, h: hi * step, l: lo * step, c: c * step});
  }
  const ev = [];
  for (const [role, lot, , , kind, tend, pend, , , path, , size] of j.ord) if (kind === 'f' && size > 0) ev.push({t: j.t0 + tend, lot, px: pend / 1e8, sz: size / 1e6, inn: role === 'e1' || role === 'e2', role});
  ev.sort((a, b) => a.t - b.t || (b.inn ? 1 : 0) - (a.inn ? 1 : 0));
  // состояние после i-го исполнения; кривая в точках: исполнения, затем минуты
  const stateAfter = i => { const op = {}; let real = 0; for (let q = 0; q <= i; q++) { const e = ev[q]; if (e.inn) op[e.lot] = {px: e.px, sz: e.sz}; else if (op[e.lot]) { const s = Math.min(e.sz, op[e.lot].sz); real += s * (op[e.lot].px - e.px) / op[e.lot].px; op[e.lot].sz -= s; } } return {op, real}; };
  const E = (st, p) => st.real + Object.values(st.op).reduce((a, l) => a + (l.sz > 1e-9 ? l.sz * (l.px - p) / l.px : 0), 0);
  let mpp = 0, mpu = 0; const up = e => { mpp = Math.max(mpp, e); mpu = Math.min(mpu, e); };
  const nEnt = ev.filter(e => e.inn).length;
  for (let i = 0; i < ev.length; i++) { up(E(stateAfter(i), ev[i].px)); }
  for (let k = 0; k < j.n; k++) {
    const b = bars[k]; if (!b) continue;
    const a0 = j.t0 + k * 60000, a1 = a0 + 60000;
    for (let i = 0; i < ev.length - 1; i++) {      // интервал i: позиция неизменна от ev[i] до ev[i+1]
      const t0 = ev[i].t, t1 = ev[i + 1].t, st = stateAfter(i);
      if (!Object.values(st.op).some(l => l.sz > 1e-9)) continue;
      if (t0 <= a0 && a1 <= t1) { up(E(st, b.l)); up(E(st, b.h)); }
      else { if (t0 <= a0 && a0 < t1) up(E(st, b.o)); if (t0 < a1 && a1 <= t1) up(E(st, b.c)); }
    }
  }
  const last = stateAfter(ev.length - 1), entry = {};
  for (const e of ev) if (e.inn) entry[e.lot] = e;
  let risk = 0;
  for (const lot of Object.keys(entry)) { const st = j.ord.find(o => o[0] === 'stop' && o[1] === +lot); if (!st) { risk = null; break; } risk += entry[lot].sz * (st[9][1] / 1e8 - entry[lot].px) / entry[lot].px; }
  if (risk != null) risk += fees;
  let sdz = 0, szz = 0, tw = 0, td = 0;
  for (const lot of Object.keys(entry)) { const st = j.ord.find(o => o[0] === 'stop' && o[1] === +lot); sdz += entry[lot].sz * (st[9][1] / 1e8 - entry[lot].px) / entry[lot].px; szz += entry[lot].sz; }
  for (const o of j.ord) if (/^take\d+$/.test(o[0]) && entry[o[1]]) { tw += o[3]; td += o[3] * (entry[o[1]].px - o[9][1] / 1e8) / entry[o[1]].px; }
  return {gross: last.real, mpp, mpu, risk, rr: risk != null ? pnl / risk : null, rrPlan: (td / tw) / (sdz / szz), nEnt, bars};
}

(async () => {
  const browser = await chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const errs = [];
  const rep = {url: base, width: W, errors: errs, fails: [], checks: 0, clicks: 0, shots: [], notes: []};
  const ok = (c, m) => { rep.checks++; if (!c) rep.fails.push(m); };
  const eq = (a, b, m) => ok(JSON.stringify(a) === JSON.stringify(b), m + ': ' + JSON.stringify(a).slice(0, 200) + ' ≠ ' + JSON.stringify(b).slice(0, 200));
  const newPage = async theme => {
    const ctx = await browser.newContext({viewport: {width: W, height: 900}, hasTouch: W <= 640, deviceScaleFactor: 1});
    const page = await ctx.newPage();
    page.on('pageerror', e => errs.push('pageerror: ' + e.message));
    page.on('console', m => { if (m.type() === 'error') errs.push('console: ' + m.text()); });
    page.on('requestfailed', r => errs.push('requestfailed: ' + r.url()));
    await page.goto(base + '#trades/d30/0'); await page.evaluate(t => localStorage.setItem('p42-theme', t), theme);
    await page.reload(); await page.waitForSelector('#tr-per button', {timeout: 20000});
    return {ctx, page};
  };
  const jsonAt = (page, p) => page.evaluate(async u => (await fetch(u, {cache: 'no-cache'})).json(), base + p);
  const {ctx, page} = await newPage('dark');
  const idx = await jsonAt(page, 'data/trades/index.json');
  const T = idx.trades.map(a => Object.fromEntries(idx.cols.map((c, k) => [c, a[k]])));

  // ── D. винрейт сводки
  const rows30 = T.filter(r => r.per === 'D30');
  const sumRows = await page.evaluate(() => [...document.querySelectorAll('table[data-trs] tbody tr')].map(r => ({cl: +r.dataset.cl, win: (r.querySelector('[data-f=win]') || {}).textContent, n: (r.querySelector('[data-f=n]') || {}).textContent, sum: (r.querySelector('[data-f=sum]') || {}).textContent, mean: (r.querySelector('[data-f=mean]') || {}).textContent})));
  ok(sumRows.length > 0, 'сводка есть');
  for (const r of sumRows) {
    const set = r.cl === 0 ? rows30 : rows30.filter(x => x.cluster === r.cl);
    const n = set.length, w = set.filter(x => x.pnl > 0).length, s = set.reduce((a, x) => a + x.pnl, 0);
    eq(r.n, String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ' '), `сводка К${r.cl}: сделок`);
    eq(r.win, n ? `${w} из ${n}` : '—', `сводка К${r.cl}: винрейт ${w}/${n}`);
    eq(r.sum, money(s), `сводка К${r.cl}: Σ P&L`);
    eq(r.mean, n ? money(s / n) : '—', `сводка К${r.cl}: на сделку`);
  }
  const heads = await page.evaluate(() => [...document.querySelectorAll('table[data-trs] thead th')].map(t => t.textContent));
  ok(heads.includes('Винрейт') && heads.includes('Сумма, $') && heads.includes('На сделку, $') && heads.includes('Сделок'), 'заголовки сводки: ' + heads.join('|'));

  // ── сделка GTCUSDT 30.10 00:59
  const gtc = T.find(r => r.sym === 'GTCUSDT' && fmtMin(r.entry_ms) === '30.10 00:59' && r.i >= 1000);
  ok(!!gtc, 'в наборе «30 дней» есть GTCUSDT 30.10 00:59'); if (!gtc) { fs.writeFileSync(out + '/report.json', JSON.stringify(rep, null, 1)); console.log('ПРОВАЛ нет сделки'); process.exit(1); }
  await page.click(`table[data-trt] tbody tr[data-i="${gtc.i}"]`); rep.clicks++;
  await page.waitForSelector('#tr-detail [data-chart="trade"][data-ready="1"]', {timeout: 20000});
  const raw = await jsonAt(page, `data/trades/${gtc.i}.json`);
  const dbg = () => page.evaluate(() => window.P42Trades.debug());
  const fees = (1 - gtc.be_px / gtc.entry_px) * STAKE;

  // ── A. x отметок == центр свечи, в которую попадает время
  const marks = [];      // [метка, время мс, цена]
  for (const [role, lot, , , kind, tend, pend, , , path] of raw.ord) {
    marks.push([`${role}#${lot}: начало`, raw.t0 + path[0], path[1] / 1e8]);
    if (kind === 'f' || kind === 'c') marks.push([`${role}#${lot}: ${kind === 'f' ? 'исполнение' : 'снятие'}`, raw.t0 + tend, (kind === 'f' ? pend : path[path.length - 2]) / 1e8]);
  }
  ok(marks.length > 20, 'отметок заявок: ' + marks.length);
  for (const tf of Object.keys(TFSEC)) {
    await page.click(`#tr-detail button[data-tf="${tf}"]`); rep.clicks++;
    await page.waitForFunction(t => { const d = window.P42Trades.debug(); return d && d.tf === t && d.ready; }, tf, {timeout: 8000});
    await page.waitForTimeout(400);
    const sec = TFSEC[tf];
    const res = await page.evaluate(({marks, sec, GMT4}) => marks.map(([label, ms, px]) => {
      const x = window.P42Trades.ovX(ms), c = window.P42Trades.ovCoord(Math.floor((ms / 1000 + GMT4) / sec) * sec, px);
      return {label, x, cx: c ? c.x : null};
    }), {marks, sec, GMT4});
    const bad = res.filter(r => r.x == null || r.cx == null || Math.abs(r.x - r.cx) > 1);
    ok(bad.length === 0, `${tf}: отметки не по центру своей свечи: ${bad.length} из ${res.length}: ${JSON.stringify(bad.slice(0, 3))}`);
    // e1 и e2 в одной минуте: на старших таймфреймах на одной свече
    if (tf !== '1m') { const e1 = res.find(r => r.label.startsWith('e1#0: исполнение')), e2 = res.find(r => r.label.startsWith('e2#1: исполнение')); ok(e1 && e2 && Math.abs(e1.x - e2.x) <= 1, `${tf}: e1 и e2 на одной свече`); }
    if (tf === '1m') {      // круг исполнения e1 у центра свечи: цвет e1 в области круга вокруг x
      const e1 = res.find(r => r.label.startsWith('e1#0: исполнение')), cc = await page.evaluate(({ms, px}) => window.P42Trades.ovCoord(Math.floor((ms / 1000 + 14400) / 60) * 60, px), {ms: raw.t0 + raw.ord.find(o => o[0] === 'e1')[5], px: raw.ord.find(o => o[0] === 'e1')[6] / 1e8});
      const n = await page.evaluate(({x, y}) => window.P42Trades.pix(x - 9, y - 9, 19, 19, [0x22, 0xd3, 0xee], 30), cc);
      ok(n >= 20, `1м: круг e1 (#22d3ee) у центра свечи: ${n} точек`);
      // приблизить к входу: колесо мыши у круга — снимок
      const box = await page.locator('#tr-detail [data-chart="trade"]').boundingBox();
      await page.mouse.move(box.x + cc.x, box.y + cc.y); for (let q = 0; q < 6; q++) { await page.mouse.wheel(0, -300); await page.waitForTimeout(80); }
      await page.waitForTimeout(500);
      rep.shots.push(await shot(page, `${out}/tk748-${W}-zoom-${gtc.i}.png`));
      const cc2 = await page.evaluate(({ms, px}) => window.P42Trades.ovCoord(Math.floor((ms / 1000 + 14400) / 60) * 60, px), {ms: raw.t0 + raw.ord.find(o => o[0] === 'e1')[5], px: raw.ord.find(o => o[0] === 'e1')[6] / 1e8});
      const x2 = await page.evaluate(ms => window.P42Trades.ovX(ms), raw.t0 + raw.ord.find(o => o[0] === 'e1')[5]);
      ok(cc2 && Math.abs(cc2.x - x2) <= 1, `1м, приближение: круг e1 по центру свечи (${cc2 && cc2.x} / ${x2})`);
      const n2 = await page.evaluate(({x, y}) => window.P42Trades.pix(x - 9, y - 9, 19, 19, [0x22, 0xd3, 0xee], 30), cc2);
      ok(n2 >= 20, `1м, приближение: круг e1 цвета e1: ${n2} точек`);
      await page.click('#tr-detail [data-act="center"]'); rep.clicks++; await page.waitForTimeout(400);
    }
  }
  await page.click('#tr-detail button[data-tf="1m"]'); rep.clicks++;
  await page.waitForFunction(() => { const d = window.P42Trades.debug(); return d && d.tf === '1m' && d.ready; }, null, {timeout: 8000}); await page.waitForTimeout(300);

  // ── B. убранное
  const det = await page.evaluate(() => { const e = document.getElementById('tr-detail'); return {text: e.innerText, feats: e.querySelectorAll('.tr-feats, [data-f=setup]').length, natrLabel: !!e.querySelector('[data-f=natr-label]'), chart: !!e.querySelector('[data-chart="trade"]'), natr: !!e.querySelector('[data-chart="trade.natr"]')}; });
  for (const s of ['Lightweight', 'TradingView', 'Выход — средняя цена всех частей', 'Картина до сигнала', 'Внизу — NATR30', 'Безубыточного стопа в базе нет', 'За 15 мин', 'За час, %', 'За 4 ч', 'Размах за час', 'Касаний за 4 ч', 'Возраст уровня', 'Оборот к обычному', 'Проколов за час', 'До максимума суток', 'До минимума суток', 'BTC за час']) ok(!det.text.includes(s), `карточка сделки без «${s}»`);
  eq(det.feats, 0, 'блока признаков сетапа нет');
  ok(det.chart && det.natr, 'свечи и график NATR на месте');

  // ── C. метрики
  const mt = await page.evaluate(() => { const g = k => { const e = document.querySelector(`#tr-detail [data-f=metrics] [data-f=${k}]`); return e ? {v: e.querySelector('[data-v="1"]').textContent, s: (e.querySelector('[data-v="2"]') || {}).textContent || ''} : null; }; return {pnl: g('pnl'), rr: g('rr'), rrp: g('rrp'), sl: g('sl'), mpp: g('mpp'), mpu: g('mpu'), n: document.querySelectorAll('#tr-detail [data-f=metrics] > div').length}; });
  eq(mt.n, 6, 'плиток метрик');
  const im = indepMetrics(raw, gtc.pnl, fees);
  ok(im.nEnt === 2, 'две части входа (e1, e2): ' + im.nEnt);
  ok(Math.abs(im.gross - fees - gtc.pnl) <= 0.02, `P&L по исполнениям (${(im.gross - fees).toFixed(4)}) == P&L сделки (${gtc.pnl}) ±0,02`);
  eq(mt.pnl, {v: money(gtc.pnl) + ' $', s: num(gtc.pnl / STAKE * 100, 2, true) + ' %'}, 'плитка P&L');
  eq(mt.rr, {v: num(im.rr, 2), s: ''}, 'плитка R:R факт');
  eq(mt.rrp, {v: num(im.rrPlan, 2), s: ''}, 'плитка R:R план');
  eq(mt.sl, {v: money(-im.risk) + ' $', s: num(-im.risk / STAKE * 100, 2, true) + ' %'}, 'плитка убытка на стопе');
  eq(mt.mpp, {v: money(im.mpp) + ' $', s: num(im.mpp / STAKE * 100, 2, true) + ' %'}, 'плитка МПП');
  eq(mt.mpu, {v: money(im.mpu) + ' $', s: num(im.mpu / STAKE * 100, 2, true) + ' %'}, 'плитка МПУ');
  ok(im.mpp >= 0 && im.mpu <= 0 && im.mpp >= Math.max(0, im.gross), `МПП ${im.mpp.toFixed(3)} ≥ 0 ≥ МПУ ${im.mpu.toFixed(3)}, МПП ≥ итог до комиссий ${im.gross.toFixed(3)}`);
  // границы по минутам: МПП ≤ ставка × (вход − минимум минут сделки) / вход, МПУ ≥ −ставка × (максимум после входа − вход) / вход
  const ent = Math.floor((gtc.entry_ms - raw.t0) / 60000), ext = Math.floor((gtc.exit_ms - raw.t0) / 60000);
  let lo = 1e9, hi = 0; for (let k = ent + 1; k <= ext; k++) { const b = im.bars[k]; if (!b) continue; lo = Math.min(lo, b.l); hi = Math.max(hi, b.h); }
  ok(im.mpp <= STAKE * (gtc.entry_px - lo) / gtc.entry_px + 1e-6, `МПП ≤ граница по минимуму минут (${(STAKE * (gtc.entry_px - lo) / gtc.entry_px).toFixed(3)})`);
  const ents = raw.ord.filter(o => (o[0] === 'e1' || o[0] === 'e2') && o[4] === 'f'), mpuBound = -ents.reduce((a, o) => a + (o[11] / 1e6) * (hi - o[6] / 1e8) / (o[6] / 1e8), 0);
  ok(im.mpu >= mpuBound - 1e-6, `МПУ ≥ граница по максимуму минут и ценам входа частей (${mpuBound.toFixed(3)})`);
  rep.metrics = {gtc: {i: gtc.i, pnl: gtc.pnl, fees, risk: im.risk, rr: im.rr, mpp: im.mpp, mpu: im.mpu, gross: im.gross, tiles: mt}};
  // разбор уровня (dg): по строке на запись файла, время — независимо от окна wc (01.09 UTC + мс журнала)
  const WC0 = 1788220800000;
  if ((await page.getAttribute('#tr-detail [data-f=review]', 'data-open')) !== '1') { await page.click('#tr-detail [data-f=review] [data-act=status]'); rep.clicks++; await page.waitForTimeout(150); }      // TK-752: блок «Статус» закрыт по умолчанию
  const rv = await page.evaluate(() => [...document.querySelectorAll('#tr-detail [data-f=review] [data-dg]')].map(e => ({role: e.dataset.dg, t: e.textContent})));
  ok(raw.dg && raw.dg.length === 8, 'в файле сделки 8 строк разбора: ' + (raw.dg || []).length);
  eq(rv.length, raw.dg.length, 'строк разбора на странице == dg файла');
  const cnt = r => rv.filter(x => x.role === r).length;
  eq([cnt('touch'), cnt('main_pierce'), cnt('inner'), cnt('age'), cnt('tick'), cnt('first_touch'), cnt('consol')], [2, 1, 1, 1, 1, 1, 1], 'строки разбора по ролям');
  const ft = rv.find(x => x.role === 'first_touch'), cs = rv.find(x => x.role === 'consol'), ag = rv.find(x => x.role === 'age'), tc = rv.filter(x => x.role === 'touch');
  ok(ft && ft.t.includes(fmtMs(WC0 + 5085720000)) && ft.t.includes(fmtMs(WC0 + 5086020000)), 'касание: время первого и последнего из журнала: ' + (ft && ft.t));
  const cd = Object.fromEntries(((raw.dg.find(d => d[0] === 'consol') || [])[4] || '').split(';').map(q => q.split('=')));      // числа проторговки — из файла сделки (окно fk у набора своё: v1-c 30 мин, v1-own 120), время ближайшего закрытия — из журнала
  ok(cs && cd.in_band != null && cs.t.includes('окно ' + cd.window_min + ' мин') && cs.t.includes('в полосе ' + cd.in_band + ' (' + (+cd.share_pct).toFixed(1).replace('.', ',') + ' %)') && cs.t.includes(fmtMin(WC0 + 5086020000)), 'проторговка == строка consol файла (' + JSON.stringify(cd) + '): ' + (cs && cs.t));
  ok(ag && ag.t.includes('659 мин') && ag.t.includes('членов 2') && ag.t.includes(fmtMin(WC0 + 5036520000)), 'возраст набора: ' + (ag && ag.t));
  ok(tc.length === 2 && tc.some(x => x.t.includes(fmtMin(WC0 + 5075220000)) && x.t.includes(fmtMin(WC0 + 5083200000))) && tc.some(x => x.t.includes(fmtMin(WC0 + 5036520000)) && x.t.includes(fmtMin(WC0 + 5047200000))), 'пивоты: экстремум и подтверждение: ' + JSON.stringify(tc));
  const rvh = await page.evaluate(() => document.querySelector('#tr-detail [data-f=review]').getBoundingClientRect().height);
  ok(rvh > 60 && rvh < (W > 640 ? 260 : 420), 'разбор компактный: высота ' + Math.round(rvh));
  // подсказка плитки: метод
  await page.hover('#tr-detail [data-f=metrics] [data-f=mpp]'); await page.waitForTimeout(500);
  const tip = await page.evaluate(() => (document.querySelector('[role=tooltip], [data-radix-popper-content-wrapper]') || {}).textContent || '');
  ok(tip.includes('минутные минимум / максимум') && tip.includes('фактически открытом размере') && tip.includes('до комиссий') && tip.includes('до последнего выхода'), 'подсказка МПП: путь, окно, размер, комиссии: ' + tip.slice(0, 120));

  // ── E. экран
  const over = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  ok(over <= 1, `перелив вправо ${over}`);
  const tb = await page.evaluate(() => [...document.querySelectorAll('#tr-detail [data-f=metrics] > div')].map(e => e.getBoundingClientRect()).map(r => ({l: r.left, r: r.right, w: r.width})));
  ok(tb.every(r => r.r <= W + 1 && r.l >= -1 && r.w > 30), `плитки метрик внутри экрана ${W}: ${JSON.stringify(tb.map(r => [Math.round(r.l), Math.round(r.r)]))}`);
  await page.evaluate(() => document.querySelector('#tr-detail [data-f=metrics]').scrollIntoView({block: 'center'}));
  rep.shots.push(await shot(page, `${out}/tk748-${W}-metrics-${gtc.i}.png`));
  await page.evaluate(() => document.getElementById('tr-detail').scrollIntoView({block: 'start'})); await page.waitForTimeout(300);
  rep.shots.push(await shot(page, `${out}/tk748-${W}-detail-${gtc.i}.png`));
  await ctx.close();

  // ── светлая тема: те же метрики и текст
  { const {ctx: c2, page: p2_} = await newPage('light'); await p2_.click(`table[data-trt] tbody tr[data-i="${gtc.i}"]`); rep.clicks++;
    await p2_.waitForSelector('#tr-detail [data-chart="trade"][data-ready="1"]', {timeout: 20000});
    const t2 = await p2_.evaluate(() => document.getElementById('tr-detail').innerText);
    ok(!t2.includes('Картина до сигнала') && !t2.includes('Lightweight'), 'светлая тема: без убранного текста');
    rep.shots.push(await shot(p2_, `${out}/tk748-${W}-light-${gtc.i}.png`)); await c2.close(); }

  async function shot(pg, f) { await pg.screenshot({path: f}); return f; }
  rep.errorsCount = errs.length;
  fs.writeFileSync(out + '/report.json', JSON.stringify(rep, null, 1));
  rep.fails.forEach(f => console.log('ПРОВАЛ ' + f.slice(0, 400)));
  errs.forEach(e => console.log('ОШИБКА ' + e.slice(0, 200)));
  console.log(JSON.stringify(rep.metrics));
  console.log(`ИТОГ ширина ${W}: проверок ${rep.checks}, кликов ${rep.clicks}, провалов ${rep.fails.length}, ошибок страницы ${errs.length}`);
  await browser.close();
  process.exit(rep.fails.length || errs.length ? 1 : 0);
})().catch(e => { console.error('СБОЙ', e); process.exit(2); });
