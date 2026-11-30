import {useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState} from 'react';
import {ints, money, num} from '@/lib/fmt';
import {POS, usd} from '@/lib/position';
import {VIEW, enumOf, eqV, fmtVal, fromConfig, parseIn, showV, unitOf, type KeyMeta, type Pair, type Val} from './graph';
import {TY_C, TY_N, addBlock2, blockOf, canWire, canon, catalogOf, checklist, clone2, connect, delBlock2, disconnect, ep, exportG2, fromV1, norm2, inPort, lostFor, outTy, problems2, pv, replaceSrc, socks, titleOf2,
  type B2, type Catalog, type G2, type Lane, type Wire} from './graph2';
import CATALOG from './catalog.json';
import DEFAULT_G2 from './default.graph.json';

// ── вкладка «Конструктор», граф v2 (TK-776 V2-P, arch-776v3 §5): блоки с гнёздами (слева, точка цвета типа) и выходами (справа); провод — тянуть от выхода к гнезду
// (подходящие гнёзда подсвечены, прочие притушены; тип — точное совпадение); клик по проводу + Del — снять; любой блок удаляется (×), гнёзда без источника — красные;
// «Пустой холст» — Минутки, Лента, Исполнение и список «собрать»; «по умолчанию» (fx300rk) только читается, «Восстановить по умолчанию» кладёт копию; ↶ / ↷ — граф целиком (провода тоже).
type Live = {tag: string | null; engine: boolean; busy: string[]; meta?: any; summary?: any; graph?: any};
type Run = {state: string; name?: string; tag?: string; sec?: number; expect?: number | null; step?: number; steps?: number; pos?: number; cached?: boolean; msg?: string; summary?: any; promoted?: boolean};      // TK-776 M2: /api/ctor/run
type Eq = {n: number; sum: number; days: number; start_ms: number; t: number[]; d: number[]; v: number[]};
type Edit = {id: string; k: string} | null;
type Drag = {from: string; ty: string; x: number; y: number; x0: number; y0: number} | null;
type Menu = {key: string; t: 'sock' | 'src'; x: number; y: number} | null;
const LANE: Record<Lane, [string, string, string]> = {ind: ['Источники и индикаторы', 'var(--c-ind)', 'индикатор'], sens: ['Сенсоры', 'var(--c-sen)', 'сенсор'], act: ['Действия', 'var(--c-act)', 'действие']};
const LS = 'p42ctor.layout';
const CAT: Catalog = catalogOf(CATALOG);
// «по умолчанию»: файл движка (V2-E src/breakout/graph/default.graph.json = fx300rk, G-A) — копия в каталоге страницы, только чтение
const DEF: G2 = Object.freeze(norm2(DEFAULT_G2)), DEF_C = canon(CAT, DEF);
const EMPTY_KINDS = ['src.bars', 'src.tape', 'exec'];
// подписи и единицы ключей — из вида блока экрана v1 (VIEW): «тейков», «от … NATR»
const LBL: Record<string, Pair> = Object.fromEntries(Object.values(VIEW).flatMap(v => v.main.map(x => [x.k, x])));
const FLG: Record<string, string> = Object.fromEntries(Object.values(VIEW).flatMap(v => v.flags || []));
Object.assign(LBL, {p: {k: 'p', l: 'период', u: 'мин'}, n: {k: 'n', l: 'окно', u: 'мин'}, k: {k: 'k', l: 'k', u: 'σ'}, tr: {k: 'tr', l: 'включён'}, kd: {k: 'kd', l: 'режим'}, fh: {k: 'fh', l: 'не старше', u: 'ч'},
  ft: {k: 'ft', l: 'после появления', u: 'мин'}, fc: {k: 'fc', l: 'без закрытий', u: 'мин'}, e2: {k: 'e2', l: 'у уровня', u: '%'}, w2: {k: 'w2', l: 'окно', u: 'мс'}, zs: {k: 'zs', l: 'за уровнем', u: '%'},
  sn: {k: 'sn', l: 'в единицах', u: '× NATR'}, ls: {k: 'ls', l: 'за зоной', u: '× NATR'}, sl: {k: 'sl', l: 'от уровня', u: '× NATR'}, tn: {k: 'tn', l: 'уровней'}, tno: {k: 'tno', l: 'отступ', u: '× NATR'},
  nx: {k: 'nx', l: 'против ≥', u: '× NATR'}, tu: {k: 'tu', l: 'не тронут', u: 'мин'}, s_glob: {k: 's_glob', l: 'стопов всего'}, w: {k: 'w', l: 'за', u: 'мин'}, ww: {k: 'ww', l: '→ пауза', u: 'мин'},
  busy: {k: 'busy', l: 'занято'}, cw: {k: 'cw', l: 'окно', u: 'мин'}, vf: {k: 'vf', l: 'режим'}, natr_min: {k: 'natr_min', l: 'NATR ≥', u: '%'}, vx: {k: 'vx', l: 'RV60 ≤', u: '%'}});
const ALIAS: Record<string, string> = {'vol.natr': 'natr нормированный atr', 'vol.atrw': 'atr wilder атр уайлдер', 'vol.bbw': 'bollinger боллинджер bb ширина полос', 'vol.rng': 'range диапазон high low', 'vol.rv': 'rv realized реализованная'};
const getJ = (u: string) => fetch(u, {cache: 'no-cache'}).then(r => (r.ok ? r.json() : null)).catch(() => null);
const hhmm = () => { const d = new Date(Date.now() + 4 * 3600e3), p = (n: number) => String(n).padStart(2, '0'); return p(d.getUTCHours()) + p(d.getUTCMinutes()); };
const dm = (s?: string) => (s ? `${s.slice(8, 10)}.${s.slice(5, 7)}` : '');
// сработал (summary.kinds Основного): вход — все сделки, выходы — по виду
const CNT: Record<string, [(s: any) => number, string]> = {
  'ent.tape': [s => s.n, 'входов'], 'stop.entry': [s => s.kinds?.stop || 0, 'стопов'], 'mng.trail': [s => s.kinds?.trail || 0, 'сделок'], 'exit.return': [s => (s.kinds?.rt || 0) + (s.kinds?.tx || 0), 'сделок'],
};
const STRUCT = new Set(['bars', 'tape', 'pos', 'levels', 'trades', 'event']);

// сводка прогона по сделкам «Эквити» (data/equity/runs/<метка>.json): Шарп по суткам (годовой, √365), просадка от максимума, перехай — самый долгий срок без нового максимума; Σ по суткам нарастающим
function eqStats(e: Eq | null) {
  if (!e || !e.v.length) return null;
  const day = new Array(e.days).fill(0);
  e.d.forEach((d, i) => { day[d] += e.v[i]; });
  const m = day.reduce((a, b) => a + b, 0) / day.length, sd = Math.sqrt(day.reduce((a, b) => a + (b - m) ** 2, 0) / Math.max(1, day.length - 1));
  let cum = 0, peak = 0, dd = 0, lastHi = e.start_ms, flat = 0;
  e.t.forEach((t, i) => { cum += e.v[i]; if (cum > peak) { flat = Math.max(flat, t - lastHi); peak = cum; lastHi = t; } dd = Math.max(dd, peak - cum); });
  flat = Math.max(flat, e.start_ms + e.days * 864e5 - lastHi);
  let c = 0;
  const curve = day.map(x => (c += x));
  return {sharpe: sd > 0 ? (m / sd) * Math.sqrt(365) : null, dd, flat: flat / 864e5, curve, start_ms: e.start_ms, sum: cum};
}
// компаундинг 100 % (владелец 30.11; В-238 — от депозита 500 $): счёт на начало суток d — acc_d, acc_0 = маржа 500 $ (позиция = счёт × 3), $ сделок — на позицию 1 500 $, acc_{d+1} = acc_d × (1 + pnl_d / маржа); ставка идёт за счётом —
// сделка суток входа d масштабируется на acc_d / маржа; дальше — та же сводка eqStats (Σ = acc_конец − маржа)
// В-238: сделки прогона ($ движка, номинал 500 $) и сводки /api/ctor (sum) — сразу в $ на позицию 1 500 $
const eqUsd = (e: Eq | null): Eq | null => (e && e.v ? {...e, sum: usd(e.sum), v: e.v.map(usd)} : e);
const smUsd = (s: any) => (s && s.sum != null ? {...s, sum: usd(s.sum)} : s);
function compound(e: Eq | null, mg: number): Eq | null {
  if (!e || !e.v.length) return e;
  const day = new Array(e.days).fill(0);
  e.d.forEach((d, i) => { day[d] += e.v[i]; });
  const k: number[] = [];
  let acc = mg;
  for (const x of day) { k.push(acc / mg); acc *= 1 + x / mg; }
  return {...e, v: e.v.map((x, i) => x * k[e.d[i]])};
}

