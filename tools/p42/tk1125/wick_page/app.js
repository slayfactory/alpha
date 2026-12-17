// TK-1125 wick page: every trade of the base on charts. No framework, uPlot vendored (vendor/). Times GMT+4. No averages, no totals over coins.
'use strict';
(() => {
const GM = 4 * 3600 * 1000;
const $ = (s, r = document) => r.querySelector(s);
const pad = (n, w = 2) => String(n).padStart(w, '0');
const KIND_RU = {'maker at the target': 'лимит на цели', 'taker at arming': 'тейкер: цель уже пройдена', 'time-out taker': 'тейкер: тайм-аут', 'end of tape': 'конец ленты',
  'cancel-and-exit taker': 'отмена + выход тейкером', 'hard stop taker': 'жёсткий стоп, тейкер'};
const CLS_NAME = ['A', 'B', 'C'];
const CLS_RU = ['A — шпиль со всосом (назад ≥ 80 % за 1 с)', 'B — слом, «в отсечку» (новый диапазон на новом уровне)', 'C — остальное (медленный возврат)'];
const SS = {};                      // state
const S = {month: 0, f: {coin: '', kind: '', res: '', pm: false, thr: 0, wick: false, cls: ''}, sort: 'name', sel: null, cache: new Map(), view: null, more: 300};
try { Object.assign(S.f, JSON.parse(localStorage.getItem('wick-f') || '{}')); } catch (e) {}

function h(tag, attrs, ...kids) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (k === 'class') e.className = v; else if (k === 'html') e.innerHTML = v; else if (k.startsWith('on')) e.addEventListener(k.slice(2), v); else if (v !== false && v != null) e.setAttribute(k, v === true ? '' : v);
  }
  for (const k of kids.flat()) if (k != null && k !== false) e.append(k.nodeType ? k : document.createTextNode(String(k)));
  return e;
}
const dp = ms => { const d = new Date(ms + GM); return {Y: d.getUTCFullYear(), M: d.getUTCMonth() + 1, D: d.getUTCDate(), h: d.getUTCHours(), m: d.getUTCMinutes(), s: d.getUTCSeconds(), ms: d.getUTCMilliseconds()}; };
const fmtDT = (ms, withMs) => { const d = dp(ms); return `${pad(d.D)}.${pad(d.M)}.${d.Y} ${pad(d.h)}:${pad(d.m)}:${pad(d.s)}${withMs ? '.' + pad(d.ms, 3) : ''}`; };
const fmtDM = (ms, withMs) => { const d = dp(ms); return `${pad(d.D)}.${pad(d.M)} ${pad(d.h)}:${pad(d.m)}:${pad(d.s)}${withMs ? '.' + pad(d.ms, 3) : ''}`; };
const fmtUsd = v => (v >= 0 ? '+' : '−') + Math.abs(v).toFixed(2);
const fmtDur = ms => { const a = Math.abs(ms) / 1000; const sg = ms < 0 ? '−' : '+'; return a < 120 ? `${sg}${a.toFixed(a < 10 ? 1 : 0)} с` : a < 7200 ? `${sg}${(a / 60).toFixed(0)} мин` : `${sg}${(a / 3600).toFixed(1)} ч`; };
const fmtP = p => String(parseFloat(p.toPrecision(10)));
const kindRu = k => KIND_RU[k] || k;
const cssv = n => getComputedStyle(document.documentElement).getPropertyValue(n).trim();
const getJSON = async u => { const r = await fetch(u, {cache: 'no-cache'}); if (!r.ok) throw new Error(`${r.status} ${u}`); return r.json(); };

// ------------------------------------------------------------------ data
async function loadLayer(id) {
  const lay = SS.layers.find(l => l.id === id) || SS.layers[0];
  SS.layer = lay;
  const IX = await getJSON('data/' + lay.index);
  SS.IX = IX;
  SS.EP = IX.eps.map((r, i) => ({i, coin: IX.coins[r[0]], start: r[1], month: r[2], hours: r[3], wicks: r[4], nf: r[5], usd: r[6], file: r[7], t0: r[8], t1: r[9], fills: []}));
  SS.FL = IX.fills.map((r, i) => {
    const o = {i}; IX.fill_cols.forEach((c, k) => { o[c] = r[k]; });
    o.tin = o.t_in; o.pin = o.p_in; o.tout = o.t_out; o.pout = o.p_out;
    SS.EP[o.ep].fills.push(o);
    return o;
  });
  SS.coinsM = IX.months.map((m, mi) => [...new Set(SS.EP.filter(e => e.month === mi).map(e => e.coin))].sort());
}
const inMonth = f => SS.EP[f.ep].month === S.month;
function passes(f) {
  const F = S.f;
  if (F.coin && SS.EP[f.ep].coin !== F.coin) return false;
  if (F.kind !== '' && String(f.kind) !== F.kind) return false;
  if (F.res === 'win' && !(f.usd > 0)) return false;
  if (F.res === 'loss' && !(f.usd < 0)) return false;
  if (F.pm && !(f.usd < 0 && f.mfe != null && f.mfe > F.thr)) return false;
  if (F.wick && !f.wick) return false;
  if (F.cls === 'out') { if (f.wick) return false; }
  else if (F.cls === 'U') { if (!(f.wick && f.wcls < 0)) return false; }
  else if (F.cls !== '') { if (!(f.wick && f.wcls === +F.cls)) return false; }
  return true;
}
const monthFills = () => SS.FL.filter(inMonth);
function clsBadge(f) {
  if (!f.wick) return h('span', {class: 'cl O', title: f.dtw == null ? 'ближайшего шпиля той же стороны в пределах часа нет' : `ближайший шпиль той же стороны: ${fmtDur(f.dtw)} от входа`}, 'вне шпиля' + (f.dtw == null ? '' : ` (${fmtDur(f.dtw)})`));
  if (f.wcls < 0) return h('span', {class: 'cl U', title: 'шпиль каталога без класса'}, '?');
  return h('span', {class: 'cl ' + CLS_NAME[f.wcls], title: CLS_RU[f.wcls] + (f.dtw != null ? `; вход ${fmtDur(f.dtw)} от экстремума` : '')}, CLS_NAME[f.wcls]);
}

