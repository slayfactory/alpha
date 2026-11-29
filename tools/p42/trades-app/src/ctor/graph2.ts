// TK-776 V2-P (arch-776v3 §1, §2, §5): граф v2 страницы — блоки с типизированными гнёздами и провода «блок.выход → блок.гнездо».
// Виды, гнёзда и выходы — только из catalog.json движка (`alpha breakout keys --json`, V2-E); страница порты не объявляет.
// Типы гнёзд совпадают точно (§1: без преобразований); гнездо берёт один провод, кроме multi (шина «И».in, «Позиция».lots).
import type {Val} from './graph';

export type PortTy = 'bars' | 'tape' | 'vol' | 'money' | 'price' | 'levels' | 'bool' | 'signal' | 'lot' | 'pos' | 'event' | 'trades' | string;
export type PIn = {name: string; ty: PortTy; required: boolean; multi: boolean; title: string; unless?: string; when?: string};
export type POut = {name: string; ty: PortTy; title: string};
// kinds.md V2-E: multi — блоков вида может быть несколько (vol.*); need — обязательный блок; def — значение ключа при блоке без него в p; off — при отсутствии блока
export type KindDef = {kind: string; lane: Lane; group: string; title: string; keys: string[]; kty: Record<string, string>; ins: PIn[]; outs: POut[];
  def: Record<string, Val>; off: Record<string, Val>; allowed: Record<string, string>; fixed: Record<string, string>; synonyms: string[]; required: boolean; multi: boolean};
export type Lane = 'ind' | 'sens' | 'act';
export type Catalog = {v: number; kinds: Record<string, KindDef>; order: string[]; groups: string[]};
export type P = Record<string, Val>;
export type B2 = {id: string; kind: string; p: P; title?: string};
export type Wire = [string, string];
// ui.lost — гнёзда, чей источник удалён: «блок.гнездо» → {вид, имя} удалённого (для «подключить вместо …»); в файл движка не уходит
export type Lost = Record<string, {kind: string; title: string; id: string}>;
export type G2 = {v: 2; name: string; side?: string; preset?: string; blocks: B2[]; wires: Wire[]; ui?: {layout?: string; pos?: Record<string, [number, number]>; lost?: Lost}};

export const TY_C: Record<string, string> = {bars: '#8a8f98', tape: '#8a8f98', vol: '#f59e0b', money: '#22c55e', price: '#3b82f6', levels: '#a78bfa', bool: '#eab308',
  signal: '#e5e7eb', lot: '#14b8a6', pos: '#14b8a6', event: '#ec4899', trades: '#94a3b8'};
export const TY_N: Record<string, string> = {bars: 'минутки', tape: 'лента', vol: 'единица', money: 'оборот', price: 'ряд цены', levels: 'уровни', bool: 'условие',
  signal: 'сигнал', lot: 'лот', pos: 'позиция', event: 'событие', trades: 'сделки'};

// ── каталог: форма движка приводится к одной (гнёзда — объекты или кортежи [имя, тип, обязательно])
const arr = (x: any): any[] => (Array.isArray(x) ? x : x && typeof x === 'object' ? Object.entries(x).map(([k, v]) => (typeof v === 'string' ? [k, v] : {name: k, ...(v as any)})) : []);
function pin(x: any): PIn {
  if (Array.isArray(x)) return {name: x[0], ty: x[1], required: !!x[2], multi: !!x[3], title: SN[x[0]] || TY_N[x[1]] || x[0]};
  return {name: x.name, ty: x.ty ?? x.type, required: !!(x.required ?? x.req), multi: !!(x.multi ?? x.many), title: x.title || SN[x.name] || TY_N[x.ty ?? x.type] || x.name, unless: x.unless, when: x.when};
}
function pout(x: any): POut {
  if (Array.isArray(x)) return {name: x[0], ty: x[1], title: TY_N[x[1]] || x[0]};
  return {name: x.name, ty: x.ty ?? x.type, title: x.title || TY_N[x.ty ?? x.type] || x.name};
}
// подписи гнёзд по имени (kinds.md): mera — «мера», unit — «единица», …; иначе — по типу
const SN: Record<string, string> = {mera: 'мера', unit: 'единица', xb: 'единица xb', width: 'ширина зоны', slope: 'наклон', src: 'источник', regime: 'режим', prio: 'приоритет',
  take: 'тейк', stop: 'стоп', turn: 'оборот', line: 'линия', in: 'условия', lots: 'лоты'};
