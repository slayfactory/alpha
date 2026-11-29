import {useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState} from 'react';
import {ints, money, num} from '@/lib/fmt';
import {COLS, GRPS, KINDS, REQ, SOCK, VIEW, VOLK, VOL_DEF, blockDiff, canOff, clone, colOf, enumOf, eqV, findBlock, fmtVal, fromConfig, grpOf, isBad, isOn, isVol, keysLine, lower, loweredKeys, normalize, parseIn, problems, rewire, setOn, showV, sockOf, titleOf, uSub, unitOf, volName, wire, wireOne, type Block, type Col, type Graph, type KeyMeta, type Pair, type Val} from './graph';
import {defaultGraph} from './default';

// ── вкладка «Конструктор», экран v2 (TK-776 M1, design-776v2 §4–§5): на всю ширину; командная строка и полоса итогов липкие; три полосы Индикаторы | Сенсоры | Действия,
// включённые сенсоры → шина «И» → «Вход»; значения правятся в блоке; справа «Блок» / «Прогоны»; изменения против Основного (прогон на «Сделках») видны на значении; счётчики — summary.kinds Основного.
type Live = {tag: string | null; engine: boolean; busy: string[]; meta?: any; summary?: any; graph?: Graph | null};
type Run = {state: string; name?: string; tag?: string; sec?: number; expect?: number | null; step?: number; steps?: number; pos?: number; cached?: boolean; msg?: string; summary?: any; promoted?: boolean};      // TK-776 M2: /api/ctor/run
type Eq = {n: number; sum: number; days: number; start_ms: number; t: number[]; d: number[]; v: number[]};
type Edit = {id: string; k: string} | null;
const LANE: Record<Col, [string, string, string]> = {ind: ['Индикаторы', 'var(--c-ind)', 'индикатор'], sens: ['Сенсоры', 'var(--c-sen)', 'сенсор'], act: ['Действия', 'var(--c-act)', 'действие']};
const LS = 'p42ctor.layout';
// палитра (arch-776v3 §5): группы видов; поиск — по имени и синонимам
const PAL: [string, string[]][] = [['Источники', ['turnover']], ['Волатильность', VOLK], ['Уровни', ['levels']], ['Сенсоры', ['live', 'squeeze', 'hours', 'zone', 'fresh', 'consol', 'approach', 'feature']],
  ['Входы', ['kill_level', 'entry']], ['Позиция', ['stop', 'ladder', 'breakeven', 'trail', 'exit']], ['Портфель', ['portfolio', 'exec']]];
const ALIAS: Record<string, string> = {natr: 'natr нормированный atr', atrw: 'atr wilder атр уайлдер', bbw: 'bollinger боллинджер bb ширина полос', rng: 'range диапазон high low'};
const DEF = normalize(defaultGraph()), DEF_KEYS = loweredKeys(DEF);
type Menu = {id: string; t: 'sock' | 'src'; x: number; y: number} | null;
const getJ = (u: string) => fetch(u, {cache: 'no-cache'}).then(r => (r.ok ? r.json() : null)).catch(() => null);
const hhmm = () => { const d = new Date(Date.now() + 4 * 3600e3), p = (n: number) => String(n).padStart(2, '0'); return p(d.getUTCHours()) + p(d.getUTCMinutes()); };
const dm = (s?: string) => (s ? `${s.slice(8, 10)}.${s.slice(5, 7)}` : '');
const blocks = (g: Graph) => COLS.flatMap(c => g[c]);
// сработал (summary.kinds Основного): вход — все сделки, выходы — по виду
const CNT: Record<string, [(s: any) => number, string]> = {
  entry: [s => s.n, 'входов'], stop: [s => s.kinds?.stop || 0, 'стопов'], trail: [s => s.kinds?.trail || 0, 'сделок'], exit: [s => (s.kinds?.rt || 0) + (s.kinds?.tx || 0), 'сделок'],
};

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
  return {sharpe: sd > 0 ? (m / sd) * Math.sqrt(365) : null, dd, flat: flat / 864e5, curve};
}

function Spark({a}: {a: number[]}) {
  if (a.length < 2) return null;
  const W = 300, H = 44, lo = Math.min(0, ...a), hi = Math.max(...a), y = (v: number) => H - 3 - ((v - lo) / (hi - lo || 1)) * (H - 6), x = (i: number) => (i / (a.length - 1)) * W;
  return (
    <svg viewBox={`0 0 ${W} ${H}`} preserveAspectRatio="none">
      <line x1="0" x2={W} y1={y(0)} y2={y(0)} stroke="var(--border)" strokeDasharray="3 3" vectorEffect="non-scaling-stroke" />
      <path d={a.map((v, i) => `${i ? 'L' : 'M'}${x(i).toFixed(1)},${y(v).toFixed(1)}`).join('')} fill="none" stroke="var(--z400)" strokeWidth="1.4" vectorEffect="non-scaling-stroke" />
    </svg>
  );
}