// ------------------------------------------------------------------ bar, filters
function buildBar() {
  const mb = $('#months'); mb.replaceChildren();
  SS.IX.months.forEach((m, i) => mb.append(h('button', {role: 'tab', 'aria-selected': String(S.month === i), onclick: () => { S.month = i; S.f.coin = ''; buildBar(); route(); }}, m.label)));
  const ls = $('#layer');
  if (SS.layers.length > 1) { ls.hidden = false; ls.replaceChildren(...SS.layers.map(l => h('option', {value: l.id, selected: l.id === SS.layer.id}, l.title))); ls.onchange = async () => { await loadLayer(ls.value); buildBar(); route(); }; } else ls.hidden = true;
  const F = S.f, fb = $('#filters'); fb.replaceChildren();
  const coin = h('select', {id: 'f-coin', onchange: e => { F.coin = e.target.value; chg(); }}, h('option', {value: ''}, 'все монеты'), ...SS.coinsM[S.month].map(c => h('option', {value: c, selected: c === F.coin}, c)));
  const kind = h('select', {onchange: e => { F.kind = e.target.value; chg(); }}, h('option', {value: ''}, 'любой выход'), ...SS.IX.kinds.map((k, i) => h('option', {value: String(i), selected: String(i) === F.kind}, kindRu(k))));
  const res = h('select', {onchange: e => { F.res = e.target.value; chg(); }}, h('option', {value: ''}, 'плюс и минус'), h('option', {value: 'win', selected: F.res === 'win'}, 'только в плюс'), h('option', {value: 'loss', selected: F.res === 'loss'}, 'только в минус'));
  const pm = h('input', {type: 'checkbox', checked: F.pm, onchange: e => { F.pm = e.target.checked; chg(); }});
  const thr = h('input', {type: 'number', min: 0, step: 1, value: F.thr, title: 'лучшая цена за время сделки лучше цены входа не меньше, чем на столько bps (до комиссий); 0 = хоть на что-то', onchange: e => { F.thr = +e.target.value || 0; chg(); }});
  const wick = h('input', {type: 'checkbox', checked: F.wick, onchange: e => { F.wick = e.target.checked; chg(); }});
  const cls = h('select', {onchange: e => { F.cls = e.target.value; chg(); }}, h('option', {value: ''}, 'любой класс'), h('option', {value: '0', selected: F.cls === '0'}, 'A — шпиль со всосом'), h('option', {value: '1', selected: F.cls === '1'}, 'B — слом'), h('option', {value: '2', selected: F.cls === '2'}, 'C — остальное'),
    h('option', {value: 'U', selected: F.cls === 'U'}, 'у шпиля без класса'), h('option', {value: 'out', selected: F.cls === 'out'}, 'вне шпиля'));
  fb.append(coin, kind, res, h('label', {class: 'chk', title: 'сделка была в плюсе по цене (до комиссий), закрылась в минусе'}, pm, 'был в плюсе → закрыт в минус, от', thr, 'bps'),
    h('label', {class: 'chk', title: 'вход не позже 2 с от экстремума шпиля каталога той же стороны'}, wick, 'только у шпиля'), cls,
    h('button', {class: 'btn', onclick: () => { Object.assign(S.f, {coin: '', kind: '', res: '', pm: false, thr: 0, wick: false, cls: ''}); buildBar(); chg(); }}, 'сбросить'), h('span', {class: 'cnt', id: 'cnt'}));
}
function chg() {
  try { localStorage.setItem('wick-f', JSON.stringify(S.f)); } catch (e) {}
  if (S.view && S.view.refresh) S.view.refresh(); else route();
  const fc = $('#f-coin'); if (fc && fc.value !== S.f.coin) fc.value = S.f.coin;
}
const setCnt = t => { const c = $('#cnt'); if (c) c.textContent = t; };