const IND = ['Источники', 'Волатильность', 'Уровни'];
export function catalogOf(raw: any): Catalog {
  const src = raw?.kinds ?? raw ?? {}, list: any[] = Array.isArray(src) ? src : Object.entries(src).map(([k, v]) => ({kind: k, ...(v as any)}));
  const kinds: Record<string, KindDef> = {};
  for (const d of list) {
    if (!d?.kind) continue;
    const ks: any[] = d.keys || [], key = (k: any) => (typeof k === 'string' ? k : k.key);
    const grp = d.group || '';
    kinds[d.kind] = {kind: d.kind, lane: IND.includes(grp) ? 'ind' : grp === 'Сенсоры' ? 'sens' : 'act', group: grp, title: d.title || d.kind, keys: ks.map(key),
      kty: Object.fromEntries(ks.filter(k => typeof k !== 'string').map(k => [k.key, k.ty])),
      def: Object.fromEntries(ks.filter(k => typeof k !== 'string' && 'def' in k).map(k => [k.key, k.def])), off: Object.fromEntries(ks.filter(k => typeof k !== 'string' && 'off' in k).map(k => [k.key, k.off])),
      allowed: Object.fromEntries(ks.filter(k => typeof k !== 'string' && k.allowed).map(k => [k.key, k.allowed])), fixed: d.fixed || {},
      ins: arr(d.ins).map(pin), outs: arr(d.outs).map(pout), synonyms: d.synonyms || [], required: !!(d.need ?? d.required), multi: !!d.multi};
  }
  return {v: raw?.v ?? 2, kinds, order: list.map(d => d.kind).filter(Boolean), groups: raw?.groups || [...new Set(list.map(d => d.group))]};
}

