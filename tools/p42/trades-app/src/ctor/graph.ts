// TK-776b: граф стратегии v1 (S0) — форма файла TK-776a (docs/findings/p42-graph-v1-2026-11-29.md): макроблоки = группы ключей движка, значения — в единицах строки ключей.
export type Val = number | string | boolean | null;
export type Col = 'ind' | 'sens' | 'act';
export type Block = {id: string; kind: string; in?: string[]; p: Record<string, Val>; title?: string; ui?: unknown};
export type Graph = {v: 1; name: string; side?: string; src?: {keys?: string}; ind: Block[]; sens: Block[]; act: Block[]; ui?: {layout?: string}};
export type KeyMeta = {key: string; val: string; unit: string; note: string; allowed: string; inrun: boolean};
export const COLS: Col[] = ['ind', 'sens', 'act'];

// вид блока → слой, имя, ключи (порядок — как в схеме), провода выгрузки
type Kind = {col: Col; t: string; keys: string[]; in: string[]; off?: (p: Record<string, Val>) => boolean};
const z = (v: Val) => v == null || v === '' || v === 0 || v === '0' || v === false;
export const KINDS: Record<string, Kind> = {
  levels: {col: 'ind', t: 'Уровни пивотов', in: [], keys: ['tf', 'k', 'd', 'n_bounce', 'tau', 'l_days', 'pk', 'lx', 'lw', 'lk', 'ld', 'lsl', 'lm', 'lz', 'pp', 'li', 'lr', 'bt']},
  natr: {col: 'ind', t: 'NATR', in: [], keys: ['natr_p', 'natr_exit_p', 'ns']},
  turnover: {col: 'ind', t: 'Оборот', in: [], keys: []},
  live: {col: 'sens', t: 'Живость', in: ['natr', 'turnover'], keys: ['natr_min', 'nf', 't1h', 't24', 'vx']},
  squeeze: {col: 'sens', t: 'Сжатие NATR', in: ['natr'], keys: ['nq', 'nr', 'nb'], off: p => z(p.nq)},
  hours: {col: 'sens', t: 'Час суток', in: [], keys: ['hr', 'hw'], off: p => z(p.hw)},
  zone: {col: 'sens', t: 'Зона входа', in: ['levels'], keys: ['track', 'e', 'color', 'f', 'r', 'ev', 'ea', 'el', 'eh']},
  fresh: {col: 'sens', t: 'Окно от пивота', in: ['levels'], keys: ['fh', 'fk', 'fm', 'fb', 'fw', 'ft', 'fc', 'fx']},
  consol: {col: 'sens', t: 'Проторговка у уровня', in: ['levels'], keys: ['fq', 'fqb'], off: p => z(p.fq)},
  approach: {col: 'sens', t: 'Подход к уровню', in: ['levels'], keys: ['ap', 'ra', 'raw'], off: p => z(p.ap) && z(p.ra)},
  feature: {col: 'sens', t: 'Фильтр по признаку', in: [], keys: ['fa', 'fo', 'fv'], off: p => z(p.fa)},
  kill_level: {col: 'act', t: 'Убийцы уровня', in: ['levels'], keys: ['pb', 'ban', 'fg'], off: p => z(p.pb) && z(p.ban) && z(p.fg)},
  entry: {col: 'act', t: 'Вход', in: ['*sens'], keys: ['ew', 'ex', 'lat', 'e2', 'w2', 'e2t', 'e1t', 'mk', 'ek', 'xb']},
  stop: {col: 'act', t: 'Стоп', in: ['entry'], keys: ['s', 's2', 'ls', 'sl', 'sm', 'sn', 'sg', 'sb', 'sr', 'sd', 'cw', 'cl', 'ch', 'cm', 'vf', 'vs', 'va', 'vb', 'vp', 'v0', 'vm', 'vz', 'vr']},
  ladder: {col: 'act', t: 'Лестница тейков', in: ['entry', 'natr'], keys: ['n_tp', 't_low', 't_high', 'q', 'tpg', 'tpk', 'tj', 'tpp', 'tn', 'tno']},
  breakeven: {col: 'act', t: 'Безубыток', in: ['entry'], keys: ['be', 'bm'], off: p => z(p.be)},
  trail: {col: 'act', t: 'Трейл', in: ['entry', 'natr'], keys: ['a', 'rr', 'tl', 'trp'], off: p => z(p.a)},
  exit: {col: 'act', t: 'Выход от уровня и по времени', in: ['entry', 'natr'], keys: ['rf', 'rs', 'rk', 'tt', 'tb', 'nx', 'tu']},
  portfolio: {col: 'act', t: 'Портфель', in: [], keys: ['c', 'm', 'mm', 's_glob', 'w', 'ww', 'p', 'reentry', 'busy', 'pr', 'pw']},
  exec: {col: 'act', t: 'Исполнение', in: [], keys: ['slip', 'best', 'latx']},
};
export const KEY_KIND: Record<string, string> = Object.fromEntries(Object.entries(KINDS).flatMap(([k, d]) => d.keys.map(x => [x, k])));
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
    const p: Record<string, Val> = {};
    for (const k of d.keys) if (by[kind] && k in by[kind]) p[k] = by[kind][k];
    const inn = d.in.flatMap(x => (x === '*sens' ? ids.filter(i => KINDS[i].col === 'sens') : [x]));
    g[d.col].push({id: kind, kind, in: inn, p});
  }
  g.src = {keys: keysLine(g)};
  return g;
}

export const fmtVal = (v: Val) => (v == null ? '—' : typeof v === 'boolean' ? (v ? '1' : '0') : String(v).replace('.', ','));
export const keysLine = (g: Graph) => COLS.flatMap(c => g[c]).flatMap(b => Object.entries(b.p).filter(([, v]) => v != null && v !== '').map(([k, v]) => `${k}=${typeof v === 'boolean' ? +v : v}`)).join(' ');
export const clone = (g: Graph): Graph => JSON.parse(JSON.stringify(g));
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