// ------------------------------------------------------------------ router
function route() {
  if (S.view && S.view.destroy) S.view.destroy();
  S.view = null; S.sel = null;
  const [path, qs] = (location.hash.slice(1) || '/').split('?');
  const q = new URLSearchParams(qs || '');
  const p = path.split('/').filter(Boolean);
  const app = $('#app'); app.replaceChildren();
  if (p[0] === 'e') return viewEpisode(app, +p[1], q.get('f') != null ? +q.get('f') : null);
  if (p[0] === 'c') return viewCoin(app, decodeURIComponent(p[1]));
  return viewHome(app);
}
function sidebar(active) {
  const rows = SS.coinsM[S.month].map(c => {
    const fl = monthFills().filter(f => SS.EP[f.ep].coin === c && passes0(f)), usd = fl.reduce((a, f) => a + f.usd, 0);
    return {c, n: fl.length, usd};
  }).filter(r => r.n > 0 || !hasFilters());
  rows.sort(S.sort === 'usd' ? (a, b) => a.usd - b.usd : S.sort === 'n' ? (a, b) => b.n - a.n : (a, b) => a.c.localeCompare(b.c));
  const sh = h('div', {class: 'sh'}, 'порядок:', ...[['name', 'имя'], ['n', 'сделки'], ['usd', '$']].map(([k, t]) => h('a', {class: S.sort === k ? 'on' : '', onclick: () => { S.sort = k; rerenderSide(); }}, t)));
  const box = h('nav', {class: 'side', id: 'side'}, sh, h('a', {class: 'coin' + (active === '' ? ' on' : ''), href: '#/'}, h('span', {}, 'все сделки месяца')),
    ...rows.map(r => h('a', {class: 'coin' + (active === r.c ? ' on' : ''), href: '#/c/' + encodeURIComponent(r.c)}, h('span', {}, r.c), h('span', {class: 'muted'}, `${r.n} · `, h('span', {class: r.usd >= 0 ? 'pos' : 'neg'}, fmtUsd(r.usd))))));
  box.dataset.active = active;
  return box;
}
function passes0(f) { return passes(f); }
const hasFilters = () => { const F = S.f; return !!(F.kind !== '' || F.res || F.pm || F.wick || F.cls !== ''); };
function rerenderSide() { const old = $('#side'); if (old) old.replaceWith(sidebar(old.dataset.active)); }
function note() {
  return h('div', {class: 'note'}, 'Времена GMT+4. $ — позиция 500 $, комиссии учтены (мейкер 1,4 bps, тейкер 3,5 bps за ногу). Суммы — только по одной монете или одному эпизоду; средних нет. Эпизод относится к месяцу по первой сделке. ',
    '«У шпиля» — вход не позже 2 с от экстремума шпиля каталога той же стороны; иначе «вне шпиля» (в скобках — расстояние до ближайшего шпиля той же стороны, если он в пределах часа). ',
    'Класс шпиля (A — шпиль со всосом, B — слом, C — остальное) известен только через 60–300 с после шпиля: это метка задним числом, а не то, что стратегия знала в момент входа.');
}

// ------------------------------------------------------------------ tables
function fillRow(f, opt = {}) {
  const e = SS.EP[f.ep], tr = h('tr', {class: 'fill' + (opt.dim ? ' dim' : ''), 'data-fi': f.i, onclick: () => opt.onclick ? opt.onclick(f) : (location.hash = `#/e/${f.ep}?f=${f.i}`)},
    opt.coin ? h('td', {class: 'l'}, e.coin) : null,
    h('td', {class: 'l'}, fmtDM(f.tin, true)),
    h('td', {class: f.side > 0 ? 'buy' : 'sell'}, f.side > 0 ? 'покупка' : 'продажа'),
    h('td', {}, f.rung), h('td', {}, fmtP(f.pin)), h('td', {}, f.pct.toFixed(1) + ' %'),
    h('td', {}, fmtDM(f.tout, true)), h('td', {}, fmtP(f.pout)), h('td', {class: 'l'}, kindRu(SS.IX.kinds[f.kind])),
    h('td', {class: f.usd >= 0 ? 'pos' : 'neg'}, fmtUsd(f.usd)),
    h('td', {title: 'лучшая цена за время сделки против цены входа, bps до комиссий'}, f.mfe == null ? '' : f.mfe.toFixed(1)),
    h('td', {title: 'худшая цена за время сделки против цены входа, bps'}, f.mae == null ? '' : f.mae.toFixed(1)),
    h('td', {class: 'l'}, clsBadge(f)),
    h('td', {title: 'контроль: $ пересчитан из двух цен и комиссий до цента; на ленте есть сделка в ту же миллисекунду входа и выхода'}, (f.ok_usd ? '✓' : '✗') + ((f.ok_t & 3) === 3 ? '✓' : '✗')));
  return tr;
}
function fillTable(fills, opt = {}) {
  const th = (t, c, tt) => h('th', {class: c || '', title: tt || ''}, t);
  return h('div', {class: 'tw'}, h('table', {}, h('thead', {}, h('tr', {}, opt.coin ? th('монета', 'l') : null, th('вход (GMT+4)', 'l'), th('сторона'), th('лимит'), th('цена входа'), th('от центра'), th('выход'), th('цена выхода'), th('вид выхода', 'l'), th('$'), th('в плюс, bps', '', 'лучшая цена за время сделки против входа, до комиссий'), th('против, bps'), th('шпиль', 'l'), th('✓', '', '$ пересчитан / лента'))),
    h('tbody', {}, fills.map(f => fillRow(f, {coin: opt.coin, dim: opt.dim ? !passes(f) : false, onclick: opt.onclick})))));
}

