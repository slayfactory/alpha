import {Fragment, useEffect, useMemo, useRef, useState} from 'react';
import {ints, money, num, trDT} from '@/lib/fmt';
import {cn} from '@/lib/utils';
import * as X from '@/lib/universe';
import type {Item, Summary, Theta, Uni} from '@/lib/universe';
import {SetupChart, type SetupMeta} from './SetupChart';

// ── «Воронка» v2 (TK-759; ядро TK-754): набор правил на сетке порогов → итог мгновенно по границе Парето (data/universe.json, tk754_pack.py).
// Слева — строки правил (вкл., порог, «снять →», лесенка, гистограмма), справа — итог, ступенчатая воронка, кривая капитала, сравнение. Портфель — движок (кэш /api/recalc, peek без запуска).
type Row = Record<string, any>;
const LS = {pins: 'p42-fn-pins', presets: 'p42-fn-presets', seen: 'p42-fn-seen'};
const ls = <T,>(k: string, d: T): T => { try { const v = localStorage.getItem(k); return v ? (JSON.parse(v) as T) : d; } catch { return d; } };
const lsSet = (k: string, v: unknown) => { try { localStorage.setItem(k, JSON.stringify(v)); } catch { /* приватный режим */ } };
const PAGE = 50;
const FEW = 15;
const ENG_AX = 10;      // осей, которые знает движок (ml_page_server.LIMITS)
const SQ_AX = ['r24', 'r72', 'rlife'];
const pctS = (v: number | null, d = 1) => (v == null ? '—' : num(v, d) + ' %');
const D4 = (ms: number) => new Date(ms + 4 * 3600e3);
const ddmm = (U: Uni, d: number) => { const t = new Date((U.day0 + d * 86400) * 1000); return `${String(t.getUTCDate()).padStart(2, '0')}.${String(t.getUTCMonth() + 1).padStart(2, '0')}`; };
const sgnCls = (v: number | null | undefined) => (v == null ? '' : v > 0.005 ? 'text-emerald-500' : v < -0.005 ? 'text-red-500' : '');

type Pin = {id: number; name: string; th: Theta};
type Engine = {state: 'idle' | 'running' | 'busy' | 'error' | 'done'; msg?: string; t0?: number; until?: number};

const thEq = (a: Theta, b: Theta) => X.thetaKey(a) === X.thetaKey(b);
const withQ = (t: Theta, a: number, q: number) => { const n = X.cloneTheta(t); n.q[a] = q; return n; };
const ruleShort = (U: Uni, a: number, q: number) => (X.isBin(U, a) ? X.axName(U, a) : `${X.axName(U, a)} ${X.axSign(U, a)} ${X.stepLabel(U, a, q)}`);
function ruleText(U: Uni, t: Theta): string {
  const p: string[] = [];
  U.axes.forEach((_, a) => { if (t.q[a] > 0) p.push(ruleShort(U, a, t.q[a])); });
  p.push(`зона ≤ ${X.zoneLabel(U, t.zone)}`);
  return p.join(' · ');
}
/** Почему набор нельзя посчитать движком (пусто — можно). */
function engBlock(U: Uni, t: Theta): string {
  if (t.q.some((q, a) => q > 0 && a >= ENG_AX)) return 'этот признак движок пока не считает';
  if (U.axes.filter((ax, a) => SQ_AX.includes(ax.key) && t.q[a] > 0).length > 1) return 'движок: одно сжатие NATR за раз';
  return '';
}

function useWidth<T extends HTMLElement>(): [React.RefObject<T>, number] {
  const ref = useRef<T>(null), [w, setW] = useState(0);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    setW(el.getBoundingClientRect().width);
    const ro = new ResizeObserver(e => setW(e[0].contentRect.width));
    ro.observe(el);
    return () => ro.disconnect();
  }, []);
  return [ref, w];
}

const Btn = ({children, className, ...p}: React.ButtonHTMLAttributes<HTMLButtonElement>) => <button type="button" {...p} className={cn('rounded border px-2 py-0.5 text-sm hover:bg-accent disabled:opacity-40', className)}>{children}</button>;
const Card = ({children, className, ...p}: React.HTMLAttributes<HTMLDivElement>) => <div {...p} className={cn('rounded-lg border bg-card p-3', className)}>{children}</div>;
const Th = ({children, className}: {children?: React.ReactNode; className?: string}) => <th className={cn('whitespace-nowrap px-2 py-1 text-right text-xs font-normal text-muted-foreground first:text-left', className)}>{children}</th>;
const Td = ({children, className, ...p}: React.TdHTMLAttributes<HTMLTableCellElement>) => <td {...p} className={cn('whitespace-nowrap px-2 py-1 text-right tabular-nums first:text-left', className)}>{children}</td>;

// ── итог: плитки (число первым)
function Tile({label, value, sub, cls, big, badge}: {label: string; value: React.ReactNode; sub?: React.ReactNode; cls?: string; big?: boolean; badge?: React.ReactNode}) {
  return (
    <div className="min-w-0">
      <div className="flex flex-wrap items-center gap-1 text-xs text-muted-foreground">{label}{badge}</div>
      <div className={cn('font-semibold tabular-nums', big ? 'text-3xl leading-tight' : 'text-lg', cls)}>{value}</div>
      {sub ? <div className="text-xs text-muted-foreground">{sub}</div> : null}
    </div>
  );
}

