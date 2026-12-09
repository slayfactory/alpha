// TK-776b: граф стратегии v1 (S0) — форма файла TK-776a (docs/findings/p42-graph-v1-2026-11-29.md): макроблоки = группы ключей движка, значения — в единицах строки ключей.
import {keys as CAT_KEYS} from './catalog.json';

export type Val = number | string | boolean | null;
export type Col = 'ind' | 'sens' | 'act';
export type Block = {id: string; kind: string; in?: string[]; p: Record<string, Val>; title?: string; ui?: unknown};
export type Graph = {v: 1; name: string; side?: string; src?: {keys?: string}; ind: Block[]; sens: Block[]; act: Block[]; ui?: {layout?: string}};
export type KeyMeta = {key: string; val: string; unit: string; note: string; allowed: string; inrun: boolean};
export const COLS: Col[] = ['ind', 'sens', 'act'];
const K = (block: string): string[] => CAT_KEYS.filter(r => r.block === block).map(r => r.key);

// вид блока → слой, имя, ключи, провода выгрузки; ключи блока — из каталога движка (TK-804: src/breakout/keys.tsv → `alpha breakout keys --json`), не копией
// page — вид только страницы (V1-P: источники единицы, кроме NATR): движку v1 не уходит, опускается в ключ ug / ue (lower)
type Kind = {col: Col; t: string; keys: string[]; in: string[]; off?: (p: Record<string, Val>) => boolean; page?: boolean};
const z = (v: Val) => v == null || v === '' || v === 0 || v === '0' || v === false;
export const KINDS: Record<string, Kind> = {
  levels: {col: 'ind', t: 'Уровни пивотов', in: [], keys: K('levels')},
  natr: {col: 'ind', t: 'NATR', in: [], keys: K('natr')},
  atrw: {col: 'ind', t: 'ATR Wilder', in: [], keys: ['atrw_p'], page: true},
  bbw: {col: 'ind', t: 'Ширина Боллинджера', in: [], keys: ['bbw_n', 'bbw_k'], page: true},
  rng: {col: 'ind', t: 'Диапазон N минут', in: [], keys: ['rng_n'], page: true},
  turnover: {col: 'ind', t: 'Оборот', in: [], keys: []},
  live: {col: 'sens', t: 'Живость', in: ['natr', 'turnover'], keys: K('live'), off: p => z(p.natr_min) && z(p.t1h) && z(p.t24) && z(p.vx)},
  squeeze: {col: 'sens', t: 'Сжатие волатильности', in: [], keys: K('squeeze'), off: p => z(p.nq)},
  hours: {col: 'sens', t: 'Час суток', in: [], keys: K('hours'), off: p => z(p.hw)},
  zone: {col: 'sens', t: 'Зона входа', in: ['levels'], keys: K('zone')},
  fresh: {col: 'sens', t: 'Окно от пивота', in: ['levels'], keys: K('fresh'), off: p => z(p.fw) && z(p.fx) && z(p.fm) && z(p.fh)},
  consol: {col: 'sens', t: 'Проторговка у уровня', in: ['levels'], keys: K('consol'), off: p => z(p.fq)},
  approach: {col: 'sens', t: 'Подход к уровню', in: ['levels'], keys: K('approach'), off: p => z(p.ap) && z(p.ra)},
  weak: {col: 'sens', t: 'Сигнал · слабый пробой', in: ['levels'], keys: K('weak'), off: p => z(p.kc) && z(p.ov)},
  feature: {col: 'sens', t: 'Фильтр по признаку', in: [], keys: K('feature'), off: p => z(p.fa)},
  kill_level: {col: 'act', t: 'Убийцы уровня', in: ['levels', 'natr'], keys: K('kill_level'), off: p => z(p.pb) && z(p.ban) && z(p.fg)},
  entry: {col: 'act', t: 'Вход', in: ['*sens', 'natr'], keys: K('entry')},
  slant: {col: 'act', t: 'Наклонная линия', in: ['levels', 'entry'], keys: K('slant'), off: p => z(p.jw)},
  first_lot: {col: 'act', t: 'Вход · первая пачка', in: ['levels', 'entry'], keys: K('first_lot'), off: p => z(p.pl)},
  lot_ladder: {col: 'act', t: 'Вход · лесенка первой пачки', in: ['entry', 'stop'], keys: K('lot_ladder'), off: p => z(p.gk)},
  lot_thirds: {col: 'act', t: 'Вход · первая пачка частями', in: ['levels', 'entry'], keys: K('lot_thirds'), off: p => z(p.e1b)},
  entry_ladder: {col: 'act', t: 'Вход · лесенка по уровням', in: ['levels', 'entry'], keys: K('entry_ladder'), off: p => z(p.lq)},
  ext_times: {col: 'act', t: 'Вход / выход · внешнее время', in: ['levels', 'entry'], keys: K('ext_times'), off: p => z(p.xe) && z(p.xx) && z(p.xk) && z(p.x2c) && z(p.xbe) && z(p.xbm)},
  ext_lot2: {col: 'act', t: 'Лот 2 / добавочный лот · внешнее время', in: ['levels', 'entry'], keys: K('ext_lot2'), off: p => z(p.x2)},
  lot2_stop: {col: 'act', t: 'Стоп · обе пачки после второго лота', in: ['entry', 'stop'], keys: K('lot2_stop'), off: p => z(p.l2s)},
  stop: {col: 'act', t: 'Стоп', in: ['entry', 'natr'], keys: K('stop')},
  ladder: {col: 'act', t: 'Лестница тейков', in: ['entry', 'natr'], keys: K('ladder')},
  breakeven: {col: 'act', t: 'Безубыток', in: ['entry'], keys: K('breakeven'), off: p => z(p.be)},
  trail: {col: 'act', t: 'Трейл', in: ['entry', 'natr'], keys: K('trail'), off: p => z(p.a)},
  exit: {col: 'act', t: 'Выход от уровня', in: ['entry', 'natr'], keys: K('exit'), off: p => z(p.rf) && z(p.tt) && z(p.tu) && z(p.nx)},
  portfolio: {col: 'act', t: 'Портфель', in: [], keys: K('portfolio')},
  exec: {col: 'act', t: 'Исполнение', in: [], keys: K('exec')},
};
export const KEY_KIND: Record<string, string> = Object.fromEntries(Object.entries(KINDS).filter(([, d]) => !d.page).flatMap(([k, d]) => d.keys.map(x => [x, k])));
export const isOff = (b: Block) => !!KINDS[b.kind]?.off?.(b.p);
export const titleOf = (b: Block) => b.title || KINDS[b.kind]?.t || b.id;
export const colOf = (b: Block): Col => KINDS[b.kind]?.col || 'act';