// ------------------------------------------------------------------ home
function viewHome(app) {
  const main = h('div', {class: 'main'});
  app.append(h('div', {class: 'layout'}, sidebar(''), main));
  const render = () => {
    main.replaceChildren();
    let fl = monthFills().filter(passes);
    const sortSel = h('select', {onchange: e => { S.tsort = e.target.value; render(); }}, ...[['t', 'по времени входа'], ['usd', 'по $, сначала убытки'], ['usd-', 'по $, сначала прибыли'], ['mfe', 'по «в плюс», bps']].map(([k, t]) => h('option', {value: k, selected: (S.tsort || 't') === k}, t)));
    const ts = S.tsort || 't';
    fl = fl.slice().sort(ts === 'usd' ? (a, b) => a.usd - b.usd : ts === 'usd-' ? (a, b) => b.usd - a.usd : ts === 'mfe' ? (a, b) => (b.mfe || 0) - (a.mfe || 0) : (a, b) => a.tin - b.tin);
    setCnt(`${fl.length} сделок`);
    main.append(h('h1', {}, 'Все сделки месяца ' + SS.IX.months[S.month].label), h('div', {class: 'sub'}, `${SS.layer.title} · по фильтрам: ${fl.length} сделок. Клик по строке — график эпизода с этой сделкой. `, 'Порядок: ', sortSel), note());
    const shown = fl.slice(0, S.more);
    main.append(fillTable(shown, {coin: true}));
    if (fl.length > shown.length) main.append(h('p', {}, h('button', {class: 'btn', onclick: () => { S.more += 500; render(); }}, `показать ещё (осталось ${fl.length - shown.length})`)));
  };
  S.view = {refresh: () => { rerenderSide(); render(); }};
  render();
}

// ------------------------------------------------------------------ coin
function viewCoin(app, coin) {
  const main = h('div', {class: 'main'});
  app.append(h('div', {class: 'layout'}, sidebar(coin), main));
  const render = () => {
    main.replaceChildren();
    const eps = SS.EP.filter(e => e.coin === coin && e.month === S.month).sort((a, b) => a.start - b.start);
    const all = eps.flatMap(e => e.fills), sel = all.filter(passes), usd = sel.reduce((a, f) => a + f.usd, 0);
    setCnt(`${coin}: ${sel.length} из ${all.length} сделок`);
    main.append(h('h1', {}, coin), h('div', {class: 'sub'}, `${SS.IX.months[S.month].label}: эпизодов ${eps.length}, сделок по фильтрам ${sel.length} из ${all.length}, итог по монете `, h('b', {class: usd >= 0 ? 'pos' : 'neg'}, fmtUsd(usd) + ' $')), note());
    for (const e of eps) {
      const fl = e.fills.filter(passes), eu = fl.reduce((a, f) => a + f.usd, 0), w = fl.filter(f => f.usd > 0).length, l = fl.filter(f => f.usd < 0).length;
      main.append(h('div', {class: 'eph'}, h('b', {}, h('a', {href: e.nf ? `#/e/${e.i}` : null}, 'эпизод с ' + fmtDT(e.start))), h('span', {class: 'muted'}, `вооружено ${e.hours.toFixed(1)} ч · шпилей ${e.wicks} · сделок ${fl.length} из ${e.nf}${fl.length ? ` (плюс ${w}, минус ${l})` : ''}`),
        e.nf ? h('span', {class: eu >= 0 ? 'pos' : 'neg'}, fmtUsd(eu) + ' $') : h('span', {class: 'muted'}, 'сделок не было')));
      if (fl.length) main.append(fillTable(fl));
    }
  };
  S.view = {refresh: () => { rerenderSide(); render(); }};
  render();
}