// ── провода
export const ep = (s: string): [string, string] => { const i = s.lastIndexOf('.'); return [s.slice(0, i), s.slice(i + 1)]; };
export const clone2 = (g: G2): G2 => JSON.parse(JSON.stringify(g));
// файл движка: `p`, `wires`, `ui` необязательны (kinds.md) — у страницы всегда есть
export const norm2 = (g: any): G2 => { const o = JSON.parse(JSON.stringify(g)); o.blocks = (o.blocks || []).map((b: any) => ({...b, p: b.p || {}})); o.wires = o.wires || []; o.ui = o.ui || {}; return o; };
export const blockOf = (g: G2, id: string) => g.blocks.find(b => b.id === id);
export const kindOf = (c: Catalog, g: G2, id: string) => { const b = blockOf(g, id); return b ? c.kinds[b.kind] : undefined; };
export const outTy = (c: Catalog, g: G2, e: string) => { const [id, n] = ep(e); return kindOf(c, g, id)?.outs.find(o => o.name === n)?.ty; };
export const inPort = (c: Catalog, g: G2, e: string) => { const [id, n] = ep(e); return kindOf(c, g, id)?.ins.find(o => o.name === n); };
export const wiresTo = (g: G2, e: string) => g.wires.filter(w => w[1] === e);
export const wiresOf = (g: G2, id: string) => g.wires.filter(w => ep(w[0])[0] === id || ep(w[1])[0] === id);
const reach = (g: G2, from: string, to: string) => {      // есть путь from → … → to по проводам
  const seen = new Set<string>(), st = [from];
  while (st.length) { const x = st.pop()!; if (x === to) return true; if (seen.has(x)) continue; seen.add(x); for (const w of g.wires) if (ep(w[0])[0] === x) st.push(ep(w[1])[0]); }
  return false;
};
// провод можно: тип выхода = тип гнезда, не в себя, без цикла
export function canWire(c: Catalog, g: G2, from: string, to: string): string | null {
  const t = outTy(c, g, from), p = inPort(c, g, to), a = ep(from)[0], b = ep(to)[0];
  if (!t || !p) return 'нет такого выхода или гнезда';
  if (t !== p.ty) return `тип ${TY_N[t] || t} ≠ ${TY_N[p.ty] || p.ty}`;
  if (a === b) return 'в себя';
  if (g.wires.some(w => w[0] === from && w[1] === to)) return 'уже подключено';
  if (reach(g, b, a)) return 'цикл';
  return null;
}
// провод в одиночное гнездо заменяет прежний; гнездо больше не «потеряно»
export function connect(c: Catalog, g: G2, from: string, to: string): G2 {
  if (canWire(c, g, from, to)) return g;
  const o = clone2(g), p = inPort(c, g, to)!;
  if (!p.multi) o.wires = o.wires.filter(w => w[1] !== to);
  o.wires.push([from, to]);
  if (o.ui?.lost) delete o.ui.lost[to];
  return o;
}
export const disconnect = (g: G2, w: Wire): G2 => ({...clone2(g), wires: g.wires.filter(x => !(x[0] === w[0] && x[1] === w[1]))});
// удалить блок: его провода уходят; гнёзда, которые он кормил, помнят его (ui.lost) → красные, «подключить вместо …»
export function delBlock2(c: Catalog, g: G2, id: string): G2 {
  const o = clone2(g), b = blockOf(g, id);
  if (!b) return g;
  o.blocks = o.blocks.filter(x => x.id !== id);
  o.wires = o.wires.filter(w => ep(w[0])[0] !== id && ep(w[1])[0] !== id);
  const lost: Lost = {...(o.ui?.lost || {})};
  for (const k of Object.keys(lost)) if (ep(k)[0] === id) delete lost[k];
  for (const w of g.wires) if (ep(w[0])[0] === id && ep(w[1])[0] !== id && !o.wires.some(x => x[1] === w[1])) lost[w[1]] = {kind: b.kind, title: b.title || c.kinds[b.kind]?.title || b.kind, id};
  o.ui = {...(o.ui || {}), lost};
  return o;
}
// «подключить вместо …»: все провода старого источника (живого — old.id, удалённого — ui.lost) → тот же тип выхода нового
export function replaceSrc(c: Catalog, g: G2, oldId: string, nu: string): G2 {
  let o = clone2(g);
  const nk = kindOf(c, g, nu);
  if (!nk) return g;
  const pick = (ty: PortTy) => nk.outs.find(x => x.ty === ty);
  for (const w of g.wires) {
    if (ep(w[0])[0] !== oldId) continue;
    const t = outTy(c, g, w[0]), np = t && pick(t);
    if (!np || ep(w[1])[0] === nu) continue;
    o.wires = o.wires.filter(x => !(x[0] === w[0] && x[1] === w[1]));
    if (!canWire(c, o, `${nu}.${np.name}`, w[1])) o = connect(c, o, `${nu}.${np.name}`, w[1]);
  }
  for (const [s, l] of Object.entries(g.ui?.lost || {})) {
    if (l.id !== oldId) continue;
    const p = inPort(c, o, s), np = p && pick(p.ty);
    if (np && !canWire(c, o, `${nu}.${np.name}`, s)) o = connect(c, o, `${nu}.${np.name}`, s);
  }
  return o;
}
// потерянные источники, которые новый блок может заменить: id удалённого → {имя, гнёзд}
export function lostFor(c: Catalog, g: G2, nu: string): {id: string; title: string; n: number}[] {
  const nk = kindOf(c, g, nu), m = new Map<string, {id: string; title: string; n: number}>();
  if (!nk) return [];
  for (const [s, l] of Object.entries(g.ui?.lost || {})) {
    const p = inPort(c, g, s);
    if (!p || !nk.outs.some(o => o.ty === p.ty) || wiresTo(g, s).length || ep(s)[0] === nu) continue;
    const x = m.get(l.id) || {id: l.id, title: l.title, n: 0};
    x.n++; m.set(l.id, x);
  }
  return [...m.values()];
}