// значение из строки конфига (data/config/run.json) → значение графа: число, строка (fa, fo), null (не задано)
function cfgVal(v: string): Val | undefined {
  if (v === '—' || v === '') return undefined;
  const n = Number(v);
  return Number.isFinite(n) && /^-?\d+(\.\d+)?(e-?\d+)?$/.test(v) ? n : v;
}

// граф из конфига прогона «Сделок» (TK-760, eq_config.py: все поля Params прогона и ключи master) — пока у прогона нет graph.json и движок не выгружает граф (TK-776a)
export function fromConfig(rows: KeyMeta[] & any[], name: string): Graph {
  const by: Record<string, Record<string, Val>> = {};
  for (const r of rows) {
    if (r.kind !== 'param' && r.kind !== 'avail') continue;
    const kind = KEY_KIND[r.key];
    if (!kind) continue;
    const v = cfgVal(String(r.val));
    if (v === undefined) {
      if (r.key === 'fo' || r.key === 'fv') (by[kind] ||= {})[r.key] = null;
      continue;
    }
    (by[kind] ||= {})[r.key] = v;
  }
  const g: Graph = {v: 1, name, side: 'short', ind: [], sens: [], act: [], ui: {layout: 'vertical'}};
  const ids = Object.keys(KINDS);
  for (const [kind, d] of Object.entries(KINDS)) {
    if (d.page) continue;
    const p: Record<string, Val> = {};
    for (const k of d.keys) if (by[kind] && k in by[kind]) p[k] = by[kind][k];
    const inn = d.in.flatMap(x => (x === '*sens' ? ids.filter(i => KINDS[i].col === 'sens') : [x]));
    g[d.col].push({id: kind, kind, in: inn, p});
  }
  g.src = {keys: keysLine(g)};
  return normalize(g);
}