// эквити полосы итогов (TK-796): $ нарастающим по суткам на позицию 1 500 $ (В-238); Основной — серый 1,4 px, Вариант — акцент 2 px, ноль пунктиром; наведение — дата и $ обеих линий
type Crv = {curve: number[]; start_ms: number};
const niceStep = (span: number, n: number) => { const r = span / n, p = 10 ** Math.floor(Math.log10(r || 1)), q = r / p; return (q <= 1 ? 1 : q <= 2 ? 2 : q <= 5 ? 5 : 10) * p; };
const dmy = (ms: number) => { const d = new Date(ms); return `${String(d.getUTCDate()).padStart(2, '0')}.${String(d.getUTCMonth() + 1).padStart(2, '0')}`; };
function EqChart({m, v, mName, vName, mg, cmp, onCmp}: {m: Crv | null; v: Crv | null; mName: string; vName: string; mg: number; cmp: boolean; onCmp: (on: boolean) => void}) {
  const ref = useRef<HTMLDivElement>(null);
  const [w, setW] = useState(0);
  const [hp, setHp] = useState<number | null>(null);
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    setW(el.clientWidth);
    const ro = new ResizeObserver(() => setW(el.clientWidth));
    ro.observe(el);
    return () => ro.disconnect();
  }, []);
  const ls = ([[m, 'm', mName], [v, 'v', vName]] as [Crv | null, string, string][]).filter(x => x[0] && x[0].curve.length > 0) as [Crv, string, string][];
  if (!ls.length) return <div className="eqc" ref={ref} />;
  const t0 = Math.min(...ls.map(x => x[0].start_ms)), off = (c: Crv) => Math.round((c.start_ms - t0) / 864e5);
  const n = Math.max(...ls.map(x => off(x[0]) + x[0].curve.length)), at = (c: Crv, p: number) => { const i = p - off(c); return i >= 0 && i < c.curve.length ? c.curve[i] : null; };
  const all = ls.flatMap(x => x[0].curve), lo0 = Math.min(0, ...all), hi0 = Math.max(0, ...all), stp = niceStep(hi0 - lo0 || 1, 3);
  const lo = Math.floor(lo0 / stp) * stp, hi = Math.ceil(hi0 / stp) * stp || stp;
  const H = 132, L = 64, R = 56, T = 8, B = 20, pw = Math.max(1, w - L - R), ph = H - T - B;
  const x = (p: number) => L + (n > 1 ? (p / (n - 1)) * pw : pw / 2), y = (val: number) => T + ph - ((val - lo) / (hi - lo)) * ph;
  const ticks: number[] = [];
  for (let t = lo; t <= hi + stp / 2; t += stp) ticks.push(Math.round(t / stp) * stp);
  // правая ось — % от начальной маржи (mg), свои круглые деления
  const pst = niceStep(((hi - lo) / mg) * 100, 3), pt: number[] = [];
  for (let q = Math.ceil(((lo / mg) * 100) / pst) * pst; q <= (hi / mg) * 100 + 1e-9; q += pst) pt.push(Math.round(q / pst) * pst);
  const xt = Array.from({length: Math.min(n, 7)}, (_, i) => Math.round((i * (n - 1)) / Math.max(1, Math.min(n, 7) - 1)));
  const path = (c: Crv) => c.curve.map((val, i) => `${i ? 'L' : 'M'}${x(i + off(c)).toFixed(1)},${y(val).toFixed(1)}`).join('');
  const move = (e: React.MouseEvent) => { const r = (e.currentTarget as SVGElement).getBoundingClientRect(), p = Math.round(((e.clientX - r.left - L) / pw) * (n - 1)); setHp(p >= 0 && p < n ? p : null); };
  return (
    <div className="eqc" ref={ref} data-eq={ls.map(z => z[1]).join('')} data-cmp={cmp ? 1 : 0}>
      <div className="lg">{ls.map(([, k, nm]) => <span key={k} data-lg={k}><i className={k} />{nm}</span>)}
        <label className="cmp"><input type="checkbox" data-act="compound" checked={cmp} onChange={e => onCmp(e.target.checked)} />компаундинг 100 %</label></div>
      {w > 0 && (
        <svg width={w} height={H} onMouseMove={move} onMouseLeave={() => setHp(null)}>
          {ticks.map(t => <g key={t}><line x1={L} x2={L + pw} y1={y(t)} y2={y(t)} className={t === 0 ? 'z' : 'gr'} /><text x={L - 6} y={y(t) + 4} textAnchor="end">{money(t, 0)} $</text></g>)}
          {pt.map(q => <text key={q} className="pr" data-pr={q} x={L + pw + 6} y={y((q * mg) / 100) + 4} textAnchor="start">{num(q, pst < 1 ? 1 : 0, true)} %</text>)}
          {xt.map(p => <text key={p} x={x(p)} y={H - 5} textAnchor={p === 0 ? 'start' : p === n - 1 ? 'end' : 'middle'}>{dmy(t0 + p * 864e5)}</text>)}
          {ls.map(([c, k]) => <path key={k} className={'ln ' + k} data-line={k} data-pts={c.curve.length} data-end={c.curve[c.curve.length - 1]} d={path(c)} />)}
          {hp != null && <line className="hl" x1={x(hp)} x2={x(hp)} y1={T} y2={T + ph} />}
          {hp != null && ls.map(([c, k]) => { const val = at(c, hp); return val == null ? null : <circle key={k} className={'dt ' + k} cx={x(hp)} cy={y(val)} r={3} />; })}
        </svg>
      )}
      {hp != null && (
        <div className="tip" data-tip={hp} style={x(hp) > w / 2 ? {right: w - x(hp) + 10} : {left: x(hp) + 10}}>
          <b>{dmy(t0 + hp * 864e5)}</b>
          {ls.map(([c, k, nm]) => { const val = at(c, hp); return <span key={k} data-tv={k}><i className={k} />{nm}<b>{val == null ? '—' : `${money(val, 2)} $ · ${num((val / mg) * 100, 1, true)} %`}</b></span>; })}
        </div>
      )}
    </div>
  );
}