// ------------------------------------------------------------------ episode
async function loadEp(file) {
  if (S.cache.has(file)) return S.cache.get(file);
  const p = (async () => {
    const r = await fetch('data/' + file, {cache: 'no-cache'});
    if (!r.ok) throw new Error(`${r.status} ${file}`);
    if (typeof DecompressionStream === 'undefined') throw new Error('браузер без DecompressionStream (нужен Chrome 80+, Firefox 113+, Safari 16.4+)');
    const buf = await new Response(r.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer();
    const dv = new DataView(buf), jl = dv.getUint32(0, true);
    const meta = JSON.parse(new TextDecoder().decode(new Uint8Array(buf, 4, jl)));
    let pos = 4 + jl; pos += (8 - pos % 8) % 8;
    const A = {};
    for (const [name, dt, cnt, delta] of meta.arrays) {
      const w = dt === 'i8' ? 8 : 4, sl = buf.slice(pos, pos + cnt * w); pos += cnt * w;
      const a = dt === 'i8' ? Float64Array.from(new BigInt64Array(sl), Number) : Float64Array.from(new Int32Array(sl));
      if (delta) { let acc = 0; for (let i = 0; i < cnt; i++) { acc += a[i]; a[i] = acc; } }
      A[name] = a;
    }
    const n = meta.n, x = new Float64Array(n), last = new Float64Array(n), hi = new Float64Array(n), lo = new Float64Array(n), c = new Float64Array(n), sg = new Float64Array(n);
    for (let i = 0; i < n; i++) { x[i] = meta.t0 / 1000 + i; last[i] = A.last[i] * meta.unit; hi[i] = last[i] + A.up[i] * meta.unit; lo[i] = last[i] - A.dn[i] * meta.unit; c[i] = A.c[i] * meta.cu; sg[i] = A.sg[i] * meta.su; }
    return {meta, n, x, last, hi, lo, c, sg};
  })();
  S.cache.set(file, p);
  p.catch(() => S.cache.delete(file));
  return p;
}
function viewEpisode(app, ei, f0) {
  const E = SS.EP[ei];
  if (!E) { app.append(h('p', {class: 'pad'}, 'нет такого эпизода')); return; }
  if (E.month !== S.month) { S.month = E.month; buildBar(); }
  const main = h('div', {class: 'main'});
  app.append(h('div', {class: 'layout'}, sidebar(E.coin), main));
  const prev = SS.EP.filter(e => e.coin === E.coin && e.month === E.month && e.nf && e.start < E.start).pop(), next = SS.EP.filter(e => e.coin === E.coin && e.month === E.month && e.nf && e.start > E.start).sort((a, b) => a.start - b.start)[0];
  const usd = E.fills.reduce((a, f) => a + f.usd, 0);
  const chartBox = h('div', {class: 'chartbox'}, h('div', {class: 'pad muted'}, 'Загрузка ленты эпизода…'));
  const info = h('div', {class: 'info muted'}, 'Клик по сделке (в таблице или на графике) — приблизить к ней. Колесо — масштаб по времени, перетаскивание — сдвиг, двойной клик — весь эпизод.');
  const tools = h('div', {class: 'tools'});
  const tableBox = h('div', {});
  main.append(h('div', {class: 'sub'}, h('a', {href: '#/c/' + encodeURIComponent(E.coin)}, '← ' + E.coin), prev ? [' · ', h('a', {href: '#/e/' + prev.i}, '← прошлый эпизод')] : null, next ? [' · ', h('a', {href: '#/e/' + next.i}, 'следующий эпизод →')] : null),
    h('h1', {}, `${E.coin} · эпизод с ${fmtDT(E.start)}`), h('div', {class: 'sub'}, `вооружено ${E.hours.toFixed(1)} ч · шпилей ${E.wicks} · сделок ${E.nf} · итог эпизода `, h('b', {class: usd >= 0 ? 'pos' : 'neg'}, fmtUsd(usd) + ' $')),
    tools, chartBox, h('div', {class: 'legend', html: `<span><i style="border-color:#60a5fa"></i>цена: последняя за секунду, серая лента — минимум и максимум каждой секунды</span><span><i style="border-color:#f59e0b"></i>центр (Калман ядра)</span><span><i style="border-color:#f59e0b;border-top-style:dotted"></i>полоса ±1 MAD-σ</span><span><i style="border-color:var(--buy)"></i>лимиты на покупку 1–5</span><span><i style="border-color:var(--sell)"></i>лимиты на продажу 1–5</span><span>▲ вход покупки, ▼ вход продажи, линия вход → выход: зелёная — плюс, красная — минус</span><span>◆ шпиль каталога (A / B / C)</span><span>полоска сверху: вооружено (синяя — окно с ордерами и сделками, серая — окно без сделок)</span>`}),
    info, h('div', {class: 'note'}, 'Центр и σ внутри вооружённых окон — значения ядра (фильтр окна стартует за 2 ч до окна); вне окон — тот же фильтр от начала ленты эпизода, на стыке возможен скачок. Лимиты рисуются только в окнах, где были сделки: уровень = центр ∓ глубина × σ, округлён до тика, как в ядре.'), tableBox, note());
  let chart = null;
  const rows = () => E.fills.slice().sort((a, b) => a.tin - b.tin);
  const renderTable = () => {
    tableBox.replaceChildren(fillTable(rows(), {dim: true, onclick: f => select(f.i, true)}));
    const sel = E.fills.filter(passes); setCnt(`в эпизоде ${sel.length} из ${E.nf} сделок по фильтрам`);
    if (S.sel != null) { const tr = tableBox.querySelector(`tr[data-fi="${S.sel}"]`); if (tr) tr.classList.add('sel'); }
  };
  function select(fi, zoom) {
    S.sel = fi; const f = SS.FL[fi];
    tableBox.querySelectorAll('tr.sel').forEach(r => r.classList.remove('sel'));
    const tr = tableBox.querySelector(`tr[data-fi="${fi}"]`); if (tr) { tr.classList.add('sel'); }
    info.classList.remove('muted');
    info.replaceChildren(h('div', {}, h('b', {class: f.side > 0 ? 'buy' : 'sell'}, f.side > 0 ? 'Покупка' : 'Продажа'), ` · лимит ${f.rung} · вход ${fmtDT(f.tin, true)} по ${fmtP(f.pin)} (${f.pct.toFixed(1)} % от центра) → ${kindRu(SS.IX.kinds[f.kind])} ${fmtDT(f.tout, true)} по ${fmtP(f.pout)} · держали ${((f.tout - f.tin) / 1000).toFixed(1)} с · `, h('b', {class: f.usd >= 0 ? 'pos' : 'neg'}, fmtUsd(f.usd) + ' $')),
      h('div', {class: 'muted'}, `лучшая цена за время сделки ${f.mfe == null ? '—' : f.mfe.toFixed(1)} bps в плюс, худшая ${f.mae == null ? '—' : f.mae.toFixed(1)} bps против входа (до комиссий) · шпиль: `, clsBadge(f)));
    if (chart) { if (zoom) chart.zoomTo(f.tin / 1000 - 90, f.tout / 1000 + 90); chart.redraw(); }
    if (tr && zoom) tr.scrollIntoView({block: 'nearest'});
  }
  renderTable();
  S.view = {refresh: () => { renderTable(); rerenderSide(); if (chart) chart.redraw(); }, destroy: () => { if (chart) chart.destroy(); window.removeEventListener('resize', onResize); }};
  const onResize = () => { if (chart) chart.resize(); };
  window.addEventListener('resize', onResize);
  loadEp(E.file).then(D => {
    chartBox.replaceChildren();
    chart = mkChart(chartBox, D, E, select, tools); S.chart = chart;
    if (f0 != null && SS.FL[f0] && SS.FL[f0].ep === E.i) select(f0, true); else chart.fitFills();
  }).catch(err => { chartBox.replaceChildren(h('div', {class: 'pad neg'}, 'Не загрузилась лента эпизода: ' + err.message)); });
}

// ------------------------------------------------------------------ chart
function mkChart(box, D, E, select, tools) {
  const meta = D.meta, n = D.n, T0 = meta.t0 / 1000, dpr = () => window.devicePixelRatio || 1;
  const dec = Math.max(0, Math.ceil(-Math.log10(meta.tick) - 1e-9));
  const fmtAx = v => v == null ? '' : v.toFixed(dec + 1);
  const flags = {rungs: true, band: true, wicks: true};
  const hits = [];
  const full = [T0, T0 + n - 1];
  const fills = E.fills;
  const wins = meta.windows;
  const col = {mfg: cssv('--mfg'), grid: cssv('--border'), buy: cssv('--buy'), sell: cssv('--sell'), pos: cssv('--pos'), neg: cssv('--neg'), acc: cssv('--accent'), fg: cssv('--fg'), cls: [cssv('--cA'), cssv('--cB'), cssv('--cC')]};
  const yRange = (u, mn, mx) => { let sp = mx - mn; if (!(sp > 0)) sp = Math.abs(mx) * 1e-4 || meta.tick; return [mn - sp * 0.06, mx + sp * 0.06]; };
  const opts = {
    width: Math.max(480, box.clientWidth - 14), height: 470, tzDate: ts => uPlot.tzDate(new Date(ts * 1e3), 'Etc/GMT-4'),
    scales: {x: {time: true, range: (u, a, b) => [a, b]}, y: {range: yRange}},
    axes: [{stroke: col.mfg, grid: {stroke: col.grid, width: 1}, ticks: {stroke: col.grid}, space: 80, values: (u, vs) => { const sp = u.scales.x.max - u.scales.x.min; return vs.map(v => { const d = dp(v * 1000); const hm = `${pad(d.h)}:${pad(d.m)}`, dm = `${pad(d.D)}.${pad(d.M)}`; return sp < 900 ? `${hm}:${pad(d.s)}` : sp < 172800 ? (d.h === 0 && d.m === 0 ? dm : hm) : `${dm} ${hm}`; }); }},
      {stroke: col.mfg, grid: {stroke: col.grid, width: 1}, ticks: {stroke: col.grid}, size: 92, values: (u, vs) => vs.map(fmtAx)}],
    cursor: {drag: {x: false, y: false}, points: {show: false}},
    legend: {live: true},
    series: [{label: 'время GMT+4'},
      {label: 'мин за сек', stroke: 'rgba(148,163,184,.55)', width: 1, points: {show: false}, value: (u, v) => v == null ? '—' : fmtP(v)},
      {label: 'макс за сек', stroke: 'rgba(148,163,184,.55)', width: 1, points: {show: false}, value: (u, v) => v == null ? '—' : fmtP(v)},
      {label: 'последняя цена', stroke: '#60a5fa', width: 1.3, points: {show: false}, value: (u, v) => v == null ? '—' : fmtP(v)},
      {label: 'центр (Калман)', stroke: '#f59e0b', width: 1.2, points: {show: false}, value: (u, v) => v == null ? '—' : fmtP(v)}],
    bands: [{series: [2, 1], fill: 'rgba(148,163,184,.28)'}],
    hooks: {draw: [drawLayer]},
  };
  const u = new uPlot(opts, [D.x, D.lo, D.hi, D.last, D.c], box);
  const over = u.over;
  function ix(sec) { return Math.round(sec - T0); }
  function drawLayer(u) {
    const ctx = u.ctx, bb = u.bbox, d = dpr();
    hits.length = 0;
    ctx.save(); ctx.beginPath(); ctx.rect(bb.left, bb.top, bb.width, bb.height); ctx.clip();
    const xmin = u.scales.x.min, xmax = u.scales.x.max, i0 = Math.max(0, Math.floor(xmin - T0)), i1 = Math.min(n - 1, Math.ceil(xmax - T0));
    const X = i => u.valToPos(T0 + i, 'x', true), Y = v => u.valToPos(v, 'y', true);
    const step = Math.max(1, Math.floor((i1 - i0) / (bb.width / d * 1.2)));
    // armed bar
    for (const w of wins) for (const [a0, a1] of w.armed) {
      const xa = u.valToPos(a0 / 1000, 'x', true), xb = u.valToPos(a1 / 1000, 'x', true);
      ctx.fillStyle = w.traded ? col.acc : 'rgba(148,163,184,.55)'; ctx.fillRect(xa, bb.top, Math.max(1, xb - xa), 5 * d);
    }
    // band and ladder of windows with fills, on their armed seconds
    for (const w of wins) {
      if (!w.traded) continue;
      for (const [a0, a1] of w.armed) {
        const ia = Math.max(i0, ix(a0 / 1000)), ib = Math.min(i1, ix(a1 / 1000) - 1);
        if (ib <= ia) continue;
        if (flags.band) {
          ctx.beginPath();
          let first = true;
          for (let i = ia; i <= ib; i += step) { const x = X(i), y = Y(D.c[i] + D.sg[i]); if (first) { ctx.moveTo(x, y); first = false; } else ctx.lineTo(x, y); }
          for (let i = ib; i >= ia; i -= step) ctx.lineTo(X(i), Y(D.c[i] - D.sg[i]));
          ctx.closePath(); ctx.fillStyle = 'rgba(245,158,11,.10)'; ctx.fill();
        }
        if (flags.rungs) for (let k = 0; k < 5; k++) for (const sd of [1, -1]) {
          ctx.beginPath(); ctx.strokeStyle = sd > 0 ? col.buy : col.sell; ctx.globalAlpha = 0.75; ctx.lineWidth = Math.max(1, 0.9 * d);
          let first = true, lx = 0, ly = 0;
          for (let i = ia; i <= ib; i += step) {
            const raw = D.c[i] - sd * w.lad[k] * D.sg[i], L = sd > 0 ? Math.floor(raw / w.tick + 1e-9) * w.tick : Math.ceil(raw / w.tick - 1e-9) * w.tick;
            const x = X(i), y = Y(L); if (first) { ctx.moveTo(x, y); first = false; } else ctx.lineTo(x, y); lx = x; ly = y;
          }
          ctx.stroke(); ctx.globalAlpha = 1;
          if (!first && lx > bb.left && lx < bb.left + bb.width && ly > bb.top && ly < bb.top + bb.height) { ctx.fillStyle = sd > 0 ? col.buy : col.sell; ctx.font = `${10 * d}px sans-serif`; ctx.fillText(String(k + 1), lx - 10 * d, ly - 2 * d); }
        }
      }
    }
    // wicks of the catalogue
    if (flags.wicks) for (const wk of meta.wicks) {
      const sec = wk.t / 1000; if (sec < xmin - 5 || sec > xmax + 5) continue;
      const x = u.valToPos(sec, 'x', true), y = Y(wk.px), cc = wk.cls >= 0 ? col.cls[wk.cls] : '#71717a';
      ctx.fillStyle = cc; ctx.beginPath(); const r = 5 * d; ctx.moveTo(x, y - r); ctx.lineTo(x + r, y); ctx.lineTo(x, y + r); ctx.lineTo(x - r, y); ctx.closePath(); ctx.fill();
      ctx.font = `bold ${11 * d}px sans-serif`; ctx.fillText(wk.cls >= 0 ? CLS_NAME[wk.cls] : '?', x + 7 * d, y + (wk.side > 0 ? 14 * d : -6 * d));
    }
    // trades: line entry -> exit by the sign of $, markers
    for (const f of fills) {
      const on = passes(f), sel = S.sel === f.i;
      if (f.tout / 1000 < xmin - 1 || f.tin / 1000 > xmax + 1) continue;
      const xa = u.valToPos(f.tin / 1000, 'x', true), ya = Y(f.pin), xb = u.valToPos(f.tout / 1000, 'x', true), yb = Y(f.pout), pc = f.usd >= 0 ? col.pos : col.neg;
      ctx.globalAlpha = on ? 1 : 0.2;
      ctx.strokeStyle = pc; ctx.lineWidth = (sel ? 3.5 : 1.6) * d; ctx.beginPath(); ctx.moveTo(xa, ya); ctx.lineTo(xb, yb); ctx.stroke();
      const r = (sel ? 8 : 5.5) * d;
      ctx.fillStyle = f.side > 0 ? col.buy : col.sell; ctx.beginPath();
      if (f.side > 0) { ctx.moveTo(xa, ya - r); ctx.lineTo(xa + r, ya + r * 0.8); ctx.lineTo(xa - r, ya + r * 0.8); } else { ctx.moveTo(xa, ya + r); ctx.lineTo(xa + r, ya - r * 0.8); ctx.lineTo(xa - r, ya - r * 0.8); }
      ctx.closePath(); ctx.fill();
      ctx.strokeStyle = pc; ctx.lineWidth = 1.6 * d; const q = r * 0.7; ctx.beginPath(); ctx.moveTo(xb - q, yb - q); ctx.lineTo(xb + q, yb + q); ctx.moveTo(xb - q, yb + q); ctx.lineTo(xb + q, yb - q); ctx.stroke();
      if (sel) { ctx.strokeStyle = col.fg; ctx.lineWidth = 1.5 * d; ctx.beginPath(); ctx.arc(xa, ya, r * 1.5, 0, 6.3); ctx.stroke(); ctx.beginPath(); ctx.arc(xb, yb, r * 1.3, 0, 6.3); ctx.stroke(); }
      ctx.globalAlpha = 1;
      if (on) { hits.push({x: xa / d - bb.left / d, y: ya / d - bb.top / d, f}); hits.push({x: xb / d - bb.left / d, y: yb / d - bb.top / d, f}); }
    }
    ctx.restore();
  }
  function setX(a, b) {
    const span = Math.max(3, b - a), full_ = full[1] - full[0];
    let lo = a, hi = a + span;
    if (span >= full_) { lo = full[0]; hi = full[1]; } else { if (lo < full[0]) { lo = full[0]; hi = lo + span; } if (hi > full[1]) { hi = full[1]; lo = hi - span; } }
    u.setScale('x', {min: lo, max: hi});
  }
  const api = {
    zoomTo: (a, b) => setX(Math.max(a, full[0]), Math.min(b, full[1])),
    fitFills: () => { if (!fills.length) return api.zoomTo(full[0], full[1]); api.zoomTo(Math.min(...fills.map(f => f.tin)) / 1000 - 120, Math.max(...fills.map(f => f.tout)) / 1000 + 120); },
    scale: () => [u.scales.x.min, u.scales.x.max], redraw: () => u.redraw(false), destroy: () => u.destroy(), resize: () => u.setSize({width: Math.max(480, box.clientWidth - 14), height: 470}),
  };
  // wheel zoom around the cursor, drag pan, click on a trade, double click = whole episode
  over.addEventListener('wheel', e => {
    e.preventDefault();
    const rect = over.getBoundingClientRect(), xv = u.posToVal(e.clientX - rect.left, 'x'), mn = u.scales.x.min, mx = u.scales.x.max, k = e.deltaY < 0 ? 0.8 : 1.25;
    setX(xv - (xv - mn) * k, xv + (mx - xv) * k);
  }, {passive: false});
  over.addEventListener('mousedown', e => {
    if (e.button !== 0) return;
    const x0 = e.clientX, mn = u.scales.x.min, mx = u.scales.x.max, w = over.clientWidth; let moved = false;
    const rect = over.getBoundingClientRect(), cx = e.clientX - rect.left, cy = e.clientY - rect.top;
    const mv = ev => { const dx = ev.clientX - x0; if (Math.abs(dx) > 3) moved = true; if (moved) { const dv = dx / w * (mx - mn); setX(mn - dv, mx - dv); } };
    const up = () => { window.removeEventListener('mousemove', mv); window.removeEventListener('mouseup', up); if (!moved) hit(cx, cy); };
    window.addEventListener('mousemove', mv); window.addEventListener('mouseup', up);
  });
  over.addEventListener('dblclick', () => api.zoomTo(full[0], full[1]));
  function hit(cx, cy) {
    let best = null, bd = 14 * 14;
    for (const q of hits) { const d2 = (q.x - cx) ** 2 + (q.y - cy) ** 2; if (d2 < bd) { bd = d2; best = q.f; } }
    if (!best) {                                         // the line entry -> exit
      for (const f of fills) {
        if (!passes(f)) continue;
        const ax = u.valToPos(f.tin / 1000, 'x'), ay = u.valToPos(f.pin, 'y'), bx = u.valToPos(f.tout / 1000, 'x'), by = u.valToPos(f.pout, 'y');
        const dx = bx - ax, dy = by - ay, l2 = dx * dx + dy * dy || 1, t = Math.max(0, Math.min(1, ((cx - ax) * dx + (cy - ay) * dy) / l2)), d2 = (ax + t * dx - cx) ** 2 + (ay + t * dy - cy) ** 2;
        if (d2 < 49 && d2 < bd) { bd = d2; best = f; }
      }
    }
    if (best) select(best.i, true);
  }
  // toolbar
  const btn = (t, fn, title) => h('button', {class: 'btn', title: title || '', onclick: fn}, t);
  const span = () => u.scales.x.max - u.scales.x.min;
  const chk = (t, k) => h('label', {class: 'chk'}, h('input', {type: 'checkbox', checked: flags[k], onchange: e => { flags[k] = e.target.checked; u.redraw(false); }}), t);
  tools.replaceChildren(btn('весь эпизод', () => api.zoomTo(full[0], full[1])), btn('все сделки', api.fitFills), btn('−', () => { const m = (u.scales.x.min + u.scales.x.max) / 2; setX(m - span(), m + span()); }, 'отдалить'), btn('+', () => { const m = (u.scales.x.min + u.scales.x.max) / 2; setX(m - span() / 4, m + span() / 4); }, 'приблизить'),
    btn('←', () => setX(u.scales.x.min - span() / 2, u.scales.x.max - span() / 2)), btn('→', () => setX(u.scales.x.min + span() / 2, u.scales.x.max + span() / 2)),
    chk('лимиты', 'rungs'), chk('полоса σ', 'band'), chk('шпили', 'wicks'),
    h('span', {class: 'muted'}, `лента: ${n} с, 1 секунда = мин / макс / последняя; фильтры сверху гасят сделки, не подходящие под них`));
  return api;
}

const fitBar = () => document.documentElement.style.setProperty('--barh', ($('.bar').offsetHeight + 4) + 'px');

// ------------------------------------------------------------------ start
async function init() {
  try {
    SS.layers = await getJSON('data/layers.json');
    let id = 'base'; try { id = localStorage.getItem('wick-layer') || 'base'; } catch (e) {}
    await loadLayer(id);
  } catch (e) { $('#app').replaceChildren(h('p', {class: 'pad neg'}, 'Данные не загрузились: ' + e.message)); return; }
  const th = $('#theme'); th.onclick = () => { const d = document.documentElement.classList.toggle('dark'); try { localStorage.setItem('p42-theme', d ? 'dark' : 'light'); } catch (e) {} route(); };
  const ck = SS.IX.checks || {};
  $('#foot').textContent = `${SS.layer.title} · собрано ${SS.IX.built} UTC · источник ${SS.IX.source.fills} (md5 ${SS.IX.source.md5.slice(0, 8)}) · проверки: $ пересчитан до цента ${ck.usd_to_the_cent}/${ck.fills}, на ленте есть сделка в миллисекунду входа ${ck.tape_print_at_entry_ms}/${ck.fills} и выхода ${ck.tape_print_at_exit_ms}/${ck.fills}`;
  window.__wick = {S, SS};
  buildBar();
  fitBar();
  window.addEventListener('resize', fitBar);
  window.addEventListener('hashchange', route);
  route();
}
init();
})();