export const fmtVal = (v: Val) => (v == null ? '—' : typeof v === 'boolean' ? (v ? '1' : '0') : String(v).replace('.', ','));
export const keysLine = (g: Graph) => COLS.flatMap(c => g[c]).flatMap(b => Object.entries(b.p).filter(([, v]) => v != null && v !== '').map(([k, v]) => `${k}=${typeof v === 'boolean' ? +v : v}`)).join(' ');
export const clone = (g: Graph): Graph => JSON.parse(JSON.stringify(g));
// граф на отправку (TK-776 M2): ключи без значения (null, '') не шлём — движок берёт базу Params::base(); выключенный «Фильтр по признаку» (fa null) иначе — отказ «не того типа»
export function wire(g: Graph): Graph {
  const o = clone(g);
  for (const c of COLS) o[c] = o[c].map(b => ({...b, p: Object.fromEntries(Object.entries(b.p).filter(([, v]) => v != null && v !== ''))}));
  return o;
}
export function findBlock(g: Graph, id: string): Block | undefined {
  for (const c of COLS) for (const b of g[c]) if (b.id === id) return b;
  return undefined;
}
export function diffKeys(a: Graph, b: Graph): string[] {
  const out: string[] = [];
  for (const c of COLS) for (const x of b[c]) {
    const y = findBlock(a, x.id);
    for (const [k, v] of Object.entries(x.p)) if (!y || y.p[k] !== v) out.push(k);
  }
  return out;
}

// перечень допустимых значений ключа из «допустимо» конфига: «0 выкл. | 1 шаг цены | 2 полоса tau; fw>0» → [[0, «выкл.»], [1, «шаг цены»], …]; не перечень — null
export function enumOf(allowed: string): [Val, string][] | null {
  const head = (allowed || '').split(';')[0];
  if (!head.includes('|')) return null;
  const out: [Val, string][] = [];
  for (const part of head.split('|').map(s => s.trim())) {
    const m = part.match(/^(-?\d+(?:\.\d+)?)\s*(.*)$/);
    if (m) out.push([Number(m[1]), m[2].trim()]);
    else if (/^[a-z]+$/.test(part)) out.push([part, '']);
    else return null;
  }
  return out.length >= 2 ? out : null;
}