// ── добавить блок: значения on каталога; обязательные одиночные гнёзда — к единственному выходу того же типа на холсте;
// его выходы — в multi-гнёзда (шина «И», «Позиция».lots); его multi-гнёзда — все выходы того же типа
export function newId(g: G2, kind: string) {
  const base = kind.split('.').pop()!.replace(/[^A-Za-z0-9_]/g, '_').slice(0, 20) || 'b';
  if (!blockOf(g, base)) return base;
  for (let i = 2; ; i++) if (!blockOf(g, base + i)) return base + i;
}
export function addBlock2(c: Catalog, g: G2, kind: string, p?: P): [G2, string] {
  const d = c.kinds[kind];
  if (!d || (!d.multi && g.blocks.some(b => b.kind === kind))) return [g, ''];
  let o = clone2(g);
  const id = newId(o, kind);
  o.blocks.push({id, kind, p: {...(p || {})}});
  for (const s of d.ins) {
    const outs = o.blocks.filter(b => b.id !== id).flatMap(b => (c.kinds[b.kind]?.outs || []).filter(x => x.ty === s.ty).map(x => `${b.id}.${x.name}`));
    if (s.multi) { for (const f of outs) o = connect(c, o, f, `${id}.${s.name}`); continue; }
    if (outs.length === 1 && s.required) o = connect(c, o, outs[0], `${id}.${s.name}`);
  }
  for (const x of d.outs) for (const b of o.blocks) {
    if (b.id === id) continue;
    for (const s of c.kinds[b.kind]?.ins || []) if (s.multi && s.ty === x.ty) o = connect(c, o, `${id}.${x.name}`, `${b.id}.${s.name}`);
  }
  return [o, id];
}

// значение ключа блока: p, иначе def каталога
export const pv = (c: Catalog, b: B2, k: string): Val => (k in b.p ? b.p[k] : c.kinds[b.kind]?.def[k] ?? null);
const on1 = (v: Val) => v != null && v !== '' && v !== 0 && v !== '0' && v !== false;
// ── замечания, закрывающие ▶ (§4.6, kinds.md «Rules the engine enforces»): виды, типы, обязательные гнёзда (unless — флаг снимает), один провод,
// один блок вида (кроме multi), ровно один источник уровней, «И» / «Позиция» / «Стоп от входа», хотя бы один вход, выход сенсора — в «И», лот — в «Позицию», циклы
export type Sock = {id: string; port: PIn; key: string; from: string[]; st: 'ok' | 'none' | 'lost' | 'bad'; lost?: string; need: boolean};
export function socks(c: Catalog, g: G2, b: B2): Sock[] {
  return (c.kinds[b.kind]?.ins || []).map(port => {
    const key = `${b.id}.${port.name}`, from = wiresTo(g, key).map(w => w[0]), l = g.ui?.lost?.[key];
    const bad = from.some(f => outTy(c, g, f) !== port.ty) || (!port.multi && from.length > 1);
    // engine (graph/v2.rs): req + unless — нужно, если флаг ≠ 1; не req + when — нужно, если ключ ≠ 0
    const need = port.required ? !(port.unless && on1(pv(c, b, port.unless))) : !!(port.when && on1(pv(c, b, port.when)));
    return {id: b.id, port, key, from, st: bad ? 'bad' : from.length ? 'ok' : l ? 'lost' : 'none', lost: l?.title, need};
  });
}
export const titleOf2 = (c: Catalog, b?: B2) => (b ? b.title || c.kinds[b.kind]?.title || b.kind : '');
const hasTy = (c: Catalog, b: B2, ty: string) => !!c.kinds[b.kind]?.outs.some(o => o.ty === ty);
export function problems2(c: Catalog, g: G2): string[] {
  const out: string[] = [];
  for (const b of g.blocks) {
    const d = c.kinds[b.kind];
    if (!d) { out.push(`неизвестный блок: ${b.kind}`); continue; }
    for (const s of socks(c, g, b)) {
      if (s.st === 'bad') out.push(`не тот провод: ${titleOf2(c, b)} · ${s.port.title}`);
      else if (s.need && s.st !== 'ok') out.push(`не подключено: ${titleOf2(c, b)} · ${s.port.title}`);
    }
    for (const o of d.outs) {
      const bus = o.ty === 'bool' ? 'И' : o.ty === 'lot' ? 'Позиция' : '';
      if (bus && !g.wires.some(w => w[0] === `${b.id}.${o.name}` && inPort(c, g, w[1])?.multi)) out.push(`не подключено: ${titleOf2(c, b)} → «${bus}»`);
    }
    if (!d.multi && g.blocks.filter(x => x.kind === b.kind).length > 1) out.push(`второй блок «${d.title}» — вид один на граф`);
  }
  for (const w of g.wires) if (!outTy(c, g, w[0]) || !inPort(c, g, w[1])) out.push(`провод к несуществующему: ${w[0]} → ${w[1]}`);
  const lv = g.blocks.filter(b => hasTy(c, b, 'levels'));
  if (lv.length > 1) out.push('источник уровней — один на прогон');
  if (!lv.length) out.push('нет блока: Уровни');
  for (const k of Object.values(c.kinds)) if (k.required && !g.blocks.some(b => b.kind === k.kind)) out.push(`нет блока: ${k.title}`);
  if (!g.blocks.some(b => hasTy(c, b, 'lot'))) out.push('нет входа — сделок не будет');
  const ids = g.blocks.map(b => b.id);
  if (ids.length !== new Set(ids).size) out.push('метка блока повторяется');
  if (g.wires.some(w => reach(g, ep(w[1])[0], ep(w[0])[0]))) out.push('цикл в проводах');
  return [...new Set(out)];
}
// список «собрать» пустого холста (§5): Уровни → И → Вход → Позиция → Стоп от входа (по типам выходов и need каталога); ✓ — блок есть и его нужные гнёзда подключены
export type Step = {t: string; ok: boolean; has: boolean; kinds: string[]};
export function checklist(c: Catalog, g: G2): Step[] {
  const full = (bs: B2[]) => bs.length > 0 && bs.every(b => socks(c, g, b).every(s => !s.need || s.st === 'ok'));
  const step = (t: string, f: (d: KindDef) => boolean): Step => {
    const bs = g.blocks.filter(b => c.kinds[b.kind] && f(c.kinds[b.kind]));
    return {t, ok: full(bs), has: bs.length > 0, kinds: Object.values(c.kinds).filter(f).map(d => d.kind)};
  };
  const ty = (t: string) => (d: KindDef) => d.outs.some(o => o.ty === t);
  // обязательные виды каталога (need) — по слоям: сенсоры до «И», прочие (Стоп от входа, Исполнение) после «Позиции»
  const req = (sens: boolean) => Object.values(c.kinds).filter(d => d.required && (d.lane === 'sens') === sens && !d.outs.some(o => ['levels', 'signal', 'lot', 'pos'].includes(o.ty))).map(d => step(d.title, x => x.kind === d.kind));
  return [step('Уровни', ty('levels')), ...req(true), step('И', ty('signal')), step('Вход', ty('lot')), step('Позиция', ty('pos')), ...req(false).sort((a, b) => +(a.kinds[0] === 'exec') - +(b.kinds[0] === 'exec'))];
}