// ── гистограмма значения признака: столбцы — сетапов на первой минуте в зоне; ниже — Σ $ по значению на минуте входа без этого правила; черта — порог (тащится по сетке)
function Hist({U, a, th, entRelax, onSet}: {U: Uni; a: number; th: Theta; entRelax: Int32Array; onSet: (q: number) => void}) {
  const h = useMemo(() => X.histogram(U, entRelax, a), [U, entRelax, a]);
  const [ref, w] = useWidth<HTMLDivElement>();
  const nb = h.bins.length, W = 28, H = 44, H2 = 40;
  const mx = Math.max(1, ...h.bins), ms = Math.max(0.01, ...h.sum.map(Math.abs));
  const drag = useRef(false);
  const pick = (e: React.PointerEvent<SVGSVGElement>) => {
    const r = e.currentTarget.getBoundingClientRect();
    onSet(Math.max(0, Math.min(nb - 1, Math.floor(((e.clientX - r.left) / r.width) * nb))));
  };
  const q = th.q[a];
  const stride = Math.max(1, Math.ceil((nb * 40) / Math.max(1, w)));      // подпись ≈ 40 px: на узком экране — через одну / две корзины
  return (
    <div className="mt-2" data-fn="hist" data-axis={U.axes[a].key} ref={ref}>
      <svg viewBox={`0 0 ${nb * W} ${H + H2}`} preserveAspectRatio="none" className="h-24 w-full cursor-ew-resize touch-none select-none" onPointerDown={e => { drag.current = true; e.currentTarget.setPointerCapture(e.pointerId); pick(e); }} onPointerMove={e => drag.current && pick(e)} onPointerUp={() => { drag.current = false; }}>
        {h.bins.map((n, i) => (
          <g key={i}>
            <title>{`${X.binLabel(U, a, i)}: сетапов ${n}; сделок ${h.cnt[i]}, Σ ${money(h.sum[i], 2)} $`}</title>
            <rect x={i * W + 2} y={H - (n / mx) * (H - 2)} width={W - 4} height={(n / mx) * (H - 2)} fill="currentColor" opacity={i < q ? 0.12 : 0.35} />
            <rect x={i * W + 2} y={h.sum[i] >= 0 ? H + H2 / 2 - (h.sum[i] / ms) * (H2 / 2 - 2) : H + H2 / 2} width={W - 4} height={(Math.abs(h.sum[i]) / ms) * (H2 / 2 - 2)} fill={h.sum[i] >= 0 ? '#10b981' : '#ef4444'} opacity={i < q ? 0.25 : 0.8} />
          </g>
        ))}
        <line x1={0} x2={nb * W} y1={H + H2 / 2} y2={H + H2 / 2} stroke="currentColor" strokeWidth={0.5} opacity={0.4} vectorEffect="non-scaling-stroke" />
        {q > 0 ? <line x1={q * W} x2={q * W} y1={0} y2={H + H2} stroke="var(--accent)" strokeWidth={2.5} vectorEffect="non-scaling-stroke" /> : null}
      </svg>
      <div className="relative h-3 text-[10px] leading-none text-muted-foreground">
        {h.bins.map((_, i) => (i % stride === 0 ? <span key={i} className="absolute -translate-x-1/2 whitespace-nowrap" style={{left: `${((i + 0.5) / nb) * 100}%`}}>{i === 0 ? (X.axSign(U, a) === '≤' ? '>' : '<') : X.stepLabel(U, a, i).replace(/ (%|k\$|M\$|мин|сут)$/, '')}</span> : null))}
      </div>
    </div>
  );
}