// ── TK-776 M1: вид блока на экране v2 (design-776v2 §4–§5): значения в строке блока (подпись · ключ · единица владельца), флажки, группа действий, «выключено» = значения ключей
export type Grp = 'Вход' | 'Позиция' | 'Портфель';
type P = Record<string, Val>;
export type Pair = {k: string; l: string; u?: string | ((p: P) => string); when?: string};
type View = {main: Pair[]; flags?: [string, string][]; grp?: Grp; note?: string; offv?: P};
export const GRPS: Grp[] = ['Вход', 'Позиция', 'Портфель'];
const on = (v: Val) => !z(v);
const tpU = (p: P) => (on(p.tpp) ? '%' : '× NATR'), trU = (p: P) => (on(p.trp) ? '%' : '× NATR');
export const VIEW: Record<string, View> = {
  levels: {main: [{k: 'tf', l: 'свечи', u: 'мин'}, {k: 'k', l: 'ширина', u: 'свеч.'}, {k: 'd', l: 'отскок', u: '%'}, {k: 'n_bounce', l: 'пивотов'}, {k: 'tau', l: 'допуск', u: '%'}, {k: 'l_days', l: 'история', u: 'сут'}],
    flags: [['lm', 'ближний'], ['lz', 'закол'], ['pp', 'прокол с допуском'], ['li', 'целостность'], ['lr', 'возврат пивотов'], ['pk', 'прокол убивает']]},
  // TK-776 быстрая правка (владелец 30.11 «не пойму где реально вводить этот натр»): индикатор — только как считается ряд; пороги — в сенсорах, единица — в выходах
  natr: {main: [{k: 'natr_p', l: 'окно отбора', u: 'мин'}, {k: 'natr_exit_p', l: 'окно выходов', u: 'мин'}]},
  turnover: {main: [], note: 'окна 1 ч, 24 ч — расчёт, не правится'},
  live: {main: [{k: 'natr_min', l: 'NATR ≥', u: '%'}, {k: 't1h', l: 'оборот 1 ч ≥', u: 'млн $'}, {k: 't24', l: 'оборот 24 ч ≥', u: 'млн $'}, {k: 'vx', l: 'RV60 ≤', u: '%', when: 'vx'}], offv: {natr_min: 0, t1h: 0, t24: 0, vx: 0}},
  squeeze: {main: [{k: 'nq', l: 'режим'}, {k: 'nr', l: 'порог', u: '‰'}, {k: 'nb', l: 'база', u: 'мин'}], offv: {nq: 0}},
  hours: {main: [{k: 'hr', l: 'с', u: 'ч UTC'}, {k: 'hw', l: 'ширина', u: 'ч'}], offv: {hw: 0}},
  zone: {main: [{k: 'e', l: 'до уровня ≤', u: '%'}, {k: 'track', l: 'слежение', u: '%'}], flags: [['color', 'цвет минутки по пробою']]},
  fresh: {main: [{k: 'fw', l: 'от', u: 'мин'}, {k: 'fx', l: 'до', u: 'мин'}, {k: 'fm', l: 'проторговка', u: '%', when: 'fm'}, {k: 'fk', l: 'за', u: 'мин', when: 'fm'}], offv: {fw: 0, fx: 0, fm: 0, ft: 0, fc: 0}},
  consol: {main: [{k: 'fq', l: 'подряд', u: 'мин'}, {k: 'fqb', l: 'полоса', u: '%'}], offv: {fq: 0}},
  approach: {main: [{k: 'ap', l: 'сторона'}, {k: 'ra', l: 'резкий ≥', u: '%'}, {k: 'raw', l: 'за', u: 'мин'}], offv: {ap: 0, ra: 0}},
  weak: {main: [{k: 'kc', l: 'заколов ≥', u: 'шт'}, {k: 'ov', l: 'объём ноги ≥', u: 'раз'}, {k: 'wm', l: 'пропуск/пометка'}], offv: {kc: 0, ov: 0}},
  feature: {main: [{k: 'fa', l: 'признак'}, {k: 'fo', l: 'сторона'}, {k: 'fv', l: 'порог'}], offv: {fa: null, fo: null, fv: null}},
  kill_level: {grp: 'Вход', main: [{k: 'fg', l: 'закол прощён через', u: '× NATR', when: 'fg'}], flags: [['pb', 'сделка за уровнем'], ['ban', 'ложный пробой']], offv: {pb: 0, ban: 0, fg: 0}},
  entry: {grp: 'Вход', main: [{k: 'ew', l: 'по ленте ≤', u: 'мс'}, {k: 'lat', l: 'задержка', u: 'мс'}, {k: 'e2', l: 'второй у уровня', u: '%', when: 'e2'}, {k: 'ex', l: 'перелёт', when: 'ex'}]},
  stop: {grp: 'Позиция', main: [{k: 's', l: 'от входа', u: '%'}, {k: 'sn', l: 'в единицах', u: '× NATR', when: 'sn'}, {k: 'ls', l: 'за зоной', u: '× NATR', when: 'ls'}, {k: 'sl', l: 'от уровня', u: '× NATR', when: 'sl'}, {k: 'zs', l: 'за уровнем', u: '%', when: 'zs'}], flags: [['s2', 'общий на два лота']]},
  ladder: {grp: 'Позиция', main: [{k: 'n_tp', l: 'тейков'}, {k: 't_low', l: 'от'}, {k: 't_high', l: '…', u: tpU}, {k: 'q', l: 'объём', u: '%'}]},
  breakeven: {grp: 'Позиция', main: [{k: 'be', l: 'после тейка'}, {k: 'bm', l: 'режим'}], offv: {be: 0}},
  trail: {grp: 'Позиция', main: [{k: 'a', l: 'через', u: trU}, {k: 'rr', l: 'откат', u: trU}], offv: {a: 0}},
  exit: {grp: 'Позиция', main: [{k: 'rf', l: 'возврат за уровень', u: '%'}, {k: 'rs', l: 'держать', u: 'с'}, {k: 'tt', l: 'по времени', u: 'мин', when: 'tt'}], flags: [['rk', 'после тейка — к уровню']], offv: {rf: 0, rk: 0, tt: 0, tu: 0, nx: 0}},
  portfolio: {grp: 'Портфель', main: [{k: 'c', l: 'пауза', u: 'мин'}, {k: 'm', l: 'стопов подряд'}, {k: 'mm', l: '→ пауза', u: 'мин'}, {k: 'p', l: 'позиций ≤'}]},
  exec: {grp: 'Портфель', main: [{k: 'slip', l: 'проскальзывание'}, {k: 'latx', l: 'выход', u: 'мс'}]},
};
export const grpOf = (b: Block): Grp => VIEW[b.kind]?.grp || 'Позиция';
export const canOff = (b: Block) => !!VIEW[b.kind]?.offv && !!KINDS[b.kind]?.off;
type Ui = {on?: boolean; prev?: P};
const uiOf = (b: Block): Ui => (b.ui && typeof b.ui === 'object' ? (b.ui as Ui) : {});
// включён: значения не «выключено» или владелец включил блок, ещё не задав значений (ui.on — блок неполный, ▶ закрыт)
export const isOn = (b: Block) => !isOff(b) || !!uiOf(b).on;
export const isBad = (b: Block) => isOff(b) && !!uiOf(b).on;
// выключить: ключи блока — значения «выключено» (опускание графа в ключи то же), прежние — в ui.prev; включить — вернуть prev, иначе блок без значений (ui.on)
export function setOn(b: Block, v: boolean): Block {
  const off = VIEW[b.kind]?.offv;
  if (!off) return b;
  if (!v) return {...b, p: {...b.p, ...off}, ui: {prev: {...b.p}}};
  const prev = uiOf(b).prev;
  if (prev) { const nb = {...b, p: {...prev}}; delete nb.ui; return nb; }
  return {...b, ui: {on: true}};
}
// единицы владельца: bps → % (владелец 19.11: без bp; 1 bp = 0,01 %)
export const isBps = (m?: KeyMeta) => m?.unit === 'bps';
export const showV = (v: Val, m?: KeyMeta): Val => (isBps(m) && typeof v === 'number' ? Math.round(v * 1e6) / 1e8 : v);
export const unitOf = (m: KeyMeta | undefined, p: P, pair?: Pair) => (isBps(m) ? '%' : typeof pair?.u === 'function' ? pair.u(p) : pair?.u ?? m?.unit ?? '');
// ввод владельца → значение графа: null — пусто, undefined — не годится
export function parseIn(s: string, cur: Val, m?: KeyMeta): Val | undefined {
  s = s.trim();
  if (s === '' || s === '—') return null;
  if (/^-?\d+([.,]\d+)?$/.test(s)) { const x = Number(s.replace(',', '.')); return isBps(m) ? Math.round(x * 1e8) / 1e6 : x; }
  if ((typeof cur === 'string' || cur == null) && /^[A-Za-z_][A-Za-z0-9_.-]{0,39}$/.test(s)) return s;
  return undefined;
}
export const eqV = (a: Val | undefined, b: Val | undefined) => (a ?? null) === (b ?? null) || (a != null && b != null && String(a) === String(b)) || (a === '' && b == null) || (a == null && b === '');
// отличие блока от основного: ключи с другим значением; '*' — блока нет в основном или другая включённость
export function blockDiff(a: Block | undefined, b: Block): string[] {
  if (!a) return ['*'];
  const out = [...new Set([...Object.keys(a.p), ...Object.keys(b.p)])].filter(k => !eqV(a.p[k], b.p[k]));
  if (isOn(a) !== isOn(b) && !out.length) out.push('*');
  if (SOCK[b.kind] && volRef(a) !== volRef(b)) out.push('in');
  return out;
}