// ── файл движка: без ui.lost (страничное); значения — все ключи вида явно (не заданный — def каталога), пустые (null, '') не пишутся
export function exportG2(c: Catalog, g: G2): G2 {
  const o = clone2(g);
  if (o.ui) { delete o.ui.lost; if (!Object.keys(o.ui).length) delete o.ui; }
  o.blocks = o.blocks.map(b => ({...b, p: Object.fromEntries([...new Set([...(c.kinds[b.kind]?.keys || []), ...Object.keys(b.p)])].map(k => [k, pv(c, b, k)]).filter(([, v]) => v != null && v !== ''))}));
  return o;
}
// канон для сравнения с «по умолчанию»: виды, значения, провода (метки блоков не важны)
export function canon(c: Catalog, g: G2): string {
  const nm = (id: string) => { const b = blockOf(exportG2(c, {...g, blocks: g.blocks.filter(x => x.id === id), wires: []}), id); return b ? b.kind + '#' + JSON.stringify(Object.entries(b.p).sort()) : id; };
  const bs = g.blocks.map(b => nm(b.id)).sort();
  const ws = g.wires.map(w => nm(ep(w[0])[0]) + '.' + ep(w[0])[1] + '>' + nm(ep(w[1])[0]) + '.' + ep(w[1])[1]).sort();
  return JSON.stringify([bs, ws]);
}
// подпись единицы: имя источника в гнезде vol блока («через 2 ATR»); NATR в подписях заменяется
const SHORT: [RegExp, string][] = [[/natr/i, 'NATR'], [/atr/i, 'ATR'], [/bb|bol/i, 'BBW'], [/rng|range|диап/i, 'диап.'], [/rv|реализ/i, 'RV']];
export function unitOf2(c: Catalog, g: G2, b: B2): string | null {
  const s = socks(c, g, b).find(x => x.port.ty === 'vol' && x.st === 'ok');
  if (!s) return null;
  const src = blockOf(g, ep(s.from[0])[0]);
  if (!src) return null;
  for (const [re, n] of SHORT) if (re.test(src.kind)) return n;
  return titleOf2(c, src);
}