// ── лесенка: все ступени сетки при остальных правилах набора; «с портфелем» — движок из кэша (✓), иначе «…»
function Ladder({rows, cur, label, onPick, port}: {rows: Summary[]; cur: number; label: (i: number) => string; onPick: (i: number) => void; port: (i: number) => Summary | null}) {
  const [all, setAll] = useState(false);
  const lo = all ? 0 : Math.max(0, Math.min(cur - 3, rows.length - 7)), hi = all ? rows.length : Math.min(rows.length, lo + 7);
  const mx = Math.max(0.01, ...rows.map(s => Math.abs(s.sum)));
  return (
    <div className="mt-2" data-fn="ladder">
      <div className="overflow-x-auto">
        <table className="w-full text-[13px]">
          <thead><tr><Th>порог</Th><Th>сделок</Th><Th>Σ $ сам</Th><Th className="mob:hidden">среднее</Th><Th className="mob:hidden">побед</Th><Th>R:R</Th><Th className="mob:hidden">стоп $</Th><Th>с портфелем</Th><Th className="w-1/5 mob:hidden" /></tr></thead>
          <tbody>
            {rows.slice(lo, hi).map((s, k) => {
              const i = lo + k, p = port(i);
              return (
                <tr key={i} data-step={i} className={cn('cursor-pointer border-t hover:bg-accent', i === cur && 'bg-accent font-semibold', s.trades < FEW && 'text-muted-foreground')} onClick={() => onPick(i)}>
                  <Td>{label(i)}</Td>
                  <Td>{ints(s.trades)}</Td>
                  <Td className={sgnCls(s.sum)}>{money(s.sum, 2)}</Td>
                  <Td className="mob:hidden">{s.mean == null ? '—' : money(s.mean, 2)}</Td>
                  <Td className="mob:hidden">{s.trades ? pctS((s.wins / s.trades) * 100, 0) : '—'}</Td>
                  <Td>{s.rr == null ? '—' : num(s.rr, 2)}</Td>
                  <Td className="mob:hidden">{s.stopMean == null ? '—' : money(s.stopMean, 1)}</Td>
                  <Td className={p ? sgnCls(p.sum) : 'text-muted-foreground'} title={p ? `движок: ${p.trades} сд.` : 'движком не считалось'}>{p ? <>{money(p.sum, 2)} ✓</> : '…'}</Td>
                  <Td className="mob:hidden"><div className="h-2 rounded-sm" style={{width: `${(Math.abs(s.sum) / mx) * 100}%`, background: s.sum >= 0 ? '#10b981' : '#ef4444', opacity: 0.7}} /></Td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
      {rows.length > 7 ? <button type="button" className="mt-1 text-xs text-muted-foreground hover:underline" data-fn="ladder-all" onClick={() => setAll(v => !v)}>{all ? 'свернуть ▴' : `ещё ${rows.length - (hi - lo)} ступеней ▾`}</button> : null}
    </div>
  );
}

// ── кривая капитала: Σ $ нарастающим по суткам
function Curve({U, lines}: {U: Uni; lines: {name: string; daily: number[]; kind: 'main' | 'base' | 'pin'; color: string}[]}) {
  const [ref, w] = useWidth<HTMLDivElement>();
  const H = w < 500 ? 90 : w > 800 ? 200 : 130, padL = 34, padB = 14;
  const cum = lines.map(l => { let c = 0; return [0, ...l.daily.map(v => (c += v))]; });
  const all = cum.flat(), lo = Math.min(0, ...all), hi = Math.max(0, ...all), span = Math.max(1e-6, hi - lo);
  const n = U.days, cw = Math.max(10, w - padL - 4);
  const x = (d: number) => padL + (d / n) * cw, y = (v: number) => 4 + (1 - (v - lo) / span) * (H - padB - 8);
  return (
    <div ref={ref} data-fn="curve">
      {w ? (
        <svg width={w} height={H} className="block">
          <line x1={padL} x2={w - 4} y1={y(0)} y2={y(0)} stroke="currentColor" opacity={0.25} />
          {y(0) - y(hi) > 12 ? <text x={padL - 4} y={y(hi) + 4} textAnchor="end" className="fill-current text-[10px] opacity-60">{money(hi, 0)}</text> : null}
          {y(lo) - y(0) > 12 ? <text x={padL - 4} y={y(lo) + 4} textAnchor="end" className="fill-current text-[10px] opacity-60">{money(lo, 0)}</text> : null}
          <text x={padL - 4} y={y(0) + 3} textAnchor="end" className="fill-current text-[10px] opacity-60">0</text>
          {[0, n >> 1, n - 1].map(d => <text key={d} x={x(d + 1)} y={H - 2} textAnchor={d === 0 ? 'start' : d === n - 1 ? 'end' : 'middle'} className="fill-current text-[10px] opacity-60">{ddmm(U, d)}</text>)}
          {lines.map((l, k) => <polyline key={k} fill="none" stroke={l.color} strokeWidth={l.kind === 'main' ? 2 : 1.2} strokeDasharray={l.kind === 'base' ? '4 3' : undefined} opacity={l.kind === 'main' ? 1 : 0.8} points={cum[k].map((v, d) => `${x(d)},${y(v)}`).join(' ')} />)}
        </svg>
      ) : <div style={{height: H}} />}
      <div className="mt-1 flex flex-wrap gap-x-3 text-xs text-muted-foreground">{lines.map((l, k) => <span key={k}><span style={{color: l.color}}>{l.kind === 'base' ? '- -' : '—'}</span> {l.name}</span>)}</div>
    </div>
  );
}

const PIN_COLORS = ['#f59e0b', '#a855f7', '#06b6d4'];

export function Builder() {
  const [U, setU] = useState<Uni | null>(null), [err, setErr] = useState('');
  const [th, setTh] = useState<Theta>(X.cloneTheta(X.BASE_Q)), [shown, setShown] = useState<number[]>([]);
  const [saved, setSaved] = useState<Record<number, number>>({});      // порог выключенного галкой правила
  const [openRow, setOpenRow] = useState<number | null>(null), [histOpen, setHistOpen] = useState(false);
  const [pins, setPins] = useState<Pin[]>(() => ls<Pin[]>(LS.pins, []));
  const [presets, setPresets] = useState<{name: string; th: Theta}[]>(() => ls(LS.presets, []));
  const [seen, setSeen] = useState<string[]>(() => ls<string[]>(LS.seen, []));
  const [eng, setEng] = useState<Engine>({state: 'idle'}), [now, setNow] = useState(Date.now());
  const [engCache, setEngCache] = useState<Record<string, Row>>({});
  const peeked = useRef(new Set<string>());
  const [listOpen, setListOpen] = useState(false), [page, setPage] = useState(0), [open, setOpen] = useState<number | null>(null);
  const [cutAxis, setCutAxis] = useState<number | null>(null), [cutPage, setCutPage] = useState(0);
  const [prior, setPrior] = useState<Uni | null>(null), [priorSt, setPriorSt] = useState<'idle' | 'loading' | 'ok' | 'none'>('idle');
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    fetch('data/universe.json?v=' + Date.now()).then(r => { if (!r.ok) throw new Error(`data/universe.json: HTTP ${r.status}`); return r.json(); }).then((u: Uni) => {
      const t = X.thetaFromHash(u, decodeURIComponent(location.hash.split('/').slice(1).join('/'))) ?? X.cloneTheta(X.BASE_Q);
      while (t.q.length < u.axes.length) t.q.push(0);
      setU(u); setTh(t); setShown(u.axes.map((_, a) => a).filter(a => t.q[a] > 0));
    }).catch(e => setErr(String(e.message || e)));
  }, []);
  // «раньше» — тяжёлый файл: по кнопке
  const loadPrior = () => {
    setPriorSt('loading');
    fetch('data/universe-prior.json?v=' + Date.now()).then(r => (r.ok ? r.json() : null)).then((u: Uni | null) => { setPrior(u); setPriorSt(u ? 'ok' : 'none'); }).catch(() => setPriorSt('none'));
  };

  const live = useMemo(() => (U ? X.liveSetups(U) : 0), [U]);
  const key = X.thetaKey(th);
  useEffect(() => {
    if (!U) return;
    history.replaceState(null, '', '#funnel/' + X.thetaToHash(U, th));
    setSeen(s => { if (s.includes(key)) return s; const n = [...s, key]; lsSet(LS.seen, n); return n; });
  }, [U, th, key]);

  const base = useMemo(() => { const t = X.cloneTheta(X.BASE_Q); if (U) while (t.q.length < U.axes.length) t.q.push(0); return t; }, [U]);
  const ent = useMemo(() => (U ? X.entries(U, th) : new Int32Array(0)), [U, th]);
  const sum = useMemo(() => (U ? X.summarize(U, ent, live) : null), [U, ent, live]);
  const baseSum = useMemo(() => (U ? X.calc(U, base, live) : null), [U, base, live]);
  const offs = useMemo(() => (U ? U.axes.map((_, a) => (th.q[a] > 0 ? X.entries(U, th, a) : null)) : []), [U, th]);
  const offSum = useMemo(() => (U ? offs.map(e => (e ? X.summarize(U, e, live) : null)) : []), [U, offs, live]);
  const sumPins = useMemo(() => (U ? pins.map(p => X.calc(U, p.th, live)) : []), [U, pins, live]);
  const priorMiss = useMemo(() => (prior && U ? U.axes.map((ax, a) => (th.q[a] > 0 && !prior.axes.some(p => p.key === ax.key) ? a : -1)).filter(a => a >= 0) : []), [prior, U, th]);
  const priorSum = useMemo(() => (prior && !priorMiss.length ? X.calc(prior, {q: th.q.slice(0, prior.axes.length), zone: th.zone}, X.liveSetups(prior)) : null), [prior, priorMiss, th]);

  // движок: сделка движка → строка вселенной (выход по стопу) — итоги в тех же метриках
  const setupIdx = useMemo(() => { const m = new Map<string, number>(); if (U) for (let i = 0; i < U.S.w.length; i++) m.set(`${U.S.w[i]}|${U.syms[U.S.s[i]]}|${U.S.l[i]}`, i); return m; }, [U]);
  const engSums = useMemo(() => {
    const out: Record<string, Summary> = {};
    if (!U) return out;
    const stop = U.kinds.indexOf('stop');
    for (const [k, res] of Object.entries(engCache)) {
      const items: Item[] = (res.trades as Row[]).map(t => {
        const sec = Math.floor(t.entry_ms / 1000), i = setupIdx.get(`${t.w}|${t.sym}|${t.level}`);
        let st = false;
        if (i != null) for (let r = U.S.r0[i]; r < U.S.r0[i + 1]; r++) if (U.R.e[r] === sec) { st = U.R.x[r] === stop; break; }
        return {d: Math.floor((sec - U.day0) / 86400), v: t.net, stop: st};
      });
      out[k] = X.summarizeItems(U, items, live);
    }
    return out;
  }, [U, engCache, setupIdx, live]);
  const engOf = (t: Theta): Summary | null => engSums[X.thetaKey(t)] ?? null;

  // peek: готовые результаты движка для набора, базы, снятых правил, ступеней открытой лесенки, закреплённых — без запуска
  const ladderThetas = useMemo(() => {
    if (!U || openRow == null) return [] as Theta[];
    if (openRow === -1) return U.zones.map((_, k) => ({...X.cloneTheta(th), zone: k}));
    return [0, ...U.axes[openRow].steps.map((_, i) => i + 1)].map(s => withQ(th, openRow, s));
  }, [U, th, openRow]);
  useEffect(() => {
    if (!U) return;
    const want = [th, base, ...U.axes.map((_, a) => (th.q[a] > 0 ? withQ(th, a, 0) : null)).filter(Boolean) as Theta[], ...ladderThetas, ...pins.map(p => p.th)]
      .filter(t => !engBlock(U, t) && !peeked.current.has(X.thetaKey(t)));
    const uniq = [...new Map(want.map(t => [X.thetaKey(t), t])).values()].slice(0, 64);
    if (!uniq.length) return;
    const id = window.setTimeout(() => {
      uniq.forEach(t => peeked.current.add(X.thetaKey(t)));
      fetch('api/recalc', {method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify({peek: uniq.map(t => ({q: t.q.slice(0, ENG_AX), zone: t.zone}))})})
        .then(r => r.json()).then(j => {
          const add: Record<string, Row> = {};
          (j.results || []).forEach((res: Row | null, k: number) => { if (res) add[X.thetaKey(uniq[k])] = res; });
          if (Object.keys(add).length) setEngCache(c => ({...c, ...add}));
        }).catch(() => uniq.forEach(t => peeked.current.delete(X.thetaKey(t))));
    }, 250);
    return () => window.clearTimeout(id);
  }, [U, th, base, ladderThetas, pins]);

  const setQ = (a: number, q: number) => setTh(t => withQ(t, a, q));
  const setZone = (k: number) => setTh(t => ({...t, zone: Math.max(0, Math.min((U?.zones.length ?? 1) - 1, k))}));
  const apply = (t: Theta) => { if (!U) return; const n = X.cloneTheta(t); while (n.q.length < U.axes.length) n.q.push(0); setTh(n); setShown(U.axes.map((_, a) => a).filter(a => n.q[a] > 0)); setSaved({}); setOpenRow(null); setEng({state: 'idle'}); setCutAxis(null); setOpen(null); setPage(0); };
  const toggle = (a: number) => { if (th.q[a] > 0) { setSaved(s => ({...s, [a]: th.q[a]})); setQ(a, 0); if (cutAxis === a) setCutAxis(null); } else setQ(a, saved[a] ?? 1); };
  const addRule = (a: number) => { if (shown.includes(a)) return; setShown(s => [...s, a]); setQ(a, 1); setOpenRow(a); };
  const dropRule = (a: number) => { setShown(s => s.filter(x => x !== a)); setQ(a, 0); setSaved(s => { const n = {...s}; delete n[a]; return n; }); if (openRow === a) setOpenRow(null); if (cutAxis === a) setCutAxis(null); };

  // «пересчитать движком»: состояния — считает (таймер), занят (кнопка неактивна 30 с), ошибка, готово
  const polling = useRef<number | null>(null);
  useEffect(() => () => { if (polling.current) window.clearTimeout(polling.current); }, []);
  const ticking = eng.state === 'running' || (eng.state === 'busy' && (eng.until ?? 0) > now);
  useEffect(() => { if (!ticking) return; const id = window.setInterval(() => setNow(Date.now()), 1000); return () => window.clearInterval(id); }, [ticking]);
  const runEngine = async () => {
    if (!U) return;
    const k = X.thetaKey(th), t0 = Date.now();
    setEng({state: 'running', t0}); setNow(t0);
    const fail = (j: Row) => setEng(j.state === 'busy' ? {state: 'busy', msg: String(j.msg || '').replace(/^занято: /, ''), until: Date.now() + 30000} : {state: 'error', msg: j.msg || 'ошибка'});
    const done = (res: Row) => { setEngCache(c => ({...c, [k]: res})); setEng({state: 'done'}); };
    const poll = async (h: string) => {
      try {
        const j = await (await fetch('api/recalc?h=' + h, {cache: 'no-store'})).json();
        if (j.state === 'done') done(j.result);
        else if (j.state === 'running') polling.current = window.setTimeout(() => poll(h), 3000);
        else fail(j);
      } catch (e: any) { setEng({state: 'error', msg: String(e.message || e)}); }
    };
    try {
      const j = await (await fetch('api/recalc', {method: 'POST', body: JSON.stringify({q: th.q.slice(0, ENG_AX), zone: th.zone}), headers: {'Content-Type': 'application/json'}})).json();
      if (j.state === 'done') done(j.result); else if (j.state === 'running') poll(j.h); else fail(j);
    } catch (e: any) { setEng({state: 'error', msg: 'нет связи с сервером: ' + String(e.message || e)}); }
  };

  const stages = useMemo(() => {
    if (!U) return [] as {label: string; s: Summary}[];
    let t = X.emptyTheta(th.zone);
    while (t.q.length < U.axes.length) t.q.push(0);
    const out = [{label: `в зоне ≤ ${X.zoneLabel(U, th.zone)}`, s: X.calc(U, t, live)}];
    shown.filter(a => th.q[a] > 0).forEach(a => { t = withQ(t, a, th.q[a]); out.push({label: '+ ' + ruleShort(U, a, th.q[a]), s: X.calc(U, t, live)}); });
    return out;
  }, [U, th, shown, live]);

  if (err) return <div className="fan-msg">не загрузилось: {err}</div>;
  if (!U || !sum || !baseSum) {
    return (
      <div className="space-y-3" data-fn="builder" data-state="loading">
        <div className="eq-h"><h2>Воронка</h2></div>
        <div className="grid grid-cols-2 gap-3 sm:grid-cols-5">{Array.from({length: 10}, (_, i) => <div key={i} className="h-14 animate-pulse rounded-lg bg-muted" />)}</div>
      </div>
    );
  }

  const eCur = engOf(th), eBase = engOf(base), block = engBlock(U, th);
  const head = eCur ?? sum, few = head.trades < FEW;
  const busyLeft = eng.state === 'busy' ? Math.max(0, Math.ceil(((eng.until ?? 0) - now) / 1000)) : 0;
  const el = eng.state === 'running' ? Math.floor((now - (eng.t0 ?? now)) / 1000) : 0;
  const link = location.origin + location.pathname + '#funnel/' + X.thetaToHash(U, th);
  const presetList: {name: string; th: Theta; own?: number}[] = [
    {name: 'База', th: base}, {name: 'NATR выкл.', th: withQ(base, 0, 0)}, {name: 'Всё выкл.', th: (() => { const t = X.emptyTheta(X.BASE_Q.zone); while (t.q.length < U.axes.length) t.q.push(0); return t; })()},
    ...presets.map((p, i) => ({...p, own: i})),
  ];
  const pin = () => { if (pins.some(p => thEq(p.th, th))) return; const nm = presetList.find(p => thEq(p.th, th))?.name ?? `набор ${pins.length + 1}`; const n = [...pins, {id: Date.now(), name: nm, th: X.cloneTheta(th)}]; setPins(n); lsSet(LS.pins, n); };
  const unpin = (id: number) => { const n = pins.filter(p => p.id !== id); setPins(n); lsSet(LS.pins, n); };
  const savePreset = () => { const name = window.prompt('Имя набора'); if (!name) return; const n = [...presets.filter(p => p.name !== name), {name, th: X.cloneTheta(th)}]; setPresets(n); lsSet(LS.presets, n); };
  const delPreset = (i: number) => { const n = presets.filter((_, j) => j !== i); setPresets(n); lsSet(LS.presets, n); };
  const tradeList = sum.rows.slice().sort((a, b) => U.R.e[a] - U.R.e[b]);
  const pages = Math.max(1, Math.ceil(tradeList.length / PAGE)), pg = Math.min(page, pages - 1);
  const setupOf = (r: number) => { let lo = 0, hi = U.S.r0.length - 2; while (lo < hi) { const m = (lo + hi + 1) >> 1; if (U.S.r0[m] <= r) lo = m; else hi = m - 1; } return lo; };
  const miss = eCur ? (() => {
    const res = engCache[key], engK = new Set((res.trades as Row[]).map(t => `${t.w}|${t.sym}|${t.level}`)), reasons = new Map<string, number>(), list: string[] = [];
    for (let i = 0; i < ent.length; i++) if (ent[i] >= 0) { const k = `${U.S.w[i]}|${U.syms[U.S.s[i]]}|${U.S.l[i]}`; if (!engK.has(k)) { const r = (res.reasons || {})[k] || 'не вошла в портфель'; reasons.set(r, (reasons.get(r) || 0) + 1); list.push(`${U.syms[U.S.s[i]].replace(/USDT$/, '')} · ${r}`); } }
    return {reasons, list};
  })() : null;
  const addable = U.axes.map((_, a) => a).filter(a => !shown.includes(a));

  // строка правила: галка · признак · порог ◀ ▶ · «снять →» · срезано · раскрыть
  const ruleRow = (a: number) => {
    const ax = U.axes[a], bin = X.isBin(U, a), q = th.q[a], on = q > 0, shownQ = on ? q : (saved[a] ?? 1), isOpen = openRow === a;
    const relax = on ? withQ(th, a, 0) : null, eOff = relax ? engOf(relax) : null, useEng = !!(eOff && eCur);
    const offS = useEng ? eOff! : offSum[a], curS = useEng ? eCur! : sum, cut = on && offs[a] ? X.cutBy(offs[a]!, ent).length : 0;
    const d = offS ? offS.sum - curS.sum : 0;
    return (
      <div key={a} className={cn('border-b px-3 py-2 last:border-b-0', isOpen && 'bg-accent/40')} data-rule={ax.key}>
        <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
          <input type="checkbox" className="h-4 w-4 accent-[var(--accent)]" checked={on} onChange={() => toggle(a)} aria-label="вкл." data-fn="on" />
          <span className={cn('font-semibold', !on && 'text-muted-foreground')} title={X.axTip(U, a)}>{X.axName(U, a)}</span>
          {bin ? null : (
            <span className={cn('inline-flex items-center gap-1 mob:order-last mob:w-full mob:pl-6', !on && 'opacity-50')}>
              <span className="text-sm">{X.axSign(U, a)}</span>
              <Btn onClick={() => setQ(a, Math.max(1, shownQ - 1))} disabled={!on || q <= 1} aria-label="меньше">◀</Btn>
              <select className="rounded border bg-card px-1 py-0.5 text-sm font-semibold tabular-nums" value={shownQ} disabled={!on} onChange={e => setQ(a, Number(e.target.value))} data-fn="thr">
                {ax.steps.map((_, i) => <option key={i} value={i + 1}>{X.stepLabel(U, a, i + 1)}</option>)}
              </select>
              <Btn onClick={() => setQ(a, Math.min(ax.steps.length, shownQ + 1))} disabled={!on || q >= ax.steps.length} aria-label="больше">▶</Btn>
            </span>
          )}
          <span className="ml-auto inline-flex gap-1">
            <Btn onClick={() => { setOpenRow(isOpen ? null : a); setHistOpen(false); }} aria-label="лесенка" data-fn="expand">{isOpen ? '⌃' : '⌄'}</Btn>
            <Btn onClick={() => dropRule(a)} aria-label="убрать правило" title="убрать">×</Btn>
          </span>
        </div>
        <div className="mt-0.5 pl-6 text-xs text-muted-foreground" data-fn="effect">
          {on && offS ? (
            <>снять → <b className="text-foreground">{ints(offS.trades)} сд., {money(offS.sum, 2)} $</b> <span className={cn('font-semibold', d < -0.005 ? 'text-emerald-500' : d > 0.005 ? 'text-red-500' : '')} title="к набору; зелёный — правило полезно">({money(d, 2)})</span>
              {' · '}{useEng ? 'движок ✓' : 'каждый сам'}
              {' · '}<button type="button" className="underline-offset-2 hover:underline" data-fn="cut-btn" onClick={() => { setCutAxis(cutAxis === a ? null : a); setCutPage(0); }}>срезано {ints(cut)}</button></>
          ) : on ? null : 'выкл.'}
        </div>
        {cutAxis === a && offs[a] ? <CutList U={U} th={th} a={a} off={offs[a]!} base={ent} page={cutPage} setPage={setCutPage} /> : null}
        {isOpen ? (
          <div className="pl-0 sm:pl-6">
            <Ladder rows={X.ladder(U, th, a, live)} cur={q} label={i => (i === 0 ? 'выкл.' : bin ? 'да' : X.axSign(U, a) + ' ' + X.stepLabel(U, a, i))} onPick={i => setQ(a, i)} port={i => engOf(withQ(th, a, i))} />
            {!bin ? <button type="button" className="mt-1 text-xs text-muted-foreground hover:underline" data-fn="hist-btn" onClick={() => setHistOpen(v => !v)}>гистограмма {histOpen ? '▴' : '▾'}</button> : null}
            {!bin && histOpen ? <Hist U={U} a={a} th={th} entRelax={offs[a] ?? X.entries(U, th, a)} onSet={q2 => setQ(a, q2)} /> : null}
          </div>
        ) : null}
      </div>
    );
  };

  const totals = (
    <Card className={cn(few && 'opacity-60')} data-fn="totals">
      <div className="grid grid-cols-2 gap-x-4 gap-y-3 sm:grid-cols-3 xl:grid-cols-5">
        <Tile label={eCur ? 'Σ $ с портфелем' : 'Σ $ каждый сам'} big value={money(head.sum, 2)} cls={sgnCls(head.sum)}
          badge={eCur ? <span className="rounded border border-emerald-600 px-1 text-[10px] text-emerald-500" data-fn="badge">движок ✓</span> : <span className="rounded border border-amber-600 px-1 text-[10px] text-amber-500" data-fn="badge" title="портфель (занятая монета, пауза, места) не учтён">без портфеля</span>}
          sub={<>к базе {money(head.sum - (eCur && eBase ? eBase.sum : baseSum.sum), 2)} · {pctS((head.sum / U.margin) * 100)} маржи</>} />
        <Tile label="сделок" value={ints(head.trades)} sub={few ? 'мало сделок' : eCur ? `каждый сам ${ints(sum.trades)}` : `из ${ints(live)} сетапов`} />
        <Tile label="среднее $" value={head.mean == null ? '—' : money(head.mean, 2)} cls={sgnCls(head.mean)} />
        <Tile label="Шарп" value={head.sharpe == null ? '—' : num(head.sharpe, 2)} />
        <Tile label="R:R" value={head.rr == null ? '—' : num(head.rr, 2)} sub={`побед ${ints(head.wins)} / ${ints(head.trades)}`} />
        <Tile label="убыток на стопе $" value={head.stopMean == null ? '—' : money(head.stopMean, 2)} sub={`стопов ${ints(head.stops)}${head.stopLoss == null ? '' : ', Σ ' + money(head.stopLoss, 2)}`} />
        <Tile label="просадка $" value={num(head.dd, 2)} sub={`${pctS(head.ddPct)} маржи`} />
        <Tile label="перехай, сут" value={String(head.gap)} sub={`из ${U.days}`} />
        <Tile label="половины Σ $" value={`${money(head.halves[0], 1)} / ${money(head.halves[1], 1)}`} sub={head.halves[0] > 0 === head.halves[1] > 0 ? 'знак совпал' : 'знак разный'} />
        <div className="min-w-0" data-fn="prior">
          <div className="text-xs text-muted-foreground">раньше {prior ? `${ddmm(prior, 0)}–${ddmm(prior, prior.days - 1)}` : '01.02–25.10'}</div>
          {priorSum ? <><div className={cn('text-lg font-semibold tabular-nums', sgnCls(priorSum.sum))}>{money(priorSum.sum, 2)}</div><div className="text-xs text-muted-foreground">{ints(priorSum.trades)} сд. · Шарп {priorSum.sharpe == null ? '—' : num(priorSum.sharpe, 2)}</div></>
            : priorMiss.length ? <div className="text-xs text-amber-500" data-fn="prior-miss">нет данных: {priorMiss.map(a => X.axName(U, a)).join(', ')}</div>
            : priorSt === 'idle' ? <Btn className="mt-1" data-fn="prior-load" onClick={loadPrior}>загрузить</Btn>
            : <div className="text-sm text-muted-foreground">{priorSt === 'loading' ? 'загрузка…' : 'нет данных'}</div>}
        </div>
      </div>
      <div className="mt-3 flex flex-wrap items-center gap-2 border-t pt-3 text-sm" data-fn="engine">
        {eCur ? <span className="text-muted-foreground" data-fn="alone">каждый сам: {ints(sum.trades)} сд., {money(sum.sum, 2)} $</span> : null}
        <Btn onClick={runEngine} disabled={!!block || eng.state === 'running' || busyLeft > 0 || !!eCur} title={block || undefined} data-fn="recalc">
          {eng.state === 'running' ? `считает… ${Math.floor(el / 60)}:${String(el % 60).padStart(2, '0')}` : eCur ? 'движок ✓' : 'пересчитать движком'}
        </Btn>
        <Btn onClick={pin} data-fn="pin">📌 в сравнение</Btn>
        <Btn onClick={() => { setListOpen(o => !o); setPage(0); setOpen(null); }} data-fn="trades-btn">сделки ({ints(sum.trades)})</Btn>
        {eng.state === 'busy' ? <span className="text-red-500" data-fn="eng-msg">srv занят: {eng.msg}</span> : null}
        {eng.state === 'error' ? <span className="text-red-500" data-fn="eng-msg">{eng.msg}</span> : null}
      </div>
      {miss && miss.list.length ? (
        <details className="mt-1 text-xs text-muted-foreground" data-fn="eng-line">
          <summary className="cursor-pointer">движок −{ints(miss.list.length)} сд.: {[...miss.reasons].map(([r, n]) => `${r} (${n})`).join(', ')}</summary>
          <div className="mt-1 space-y-0.5">{miss.list.slice(0, 60).map((s, i) => <div key={i}>{s}</div>)}</div>
        </details>
      ) : null}
    </Card>
  );

  const mx = Math.max(1, live);
  const funnel = (
    <Card data-fn="stages">
      <h3 className="mb-2 text-sm font-semibold">Воронка набора</h3>
      <div className="grid grid-cols-[minmax(7rem,auto)_1fr_auto] items-center gap-x-3 gap-y-1 text-sm">
        {[{label: 'сетапов в периоде', n: live, s: null as Summary | null}, ...stages.map(x => ({label: x.label, n: x.s.trades, s: x.s})), {label: 'с портфелем', n: eCur ? eCur.trades : -1, s: eCur, port: true}].map((x: any, i) => (
          <Fragment key={i}>
            <span className={cn('leading-tight', x.port && 'font-semibold')}>{x.label}</span>
            <div className="h-3"><div className={cn('h-3 rounded-sm', x.port ? 'bg-[var(--accent)]' : 'bg-slate-500/50')} style={{width: x.n >= 0 ? `max(3px, ${(x.n / mx) * 100}%)` : 0}} /></div>
            <span className={cn('whitespace-nowrap text-right tabular-nums', x.port && 'font-semibold')}>{x.n < 0 ? <span className="text-muted-foreground" title="движком не считалось">…</span> : x.s ? <>{ints(x.n)} сд. <span className={sgnCls(x.s.sum)}>{money(x.s.sum, 2)}</span></> : ints(x.n)}</span>
          </Fragment>
        ))}
      </div>
    </Card>
  );

  const lines = [
    {name: eCur ? 'набор, движок' : 'набор', daily: head.daily, kind: 'main' as const, color: 'var(--accent)'},
    ...(thEq(th, base) ? [] : [{name: 'база', daily: (eCur && eBase ? eBase : baseSum).daily, kind: 'base' as const, color: '#a1a1aa'}]),
    ...pins.filter(p => !thEq(p.th, th)).slice(0, 3).map((p, k) => ({name: p.name, daily: (engOf(p.th) ?? sumPins[pins.indexOf(p)]).daily, kind: 'pin' as const, color: PIN_COLORS[k]})),
  ];

  return (
    <div className="space-y-3" data-fn="builder">
      {/* 390: итог прилипает сверху */}
      <div className="sticky top-[54px] z-[4] -mx-2 flex items-center gap-3 border-b bg-[var(--bar2)] px-2 py-1.5 text-sm backdrop-blur lg:hidden" data-fn="sticky">
        <span className="text-xs text-muted-foreground">{eCur ? 'с портфелем' : 'сам'}</span>
        <b className={cn('tabular-nums', sgnCls(head.sum))}>{money(head.sum, 2)} $</b>
        <span className="tabular-nums">{ints(head.trades)} сд.</span>
        <span className="tabular-nums">Шарп {head.sharpe == null ? '—' : num(head.sharpe, 2)}</span>
      </div>

      <div className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
        <h2 className="text-xl font-bold">Воронка</h2>
        <span className="text-xs text-muted-foreground" data-fn="label" title="Правила — «И»; Σ $ после комиссий и фандинга, ставка 500 $; время GMT+4">{ddmm(U, 0)}–{ddmm(U, U.days - 1)} · шорт · Binance · наборов {ints(seen.length)}</span>
      </div>

      <div className="flex flex-wrap items-center gap-1.5" data-fn="presets">
        <span className="text-sm text-muted-foreground">Наборы:</span>
        {presetList.map(p => <span key={p.name} className="inline-flex"><Btn className={cn(thEq(p.th, th) && 'bg-accent font-semibold', p.own != null && 'rounded-r-none')} onClick={() => apply(p.th)}>{p.name}</Btn>{p.own != null ? <Btn className="rounded-l-none border-l-0" title="удалить" onClick={() => delPreset(p.own!)}>×</Btn> : null}</span>)}
        <Btn onClick={savePreset}>сохранить…</Btn>
        <Btn onClick={() => { navigator.clipboard?.writeText(link); setCopied(true); window.setTimeout(() => setCopied(false), 1500); }} title="ссылка на набор" data-fn="link">{copied ? '✓' : '🔗'}</Btn>
      </div>

      <div className="grid items-start gap-4 lg:grid-cols-[minmax(440px,5fr)_minmax(0,6fr)] 2xl:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
        <div className="min-w-0 space-y-2">
          <div className="rounded-lg border bg-card" data-fn="rules">
            {shown.map(ruleRow)}
            <div className={cn('px-3 py-2', openRow === -1 && 'bg-accent/40')} data-rule="zone">
              <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
                <span className="font-semibold" title="цена не дальше от уровня, чем">Зона входа ≤</span>
                <Btn onClick={() => setZone(th.zone - 1)} disabled={th.zone === 0} aria-label="уже">◀</Btn>
                <select className="rounded border bg-card px-1 py-0.5 text-sm font-semibold tabular-nums" value={th.zone} onChange={e => setZone(Number(e.target.value))} data-fn="zone">
                  {U.zones.map((_, k) => <option key={k} value={k}>{X.zoneLabel(U, k)}</option>)}
                </select>
                <Btn onClick={() => setZone(th.zone + 1)} disabled={th.zone === U.zones.length - 1} aria-label="шире">▶</Btn>
                <span className="ml-auto"><Btn onClick={() => setOpenRow(openRow === -1 ? null : -1)} aria-label="лесенка" data-fn="expand">{openRow === -1 ? '⌃' : '⌄'}</Btn></span>
              </div>
              {openRow === -1 ? <Ladder rows={X.zoneLadder(U, th, live)} cur={th.zone} label={i => '≤ ' + X.zoneLabel(U, i)} onPick={setZone} port={i => engOf({...X.cloneTheta(th), zone: i})} /> : null}
            </div>
          </div>
          {addable.length ? (
            <select className="rounded border bg-card px-2 py-1 text-sm" value="" onChange={e => { if (e.target.value !== '') addRule(Number(e.target.value)); }} data-fn="add">
              <option value="">+ правило</option>
              {X.GROUPS.map(g => { const as = addable.filter(a => X.axGroup(U, a) === g); return as.length ? <optgroup key={g} label={g}>{as.map(a => <option key={a} value={a}>{X.axName(U, a)}</option>)}</optgroup> : null; })}
            </select>
          ) : null}
        </div>

        <div className="min-w-0 space-y-3 lg:sticky lg:top-[62px] lg:max-h-[calc(100vh-70px)] lg:overflow-y-auto" data-fn="result">
          {totals}
          {listOpen ? (
            <Card data-fn="trades">
              <div className="mb-1 flex items-center gap-2 text-sm text-muted-foreground">
                <Btn disabled={pg === 0} onClick={() => { setPage(pg - 1); setOpen(null); }}>‹</Btn>
                <span>{tradeList.length ? `${ints(pg * PAGE + 1)}–${ints(Math.min(tradeList.length, (pg + 1) * PAGE))} из ${ints(tradeList.length)}` : '0'}</span>
                <Btn disabled={pg >= pages - 1} onClick={() => { setPage(pg + 1); setOpen(null); }}>›</Btn>
                <span>GMT+4</span>
              </div>
              <table className="w-full text-[13px]">
                <thead><tr><Th>монета, вход</Th><Th>Σ $</Th><Th>выход</Th><Th>мин</Th></tr></thead>
                <tbody>
                  {tradeList.slice(pg * PAGE, (pg + 1) * PAGE).map(r => {
                    const i = setupOf(r);
                    return (
                      <Fragment key={r}>
                        <tr className="cursor-pointer border-t hover:bg-accent" onClick={() => setOpen(open === r ? null : r)} data-row={r}>
                          <Td><b>{U.syms[U.S.s[i]].replace(/USDT$/, '')}</b> <span className="text-muted-foreground">{trDT(U.R.e[r] * 1000)}</span></Td>
                          <Td className={sgnCls(U.R.n[r])}>{money(U.R.n[r] / 10000, 2)}</Td>
                          <Td>{U.kinds[U.R.x[r]]}</Td>
                          <Td>{ints(U.R.m[r])}</Td>
                        </tr>
                        {open === r ? <tr><td colSpan={4} className="bg-muted/30"><SetupView U={U} setup={i} entryMs={U.R.e[r] * 1000} /></td></tr> : null}
                      </Fragment>
                    );
                  })}
                </tbody>
              </table>
            </Card>
          ) : null}
          {funnel}
          <Card><h3 className="mb-2 text-sm font-semibold">Капитал по суткам, $</h3><Curve U={U} lines={lines} /></Card>
          {pins.length ? (
            <Card data-fn="pins">
              <h3 className="mb-2 text-sm font-semibold">Сравнение</h3>
              <div className="overflow-x-auto">
                <table className="w-full text-[13px]">
                  <thead><tr><Th>набор</Th><Th>сделок</Th><Th>Σ $ сам</Th><Th>с портфелем</Th><Th>среднее</Th><Th>Шарп</Th><Th>просадка</Th><Th>половины</Th><Th /></tr></thead>
                  <tbody>
                    {pins.map((p, i) => {
                      const s = sumPins[i], e = engOf(p.th);
                      return (
                        <tr key={p.id} data-pin={i} className={cn('border-t', s.trades < FEW && 'text-muted-foreground', thEq(p.th, th) && 'bg-accent')}>
                          <Td className="whitespace-normal"><button type="button" className="text-left font-semibold hover:underline" onClick={() => apply(p.th)} title={ruleText(U, p.th)}>{p.name}</button></Td>
                          <Td>{ints(s.trades)}</Td>
                          <Td className={sgnCls(s.sum)}>{money(s.sum, 2)}</Td>
                          <Td className={e ? sgnCls(e.sum) : 'text-muted-foreground'}>{e ? <>{money(e.sum, 2)} ✓ <span className="text-xs text-muted-foreground">({ints(e.trades)})</span></> : '…'}</Td>
                          <Td>{s.mean == null ? '—' : money(s.mean, 2)}</Td>
                          <Td>{s.sharpe == null ? '—' : num(s.sharpe, 2)}</Td>
                          <Td>{pctS(s.ddPct)}</Td>
                          <Td>{money(s.halves[0], 1)} / {money(s.halves[1], 1)}</Td>
                          <Td><Btn onClick={() => unpin(p.id)} title="убрать">×</Btn></Td>
                        </tr>
                      );
                    })}
                  </tbody>
                </table>
              </div>
            </Card>
          ) : null}
        </div>
      </div>
    </div>
  );
}

function SetupView({U, setup, entryMs}: {U: Uni; setup: number; entryMs: number}) {
  const [raw, setRaw] = useState<Row | null>(null), [err, setErr] = useState(''), [wide, setWide] = useState(false);
  const dark = document.documentElement.classList.contains('dark');
  useEffect(() => {
    let live = true;
    mapOf().then(m => {
      const i = m.get(`${U.S.w[setup]}|${U.syms[U.S.s[setup]]}|${U.S.l[setup]}`);
      if (i == null) throw new Error('нет минуток сетапа');
      return fetch(`data/funnel/${i}.json`).then(r => { if (!r.ok) throw new Error(`HTTP ${r.status}`); return r.json(); });
    }).then(j => live && setRaw(j)).catch(e => live && setErr(String(e.message || e)));
    return () => { live = false; };
  }, [U, setup]);
  const meta: SetupMeta = useMemo(() => ({ms: entryMs, level: 0, natrThr: null, entryLabel: 'вход здесь', killLabel: 'убит', endLabel: 'конец жизни'}), [entryMs]);
  return (
    <div className="space-y-2 p-2" data-fn="ex">
      <div className="flex gap-2 text-sm">
        <Btn className={cn(!wide && 'bg-accent font-semibold')} onClick={() => setWide(false)}>±3 ч</Btn>
        <Btn className={cn(wide && 'bg-accent font-semibold')} onClick={() => setWide(true)}>сутки</Btn>
        <span className="text-muted-foreground">вход {D4(entryMs).toISOString().slice(5, 16).replace('T', ' ')}</span>
      </div>
      {err ? <div className="fan-msg">{err}</div> : raw ? <SetupChart raw={raw} meta={meta} wide={wide} dark={dark} /> : <div className="fan-msg">загрузка…</div>}
    </div>
  );
}
let _map: Promise<Map<string, number>> | null = null;
function mapOf() {
  if (!_map) _map = fetch('data/funnel-setups.json?v=' + Date.now()).then(r => r.json()).then((rows: Row[]) => new Map(rows.map(r => [`${r.w}|${r.s}|${r.lv}`, r.i] as [string, number])));
  return _map;
}

function CutList({U, th, a, off, base, page, setPage}: {U: Uni; th: Theta; a: number; off: Int32Array; base: Int32Array; page: number; setPage: (n: number) => void}) {
  const idx = useMemo(() => X.cutBy(off, base).sort((x, y) => U.R.e[off[x]] - U.R.e[off[y]]), [U, off, base]);
  const [open, setOpen] = useState<number | null>(null);
  const pages = Math.max(1, Math.ceil(idx.length / PAGE)), pg = Math.min(page, pages - 1);
  return (
    <div className="mt-2 space-y-1" data-fn="cut-list">
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <Btn disabled={pg === 0} onClick={() => { setPage(pg - 1); setOpen(null); }}>‹</Btn><span>{idx.length ? `${ints(pg * PAGE + 1)}–${ints(Math.min(idx.length, (pg + 1) * PAGE))} из ${ints(idx.length)}` : '0'}</span><Btn disabled={pg >= pages - 1} onClick={() => { setPage(pg + 1); setOpen(null); }}>›</Btn>
      </div>
      <table className="w-full text-[13px]">
        <thead><tr><Th>монета, вход без правила</Th><Th>значение</Th><Th>Σ $</Th></tr></thead>
        <tbody>
          {idx.slice(pg * PAGE, (pg + 1) * PAGE).map(i => {
            const r = off[i];
            return (
              <Fragment key={i}>
                <tr className="cursor-pointer border-t hover:bg-accent" onClick={() => setOpen(open === i ? null : i)}>
                  <Td><b>{U.syms[U.S.s[i]].replace(/USDT$/, '')}</b> <span className="text-muted-foreground">{trDT(U.R.e[r] * 1000)}</span></Td>
                  <Td>{X.binLabel(U, a, X.unq(U.R.q[r], a))} <span className="text-muted-foreground">/ {X.stepLabel(U, a, th.q[a])}</span></Td>
                  <Td className={sgnCls(U.R.n[r])}>{money(U.R.n[r] / 10000, 2)}</Td>
                </tr>
                {open === i ? <tr><td colSpan={3} className="bg-muted/30"><SetupView U={U} setup={i} entryMs={U.R.e[r] * 1000} /></td></tr> : null}
              </Fragment>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