// провода (§5.3): индикатор → сенсор по своей дорожке в просвете 1; включённый сенсор → шина «И» (просвет 2) → «Вход»; к выключенным блокам и между действиями проводов нет
type W = {d: string; c: string; w: number; op: number; dash?: string; ends: string[]};
function useWires(cv: HTMLDivElement | null, g: Graph, h: boolean, tick: number, hot: string) {
  const [out, setOut] = useState<{p: W[]; gate: {x: number; y: number; left: boolean; n: number; m: number} | null}>({p: [], gate: null});
  useLayoutEffect(() => {
    if (!cv) return;
    const R = cv.getBoundingClientRect();
    const r = (id: string) => { const e = cv.querySelector<HTMLElement>(`[data-b="${id}"]`); if (!e) return null; const q = e.getBoundingClientRect(); return {l: q.left - R.left, r: q.right - R.left, t: q.top - R.top, b: q.bottom - R.top, cx: q.left - R.left + q.width / 2}; };
    const gut = (n: string) => { const e = cv.querySelector<HTMLElement>(`[data-g="${n}"]`); if (!e) return null; const q = e.getBoundingClientRect(); return {l: q.left - R.left, r: q.right - R.left, t: q.top - R.top, b: q.bottom - R.top}; };
    const G1 = gut('1'), G2 = gut('2');
    if (!G1 || !G2) return;
    const rad = 6, PY = 15, p: W[] = [];
    const pathV = (x1: number, y1: number, tx: number, x2: number, y2: number) => { const s = Math.sign(y2 - y1) || 1, k = Math.min(rad, Math.abs(y2 - y1) / 2); return Math.abs(y2 - y1) < 1 ? `M${x1},${y1}H${x2}` : `M${x1},${y1}H${tx - k}Q${tx},${y1} ${tx},${y1 + s * k}V${y2 - s * k}Q${tx},${y2} ${tx + k},${y2}H${x2}`; };
    const pathH = (x1: number, y1: number, ty: number, x2: number, y2: number) => { const s = Math.sign(x2 - x1) || 1, k = Math.min(rad, Math.abs(x2 - x1) / 2); return Math.abs(x2 - x1) < 1 ? `M${x1},${y1}V${y2}` : `M${x1},${y1}V${ty - k}Q${x1},${ty} ${x1 + s * k},${ty}H${x2 - s * k}Q${x2},${ty} ${x2},${ty + k}V${y2}`; };
    const inds = g.ind.filter(isOn).map(b => b.id), step = inds.length > 4 ? 6 : 10;
    for (const s of g.sens.filter(isOn)) for (const src of s.in || []) {
      const i = inds.indexOf(src), a = r(src), b = r(s.id);
      if (i < 0 || !a || !b) continue;
      const d = h ? pathH(a.cx + (i - (inds.length - 1) / 2) * 10, a.b, G1.t + 12 + i * 9, b.cx - 14 + i * 9, b.t) : pathV(a.r, a.t + PY, G1.l + 14 + step * i, b.l, b.t + PY);
      p.push({d, c: VOLK.includes(src) ? 'var(--c-vol)' : 'var(--c-ind)', w: 1.4, op: 0.6, ends: [src, s.id]});
    }
    const on = g.sens.filter(isOn), ent = g.act.find(b => b.kind === 'entry' && isOn(b)), e = ent && r(ent.id);
    let gate = null;
    if (on.length && e) {
      const rs = on.map(b => [b.id, r(b.id)] as const).filter(x => x[1]);
      if (!h) {
        const bx = G2.l + (G2.r - G2.l) / 2, ys = rs.map(x => x[1]!.t + PY), y0 = Math.min(...ys, e.t + PY), y1 = Math.max(...ys, e.t + PY);
        for (const [id, a] of rs) p.push({d: `M${a!.r},${a!.t + PY}H${bx}`, c: 'var(--c-sen)', w: 1.6, op: 0.8, ends: [id, 'AND']});
        p.push({d: `M${bx},${y0}V${y1}`, c: 'var(--c-and)', w: 3, op: 1, ends: ['AND']});
        p.push({d: `M${bx},${e.t + PY}H${e.l}`, c: 'var(--c-and)', w: 2.2, op: 1, ends: ['AND', ent!.id]});
        gate = {x: bx, y: y0 - 22, left: false, n: on.length, m: g.sens.length};
      } else {
        const by = G2.t + (G2.b - G2.t) / 2, xs = rs.map(x => x[1]!.cx), x0 = Math.min(...xs, e.cx), x1 = Math.max(...xs, e.cx);
        for (const [id, a] of rs) p.push({d: `M${a!.cx},${a!.b}V${by}`, c: 'var(--c-sen)', w: 1.6, op: 0.8, ends: [id, 'AND']});
        p.push({d: `M${x0},${by}H${x1}`, c: 'var(--c-and)', w: 3, op: 1, ends: ['AND']});
        p.push({d: `M${e.cx},${by}V${e.t}`, c: 'var(--c-and)', w: 2.2, op: 1, ends: ['AND', ent!.id]});
        gate = {x: x0 - 6, y: by, left: true, n: on.length, m: g.sens.length};
      }
    }
    setOut({p, gate});
  }, [cv, g, h, tick]);
  return (
    <>
      <svg className="wires">
        {out.p.map((x, i) => {
          const lit = !hot || x.ends.includes(hot), big = !!hot && x.ends.includes(hot);
          return <path key={i} d={x.d} fill="none" stroke={x.c} strokeOpacity={lit ? (big ? 1 : x.op) : 0.25} strokeWidth={big ? x.w + 0.6 : x.w} strokeLinecap="round" />;
        })}
        {out.p.filter(x => x.ends[1] === 'AND').map((x, i) => { const m = x.d.match(/[HV](-?[\d.]+)$/), pts = x.d.match(/^M(-?[\d.]+),(-?[\d.]+)/); if (!m || !pts) return null; const cx = h ? +pts[1] : +m[1], cy = h ? +m[1] : +pts[2]; return <circle key={'c' + i} cx={cx} cy={cy} r="2.5" fill="var(--c-and)" />; })}
      </svg>
      {out.gate && <div className="gate" data-gate={`${out.gate.n}/${out.gate.m}`} style={{left: out.gate.x, top: out.gate.y, transform: out.gate.left ? 'translate(-100%,-50%)' : 'translate(-50%,-50%)'}}>И <span>{out.gate.n} из {out.gate.m}</span></div>}
    </>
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

function Toggle({on, can, c, onClick}: {on: boolean; can: boolean; c: string; onClick: () => void}) {
  return <button type="button" className={'tg' + (on ? ' on' : '') + (can ? '' : ' lock')} style={{'--c': c} as any} data-tg="1" disabled={!can}
    title={can ? (on ? 'выключить блок' : 'включить блок') : 'обязательный блок'} onClick={e => { e.stopPropagation(); if (can) onClick(); }} />;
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

export function Ctor() {
  const [live, setLive] = useState<Live | null>(null);
  const [meta, setMeta] = useState<Record<string, KeyMeta>>({});
  const [base, setBase] = useState<Graph | null>(null);
  const [g, setG] = useState<Graph | null>(null);
  const [hist, setHist] = useState<{u: Graph[]; r: Graph[]}>({u: [], r: []});
  const [eq, setEq] = useState<Eq | null>(null);
  const [margin, setMargin] = useState(250);
  const [sel, setSel] = useState('');
  const [hov, setHov] = useState('');
  const [tab, setTab] = useState<'blk' | 'runs'>('runs');
  const [drawer, setDrawer] = useState(false);
  const [more, setMore] = useState(false);
  const [h, setH] = useState(() => localStorage.getItem(LS) === 'h');
  const [edit, setEdit] = useState<Edit>(null);
  const [run, setRun] = useState<Run | null>(null);
  const [res, setRes] = useState<{tag: string; key: string; eq: Eq | null} | null>(null);      // TK-776 M2: готовый пробный прогон — граф (ключ сравнения) и его «Эквити»
  const runKey = useRef('');
  const [err, setErr] = useState('');
  const [pal, setPal] = useState(false);      // V1-P: палитра блоков
  const [q, setQ] = useState('');
  const [menu, setMenu] = useState<Menu>(null);      // V1-P: меню гнезда (выбрать источник) / источника («заменить на…»)
  const [cv, setCv] = useState<HTMLDivElement | null>(null);
  const [tick, setTick] = useState(0);
  const rootRef = useRef<HTMLDivElement>(null);
  const cmdRef = useRef<HTMLDivElement>(null);
  const poll = useRef(0);

  const load = useCallback(() => {
    Promise.all([getJ('api/ctor/live'), getJ('data/config/run.json'), getJ('data/trades/index.json')]).then(([lv, cfg, ix]) => {
      if (!lv) { setErr('нет ответа /api/ctor/live'); return; }
      const rows = (cfg?.rows || []) as any[];
      const m: Record<string, KeyMeta> = {};
      for (const r of rows) if ((r.kind === 'param' || r.kind === 'avail') && !m[r.key]) m[r.key] = r;
      const gr: Graph | null = lv.graph ? normalize(lv.graph) : rows.length ? fromConfig(rows, lv.tag || 'live') : null;
      if (!gr) { setErr('нет графа и конфига прогона (data/config/run.json)'); return; }
      setLive(lv); setMeta(m); setBase(gr); setG(clone(gr));
      if (ix?.margin) setMargin(ix.margin);
      if (lv.tag) getJ(`data/equity/runs/${lv.tag}.json`).then(setEq);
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

  const commit = (ng: Graph) => { setHist({u: [...hist.u, g!].slice(-100), r: []}); setG(ng); };
  const undo = () => { if (!hist.u.length) return; setHist({u: hist.u.slice(0, -1), r: [...hist.r, g!]}); setG(hist.u[hist.u.length - 1]); };
  const redo = () => { if (!hist.r.length) return; setHist({u: [...hist.u, g!], r: hist.r.slice(0, -1)}); setG(hist.r[hist.r.length - 1]); };
  const putBlock = (nb: Block) => { const ng = clone(g!); for (const c of COLS) ng[c] = ng[c].map(b => (b.id === nb.id ? nb : b)); commit(ng); };
  const setP = (id: string, k: string, v: Val) => { const b = findBlock(g!, id); if (!b || eqV(b.p[k], v)) return; putBlock({...b, p: {...b.p, [k]: v}}); };
  const toggle = (id: string) => { const b = findBlock(g!, id); if (b && canOff(b)) putBlock(setOn(b, !isOn(b))); };
  const blockToBase = (id: string) => { const a = findBlock(base!, id); if (a) putBlock(JSON.parse(JSON.stringify(a))); };
  const allToBase = () => commit(clone(base!));
  // V1-P: блоки и провода единицы; «по умолчанию» (fx300rk, только чтение) и «пустой холст» кладутся на холст копией, прежний — в ↶
  const addBlock = (kind: string) => {
    const d = KINDS[kind], ng = clone(g!);
    if (!d || findBlock(ng, kind)) return;
    const b: Block = isVol({kind} as Block) ? {id: kind, kind, in: [], p: {...VOL_DEF[kind]}} : clone(DEF)[d.col].find(x => x.kind === kind) || {id: kind, kind, in: [], p: {}};
    const order = Object.keys(KINDS);
    ng[d.col] = [...ng[d.col], b].sort((x, y) => order.indexOf(x.kind) - order.indexOf(y.kind));
    commit(ng); setSel(kind); setPal(false);
  };
  const delBlock = (id: string) => { const ng = clone(g!); for (const c of COLS) ng[c] = ng[c].filter(b => b.id !== id); commit(ng); if (sel === id) setSel(''); setMenu(null); };
  const restoreDef = () => { commit(clone(DEF)); setSel(''); };
  const emptyCanvas = () => { const e: Graph = {...clone(DEF), name: 'пустой', ind: [], sens: [], act: clone(DEF).act.filter(b => b.kind === 'exec')}; commit(e); setSel(''); };

  // ответ ручки прогона; готов — подгрузить его «Эквити» (data/equity/runs/<метка>.json) для полосы итогов
  const got = useCallback((r: Run) => {
    setRun(r);
    const tag = r.tag || r.name;
    if (r.state === 'done' && tag) { const key = runKey.current; getJ(`data/equity/runs/${tag}.json`).then(e => setRes({tag, key, eq: e})); }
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

  const diff = useMemo(() => (g && base ? Object.fromEntries(blocks(g).map(b => [b.id, blockDiff(findBlock(base, b.id), b)])) : {}), [g, base]);
  const gone = g && base ? blocks(base).filter(b => !findBlock(g, b.id)) : [];
  const nChg = Object.values(diff).filter(x => x.length).length + gone.length;
  const bad = g ? blocks(g).filter(isBad).map(b => b.id) : [];
  const probs = useMemo(() => (g ? problems(g) : []), [g]), nSock = probs.filter(x => x.startsWith('не подключено')).length;
  const isDef = useMemo(() => !!g && loweredKeys(g) === DEF_KEYS && blocks(g).every(b => !isVol(b) || b.kind === 'natr'), [g]);
  const st = useMemo(() => eqStats(eq), [eq]);
  const vst = useMemo(() => eqStats(res?.eq || null), [res]);
  const running = run?.state === 'running' || run?.state === 'queued', rt = run?.tag || run?.name || '';

  const go = () => {
    if (!g || !live || running || bad.length || probs.length) return;
    const name = `${(live.tag || 'k').replace(/[^A-Za-z0-9_-]/g, '').slice(0, 30)}-${hhmm()}`;
    const body = lower(g);      // V1-P: единица — ключами движка v1 (natr_p / natr_exit_p или ug / ue)
    body.name = name;
    body.ui = {layout: h ? 'horizontal' : 'vertical'};
    body.src = {keys: keysLine(body)};
    runKey.current = JSON.stringify(g);
    setRes(null);
    setRun({state: 'running', name, sec: 0, msg: 'отправка'});
    // TK-776 M2: пробный прогон («Сделки» не трогает); тот же граф тем же движком — готовый прогон сразу (cached)
    fetch('api/ctor/run', {method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify({name, graph: wire(body), parent: live.tag || null, label: name})})
      .then(r => r.json()).then((r: Run) => { got(r); if (r.tag && (r.state === 'running' || r.state === 'queued')) watch(r.tag); })
      .catch(e => setRun({state: 'error', msg: String(e)}));
  };
  const promote = (tag: string) => {      // TK-776 M2: «Сделать основным» — «Сделки» и «Эквити» из этого прогона, метка «основной» переезжает
    if (!window.confirm(`«Сделки» покажут прогон ${tag}. Сделать основным?`)) return;
    fetch('api/ctor/promote', {method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify({tag})})
      .then(r => r.json()).then((r: Run) => { setRun(r); if (r.promoted) { setHist({u: [], r: []}); load(); } })
      .catch(e => setRun({state: 'error', msg: String(e)}));
  };

  // клавиши (§5.7): Ctrl+Enter — прогнать, Ctrl+Z / Ctrl+Shift+Z, Esc — закрыть, Del — выключить выбранный блок
  const keys = useRef<(e: KeyboardEvent) => void>(() => {});
  keys.current = (e: KeyboardEvent) => {
    if (!rootRef.current || !rootRef.current.offsetParent) return;
    const inField = /^(INPUT|TEXTAREA|SELECT)$/.test((e.target as HTMLElement)?.tagName || '');
    if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') { e.preventDefault(); go(); return; }
    if (inField) return;
    if ((e.ctrlKey || e.metaKey) && (e.key === 'z' || e.key === 'Z' || e.key === 'я' || e.key === 'Я')) { e.preventDefault(); e.shiftKey ? redo() : undo(); return; }
    if ((e.ctrlKey || e.metaKey) && (e.key === 'y' || e.key === 'н')) { e.preventDefault(); redo(); return; }
    if (e.key === 'Escape') { setDrawer(false); setSel(''); setPal(false); setMenu(null); return; }
    if (e.key === 'Delete' && sel) { const b = findBlock(g!, sel); if (b && isVol(b)) delBlock(sel); else if (b && canOff(b) && isOn(b)) toggle(sel); }
  };
  useEffect(() => { const f = (e: KeyboardEvent) => keys.current(e); window.addEventListener('keydown', f); return () => window.removeEventListener('keydown', f); }, []);

  if (err) return <div className="msg">{err}</div>;
  if (!g || !base || !live) return <div className="msg">загрузка…</div>;

  const s = live.summary, chg = nChg > 0;
  // полоса итогов (§11 п. 5): прогнан ровно этот граф — числа прогона («Эквити» прогона через eqStats), подпись — числа основного
  const vr = res && run?.state === 'done' && res.tag === rt && res.tag !== live.tag && res.key === JSON.stringify(g) ? res : null, vs = vr ? run!.summary : null;
  const pick = (id: string) => { setSel(id); setTab('blk'); setDrawer(true); setMore(false); };
  const pairsOf = (b: Block) => {
    const bb = findBlock(base, b.id);
    return (VIEW[b.kind]?.main || []).filter(x => (x.k in b.p || (bb && x.k in bb.p)) && (!x.when || !eqV(b.p[x.when] ?? 0, 0) || (bb && !eqV(bb.p[x.when] ?? 0, 0))));
  };

  const blk = (b: Block) => {
    const c = colOf(b), bb = findBlock(base, b.id), d = diff[b.id] || [], on = isOn(b), can = canOff(b), isNew = !bb, wasOn = bb ? isOn(bb) : false;
    const cnt = CNT[b.kind] && s && on ? CNT[b.kind] : null;
    const ins = (b.in || []).map(i => findBlock(g, i)).filter(x => x && colOf(x) === 'ind' && c === 'act' && !isVol(x)) as Block[];
    const so = on ? sockOf(g, b) : null, vol = isVol(b);
    const users = vol ? blocks(g).filter(x => SOCK[x.kind] && (x.in || []).includes(b.id)).length : 0;
    const lost = vol ? [...new Set(blocks(g).map(x => sockOf(g, x)).filter(x => x && x.st === 'lost' && x.ref !== b.id).map(x => x!.ref!))] : [];
    const empty = vol && blocks(g).some(x => { const t = sockOf(g, x); return t && t.need && t.st === 'none'; });
    const ports = <>{(c === 'sens' ? (b.in || []).some(i => findBlock(g, i) && colOf(findBlock(g, i)!) === 'ind') : b.kind === 'entry') && <span className="port in" />}{c !== 'act' && <span className="port out" />}</>;
    const cls = `blk ${c}${on ? '' : ' off'}${d.length ? ' chg' : ''}${isNew ? ' new' : ''}${isBad(b) ? ' bad' : ''}${sel === b.id ? ' sel' : ''}`;
    const prs = on ? pairsOf(b) : [];
    const fl = on ? (VIEW[b.kind]?.flags || []).filter(([k]) => !eqV(b.p[k] ?? 0, 0) || (bb && !eqV(bb.p[k] ?? 0, 0))) : [];
    return (
      <div key={b.id} data-b={b.id} data-on={on ? 1 : 0} className={cls + (vol ? ' vol' : '')} onClick={() => pick(b.id)} onMouseEnter={() => setHov(b.id)} onMouseLeave={() => setHov('')}
        onContextMenu={vol ? e => { e.preventDefault(); const r = cv!.getBoundingClientRect(); setMenu({id: b.id, t: 'src', x: e.clientX - r.left, y: e.clientY - r.top}); } : undefined}
        title={!on && wasOn ? 'выключен в варианте, включён в основном' : vol ? 'источник единицы · vol; правый клик — заменить на…' : undefined}>
        {on && ports}
        <div className="hd">
          <span className="t">{titleOf(b)}</span>
          {isNew && <span className="tagn">новый</span>}
          {cnt && <span className={'cnt' + (chg ? ' stale' : '')} data-cnt={cnt[0](s)} title={chg ? 'счётчик основного; вариант не прогнан' : 'сработал в основном'}>{cnt[0](s)} {cnt[1]}</span>}
          {vol ? <button type="button" className="del" data-del={b.id} title="удалить с холста (Del)" onClick={e => { e.stopPropagation(); delBlock(b.id); }}>×</button> : <Toggle on={on} can={can} c={LANE[c][1]} onClick={() => toggle(b.id)} />}
        </div>
        {on && (prs.length > 0 || VIEW[b.kind]?.note) && (
          <div className="kvs">
            {VIEW[b.kind]?.note && <span className="kv">{VIEW[b.kind].note}</span>}
            {prs.map((x, i) => {
              const m = meta[x.k], v = b.p[x.k] ?? null, bv = bb?.p[x.k] ?? null, ch = bb && !eqV(v, bv), u = uSub(unitOf(m, b.p, x), g, b);
              return (
                <span className="kv" key={x.k} data-k={x.k}>
                  {uSub(x.l, g, b)} {ch && <s>{fmtVal(showV(bv, m))}</s>}
                  <span className={ch ? 'c' : ''}>
                    <InlineVal v={v} m={m} editing={edit?.id === b.id && edit.k === x.k} onStart={() => { setEdit({id: b.id, k: x.k}); setSel(b.id); }}
                      onDone={nv => { setEdit(null); if (nv !== undefined) setP(b.id, x.k, nv); }}
                      onTab={back => { const nx = prs[(i + (back ? prs.length - 1 : 1)) % prs.length]; setEdit({id: b.id, k: nx.k}); }} />
                  </span>
                  {u && <u> {u}</u>}
                </span>
              );
            })}
          </div>
        )}
        {fl.length > 0 && (
          <div className="flags">
            {fl.map(([k, t]) => { const v = !eqV(b.p[k] ?? 0, 0), bv = bb ? !eqV(bb.p[k] ?? 0, 0) : false; return <button type="button" key={k} data-flag={k} className={'flag' + (v !== bv ? ' c' : '')} title="переключить" onClick={e => { e.stopPropagation(); setP(b.id, k, v ? 0 : 1); }}>{v ? '✓ ' + t : <s>{t}</s>}</button>; })}
          </div>
        )}
        {vol && (
          <div className="vout">
            <span className="pt" data-port="vol" title="выход · vol">● vol</span><span>{users ? `→ ${users} ${users === 1 ? 'гнездо' : users < 5 ? 'гнезда' : 'гнёзд'}` : 'не подключён'}</span>
            {lost.map(r => <button type="button" key={r} className="rew" data-rewire={r} onClick={e => { e.stopPropagation(); commit(rewire(g, r, b.id)); }}>подключить вместо {KINDS[r]?.t || r}</button>)}
            {!lost.length && empty && <button type="button" className="rew" data-rewire="" onClick={e => { e.stopPropagation(); commit(rewire(g, null, b.id)); }}>подключить к пустым</button>}
          </div>
        )}
        {so && (
          <div className="socks">
            <button type="button" className={'sock ' + (so.st === 'ok' ? 'ok' : so.need ? 'red' : 'idle')} data-sock={b.id} data-st={so.st} title={`${so.s.l} · vol${so.need ? ' · нужна' : ' · сейчас не нужна'}`}
              onClick={e => { e.stopPropagation(); const r = cv!.getBoundingClientRect(), q2 = (e.currentTarget as HTMLElement).getBoundingClientRect(); setMenu({id: b.id, t: 'sock', x: q2.left - r.left, y: q2.bottom - r.top + 4}); }}>
              <i />{so.s.l} {so.st === 'ok' ? <>← <b>{volName(so.src!)}</b></> : <>— не подключено{so.ref ? ` (было: ${KINDS[so.ref]?.t || so.ref})` : ''}</>}
            </button>
            {so.st !== 'ok' && so.need && <button type="button" className="ghost" data-ghost={b.id} onClick={e => { e.stopPropagation(); setPal(true); setQ(''); }}>+ источник</button>}
          </div>
        )}
        {on && ins.length > 0 && <div className="ins">{ins.map(x => <span key={x.id} onMouseEnter={() => setHov(x.id)} onMouseLeave={() => setHov(b.id)}>← {titleOf(x)}</span>)}</div>}
      </div>
    );
  };

  const lane = (c: Col) => {
    const bl = g[c];
    const head = <h2><i style={{background: LANE[c][1]}} />{LANE[c][0]}<button type="button" className="add" data-add={c} title="палитра блоков" onClick={() => { setPal(true); setQ(''); }}>+ {LANE[c][2]}</button></h2>;
    // действия: «Вход» первым в группе — шина «И» входит в него, не пересекая соседей
    if (c === 'act') return (
      <section className="lane actl" key={c}>{head}
        <div className="groups">{GRPS.map(gr => { const xs = bl.filter(b => grpOf(b) === gr).sort((x, y) => +(y.kind === 'entry') - +(x.kind === 'entry')); return xs.length ? <div className="grp" key={gr}><h3>{gr}</h3><div className="stack">{xs.map(blk)}</div></div> : null; })}</div>
      </section>);
    const on = bl.filter(isOn), off = bl.filter(b => !isOn(b));
    return (
      <section className={`lane ${c}l`} key={c}>{head}
        {h ? <div className="row"><div className="stack onr" style={{'--n': Math.max(1, on.length)} as any}>{on.map(blk)}</div>{off.length > 0 && <div className="stack offc">{off.map(blk)}</div>}</div>
          : <div className="stack">{bl.map(blk)}</div>}
      </section>
    );
  };

  const cell = (l: string, v: string | null, cls = '', key: string, w?: string | null, wcls = '') => (
    <div key={key} data-cell={key} data-of={vr ? vr.tag : chg ? 'draft' : 'base'}><div className="l">{l}</div>
      {vr ? <div className={'v ' + wcls}>{w ?? '—'}</div> : <div className={'v ' + (chg ? 'na' : cls)}>{chg ? '—' : v ?? '—'}</div>}
      <div className="b">{vr || chg ? `осн. ${v ?? '—'}` : 'основной'}</div></div>
  );
  const pos = s && s.sum >= 0 ? 'pos' : 'neg', vpos = vs && vs.sum >= 0 ? 'pos' : 'neg';
  const sb = sel ? findBlock(g, sel) : undefined;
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
    const c = colOf(sb), bb = findBlock(base, sb.id), prs = pairsOf(sb), mainK = prs.map(x => x.k), on = isOn(sb);
    const rest = [...(KINDS[sb.kind]?.keys || []).filter(k => k in sb.p), ...Object.keys(sb.p).filter(k => !(KINDS[sb.kind]?.keys || []).includes(k))].filter(k => !mainK.includes(k));
    const shownRest = rest.filter(k => more || !eqV(sb.p[k], bb?.p[k])), hid = rest.length - shownRest.length;
    const cnt = CNT[sb.kind] && s ? CNT[sb.kind] : null;
    const ins = (sb.in || []).map(i => findBlock(g, i)).filter(Boolean) as Block[], outs = blocks(g).filter(x => (x.in || []).includes(sb.id));
    const row = (k: string, pair?: Pair) => <Field key={k} k={k} v={sb.p[k] ?? null} bv={bb?.p[k] ?? null} m={meta[k]} pair={pair} p={sb.p} us={x => uSub(x, g, sb)} onSet={v => setP(sb.id, k, v)} />;
    const so = sockOf(g, sb), vols = g.ind.filter(isVol);
    return (
      <div data-insp={sb.id}>
        <div className="ihd"><span className="ltag" style={{color: LANE[c][1], background: `color-mix(in srgb, ${LANE[c][1]} 16%, transparent)`}}>{LANE[c][2]}</span><b>{titleOf(sb)}</b><Toggle on={on} can={canOff(sb)} c={LANE[c][1]} onClick={() => toggle(sb.id)} /></div>
        {on ? (
          <>
            <div className="fl">{prs.map(x => row(x.k, x))}{shownRest.map(k => row(k))}</div>
            {hid > 0 && <button type="button" className="more" onClick={() => setMore(true)}>ещё {hid} параметров — как у основного ▸</button>}
          </>
        ) : <div className="sub">выключен{bb && isOn(bb) ? ' · в основном включён' : ''}</div>}
        {cnt && <><div className="sub">Сработал</div><div className="fl2"><span>{cnt[1]} в основном</span><b>{cnt[0](s)}</b></div></>}
        {so && <><div className="sub">Гнездо «{so.s.l}» · vol{so.need ? '' : ' (сейчас не нужно)'}</div><div className="flags" data-isock={sb.id}>{vols.map(v => <button type="button" key={v.id} className={'flag' + (so.ref === v.id ? ' c' : '')} data-wire-to={v.id} onClick={() => commit(wireOne(g, sb.id, v.id))}>{so.ref === v.id ? '● ' : ''}{volName(v)}</button>)}{!vols.length && <span className="flag">источников нет — «+ индикатор»</span>}</div></>}
        {isVol(sb) && vols.length > 1 && <><div className="sub">Заменить на… (все гнёзда этого источника)</div><div className="flags">{vols.filter(v => v.id !== sb.id).map(v => <button type="button" key={v.id} className="flag" data-replace={v.id} onClick={() => commit(rewire(g, sb.id, v.id))}>{volName(v)}</button>)}</div></>}
        {(ins.length > 0 || outs.length > 0) && <><div className="sub">Связи</div><div className="flags">{ins.map(x => <span key={'i' + x.id} className="flag" style={{color: LANE[colOf(x)][1]}}>← {titleOf(x)}</span>)}{outs.map(x => <span key={'o' + x.id} className="flag" style={{color: LANE[colOf(x)][1]}}>→ {titleOf(x)}</span>)}</div></>}
        <div className="ifoot">
          <button type="button" data-act="block-base" disabled={!(diff[sb.id] || []).length || !bb} onClick={() => blockToBase(sb.id)}>Блок к основному</button>
          {canOff(sb) && <button type="button" data-act="block-off" onClick={() => toggle(sb.id)}>{on ? 'Выключить' : 'Включить'}</button>}
          <button type="button" data-act="block-del" onClick={() => delBlock(sb.id)}>Удалить</button>
        </div>
      </div>
    );
  };
  const runBtn = run?.state === 'queued' ? '… в очереди' : running ? `■ ${run?.sec ?? 0} с` : '▶ Прогнать';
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
          {bad.length > 0 && <span className="chip err" data-bad={bad.length} title="включённый блок без значений: задайте значения">не заполнен: {bad.map(id => titleOf(findBlock(g, id)!)).join(', ')}</span>}
          {run?.state === 'running' && <span className="chip ed" data-run-state="running" title={run.msg || ''}>{rt}: считает {run.sec ?? 0} с{run.expect ? ` из ~${run.expect}` : ''}{run.steps ? ` · шаг ${run.step ?? 0} из ${run.steps}` : ''}</span>}
          {run?.state === 'queued' && <span className="chip stale" data-run-state="queued" data-queue={run.pos} title={run.msg || ''}>{rt}: {run.msg || 'в очереди'}{run.expect ? ` · прогон ~${run.expect} с` : ''}</span>}
          {run && !['running', 'queued', 'done'].includes(run.state) && <span className={'chip ' + (run.state === 'error' ? 'err' : 'stale')} data-run-state={run.state} title={run.msg || ''}>{run.state === 'wait_engine' ? 'ждёт движок' : run.state === 'busy' ? 'очередь: ' + (run.msg || 'движок занят') : 'ошибка' + (run.msg ? ': ' + run.msg.slice(0, 80) : '')}</span>}
          {run?.state === 'done' && <span className="chip done" data-run-state="done">{rt}: {run.summary ? `${ints(run.summary.n)} сд., Σ ${money(run.summary.sum, 2)} $` : 'готово'}{run.cached ? ' · из кэша' : ''}{run.sec != null ? ` · ${run.sec} с` : ''}
            {' · '}<a data-trades={rt} href={`#trades/${rt}/0`}>«Сделки» прогона</a>
            {rt === live.tag ? <span data-badge="live"> · основной</span> : <>{' · '}<button type="button" className="lnk" data-promote={rt} onClick={() => promote(rt)}>Сделать основным</button></>}</span>}
          <button type="button" className="ib" data-act="undo" title="назад, Ctrl+Z" disabled={!hist.u.length} onClick={undo}>↶</button>
          <button type="button" className="ib" data-act="redo" title="вперёд, Ctrl+Shift+Z" disabled={!hist.r.length} onClick={redo}>↷</button>
          <button type="button" className="ib" data-act="to-base" title="к основному" disabled={!chg} onClick={allToBase}>⟲<span className="lbl"> К основному</span></button>
          <span className="sp" />
          <button type="button" className="ib narrow" data-act="runs" title="прогоны" onClick={() => { setTab('runs'); setDrawer(true); }}>☰<span className="lbl"> Прогоны 1</span></button>
          <span className="seg">
            <button type="button" className={!h ? 'on' : ''} data-layout="v" title="вертикально" onClick={() => setH(false)}>⇥<span className="lbl"> Вертикально</span></button>
            <button type="button" className={h ? 'on' : ''} data-layout="h" title="горизонтально" onClick={() => setH(true)}>⤓<span className="lbl"> Горизонтально</span></button>
          </span>
          <button type="button" className="runb" data-run="1" disabled={running || bad.length > 0 || probs.length > 0} title={probs.length ? probs.join(' · ') : bad.length ? 'заполните блок: ' + bad.map(id => titleOf(findBlock(g, id)!)).join(', ') : 'Ctrl+Enter'} onClick={go}>{runBtn} <kbd>Ctrl ↵</kbd></button>
        </div>
        <div className="strip">
          {cell('Сделок', s ? ints(s.n) : null, '', 'n', vs ? ints(vs.n) : null)}
          {cell('Σ, ставка 500 $', s ? money(s.sum, 2) + ' $' : null, pos, 'sum', vs ? money(vs.sum, 2) + ' $' : null, vpos)}
          {cell(`% маржи ${margin} $`, s ? num((s.sum / margin) * 100, 1, true) + ' %' : null, pos, 'pct', vs ? num((vs.sum / margin) * 100, 1, true) + ' %' : null, vpos)}
          {cell('Шарп, год', st?.sharpe != null ? num(st.sharpe, 2) : null, '', 'sharpe', vst?.sharpe != null ? num(vst.sharpe, 2) : null)}
          {cell('Просадка $', st ? num(st.dd, 2) + ' $' : null, '', 'dd', vst ? num(vst.dd, 2) + ' $' : null)}
          {cell('Перехай', st ? num(st.flat, 1) + ' дн' : null, '', 'flat', vst ? num(vst.flat, 1) + ' дн' : null)}
          <div className="spark">{vst ? <Spark a={vst.curve} /> : st && <Spark a={st.curve} />}<div className="lg"><span><i style={{background: 'var(--z400)'}} />{vr ? vr.tag : 'основной'}</span></div></div>
          <div className="links"><a href="#trades">Сделки ›</a><a href="#equity">Эквити ›</a></div>
        </div>
      </div>
      <div className="body">
        <div className="canvas" ref={setCv} onClick={() => { setMenu(null); }}>
          {running && <div className="prog2" />}
          <div className="cbar">
            {isDef ? <span className="chip pre" data-preset="default">по умолчанию · fx300rk</span> : <span className="chip" data-preset="">свой граф</span>}
            <button type="button" className="ib" data-act="restore-default" disabled={isDef} title="граф по умолчанию (fx300rk) на холст; текущий — в ↶" onClick={restoreDef}>⟲ Восстановить по умолчанию</button>
            <button type="button" className="ib" data-act="empty" title="холст только с «Исполнением»; «по умолчанию» не меняется" onClick={emptyCanvas}>Пустой холст</button>
            <button type="button" className="ib" data-act="palette" onClick={() => { setPal(!pal); setQ(''); }}>+ блок</button>
            {REQ.some(k => !blocks(g).some(b => b.kind === k)) && (
              <span className="need" data-need="1">собрать: {REQ.filter(k => !blocks(g).some(b => b.kind === k)).map(k => <button type="button" key={k} data-need-add={k} onClick={() => addBlock(k)}>{KINDS[k].t}</button>)}</span>
            )}
          </div>
          {pal && (
            <div className="pal" data-pal="1" onClick={e => e.stopPropagation()}>
              <input autoFocus data-pal-q="1" placeholder="поиск: atr, боллинджер, диапазон…" value={q} onChange={e => setQ(e.target.value)} onKeyDown={e => { if (e.key === 'Escape') setPal(false); }} />
              <button type="button" className="x" onClick={() => setPal(false)}>×</button>
              <div className="pgs">
                {PAL.map(([gn, ks]) => {
                  const ql = q.trim().toLowerCase(), xs = ks.filter(k => !ql || (KINDS[k].t + ' ' + k + ' ' + (ALIAS[k] || '')).toLowerCase().includes(ql));
                  return xs.length ? (
                    <div className="pg" key={gn} data-pg={gn}><h4>{gn}</h4>
                      {xs.map(k => { const here = !!findBlock(g, k), vk = VOLK.includes(k); return (
                        <button type="button" key={k} className="pi" data-pal-add={k} disabled={here} onClick={() => addBlock(k)} title={here ? 'уже на холсте' : 'добавить'}>
                          <span className="pd">{vk ? <i className="d bars" title="вход · bars" /> : SOCK[k] ? <i className="d vol" title={SOCK[k].l + ' · vol'} /> : null}</span>
                          <span className="pn">{KINDS[k].t}</span>{vk && <i className="d vol" title="выход · vol" />}{here && <em>на холсте</em>}
                        </button>); })}
                    </div>) : null;
                })}
              </div>
            </div>
          )}
          {menu && (() => {
            const mb = findBlock(g, menu.id), vols = g.ind.filter(isVol).filter(v => menu.t === 'sock' || v.id !== menu.id);
            if (!mb) return null;
            return (
              <div className="cmenu" data-menu={menu.t} style={{left: menu.x, top: menu.y}} onClick={e => e.stopPropagation()}>
                <div className="mh">{menu.t === 'sock' ? `${titleOf(mb)} · ${SOCK[mb.kind]?.l} ← …` : `заменить ${volName(mb)} на…`}</div>
                {vols.map(v => <button type="button" key={v.id} data-menu-to={v.id} onClick={() => { commit(menu.t === 'sock' ? wireOne(g, menu.id, v.id) : rewire(g, menu.id, v.id)); setMenu(null); }}>{volName(v)}</button>)}
                <button type="button" data-menu-pal="1" onClick={() => { setMenu(null); setPal(true); setQ(''); }}>+ новый источник…</button>
              </div>
            );
          })()}
          <WiresEl cv={cv} g={g} h={h} tick={tick} hot={hov || sel} />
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

// провода — отдельный компонент: своё состояние, пересчёт после раскладки
function WiresEl(p: {cv: HTMLDivElement | null; g: Graph; h: boolean; tick: number; hot: string}) { return useWires(p.cv, p.g, p.h, p.tick, p.hot); }