// ── граф v1 (выгрузка движка TK-776a, конфиг «Сделок») → граф v2 страницы: блоки — виды каталога, чьи ключи отличны от off (или нужные);
// провода — как при добавлении (обязательные — к единственному выходу типа; шины), необязательные структурные (event, levels, …) — к единственному; vol — к NATR допуска / выхода.
// Пока движок не выгрузил свой default.graph.json (V2-E) — им же строится «по умолчанию» (fx300rk); основной в v1 — так же.
type V1 = {name?: string; side?: string; ind?: {p: P}[]; sens?: {p: P}[]; act?: {p: P}[]};
const LVL: Record<number, string> = {0: 'lvl.pivots', 1: 'lvl.source', 2: 'lvl.source', 3: 'lvl.source', 4: 'lvl.slant'};
export function fromV1(c: Catalog, v1: V1, name = 'default'): G2 {
  const kv: P = {};
  for (const col of ['ind', 'sens', 'act'] as const) for (const b of v1[col] || []) Object.assign(kv, b.p);
  let g: G2 = {v: 2, name, side: v1.side || 'short', preset: name === 'default' ? 'default' : undefined, blocks: [], wires: [], ui: {}};
  const take = (kind: string): P => Object.fromEntries((c.kinds[kind]?.keys || []).filter(k => k in kv && kv[k] !== '').map(k => [k, kv[k]]));
  const add = (kind: string, p: P, id?: string) => { const [o, nid] = addBlock2(c, g, kind, p); if (nid && id && nid !== id) { o.blocks = o.blocks.map(b => (b.id === nid ? {...b, id} : b)); o.wires = o.wires.map(w => w.map(e => (ep(e)[0] === nid ? id + '.' + ep(e)[1] : e)) as Wire); } g = o; return id || nid; };
  add('src.bars', {}, 'm1'); add('src.tape', {}, 'tape');
  const gp = Number(kv.natr_p ?? 30), xp = Number(kv.natr_exit_p ?? gp);
  const ng = add('vol.natr', {p: gp}, 'natr'), nx = xp !== gp ? add('vol.natr', {p: xp}, 'natrx') : ng;
  add(LVL[Number(kv.lx ?? 0)] || 'lvl.pivots', take(LVL[Number(kv.lx ?? 0)] || 'lvl.pivots'));
  // ключа нет в v1 (новый V2-E: `tr` — трейл вкл/выкл) — v1 подразумевает базу (def); def ≠ off → блок стоял
  const diffOff = (kind: string) => { const d = c.kinds[kind]; return d.keys.some(k => (k in kv ? kv[k] !== '' && kv[k] != null && String(kv[k]) !== String(d.off[k] ?? 0) : k in d.def && String(d.def[k]) !== String(d.off[k]))); };
  const skip = new Set(['src.bars', 'src.tape', 'vol.natr', 'vol.rv', 'vol.atrw', 'vol.bbw', 'vol.rng', 'lvl.pivots', 'lvl.source', 'lvl.slant', 'line.minute', 'ent.line']);
  if (on1(kv.t1h) || on1(kv.t24)) add('src.turnover', {});
  for (const k of c.order) if (!skip.has(k) && (c.kinds[k].required || c.kinds[k].lane === 'sens' && diffOff(k) || c.kinds[k].lane === 'act' && (diffOff(k) || k === 'exec' || k === 'ent.tape'))) {
    if (k === 'sens.and' || k === 'pos.hub') continue;
    add(k, take(k));
  }
  add('sens.and', {}); add('pos.hub', take('pos.hub'));
  for (const b of g.blocks) for (const s of socks(c, g, b)) {
    if (s.st === 'ok') continue;
    if (s.port.ty === 'vol') { if (s.need) g = connect(c, g, `${c.kinds[b.kind].lane === 'sens' ? ng : nx}.vol`, s.key); continue; }
    const outs = g.blocks.filter(x => x.id !== b.id).flatMap(x => (c.kinds[x.kind]?.outs || []).filter(o => o.ty === s.port.ty).map(o => `${x.id}.${o.name}`));
    if (outs.length === 1) g = connect(c, g, outs[0], s.key);
  }
  return g;
}
