// ── «Сделки» (TK-741, В-192; TK-742): вкладка — приложение React + shadcn/ui (tools/p42/trades-app), собранное в trades-app/trades.js и trades.css рядом со страницей.
// Здесь только мост: подгрузка файлов при первом входе на вкладку и общее состояние TR (период, кластер, открытая сделка) с хешем #trades/<период: d30|q3 (TK-805); main|JAN|N1|all — прежние, ведут к d30>/<кластер, 0 — все>[/<№ сделки>].
// Вставляется в tk593_template.html сборкой (tk593_page.py, метка __TRADESJS__). Данные — data/trades/ (tk741_pagedata.py): index.json и <№>.json (минутки сделки).
const TR = {per: 'c5n', cl: 0, open: null, run: ''};      // TK-776 M2: run — пробный прогон «Конструктора» (#trades/<метка>/…: сделки из data/runs/<метка>/trades/); '' — «Сделки» (data/trades/)
const TR_SUB = 'шорт, база без выхода по времени · после комиссий · ' + POS.label + ' · время GMT+4 · кластеры найдены на этих данных';
const TR_PER_IDS = ['c5n', 'k0n', 'b25', 'base', 'd30', 'q3', 'main', 'JAN', 'N1', 'all'], TR_APP_V = /*__TRADESV__*/'';
let trMounted = false, trBoot = null;
const trBase = () => (TR.run ? 'data/runs/' + TR.run + '/trades' : TR.per === 'q3' ? 'data/trades-q3' : TR.per === 'base' ? 'data/trades-base' : TR.per === 'b25' ? 'data/trades-b25' : TR.per === 'c5n' ? 'data/trades-c5n' : TR.per === 'k0n' ? 'data/trades-k0n' : 'data/trades');      // TK-856: база бота 4 %; TK-861: база 2,5 % · плечо 5 (по умолчанию)      // TK-805: период q3 (01.07–30.09) — свой каталог
function trHash() { return '/' + (TR.run || TR.per) + '/' + TR.cl + (TR.open != null ? '/' + TR.open : ''); }
function trParse(b, c, d) {
  TR.run = !b ? 'wk-pa' : b && !TR_PER_IDS.includes(b) && /^[A-Za-z0-9_-]{1,40}$/.test(b) ? b : '';      // В-341: no hash → the current strategy (wick layer wk-pa = one position per coin, 14.10 – 13.11); c5n stays one choice of the strategy dropdown (#trades/c5n/0)
  TR.per = TR_PER_IDS.includes(b) ? b : 'c5n';
  TR.cl = /^\d+$/.test(c || '') ? +c : 0;
  TR.open = /^\d+$/.test(d || '') ? +d : null;
}
function trAssets() {
  if (trBoot) return trBoot;
  const q = TR_APP_V ? '?v=' + TR_APP_V : '';
  // TK-758: опись сделок (index.json) качается сразу, вместе с приложением, а не после его запуска; приложение берёт её из window.P42TradesIdx
  window.P42TradesIdxBase = trBase();
  window.P42TradesIdx = fetch(trBase() + '/index.json', {cache: 'no-cache'}).then(r => { if (!r.ok) throw new Error('index.json: HTTP ' + r.status); return r.json(); });
  window.P42TradesIdx.catch(() => {});
  trBoot = new Promise((ok, no) => {
    const css = document.createElement('link'); css.rel = 'stylesheet'; css.href = 'trades-app/trades.css' + q;
    const js = document.createElement('script'); js.src = 'trades-app/trades.js' + q; js.onload = ok; js.onerror = () => no(new Error('trades-app/trades.js не загрузился'));
    document.head.append(css, js);
  });
  trBoot.catch(() => { trBoot = null; });
  return trBoot;
}
function renderTrades() {
  const root = document.getElementById('trades');
  if (trMounted) { window.P42Trades.sync(); return; }
  if (!root.firstChild) root.append(h('div', {class: 'eq-h'}, [h('h2', {}, 'Сделки'), h('span', {class: 'muted small'}, TR_SUB)]), h('div', {class: 'fan-msg'}, 'загрузка…'));
  trAssets().then(() => {
    if (!trMounted) { trMounted = true; const app = h('div', {id: 'trades-root'}); root.replaceChildren(app); window.P42Trades.mount(app, TR, setHash); }
    else window.P42Trades.sync();
  }).catch(e => { root.replaceChildren(h('div', {class: 'fan-msg'}, 'не загрузилось: ' + (e.message || e))); });
}
// ── «Воронка» (TK-749): свой пакет trades-app/funnel.js + funnel.css (тот же исходник приложения, но отдельная сборка: «Сделки» при выкладке не затрагиваются); данные — data/funnel.json (tk749_report.py), подгружает сам компонент.
let fnMounted = false, fnBoot = null;
function fnAssets() {
  if (fnBoot) return fnBoot;
  fnBoot = new Promise((ok, no) => {
    const css = document.createElement('link'); css.rel = 'stylesheet'; css.href = 'trades-app/funnel.css';
    const js = document.createElement('script'); js.src = 'trades-app/funnel.js'; js.onload = ok; js.onerror = () => no(new Error('trades-app/funnel.js не загрузился'));
    document.head.append(css, js);
  });
  fnBoot.catch(() => { fnBoot = null; });
  return fnBoot;
}
function renderFunnel() {
  const root = document.getElementById('funnel');
  if (fnMounted) return;
  if (!root.firstChild) root.append(h('div', {class: 'fan-msg'}, 'загрузка…'));
  fnAssets().then(() => {
    if (fnMounted) return;
    fnMounted = true;
    const app = h('div', {id: 'funnel-root'});
    root.replaceChildren(app);
    window.P42Funnel.mount(app);
  }).catch(e => { root.replaceChildren(h('div', {class: 'fan-msg'}, 'не загрузилось: ' + (e.message || e))); });
}