// ── TK-776 V1-P (arch-776v3 §1, §2, §5): единица — типизированное гнездо `vol`. Источник единицы — блок слоя «Индикаторы» (NATR, ATR Wilder, ширина Боллинджера, диапазон N);
// гнездо потребителя — ссылка на источник в его `in` (у источника id = вид, один на вид). Удалённый источник оставляет ссылку — гнездо «было: NATR», красное, если единица нужна.
// V1 (§8 п. 3): одна единица допуска (ug — «Живость», «Убийцы уровня») и одна единица выходов (ue — стопы, тейки, трейл, выход, xb); NATR опускается в старые ключи (natr_p, natr_exit_p), прочие — в ug / ue (§4.1).
export const VOLK = ['natr', 'atrw', 'bbw', 'rng'];
export const isVol = (b?: Block) => !!b && VOLK.includes(b.kind);
const UNAME: Record<string, string> = {natr: 'NATR', atrw: 'ATR', bbw: 'BBW', rng: 'диап.'};
export const VOL_DEF: Record<string, P> = {natr: {natr_p: 30, natr_exit_p: 30, ns: 0}, atrw: {atrw_p: 30}, bbw: {bbw_n: 20, bbw_k: 2}, rng: {rng_n: 60}};
Object.assign(VIEW, {
  atrw: {main: [{k: 'atrw_p', l: 'период', u: 'мин'}]},
  bbw: {main: [{k: 'bbw_n', l: 'окно', u: 'мин'}, {k: 'bbw_k', l: 'k', u: 'σ'}]},
  rng: {main: [{k: 'rng_n', l: 'окно', u: 'мин'}]},
});
export type Role = 'g' | 'e';
export type Sock = {n: string; l: string; role: Role; need: (p: P) => boolean};
export const SOCK: Record<string, Sock> = {
  live: {n: 'mera', l: 'мера', role: 'g', need: () => true},
  kill_level: {n: 'mera', l: 'мера', role: 'g', need: p => on(p.fg)},
  entry: {n: 'xb', l: 'единица xb', role: 'e', need: p => on(p.xb)},
  stop: {n: 'unit', l: 'единица', role: 'e', need: p => on(p.sn) || on(p.ls) || on(p.sl) || on(p.cw)},
  ladder: {n: 'unit', l: 'единица', role: 'e', need: p => !on(p.tpp) || on(p.tno)},
  trail: {n: 'unit', l: 'единица', role: 'e', need: p => !on(p.trp)},
  exit: {n: 'unit', l: 'единица', role: 'e', need: p => on(p.nx)},
};
// без этих видов прогона нет (ключей «выключено» у них нет); вид с offv, которого нет на холсте, опускается выключенным
export const REQ = ['levels', 'zone', 'entry', 'stop', 'ladder', 'portfolio', 'exec'];
export const allBlocks = (g: Graph) => COLS.flatMap(c => g[c]);
export const volRef = (b: Block) => (b.in || []).find(i => VOLK.includes(i)) || null;
export const volName = (b: Block) => {
  const p = b.p;
  return b.kind === 'natr' ? `NATR ${p.natr_p}` : b.kind === 'atrw' ? `ATR Wilder ${p.atrw_p}` : b.kind === 'bbw' ? `Боллинджер ${p.bbw_n}·${fmtVal(p.bbw_k)}σ` : b.kind === 'rng' ? `диапазон ${p.rng_n}` : titleOf(b);
};
// гнездо блока: ok — провод к источнику; lost — источник удалён (ref — его вид); none — не подключено
export type SockSt = {s: Sock; st: 'ok' | 'lost' | 'none'; ref: string | null; src?: Block; need: boolean};
export function sockOf(g: Graph, b: Block): SockSt | null {
  const s = SOCK[b.kind];
  if (!s) return null;
  const ref = volRef(b), src = ref ? findBlock(g, ref) : undefined;
  return {s, ref, src, st: src ? 'ok' : ref ? 'lost' : 'none', need: isOn(b) && s.need(b.p)};
}
// источник роли: первое подключённое нужное гнездо (V1 — одна единица на роль), иначе любое подключённое
export function roleSrc(g: Graph, r: Role): Block | undefined {
  const ss = allBlocks(g).map(b => sockOf(g, b)).filter((x): x is SockSt => !!x && x.s.role === r && x.st === 'ok');
  return (ss.find(x => x.need) || ss[0])?.src;
}
export const unitName = (g: Graph, r: Role) => { const s = roleSrc(g, r); return s ? UNAME[s.kind] : 'ед.'; };
// источник роли с периодом: допуск — «NATR 30» (natr_p), выходы — «NATR 30» (natr_exit_p), иной — «ATR Wilder 30»
export const srcName = (g: Graph, r: Role) => { const s = roleSrc(g, r); return !s ? 'ед.' : s.kind === 'natr' ? `NATR ${r === 'g' ? s.p.natr_p : s.p.natr_exit_p}` : volName(s); };
export const roleOf = (b: Block): Role => (colOf(b) === 'sens' || b.kind === 'kill_level' ? 'g' : 'e');
// подпись по подключённому источнику: «NATR 30 ≥ 0,4 %», «1 … 5 × NATR 30», на ATR — «2 × ATR Wilder 30»
export const uSub = (s: string, g: Graph, b: Block) => (isVol(b) ? s : s.replace(/NATR/g, srcName(g, roleOf(b))));
// текст ColSpec (§4.1): natr30, atrw30, bbw20k2, rng60
export function colSpec(b: Block, r: Role): string {
  const p = b.p;
  if (b.kind === 'natr') return `natr${r === 'g' ? p.natr_p : p.natr_exit_p}`;
  if (b.kind === 'atrw') return `atrw${p.atrw_p}`;
  if (b.kind === 'bbw') return `bbw${p.bbw_n}k${p.bbw_k}`;
  return `rng${p.rng_n}`;
}
function fromSpec(s: string): Block | null {
  let m = s.match(/^natr(\d+)$/);
  if (m) return {id: 'natr', kind: 'natr', in: [], p: {...VOL_DEF.natr, natr_p: +m[1], natr_exit_p: +m[1]}};
  if ((m = s.match(/^atrw(\d+)$/))) return {id: 'atrw', kind: 'atrw', in: [], p: {atrw_p: +m[1]}};
  if ((m = s.match(/^bbw(\d+)k(\d+(?:\.\d+)?)$/))) return {id: 'bbw', kind: 'bbw', in: [], p: {bbw_n: +m[1], bbw_k: +m[2]}};
  if ((m = s.match(/^rng(\d+)$/))) return {id: 'rng', kind: 'rng', in: [], p: {rng_n: +m[1]}};
  return null;
}
// гнёзда роли r (или все) со ссылкой from (null — не подключённые и потерянные) → на источник to
export function rewire(g: Graph, from: string | null, to: string, r?: Role): Graph {
  const o = clone(g);
  for (const c of COLS) o[c] = o[c].map(b => {
    const s = SOCK[b.kind];
    if (!s || (r && s.role !== r)) return b;
    const ref = volRef(b);
    if (from === null ? ref === null || !findBlock(g, ref) : ref === from) return {...b, in: [...(b.in || []).filter(i => !VOLK.includes(i)), to]};
    return b;
  });
  return o;
}
// одно гнездо блока id → источник to
export function wireOne(g: Graph, id: string, to: string): Graph {
  const o = clone(g);
  for (const c of COLS) o[c] = o[c].map(b => (b.id === id ? {...b, in: [...(b.in || []).filter(i => !VOLK.includes(i)), to]} : b));
  return o;
}
// граф страницы из графа v1 движка / конфига: источники единицы — без входов; лишние ссылки на NATR (сжатие, зона — гнезда нет, §2.2) сняты;
// гнездо без ссылки → NATR (опускание v1 без ug/ue = NATR); ug / ue движка (natr.p) → блок источника и провода роли
export function normalize(g: Graph): Graph {
  const o = clone(g);
  for (const c of COLS) o[c] = o[c].map(b => (isVol(b) ? {...b, in: []} : SOCK[b.kind] ? b : {...b, in: (b.in || []).filter(i => !VOLK.includes(i))}));
  const nat = findBlock(o, 'natr');
  for (const c of COLS) o[c] = o[c].map(b => (SOCK[b.kind] && !volRef(b) && nat ? {...b, in: [...(b.in || []), 'natr']} : b));
  let out = o;
  for (const [k, r] of [['ug', 'g'], ['ue', 'e']] as [string, Role][]) {
    const n = findBlock(out, 'natr');
    if (!n || n.p[k] === undefined) continue;
    const s = typeof n.p[k] === 'string' ? fromSpec(n.p[k] as string) : null, np = {...n.p};
    delete np[k];
    out.ind = out.ind.map(b => (b.id === 'natr' ? {...b, p: np} : b));
    if (!s || s.kind === 'natr') continue;
    if (!findBlock(out, s.id)) out.ind.splice(out.ind.findIndex(b => b.id === 'natr') + 1, 0, s);
    out = rewire(out, 'natr', s.id, r);
  }
  return out;
}
// замечания, закрывающие ▶ (§1 «required socket», §4.6 V1): не подключено, разные единицы, нет обязательного блока, значения источника
export function problems(g: Graph): string[] {
  const out: string[] = [];
  const ss = allBlocks(g).map(b => [b, sockOf(g, b)] as const).filter(x => x[1]?.need) as [Block, SockSt][];
  for (const [b, s] of ss) if (s.st !== 'ok') out.push(`не подключено: ${titleOf(b)} · ${s.s.l}`);
  for (const r of ['g', 'e'] as Role[]) {
    const ids = new Set(ss.filter(([, s]) => s.s.role === r && s.st === 'ok').map(([, s]) => s.ref));
    if (ids.size > 1) out.push(r === 'e' ? 'разные единицы у выходов — будет в V3' : 'разные единицы допуска — будет в V3');
  }
  for (const k of REQ) if (!allBlocks(g).some(b => b.kind === k)) out.push(`нет блока: ${KINDS[k].t}`);
  const rng = (v: Val, lo: number, hi: number) => typeof v === 'number' && Number.isInteger(v) && v >= lo && v <= hi;
  for (const b of g.ind.filter(isVol)) {
    const p = b.p;
    if (b.kind === 'natr' && (![5, 15, 30, 60].includes(p.natr_p as number) || ![15, 30, 60].includes(p.natr_exit_p as number))) out.push('NATR: период 5 | 15 | 30 | 60, для выхода 15 | 30 | 60');
    if (b.kind === 'atrw' && !rng(p.atrw_p, 2, 1440)) out.push('ATR Wilder: период 2…1440');
    if (b.kind === 'bbw' && (!rng(p.bbw_n, 2, 1440) || !(typeof p.bbw_k === 'number' && p.bbw_k > 0))) out.push('Боллинджер: окно 2…1440, k > 0');
    if (b.kind === 'rng' && !rng(p.rng_n, 1, 1440)) out.push('Диапазон: окно 1…1440');
  }
  return out;
}
// граф страницы → граф v1 движка (§4.6 п. 3 «prefer old key»): NATR — старые ключи, иной источник — ug / ue в блоке natr (носитель);
// источники страницы и ссылки на них сняты; вид с выключением, удалённый с холста, — выключенным (значения offv)
export function lower(g: Graph): Graph {
  const o = clone(g), gs = roleSrc(g, 'g'), es = roleSrc(g, 'e');
  let nat = findBlock(o, 'natr');
  if (!nat) { nat = {id: 'natr', kind: 'natr', in: [], p: {}}; o.ind.push(nat); }
  if (gs && gs.kind !== 'natr') nat.p.ug = colSpec(gs, 'g');
  if (es && es.kind !== 'natr') nat.p.ue = colSpec(es, 'e');
  o.ind = o.ind.filter(b => !KINDS[b.kind]?.page);
  for (const [k, d] of Object.entries(KINDS)) {
    const off = VIEW[k]?.offv;
    if (d.page || !off || findBlock(o, k)) continue;
    o[d.col].push({id: k, kind: k, in: [], p: {...off}});
  }
  const ids = new Set(allBlocks(o).map(b => b.id));
  for (const c of COLS) o[c] = o[c].map(b => ({...b, in: (b.in || []).filter(i => ids.has(i))}));
  return o;
}
// ключи опущенного графа без пустых — сравнение с «по умолчанию» (чип)
export const loweredKeys = (g: Graph) => keysLine(lower(g)).split(' ').filter(x => x && !/=$/.test(x)).sort().join(' ');