// значение в строке блока: клик → поле на месте; Enter / уход — записать, Esc — отмена, Tab — следующее значение блока
function InlineVal({v, m, editing, onStart, onDone, onTab}: {v: Val; m?: KeyMeta; editing: boolean; onStart: () => void; onDone: (v: Val | undefined) => void; onTab: (back: boolean) => void}) {
  const shown = fmtVal(showV(v, m));
  const [txt, setTxt] = useState(shown);
  const [bad, setBad] = useState(false);
  const ref = useRef<HTMLInputElement>(null);
  useEffect(() => { if (editing) { setTxt(shown); setBad(false); setTimeout(() => ref.current?.select(), 0); } }, [editing]);
  if (!editing) return <b className="val" data-v={shown} onClick={e => { e.stopPropagation(); onStart(); }}>{shown}</b>;
  const commit = () => { const x = parseIn(txt, v, m); if (x === undefined) { setBad(true); return false; } onDone(x); return true; };
  return (
    <input ref={ref} className={'vin' + (bad ? ' bad' : '')} value={txt} size={Math.max(2, txt.length + 1)} onClick={e => e.stopPropagation()}
      onChange={e => { setTxt(e.target.value); setBad(false); }}
      onBlur={() => { if (parseIn(txt, v, m) === undefined) onDone(undefined); else commit(); }}
      onKeyDown={e => {
        if (e.key === 'Enter') { e.preventDefault(); commit(); }
        else if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); onDone(undefined); }
        else if (e.key === 'Tab') { e.preventDefault(); if (commit()) onTab(e.shiftKey); }
      }} />
  );
}

// поле инспектора: подпись · значение + единица · «осн.»
function Field({k, v, bv, m, pair, p, onSet, us = x => x}: {k: string; v: Val; bv: Val; m?: KeyMeta; pair?: Pair; p: Record<string, Val>; onSet: (v: Val) => void; us?: (s: string) => string}) {
  const opts = enumOf(m?.allowed || '');
  const [txt, setTxt] = useState(fmtVal(showV(v, m)));
  const [bad, setBad] = useState(false);
  useEffect(() => { setTxt(fmtVal(showV(v, m))); setBad(false); }, [v]);
  const chg = !eqV(v, bv), commit = () => { const x = parseIn(txt, v, m); if (x === undefined) { setBad(true); return; } if (!eqV(x, v)) onSet(x); };
  const lab = us(pair?.l || m?.note || k);
  return (
    <>
      <span className={'lb' + (chg ? ' c' : '')} title={[m?.note, m?.allowed && 'допустимо: ' + m.allowed].filter(Boolean).join(' · ') || k}>{lab}</span>
      {opts ? (
        <span className="seg sm wrapseg" data-f={k}>
          {opts.map(([o, t]) => <button key={String(o)} type="button" className={eqV(v, o) ? 'on' : ''} title={t} onClick={() => onSet(o)}>{t && t.length <= 12 ? t : fmtVal(o)}</button>)}
        </span>
      ) : (
        <span className={'in' + (chg ? ' c' : '') + (bad ? ' bad' : '')}>
          <input data-f={k} value={txt} onChange={e => { setTxt(e.target.value); setBad(false); }} onBlur={commit} onKeyDown={e => { if (e.key === 'Enter') commit(); if (e.key === 'Escape') { setTxt(fmtVal(showV(v, m))); setBad(false); } }} />
          <u>{us(unitOf(m, p, pair))}</u>
        </span>
      )}
      <span className="bs">осн. {fmtVal(showV(bv, m))}</span>
    </>
  );
}


// провода: от точки выхода (data-out) к точке гнезда (data-in), измерены после раскладки; цвет — тип; структурные (минутки, позиция, уровни…) — бледные, пока блок не выбран
type WP = {w: Wire; d: string; c: string; op: number};
function Wires({cv, g, tick, hot, selW, drag, onPick}: {cv: HTMLDivElement | null; g: G2; tick: number; hot: string; selW: Wire | null; drag: Drag; onPick: (w: Wire) => void}) {
  const [ps, setPs] = useState<WP[]>([]);
  useLayoutEffect(() => {
    if (!cv) return;
    const R = cv.getBoundingClientRect();
    const at = (sel: string) => { const e = cv.querySelector<HTMLElement>(sel); if (!e) return null; const q = e.getBoundingClientRect(); return {x: q.left - R.left + q.width / 2, y: q.top - R.top + q.height / 2}; };
    const out: WP[] = [];
    for (const w of g.wires) {
      const a = at(`[data-out="${w[0]}"]`), b = at(`[data-in="${w[1]}"]`);
      if (!a || !b) continue;
      const ty = outTy(CAT, g, w[0]) || '', dx = Math.max(40, Math.abs(b.x - a.x) / 2);
      out.push({w, d: `M${a.x},${a.y}C${a.x + dx},${a.y} ${b.x - dx},${b.y} ${b.x},${b.y}`, c: TY_C[ty] || '#888', op: STRUCT.has(ty) ? 0.16 : 0.55});
    }
    setPs(out);
  }, [cv, g, tick]);
  const isSel = (w: Wire) => !!selW && selW[0] === w[0] && selW[1] === w[1];
  return (
    <svg className="wires">
      {ps.map(p => {
        const lit = isSel(p.w) || (!!hot && (ep(p.w[0])[0] === hot || ep(p.w[1])[0] === hot));
        return (
          <g key={p.w.join('>')}>
            <path d={p.d} fill="none" stroke={p.c} strokeOpacity={lit ? 1 : hot ? p.op * 0.5 : p.op} strokeWidth={isSel(p.w) ? 3 : lit ? 2 : 1.3} />
            <path className="hit" d={p.d} data-wire={p.w.join('>')} fill="none" stroke="transparent" strokeWidth="10" onClick={e => { e.stopPropagation(); onPick(p.w); }} />
          </g>
        );
      })}
      {drag && <path d={`M${drag.x0},${drag.y0}C${drag.x0 + 60},${drag.y0} ${drag.x - 60},${drag.y} ${drag.x},${drag.y}`} fill="none" stroke={TY_C[drag.ty] || '#888'} strokeWidth="2" strokeDasharray="5 4" />}
    </svg>
  );
}

export function Ctor() {
  const [live, setLive] = useState<Live | null>(null);
  const [meta, setMeta] = useState<Record<string, KeyMeta>>({});
  const [base, setBase] = useState<G2 | null>(null);
  const [g, setG] = useState<G2 | null>(null);
  const [hist, setHist] = useState<{u: G2[]; r: G2[]}>({u: [], r: []});
  const [eq, setEq] = useState<Eq | null>(null);
  const margin = POS.margin;      // В-238: % и компаундинг — от маржи 500 $ (position.py)
  const [cmp, setCmp] = useState(false);      // компаундинг 100 % — линии и полоса итогов
  const [sel, setSel] = useState('');
  const [selW, setSelW] = useState<Wire | null>(null);
  const [hov, setHov] = useState('');
  const [tab, setTab] = useState<'blk' | 'runs'>('runs');
  const [drawer, setDrawer] = useState(false);
  const [h, setH] = useState(() => localStorage.getItem(LS) === 'h');
  const [edit, setEdit] = useState<Edit>(null);
  const [run, setRun] = useState<Run | null>(null);
  const [res, setRes] = useState<{tag: string; key: string; eq: Eq | null} | null>(null);
  const runKey = useRef('');
  const [err, setErr] = useState('');
  const [pal, setPal] = useState<{ty?: string; to?: string; kinds?: string[]} | null>(null);      // палитра; ty/to — для гнезда («+ источник»), kinds — шаг списка «собрать»
  const [q, setQ] = useState('');
  const [menu, setMenu] = useState<Menu>(null);
  const [drag, setDrag] = useState<Drag>(null);
  const [cv, setCv] = useState<HTMLDivElement | null>(null);
  const [tick, setTick] = useState(0);
  const rootRef = useRef<HTMLDivElement>(null);
  const cmdRef = useRef<HTMLDivElement>(null);
  const poll = useRef(0);

  const load = useCallback(() => {
    Promise.all([getJ('api/ctor/live'), getJ('data/config/run.json')]).then(([lv, cfg]) => {
      if (!lv) { setErr('нет ответа /api/ctor/live'); return; }
      const rows = (cfg?.rows || []) as any[];
      const m: Record<string, KeyMeta> = {};
      for (const r of rows) if ((r.kind === 'param' || r.kind === 'avail') && !m[r.key]) m[r.key] = r;
      // основной: граф v2 прогона; v1 (выгрузка движка или конфиг «Сделок») — переводится в v2
      const v = lv.graph;
      const gr: G2 | null = v?.v === 2 ? norm2(v) : v?.v === 1 ? fromV1(CAT, v, lv.tag || 'live') : rows.length ? fromV1(CAT, fromConfig(rows, lv.tag || 'live') as any, lv.tag || 'live') : null;
      if (!gr) { setErr('нет графа и конфига прогона (data/config/run.json)'); return; }
      setLive(lv); setMeta(m); setBase(gr); setG(clone2(gr));
      if (lv.tag) getJ(`data/equity/runs/${lv.tag}.json`).then(e => setEq(eqUsd(e)));
    });
  }, []);
  useEffect(load, [load]);
  useEffect(() => {
    if (!cv) return;
    const ro = new ResizeObserver(() => setTick(t => t + 1));
    ro.observe(cv);
    return () => ro.disconnect();
  }, [cv]);
  useEffect(() => {
    const el = cmdRef.current;
    if (!el) return;
    const ro = new ResizeObserver(() => rootRef.current?.style.setProperty('--cmdh', el.offsetHeight + 'px'));
    ro.observe(el);
    return () => ro.disconnect();
  }, [live]);
  useEffect(() => { localStorage.setItem(LS, h ? 'h' : 'v'); setTick(t => t + 1); }, [h]);
  useLayoutEffect(() => setTick(t => t + 1), [g, drag]);

  const commit = (ng: G2) => { if (ng === g) return; setHist({u: [...hist.u, g!].slice(-100), r: []}); setG(ng); };
  const undo = () => { if (!hist.u.length) return; setHist({u: hist.u.slice(0, -1), r: [...hist.r, g!]}); setG(hist.u[hist.u.length - 1]); setSelW(null); };
  const redo = () => { if (!hist.r.length) return; setHist({u: [...hist.u, g!], r: hist.r.slice(0, -1)}); setG(hist.r[hist.r.length - 1]); setSelW(null); };
  const setP = (id: string, k: string, v: Val) => { const b = blockOf(g!, id); if (!b || eqV(pv(CAT, b, k), v)) return; const ng = clone2(g!); ng.blocks = ng.blocks.map(x => (x.id === id ? {...x, p: {...x.p, [k]: v}} : x)); commit(ng); };
  const add = (kind: string) => {
    const [ng, id] = addBlock2(CAT, g!, kind);
    if (!id) return;
    let o = ng;
    if (pal?.to && pal.ty) { const out = CAT.kinds[kind].outs.find(x => x.ty === pal.ty); if (out) o = connect(CAT, o, `${id}.${out.name}`, pal.to); }
    commit(o); setSel(id); setPal(null);
  };
  const del = (id: string) => { commit(delBlock2(CAT, g!, id)); if (sel === id) setSel(''); setMenu(null); setSelW(null); };
  const restoreDef = () => { commit(clone2(DEF)); setSel(''); setSelW(null); };
  const emptyCanvas = () => {
    let e: G2 = {v: 2, name: 'пустой', side: g!.side || 'short', blocks: [], wires: [], ui: {}};
    for (const k of EMPTY_KINDS) e = addBlock2(CAT, e, k)[0];
    commit(e); setSel(''); setSelW(null);
  };

  // тянуть провод: от выхода; отпустить над гнездом (точка или строка гнезда) — провод, если тип тот же
  const startDrag = (e: React.PointerEvent, from: string) => {
    e.preventDefault(); e.stopPropagation();
    const R = cv!.getBoundingClientRect(), q2 = (e.currentTarget as HTMLElement).getBoundingClientRect();
    setDrag({from, ty: outTy(CAT, g!, from) || '', x0: q2.left - R.left + q2.width / 2, y0: q2.top - R.top + q2.height / 2, x: e.clientX - R.left, y: e.clientY - R.top});
  };
  useEffect(() => {
    if (!drag) return;
    const mv = (e: PointerEvent) => { const R = cv!.getBoundingClientRect(); setDrag(d => (d ? {...d, x: e.clientX - R.left, y: e.clientY - R.top} : d)); };
    const up = (e: PointerEvent) => {
      const t = (document.elementFromPoint(e.clientX, e.clientY) as HTMLElement | null)?.closest('[data-sock]') as HTMLElement | null, to = t?.dataset.sock;
      if (to && !canWire(CAT, g!, drag.from, to)) commit(connect(CAT, g!, drag.from, to));
      setDrag(null);
    };
    window.addEventListener('pointermove', mv); window.addEventListener('pointerup', up);
    return () => { window.removeEventListener('pointermove', mv); window.removeEventListener('pointerup', up); };
  }, [drag?.from, g]);

  const got = useCallback((r: Run) => {
    setRun(r);
    const tag = r.tag || r.name;
    if (r.state === 'done' && tag) { const key = runKey.current; getJ(`data/equity/runs/${tag}.json`).then(e => setRes({tag, key, eq: eqUsd(e)})); }
  }, []);
  const watch = useCallback((nm: string) => {
    clearTimeout(poll.current);
    const step = () => getJ('api/ctor/run?tag=' + encodeURIComponent(nm)).then((r: Run | null) => {
      if (r) got(r);
      if (!r || r.state === 'running' || r.state === 'queued') poll.current = window.setTimeout(step, 2000);
    });
    step();
  }, []);
  useEffect(() => () => clearTimeout(poll.current), []);

  const diff = useMemo(() => {
    const o: Record<string, string[]> = {};
    if (!g || !base) return o;
    const wi = (x: G2, id: string) => x.wires.filter(w => ep(w[1])[0] === id).map(w => w.join('>')).sort().join(' ');
    for (const b of g.blocks) {
      const a = blockOf(base, b.id);
      if (!a || a.kind !== b.kind) { o[b.id] = ['*']; continue; }
      const ks = CAT.kinds[b.kind]?.keys.filter(k => !eqV(pv(CAT, a, k), pv(CAT, b, k))) || [];
      if (wi(g, b.id) !== wi(base, b.id)) ks.push('in');
      o[b.id] = ks;
    }
    return o;
  }, [g, base]);
  const gone = g && base ? base.blocks.filter(b => !blockOf(g, b.id)) : [];
  const nChg = Object.values(diff).filter(x => x.length).length + gone.length;
  const probs = useMemo(() => (g ? problems2(CAT, g) : []), [g]), nSock = probs.filter(x => x.startsWith('не подключено')).length;
  const steps = useMemo(() => (g ? checklist(CAT, g) : []), [g]);
  const isDef = useMemo(() => !!g && canon(CAT, g) === DEF_C, [g]);
  const st = useMemo(() => eqStats(cmp ? compound(eq, margin) : eq), [eq, cmp, margin]);
  const vst = useMemo(() => eqStats(cmp ? compound(res?.eq || null, margin) : res?.eq || null), [res, cmp, margin]);
  const running = run?.state === 'running' || run?.state === 'queued', rt = run?.tag || run?.name || '';

  const go = () => {
    if (!g || !live || running || probs.length) return;
    const name = `${(live.tag || 'k').replace(/[^A-Za-z0-9_-]/g, '').slice(0, 30)}-${hhmm()}`;
    const body = {...exportG2(CAT, g), name, ui: {layout: h ? 'horizontal' : 'vertical'}};      // V2-P: граф v2 — опускает движок (`breakout graph lower`)
    runKey.current = JSON.stringify(g);
    setRes(null);
    setRun({state: 'running', name, sec: 0, msg: 'отправка'});
    fetch('api/ctor/run', {method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify({name, graph: body, parent: live.tag || null, label: name})})
      .then(r => r.json()).then((r: Run) => { got(r); if (r.tag && (r.state === 'running' || r.state === 'queued')) watch(r.tag); })
      .catch(e => setRun({state: 'error', msg: String(e)}));
  };
  const promote = (tag: string) => {
    if (!window.confirm(`«Сделки» покажут прогон ${tag}. Сделать основным?`)) return;
    fetch('api/ctor/promote', {method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify({tag})})
      .then(r => r.json()).then((r: Run) => { setRun(r); if (r.promoted) { setHist({u: [], r: []}); load(); } })
      .catch(e => setRun({state: 'error', msg: String(e)}));
  };
  // выгрузка графа (файл v2 для движка): «Выгрузить» — скачать .graph.json; window.P42CtorGraph() — то же для проверок
  (window as any).P42CtorGraph = () => (g ? exportG2(CAT, g) : null);
  const download = () => { const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([JSON.stringify(exportG2(CAT, g!), null, 1)], {type: 'application/json'})); a.download = `${g!.name || 'graph'}.graph.json`; a.click(); };

  const keys = useRef<(e: KeyboardEvent) => void>(() => {});
  keys.current = (e: KeyboardEvent) => {
    if (!rootRef.current || !rootRef.current.offsetParent) return;
    const inField = /^(INPUT|TEXTAREA|SELECT)$/.test((e.target as HTMLElement)?.tagName || '');
    if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') { e.preventDefault(); go(); return; }
    if (inField) return;
    if ((e.ctrlKey || e.metaKey) && (e.key === 'z' || e.key === 'Z' || e.key === 'я' || e.key === 'Я')) { e.preventDefault(); e.shiftKey ? redo() : undo(); return; }
    if ((e.ctrlKey || e.metaKey) && (e.key === 'y' || e.key === 'н')) { e.preventDefault(); redo(); return; }
    if (e.key === 'Escape') { setDrawer(false); setSel(''); setSelW(null); setPal(null); setMenu(null); setDrag(null); return; }
    if (e.key === 'Delete') { if (selW) { commit(disconnect(g!, selW)); setSelW(null); } else if (sel && blockOf(g!, sel)) del(sel); }
  };
  useEffect(() => { const f = (e: KeyboardEvent) => keys.current(e); window.addEventListener('keydown', f); return () => window.removeEventListener('keydown', f); }, []);

  if (err) return <div className="msg">{err}</div>;
  if (!g || !base || !live) return <div className="msg">загрузка…</div>;

  const s = smUsd(live.summary), chg = nChg > 0;
  const vr = res && run?.state === 'done' && res.tag === rt && res.tag !== live.tag && res.key === JSON.stringify(g) ? res : null, vs = vr ? smUsd(run!.summary) : null;
  const pick = (id: string) => { setSel(id); setSelW(null); setTab('blk'); setDrawer(true); };
  const mainOf = (b: B2) => (CAT.kinds[b.kind]?.keys || []).filter(k => LBL[k] && !FLG[k]).slice(0, 5);
  const srcTitle = (e: string) => {
    const b = blockOf(g, ep(e)[0]), d = b && CAT.kinds[b.kind];
    const o = d && d.outs.length > 1 ? ' · ' + (d.outs.find(x => x.name === ep(e)[1])?.title || ep(e)[1]) : '';
    return titleOf2(CAT, b) + (b && d?.keys[0] && /^vol\./.test(b.kind) ? ' ' + fmtVal(pv(CAT, b, d.keys[0])) : '') + o;
  };
  // подпись по подключённому источнику (быстрая правка 30.11): имя с периодом — «NATR 30 ≥ 0,4 %», «1 … 5 × NATR 30», на ATR — «2 × ATR Wilder 30»; без источника — «ед.»
  const uLab = (b: B2, x: string) => {
    if (!/NATR/.test(x) || /^vol\./.test(b.kind)) return x;
    const so = socks(CAT, g, b).find(y => y.port.ty === 'vol' && y.st === 'ok');
    return x.replace(/NATR/g, so ? srcTitle(so.from[0]) : 'ед.');
  };
  const openSock = (e: React.MouseEvent, key: string) => { e.stopPropagation(); const r = cv!.getBoundingClientRect(), q2 = (e.currentTarget as HTMLElement).getBoundingClientRect(); setMenu({key, t: 'sock', x: q2.left - r.left, y: q2.bottom - r.top + 4}); };
  const candOf = (key: string, ty: string) => g.blocks.flatMap(o => (CAT.kinds[o.kind]?.outs || []).filter(t => t.ty === ty).map(t => `${o.id}.${t.name}`)).filter(f => ep(f)[0] !== ep(key)[0]);
  const vols = (but: string) => g.blocks.filter(o => o.id !== but && CAT.kinds[o.kind]?.outs.some(t => t.ty === 'vol'));

  const blk = (b: B2) => {
    const d = CAT.kinds[b.kind], ln: Lane = d?.lane || 'act', bb = blockOf(base, b.id), df = diff[b.id] || [], isNew = !bb || bb.kind !== b.kind;
    const ss = socks(CAT, g, b), cnt = CNT[b.kind] && s ? CNT[b.kind] : null;
    const lost = d?.outs.length ? lostFor(CAT, g, b.id) : [];
    const red = ss.some(x => x.need && x.st !== 'ok');
    const prs = mainOf(b), fl = (d?.keys || []).filter(k => FLG[k]), isVolSrc = !!d?.outs.some(o => o.ty === 'vol');
    return (
      <div key={b.id} data-b={b.id} data-kind={b.kind} className={`blk ${ln}${df.length ? ' chg' : ''}${isNew ? ' new' : ''}${red ? ' bad' : ''}${sel === b.id ? ' sel' : ''}${isVolSrc ? ' vol' : ''}`}
        onClick={() => pick(b.id)} onMouseEnter={() => setHov(b.id)} onMouseLeave={() => setHov('')}
        onContextMenu={isVolSrc ? e => { e.preventDefault(); const r = cv!.getBoundingClientRect(); setMenu({key: b.id, t: 'src', x: e.clientX - r.left, y: e.clientY - r.top}); } : undefined}>
        <div className="hd">
          <span className="t">{titleOf2(CAT, b)}</span>
          {isNew && <span className="tagn">новый</span>}
          {cnt && <span className={'cnt' + (chg ? ' stale' : '')} data-cnt={cnt[0](s)} title={chg ? 'счётчик основного; вариант не прогнан' : 'сработал в основном'}>{cnt[0](s)} {cnt[1]}</span>}
          <button type="button" className="del" data-del={b.id} title="удалить с холста (Del)" onClick={e => { e.stopPropagation(); del(b.id); }}>×</button>
        </div>
        {(ss.length > 0 || (d?.outs.length || 0) > 0) && (
          <div className="io">
            <div className="ins2">
              {ss.map(x => {
                const ok = drag ? !canWire(CAT, g, drag.from, x.key) : null, cls = `sk ${x.st === 'ok' ? 'ok' : x.need ? 'red' : 'idle'}${ok === true ? ' can' : ok === false ? ' no' : ''}`;
                return (
                  <div key={x.key} className={cls} data-sock={x.key} data-st={x.st} data-ty={x.port.ty} title={`${x.port.title} · ${x.port.ty}${x.need ? ' · нужно' : ' · необязательно'}${x.port.multi ? ' · много проводов' : ''}`} onClick={e => openSock(e, x.key)}>
                    <i className="pd" data-in={x.key} style={{'--t': TY_C[x.port.ty]} as any} />
                    <span className="pn">{x.port.title}</span>
                    {x.st === 'ok' ? (x.port.multi ? <b>{x.from.length}</b> : <b>← {srcTitle(x.from[0])}</b>) : x.need ? <em>не подключено{x.lost ? ` (было: ${x.lost})` : ''}</em> : <em className="o">—</em>}
                    {x.st !== 'ok' && x.need && <button type="button" className="ghost" data-ghost={x.key} onClick={e => { e.stopPropagation(); setPal({ty: x.port.ty, to: x.key}); setQ(''); }}>+ источник</button>}
                  </div>
                );
              })}
            </div>
            <div className="outs2">
              {d?.outs.map(o => { const k = `${b.id}.${o.name}`, n = g.wires.filter(w => w[0] === k).length; return (
                <div key={k} className="po" title={`выход · ${o.ty} · тянуть к гнезду`}><span>{o.title}{n ? ` → ${n}` : ''}</span><i className="pd out" data-out={k} style={{'--t': TY_C[o.ty]} as any} onPointerDown={e => startDrag(e, k)} onClick={e => e.stopPropagation()} /></div>); })}
            </div>
          </div>
        )}
        {prs.length > 0 && (
          <div className="kvs">
            {prs.map((k, i) => {
              const m = meta[k], v = pv(CAT, b, k), bv = bb && !isNew ? pv(CAT, bb, k) : null, ch = !!bb && !isNew && !eqV(v, bv), u = uLab(b, unitOf(m, {...CAT.kinds[b.kind].def, ...b.p}, LBL[k]));
              return (
                <span className="kv" key={k} data-k={k}>
                  {uLab(b, LBL[k].l)} {ch && <s>{fmtVal(showV(bv, m))}</s>}
                  <span className={ch ? 'c' : ''}>
                    <InlineVal v={v} m={m} editing={edit?.id === b.id && edit.k === k} onStart={() => { setEdit({id: b.id, k}); setSel(b.id); }}
                      onDone={nv => { setEdit(null); if (nv !== undefined) setP(b.id, k, nv); }}
                      onTab={back => { const nx = prs[(i + (back ? prs.length - 1 : 1)) % prs.length]; setEdit({id: b.id, k: nx}); }} />
                  </span>
                  {u && <u> {u}</u>}
                </span>
              );
            })}
          </div>
        )}
        {fl.length > 0 && <div className="flags">{fl.map(k => { const v = !eqV(pv(CAT, b, k) ?? 0, 0); return <button type="button" key={k} data-flag={k} className="flag" onClick={e => { e.stopPropagation(); setP(b.id, k, v ? 0 : 1); }}>{v ? '✓ ' + FLG[k] : <s>{FLG[k]}</s>}</button>; })}</div>}
        {lost.length > 0 && <div className="vout">{lost.map(l => <button type="button" key={l.id} className="rew" data-rewire={l.id} onClick={e => { e.stopPropagation(); commit(replaceSrc(CAT, g, l.id, b.id)); }}>подключить вместо {l.title} ({l.n})</button>)}</div>}
      </div>
    );
  };

  const lane = (ln: Lane) => {
    const bl = g.blocks.filter(b => (CAT.kinds[b.kind]?.lane || 'act') === ln);
    const head = <h2><i style={{background: LANE[ln][1]}} />{LANE[ln][0]}<button type="button" className="add" data-add={ln} title="палитра блоков" onClick={e => { e.stopPropagation(); setPal({}); setQ(''); }}>+ {LANE[ln][2]}</button></h2>;
    const order = (b: B2) => CAT.order.indexOf(b.kind);
    const grps = [...new Set(bl.map(b => CAT.kinds[b.kind]?.group || ''))].sort((x, y) => CAT.groups.indexOf(x) - CAT.groups.indexOf(y));
    return (
      <section className={`lane ${ln}l`} key={ln}>{head}
        <div className="groups">{grps.map(gr => <div className="grp" key={gr}>{ln !== 'sens' && <h3>{gr}</h3>}<div className="stack">{bl.filter(b => (CAT.kinds[b.kind]?.group || '') === gr).sort((x, y) => order(x) - order(y)).map(blk)}</div></div>)}</div>
      </section>
    );
  };

  // ячейка полосы: Вариант (прогон на экране) / «осн. X · Δ ±Y» — цвет Δ по направлению (dir 1: больше — лучше, −1: больше — хуже); правка без прогона — «—»;
  // деньги (pc) — $ и % от маржи (владелец 30.11: «всегда теперь выводишь с процентами»)
  const cell = (key: string, l: string, a: number | null, b: number | null, f: (x: number, sg?: boolean) => string, dir: 1 | -1, cls = '', vcls = '', pc = false) => {
    const fa = a != null ? f(a) : '—', d = vr && a != null && b != null ? b - a : null, same = d == null || f(b!) === fa;
    const dc = same ? '' : (d! > 0) === (dir > 0) ? 'good' : 'bad', sg0 = key === 'sum';
    const P = (x: number | null, sg: boolean) => (pc && x != null ? <small> {num((x / margin) * 100, 1, sg)} %</small> : null);
    return (
      <div key={key} data-cell={key} data-of={vr ? vr.tag : chg ? 'draft' : 'base'}><div className="l">{l}</div>
        {vr ? <div className={'v ' + vcls}>{b != null ? f(b) : '—'}{P(b, sg0)}</div> : <div className={'v ' + (chg ? 'na' : cls)}>{chg ? '—' : <>{fa}{P(a, sg0)}</>}</div>}
        <div className="b">{vr || chg ? <><span>осн. {fa}{P(a, sg0)}</span>{d != null && <span className={'dl ' + dc} data-d={d}> · Δ {f(d, true)}{P(d, true)}</span>}</> : 'основной'}</div></div>
    );
  };
  const sumA = s ? (cmp ? st?.sum ?? s.sum : s.sum) : 0, sumB = vs ? (cmp ? vst?.sum ?? vs.sum : vs.sum) : 0, pos = sumA >= 0 ? 'pos' : 'neg', vpos = sumB >= 0 ? 'pos' : 'neg';
  const sb = sel ? blockOf(g, sel) : undefined;
  const runCard = (
    <div className="runr cur" data-run={live.tag || ''}>
      <div className="r1"><span className="nm">{live.tag || '—'}</span><span className="bd">основной</span></div>
      <div className="tagm">на «Сделках» · {dm(live.meta?.lo)}–{dm(live.meta?.hi)}</div>
      <div className="nums">
        <span>сделок<b>{s ? ints(s.n) : '—'}</b></span><span>Σ $<b className={s && s.sum < 0 ? 'bad' : 'good'}>{s ? money(s.sum, 2) : '—'}</b></span>
        <span>Шарп<b>{st?.sharpe != null ? num(st.sharpe, 2) : '—'}</b></span><span>просадка<b>{st ? num(st.dd, 2) : '—'}</b></span><span>перехай<b>{st ? num(st.flat, 1) : '—'}</b></span>
      </div>
    </div>
  );
  const inspector = () => {
    if (!sb) return <div className="sub">блок не выбран — клик по блоку</div>;
    const d = CAT.kinds[sb.kind], ln: Lane = d?.lane || 'act', bb = blockOf(base, sb.id), same = !!bb && bb.kind === sb.kind;
    const cnt = CNT[sb.kind] && s ? CNT[sb.kind] : null, ss = socks(CAT, g, sb);
    const row = (k: string) => <Field key={k} k={k} v={pv(CAT, sb, k)} bv={same ? pv(CAT, bb!, k) : null} m={meta[k] ?? (d?.allowed[k] ? {key: k, val: '', unit: '', note: '', allowed: d.allowed[k], inrun: true} : undefined)} pair={LBL[k] || (FLG[k] ? {k, l: FLG[k]} : undefined)} p={{...d.def, ...sb.p}} us={x => uLab(sb, x)} onSet={v => setP(sb.id, k, v)} />;
    const vs2 = d?.outs.some(o => o.ty === 'vol') ? vols(sb.id) : [];
    return (
      <div data-insp={sb.id}>
        <div className="ihd"><span className="ltag" style={{color: LANE[ln][1], background: `color-mix(in srgb, ${LANE[ln][1]} 16%, transparent)`}}>{d?.group || 'неизвестный вид'}</span><b>{titleOf2(CAT, sb)}</b><code className="kd">{sb.kind}</code></div>
        {d && d.keys.length > 0 && <div className="fl">{d.keys.map(row)}</div>}
        {cnt && <><div className="sub">Сработал</div><div className="fl2"><span>{cnt[1]} в основном</span><b>{cnt[0](s)}</b></div></>}
        {ss.length > 0 && <><div className="sub">Гнёзда</div>{ss.map(x => {
          const cands = candOf(x.key, x.port.ty);
          return (
            <div key={x.key} className="isock" data-isock={x.key}><span className={'lb' + (x.st !== 'ok' && x.need ? ' bad' : '')}><i className="d" style={{background: TY_C[x.port.ty]}} /> {x.port.title} · {TY_N[x.port.ty] || x.port.ty}{x.need ? '' : ' (необяз.)'}</span>
              <div className="flags">{cands.map(f => { const on = x.from.includes(f); return <button type="button" key={f} className={'flag' + (on ? ' c' : '')} data-wire-to={f} onClick={() => commit(on ? disconnect(g, [f, x.key]) : connect(CAT, g, f, x.key))}>{on ? '● ' : ''}{srcTitle(f)}</button>; })}
                {!cands.length && <button type="button" className="flag" onClick={() => { setPal({ty: x.port.ty, to: x.key}); setQ(''); }}>нет источника «{TY_N[x.port.ty]}» — + блок</button>}</div>
            </div>);
        })}</>}
        {vs2.length > 0 && <><div className="sub">Заменить на… (все провода этого источника)</div>
          <div className="flags">{vs2.map(o => <button type="button" key={o.id} className="flag" data-replace={o.id} onClick={() => commit(replaceSrc(CAT, g, sb.id, o.id))}>{srcTitle(o.id + '.vol')}</button>)}</div></>}
        <div className="ifoot">
          <button type="button" data-act="block-base" disabled={!(diff[sb.id] || []).length || !same} onClick={() => { const ng = clone2(g); ng.blocks = ng.blocks.map(x => (x.id === sb.id ? JSON.parse(JSON.stringify(bb)) : x)); commit(ng); }}>Блок к основному</button>
          <button type="button" data-act="block-del" onClick={() => del(sb.id)}>Удалить</button>
        </div>
      </div>
    );
  };

  const runBtn = run?.state === 'queued' ? '… в очереди' : running ? `■ ${run?.sec ?? 0} с` : '▶ Прогнать';
  const ql = q.trim().toLowerCase();
  const palKinds = CAT.order.filter(k => {
    const d = CAT.kinds[k];
    if (pal?.ty && !d.outs.some(o => o.ty === pal.ty)) return false;
    if (pal?.kinds && !pal.kinds.includes(k)) return false;
    return !ql || (d.title + ' ' + k + ' ' + d.group + ' ' + d.synonyms.join(' ') + ' ' + (ALIAS[k] || '')).toLowerCase().includes(ql);
  });
  const needSteps = steps.filter(x => !x.ok);
  const menuEl = () => {
    if (!menu) return null;
    if (menu.t === 'sock') {
      const p = inPort(CAT, g, menu.key), from = g.wires.filter(w => w[1] === menu.key).map(w => w[0]);
      if (!p) return null;
      return (
        <div className="cmenu" data-menu="sock" style={{left: menu.x, top: menu.y}} onClick={e => e.stopPropagation()}>
          <div className="mh">{titleOf2(CAT, blockOf(g, ep(menu.key)[0]))} · {p.title} ({TY_N[p.ty] || p.ty}) ← …</div>
          {candOf(menu.key, p.ty).map(f => <button type="button" key={f} data-menu-to={f} onClick={() => { commit(from.includes(f) ? disconnect(g, [f, menu.key]) : connect(CAT, g, f, menu.key)); setMenu(null); }}>{from.includes(f) ? '● ' : ''}{srcTitle(f)}</button>)}
          {from.length > 0 && !p.multi && <button type="button" data-menu-off="1" onClick={() => { commit(disconnect(g, [from[0], menu.key])); setMenu(null); }}>отключить</button>}
          <button type="button" data-menu-pal="1" onClick={() => { setMenu(null); setPal({ty: p.ty, to: menu.key}); setQ(''); }}>+ новый источник…</button>
        </div>
      );
    }
    return (
      <div className="cmenu" data-menu="src" style={{left: menu.x, top: menu.y}} onClick={e => e.stopPropagation()}>
        <div className="mh">заменить {srcTitle(menu.key + '.vol')} на…</div>
        {vols(menu.key).map(v => <button type="button" key={v.id} data-menu-to={v.id} onClick={() => { commit(replaceSrc(CAT, g, menu.key, v.id)); setMenu(null); }}>{srcTitle(v.id + '.vol')}</button>)}
        <button type="button" data-menu-pal="1" onClick={() => { setMenu(null); setPal({ty: 'vol'}); setQ(''); }}>+ новый источник…</button>
      </div>
    );
  };
  return (
    <div ref={rootRef} className={'ctor2' + (h ? ' H' : '')}>
      <div className="cmd" ref={cmdRef}>
        <div className="cmd-row">
          <span className="vsel" data-variant={chg ? 'draft' : 'base'}>{chg ? 'черновик' : live.tag || base.name}{chg && <span className="k">от {live.tag || base.name}</span>}</span>
          <span className="chip"><span className="dot" />основной {live.tag || '—'}</span>
          <span className="chip">{g.side === 'long' ? 'лонг' : 'шорт'}{live.meta ? ` · ${dm(live.meta.lo)}–${dm(live.meta.hi)}` : ''}</span>
          {chg && <span className="chip ed" data-changed={nChg}>изменено: {nChg} {nChg === 1 ? 'блок' : nChg < 5 ? 'блока' : 'блоков'}</span>}
          {chg && !vr && !running && <span className="chip stale" data-stale="1">не прогнан</span>}
          {probs.length > 0 && <span className="chip err" data-probs={probs.length} data-nsock={nSock} title={probs.join(' · ')}>{nSock ? `не подключено: ${nSock}` : probs[0]}</span>}
          {run?.state === 'running' && <span className="chip ed" data-run-state="running" title={run.msg || ''}>{rt}: считает {run.sec ?? 0} с{run.expect ? ` из ~${run.expect}` : ''}{run.steps ? ` · шаг ${run.step ?? 0} из ${run.steps}` : ''}</span>}
          {run?.state === 'queued' && <span className="chip stale" data-run-state="queued" data-queue={run.pos} title={run.msg || ''}>{rt}: {run.msg || 'в очереди'}{run.expect ? ` · прогон ~${run.expect} с` : ''}</span>}
          {run && !['running', 'queued', 'done'].includes(run.state) && <span className={'chip ' + (run.state === 'error' ? 'err' : 'stale')} data-run-state={run.state} title={run.msg || ''}>{run.state === 'wait_engine' ? 'ждёт движок' : run.state === 'busy' ? 'очередь: ' + (run.msg || 'движок занят') : 'ошибка' + (run.msg ? ': ' + run.msg.slice(0, 80) : '')}</span>}
          {run?.state === 'done' && !(chg && !vr) && <span className="chip done" data-run-state="done">{rt}: {run.summary ? `${ints(run.summary.n)} сд., Σ ${money(usd(run.summary.sum), 2)} $` : 'готово'}{run.cached ? ' · из кэша' : ''}{run.sec != null ? ` · ${run.sec} с` : ''}
            {' · '}<a data-trades={rt} href={`#trades/${rt}/0`}>«Сделки» прогона</a>
            {rt === live.tag ? <span data-badge="live"> · основной</span> : <>{' · '}<button type="button" className="lnk" data-promote={rt} onClick={() => promote(rt)}>Сделать основным</button></>}</span>}
          <button type="button" className="ib" data-act="undo" title="назад, Ctrl+Z" disabled={!hist.u.length} onClick={undo}>↶</button>
          <button type="button" className="ib" data-act="redo" title="вперёд, Ctrl+Shift+Z" disabled={!hist.r.length} onClick={redo}>↷</button>
          <button type="button" className="ib" data-act="to-base" title="к основному" disabled={!chg} onClick={() => commit(clone2(base))}>⟲<span className="lbl"> К основному</span></button>
          <span className="sp" />
          <button type="button" className="ib narrow" data-act="runs" title="прогоны" onClick={() => { setTab('runs'); setDrawer(true); }}>☰<span className="lbl"> Прогоны 1</span></button>
          <span className="seg">
            <button type="button" className={!h ? 'on' : ''} data-layout="v" title="вертикально" onClick={() => setH(false)}>⇥<span className="lbl"> Вертикально</span></button>
            <button type="button" className={h ? 'on' : ''} data-layout="h" title="горизонтально" onClick={() => setH(true)}>⤓<span className="lbl"> Горизонтально</span></button>
          </span>
          <button type="button" className="runb" data-run="1" disabled={running || probs.length > 0} title={probs.length ? probs.join(' · ') : 'Ctrl+Enter'} onClick={go}>{runBtn} <kbd>Ctrl ↵</kbd></button>
        </div>
        <div className="strip">
          {cell('n', 'Сделок', s ? s.n : null, vs ? vs.n : null, (x, sg) => (x < 0 ? '−' : sg && x > 0 ? '+' : '') + ints(Math.abs(x)), 1)}
          {cell('sum', `Σ, позиция ${ints(POS.pos)} $ · % от маржи ${margin} $`, s ? (cmp ? st?.sum ?? null : s.sum) : null, vs ? (cmp ? vst?.sum ?? null : vs.sum) : null, x => money(x, 2) + ' $', 1, pos, vpos, true)}
          {cell('sharpe', 'Шарп, год', st?.sharpe ?? null, vst?.sharpe ?? null, (x, sg) => num(x, 2, sg), 1)}
          {cell('dd', 'Просадка $ · %', st ? st.dd : null, vst ? vst.dd : null, (x, sg) => num(x, 2, sg) + ' $', -1, '', '', true)}
          {cell('flat', 'Перехай', st ? st.flat : null, vst ? vst.flat : null, (x, sg) => num(x, 1, sg) + ' дн', -1)}
          <div className="links"><a href="#trades">Сделки ›</a><a href="#equity">Эквити ›</a></div>
        </div>
        <EqChart m={st} v={vr ? vst : null} mName={'основной ' + (live.tag || '')} vName={vr ? vr.tag : ''} mg={margin} cmp={cmp} onCmp={setCmp} />
      </div>
      <div className="body">
        <div className={'canvas' + (drag ? ' dragging' : '')} ref={setCv} onClick={() => { setMenu(null); setSelW(null); }}>
          {running && <div className="prog2" />}
          <div className="cbar">
            {isDef ? <span className="chip pre" data-preset="default">по умолчанию · fx300rk</span> : <span className="chip" data-preset="">свой граф</span>}
            <button type="button" className="ib" data-act="restore-default" disabled={isDef} title="граф по умолчанию (fx300rk) на холст; текущий — в ↶" onClick={restoreDef}>⟲ Восстановить по умолчанию</button>
            <button type="button" className="ib" data-act="empty" title="Минутки, Лента, Исполнение; «по умолчанию» не меняется" onClick={emptyCanvas}>Пустой холст</button>
            <button type="button" className="ib" data-act="palette" onClick={e => { e.stopPropagation(); setPal(pal ? null : {}); setQ(''); }}>+ блок</button>
            <button type="button" className="ib" data-act="export" title="граф v2 для движка (.graph.json)" onClick={download}>⤓ Выгрузить</button>
            {selW && <span className="chip ed" data-selw={selW.join('>')}>провод {srcTitle(selW[0])} → {titleOf2(CAT, blockOf(g, ep(selW[1])[0]))} · {inPort(CAT, g, selW[1])?.title} <button type="button" className="lnk" data-act="unwire" onClick={e => { e.stopPropagation(); commit(disconnect(g, selW)); setSelW(null); }}>снять (Del)</button></span>}
            {needSteps.length > 0 && (
              <span className="need" data-need={needSteps.length}>собрать: {steps.map((x, i) => <span key={x.t}>{i > 0 && ' → '}<button type="button" data-step={x.t} className={x.ok ? 'ok' : x.has ? 'half' : ''} title={x.ok ? 'готово' : x.has ? 'есть, гнёзда не подключены' : 'добавить'}
                onClick={e => { e.stopPropagation(); if (x.kinds.length === 1 && !x.has) add(x.kinds[0]); else { setPal({kinds: x.kinds}); setQ(''); } }}>{x.ok ? '✓ ' : ''}{x.t}</button></span>)}</span>
            )}
          </div>
          {pal && (
            <div className="pal" data-pal="1" data-pal-ty={pal.ty || ''} onClick={e => e.stopPropagation()}>
              <input autoFocus data-pal-q="1" placeholder="поиск: atr, боллинджер, диапазон…" value={q} onChange={e => setQ(e.target.value)} onKeyDown={e => { if (e.key === 'Escape') setPal(null); if (e.key === 'Enter' && palKinds.length === 1) add(palKinds[0]); }} />
              <button type="button" className="x" onClick={() => setPal(null)}>×</button>
              {pal.ty && <div className="sub">источник «{TY_N[pal.ty] || pal.ty}»{pal.to ? ` для «${titleOf2(CAT, blockOf(g, ep(pal.to)[0]))}» — подключится сразу` : ''}</div>}
              <div className="pgs">
                {CAT.groups.map(gn => {
                  const xs = palKinds.filter(k => CAT.kinds[k].group === gn);
                  return xs.length ? (
                    <div className="pg" key={gn} data-pg={gn}><h4>{gn}</h4>
                      {xs.map(k => { const d = CAT.kinds[k], here = !d.multi && g.blocks.some(b => b.kind === k); return (
                        <button type="button" key={k} className="pi" data-pal-add={k} disabled={here} onClick={() => add(k)} title={here ? 'уже на холсте' : k}>
                          <span className="pd2">{d.ins.map(x => <i key={x.name} className="d" style={{background: TY_C[x.ty]}} title={`${x.title} · ${x.ty}`} />)}</span>
                          <span className="pn">{d.title}</span><span className="pd2">{d.outs.map(x => <i key={x.name} className="d" style={{background: TY_C[x.ty]}} title={`выход ${x.title} · ${x.ty}`} />)}</span>{here && <em>на холсте</em>}
                        </button>); })}
                    </div>) : null;
                })}
                {!palKinds.length && <div className="sub">ничего не найдено</div>}
              </div>
            </div>
          )}
          {menuEl()}
          <Wires cv={cv} g={g} tick={tick} hot={hov || sel} selW={selW} drag={drag} onPick={w => { setSelW(w); setMenu(null); }} />
          <div className="lanes">
            {lane('ind')}<div className="gut" data-g="1" />{lane('sens')}<div className="gut" data-g="2" />{lane('act')}
          </div>
        </div>
        <aside className={'insp' + (drawer ? ' open' : '')} data-tab={tab}>
          <div className="itabs">
            <button type="button" className={tab === 'blk' ? 'on' : ''} data-itab="blk" onClick={() => setTab('blk')}>Блок</button>
            <button type="button" className={tab === 'runs' ? 'on' : ''} data-itab="runs" onClick={() => setTab('runs')}>Прогоны 1</button>
            <button type="button" className="x" title="закрыть, Esc" onClick={() => setDrawer(false)}>×</button>
          </div>
          <div className="pad">{tab === 'runs' ? runCard : inspector()}</div>
        </aside>
      </div>
    </div>
  );
}
