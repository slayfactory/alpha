import {Fragment, useCallback, useEffect, useMemo, useRef, useState} from 'react';
import {Table, TableBody, TableCell, TableHead, TableHeader, TableRow} from '@/components/ui/table';
import {ints, money, num, trDT} from '@/lib/fmt';
import {POS, usd} from '@/lib/position';
import {cn} from '@/lib/utils';
import * as X from '@/lib/universe';
import type {Summary, Theta, Uni} from '@/lib/universe';
import {SetupChart, type SetupMeta} from './SetupChart';

// ── TK-754: интерактивная модульная «Воронка». Набор правил на сетке порогов → итог мгновенно, без движка: у каждого сетапа заранее посчитан независимый исход сделки на каждой минуте границы Парето
// (data/universe.json, tk754_pack.py), страница выбирает первую минуту, где сданы все правила. Портфель и структурные правила — кнопка «пересчитать движком». Метка всех чисел — «найдено на этих данных».
type Row = Record<string, any>;
const LS = {pins: 'p42-fn-pins', presets: 'p42-fn-presets', seen: 'p42-fn-seen'};
const ls = <T,>(k: string, d: T): T => { try { const v = localStorage.getItem(k); return v ? (JSON.parse(v) as T) : d; } catch { return d; } };
const lsSet = (k: string, v: unknown) => { try { localStorage.setItem(k, JSON.stringify(v)); } catch { /* приватный режим */ } };
const PAGE = 50;
const FEW = 15;
const pctS = (v: number | null, d = 1) => (v == null ? '—' : num(v, d) + ' %');
// В-238: $ «Воронки» — движка (номинал 500 $, вселенная tk754_pack.py); % — от маржи 500 $ позиции 1 500 $: $ × 3 / 500
const mPct = (x: number) => (usd(x) / POS.margin) * 100;
const D4 = (ms: number) => new Date(ms + 4 * 3600e3);

type Pin = {id: number; name: string; th: Theta};
type Engine = {state: 'idle' | 'running' | 'busy' | 'error' | 'done'; msg?: string; res?: Row};

function ruleText(U: Uni, t: Theta): string {
  const p: string[] = [];
  U.axes.forEach((ax, a) => { if (t.q[a] > 0) p.push(ax.steps.length === 1 && !ax.unit ? ax.name : `${ax.name} ${X.axSign(U, a)} ${X.stepLabel(U, a, t.q[a])}`); });
  p.push(`зона ≤ ${X.zoneLabel(U, t.zone)}`);
  return p.join(' И ');
}
const thEq = (a: Theta, b: Theta) => X.thetaKey(a) === X.thetaKey(b);

function Metric({label, value, sub, grey}: {label: string; value: string; sub?: string; grey?: boolean}) {
  return (
    <div className={cn('min-w-[7.5rem]', grey && 'text-muted-foreground')}>
      <div className="text-xs text-muted-foreground">{label}</div>
      <div className="text-base font-semibold tabular-nums">{value}</div>
      {sub ? <div className="text-xs text-muted-foreground">{sub}</div> : null}
    </div>
  );
}

function Totals({U, s}: {U: Uni; s: Summary}) {
  const few = s.trades < FEW;
  return (
    <div className={cn('flex flex-wrap gap-x-6 gap-y-2', few && 'opacity-60')} data-fn="totals">
      <Metric label="сетапов → сделок" value={`${ints(s.setups)} → ${ints(s.trades)}`} sub={few ? 'мало сделок' : undefined} />
      <Metric label={`Σ $ (номинал ${U.stake} $), ${ints(s.trades)} сд.`} value={money(s.sum, 2)} sub={`с фандингом (в «Воронке» TK-749 — без) · % от маржи ${POS.margin} $ (позиция ${ints(POS.pos)} $): ${pctS(mPct(s.sum))}`} />
      <Metric label="среднее на сделку, $" value={s.mean == null ? '—' : money(s.mean, 2)} />
      <Metric label="побед / всего" value={`${ints(s.wins)} / ${ints(s.trades)}`} sub={s.trades ? pctS((s.wins / s.trades) * 100, 0) : undefined} />
      <Metric label="Шарп (по суткам)" value={s.sharpe == null ? '—' : num(s.sharpe, 2)} />
      <Metric label="R:R (выигрыш ÷ проигрыш)" value={s.rr == null ? '—' : num(s.rr, 2)} />
      <Metric label="убыток на стопе, $" value={s.stopMean == null ? '—' : money(s.stopMean, 2)} sub={`стопов ${ints(s.stops)}, Σ ${s.stopLoss == null ? '—' : money(s.stopLoss, 2)}`} />
      <Metric label="просадка" value={`${num(s.dd, 2)} $`} sub={pctS(mPct(s.dd)) + ' маржи ' + POS.margin + ' $'} />
      <Metric label="перехай, сут" value={String(s.gap)} sub={`из ${U.days}`} />
      <Metric label="Σ $ половины 26.10–09.11 / 10.11–24.11" value={`${money(s.halves[0], 1)} / ${money(s.halves[1], 1)}`} sub={s.halves[0] > 0 === s.halves[1] > 0 ? 'знак совпал' : 'знак разный'} />
    </div>
  );
}

// гистограмма значения признака на первой минуте в зоне: серые столбцы — сетапов; ниже — Σ $ сделок по значению на минуте входа при остальных правилах; черта — порог (тащится по сетке)
function Hist({U, a, th, entRelax, onSet}: {U: Uni; a: number; th: Theta; entRelax: Int32Array; onSet: (q: number) => void}) {
  const h = useMemo(() => X.histogram(U, entRelax, a), [U, entRelax, a]);
  const nb = h.bins.length, W = 28, H = 44, H2 = 40;
  const mx = Math.max(1, ...h.bins), ms = Math.max(0.01, ...h.sum.map(Math.abs));
  const drag = useRef(false);
  const pick = (e: React.PointerEvent<SVGSVGElement>) => {
    const r = e.currentTarget.getBoundingClientRect();
    const i = Math.max(0, Math.min(nb - 1, Math.floor(((e.clientX - r.left) / r.width) * nb)));
    onSet(i);
  };
  const q = th.q[a], ax = U.axes[a];
  const label = (i: number) => X.binLabel(U, a, i);
  return (
    <div className="mt-1" data-fn="hist" data-axis={ax.key}>
      <svg viewBox={`0 0 ${nb * W} ${H + H2}`} preserveAspectRatio="none" className="h-24 w-full cursor-ew-resize touch-none select-none" onPointerDown={e => { drag.current = true; e.currentTarget.setPointerCapture(e.pointerId); pick(e); }} onPointerMove={e => drag.current && pick(e)} onPointerUp={() => { drag.current = false; }}>
        {h.bins.map((n, i) => (
          <g key={i}>
            <title>{`${label(i)}: сетапов ${n}; сделок ${h.cnt[i]}, Σ ${money(h.sum[i], 2)} $`}</title>
            <rect x={i * W + 2} y={H - (n / mx) * (H - 2)} width={W - 4} height={(n / mx) * (H - 2)} fill="currentColor" opacity={i < q ? 0.12 : 0.35} />
            <rect x={i * W + 2} y={h.sum[i] >= 0 ? H + H2 / 2 - (h.sum[i] / ms) * (H2 / 2 - 2) : H + H2 / 2} width={W - 4} height={(Math.abs(h.sum[i]) / ms) * (H2 / 2 - 2)} fill={h.sum[i] >= 0 ? 'var(--accent)' : 'currentColor'} opacity={i < q ? 0.25 : 0.8} />
          </g>
        ))}
        <line x1={0} x2={nb * W} y1={H + H2 / 2} y2={H + H2 / 2} stroke="currentColor" strokeWidth={0.5} opacity={0.4} vectorEffect="non-scaling-stroke" />
        {q > 0 ? <line x1={q * W} x2={q * W} y1={0} y2={H + H2} stroke="var(--accent)" strokeWidth={2.5} vectorEffect="non-scaling-stroke" /> : null}
      </svg>
      <div className="flex text-[10px] leading-none text-muted-foreground">{h.bins.map((_, i) => <span key={i} className="flex-1 overflow-hidden text-ellipsis whitespace-nowrap text-center max-sm:[&:not(:nth-child(4n+1))]:text-transparent">{i === 0 ? (X.axSign(U, a) === '≤' ? '>' : '<') : X.stepLabel(U, a, i).replace(' ', '')}</span>)}</div>
    </div>
  );
}

function Ladder({U, rows, cur, label, onPick, zone}: {U: Uni; rows: Summary[]; cur: number; label: (i: number) => string; onPick: (i: number) => void; zone?: boolean}) {
  return (
    <div className="mt-2 overflow-x-auto rounded-md border" data-fn="ladder">
      <Table>
        <TableHeader><TableRow className="hover:bg-transparent">
          <TableHead className="whitespace-normal px-2">{zone ? 'Зона ≤' : 'Порог'}</TableHead><TableHead className="px-2 text-right">сетапов</TableHead><TableHead className="px-2 text-right">сделок</TableHead><TableHead className="px-2 text-right">Σ $</TableHead>
          <TableHead className="px-2 text-right">среднее</TableHead><TableHead className="px-2 text-right">побед</TableHead><TableHead className="px-2 text-right">R:R</TableHead><TableHead className="px-2 text-right">стоп $</TableHead>
        </TableRow></TableHeader>
        <TableBody>
          {rows.map((s, i) => (
            <TableRow key={i} data-step={i} className={cn('cursor-pointer', i === cur && 'bg-accent font-semibold', s.trades < FEW && 'text-muted-foreground')} onClick={() => onPick(i)}>
              <TableCell className="px-2 py-1">{label(i)}</TableCell>
              <TableCell className="px-2 py-1 text-right tabular-nums">{ints(s.setups)}</TableCell>
              <TableCell className="px-2 py-1 text-right tabular-nums">{ints(s.trades)}</TableCell>
              <TableCell className="px-2 py-1 text-right tabular-nums">{money(s.sum, 2)}</TableCell>
              <TableCell className="px-2 py-1 text-right tabular-nums">{s.mean == null ? '—' : money(s.mean, 2)}</TableCell>
              <TableCell className="px-2 py-1 text-right tabular-nums">{s.trades ? pctS((s.wins / s.trades) * 100, 0) : '—'}</TableCell>
              <TableCell className="px-2 py-1 text-right tabular-nums">{s.rr == null ? '—' : num(s.rr, 2)}</TableCell>
              <TableCell className="px-2 py-1 text-right tabular-nums">{s.stopMean == null ? '—' : money(s.stopMean, 1)}</TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
}

const Btn = ({children, className, ...p}: React.ButtonHTMLAttributes<HTMLButtonElement>) => <button type="button" {...p} className={cn('rounded border px-2 py-0.5 text-sm hover:bg-accent disabled:opacity-40', className)}>{children}</button>;

export function Builder() {
  const [U, setU] = useState<Uni | null>(null), [err, setErr] = useState('');
  const [th, setTh] = useState<Theta>(X.cloneTheta(X.BASE_Q)), [shown, setShown] = useState<number[]>([]);
  const [lad, setLad] = useState<number | null>(null);
  const [pins, setPins] = useState<Pin[]>(() => ls<Pin[]>(LS.pins, []));
  const [presets, setPresets] = useState<{name: string; th: Theta}[]>(() => ls(LS.presets, []));
  const [seen, setSeen] = useState<string[]>(() => ls<string[]>(LS.seen, []));
  const [eng, setEng] = useState<Engine>({state: 'idle'});
  const [engCache, setEngCache] = useState<Record<string, Row>>({});
  const [listOpen, setListOpen] = useState(false), [page, setPage] = useState(0), [open, setOpen] = useState<number | null>(null);
  const [cutAxis, setCutAxis] = useState<number | null>(null), [cutPage, setCutPage] = useState(0);
  const [prior, setPrior] = useState<Uni | null>(null);

  useEffect(() => {
    fetch('data/universe.json?v=' + Date.now()).then(r => { if (!r.ok) throw new Error(`data/universe.json: HTTP ${r.status}`); return r.json(); }).then((u: Uni) => {
      setU(u);
      const t0 = X.thetaFromHash(u, decodeURIComponent(location.hash.split('/').slice(1).join('/')));
      const t = t0 ?? X.cloneTheta(X.BASE_Q);
      setTh(t); setShown(u.axes.map((_, a) => a).filter(a => t.q[a] > 0));
    }).catch(e => setErr(String(e.message || e)));
  }, []);

  // «раньше» — тяжёлый файл (≈ 15 МБ сжатого, 1,8 млн строк): грузится по кнопке, не при открытии страницы
  const [priorSt, setPriorSt] = useState<'idle' | 'loading' | 'ok' | 'none'>('idle');
  const loadPrior = useCallback(() => {
    setPriorSt('loading');
    fetch('data/universe-prior.json?v=' + Date.now()).then(r => (r.ok ? r.json() : null)).then((u: Uni | null) => { setPrior(u); setPriorSt(u ? 'ok' : 'none'); }).catch(() => setPriorSt('none'));
  }, []);

  const live = useMemo(() => (U ? X.liveSetups(U) : 0), [U]);
  const key = X.thetaKey(th);
  // набор записан в «наборов проверено» и в адрес
  useEffect(() => {
    if (!U) return;
    history.replaceState(null, '', '#funnel/' + X.thetaToHash(U, th));
    setSeen(s => { if (s.includes(key)) return s; const n = [...s, key]; lsSet(LS.seen, n); return n; });
  }, [U, th, key]);

  const ent = useMemo(() => (U ? X.entries(U, th) : new Int32Array(0)), [U, th]);
  const sum = useMemo(() => (U ? X.summarize(U, ent, live) : null), [U, ent, live]);
  const offs = useMemo(() => (U ? U.axes.map((_, a) => (th.q[a] > 0 ? X.entries(U, th, a) : null)) : []), [U, th]);
  const offSum = useMemo(() => (U ? offs.map(e => (e ? X.summarize(U, e, live) : null)) : []), [U, offs, live]);
  const priorSum = useMemo(() => (prior ? X.calc(prior, th, X.liveSetups(prior)) : null), [prior, th]);
  const sumPins = useMemo(() => (U ? pins.map(p => X.calc(U, p.th, live)) : []), [U, pins, live]);
  const priorPins = useMemo(() => (prior ? pins.map(p => X.calc(prior, p.th, X.liveSetups(prior))) : []), [prior, pins]);

  const setQ = useCallback((a: number, q: number) => setTh(t => { const n = X.cloneTheta(t); n.q[a] = q; return n; }), []);
  const setZone = (k: number) => setTh(t => ({...t, zone: Math.max(0, Math.min((U?.zones.length ?? 1) - 1, k))}));
  const apply = (t: Theta) => { if (!U) return; setTh(X.cloneTheta(t)); setShown(U.axes.map((_, a) => a).filter(a => t.q[a] > 0)); setLad(null); setEng({state: 'idle'}); setCutAxis(null); setOpen(null); setPage(0); };
  const addRule = () => { if (!U) return; const a = U.axes.findIndex((_, i) => !shown.includes(i)); if (a < 0) return; setShown(s => [...s, a]); if (th.q[a] === 0) setQ(a, 1); };
  const dropRule = (a: number) => { setShown(s => s.filter(x => x !== a)); setQ(a, 0); if (lad === a) setLad(null); };

  const polling = useRef<number | null>(null);
  useEffect(() => () => { if (polling.current) window.clearTimeout(polling.current); }, []);
  const hashOf = (t: Theta) => t.q.join('.') + 'z' + t.zone;
  const runEngine = async () => {
    if (!U) return;
    const body = JSON.stringify({q: th.q, zone: th.zone});
    setEng({state: 'running', msg: 'запуск…'});
    const poll = async (h: string) => {
      try {
        const r = await fetch('api/recalc?h=' + h, {cache: 'no-store'}), j = await r.json();
        if (j.state === 'done') { setEngCache(c => ({...c, [h]: j.result})); setEng({state: 'done', res: j.result}); }
        else if (j.state === 'running') { setEng({state: 'running', msg: j.msg || 'считает…'}); polling.current = window.setTimeout(() => poll(h), 3000); }
        else setEng({state: j.state === 'busy' ? 'busy' : 'error', msg: j.msg || 'ошибка'});
      } catch (e: any) { setEng({state: 'error', msg: String(e.message || e)}); }
    };
    try {
      const r = await fetch('api/recalc', {method: 'POST', body, headers: {'Content-Type': 'application/json'}}), j = await r.json();
      if (j.state === 'busy' || j.state === 'error') setEng({state: j.state, msg: j.msg});
      else if (j.state === 'done') { setEngCache(c => ({...c, [j.h]: j.result})); setEng({state: 'done', res: j.result}); }
      else poll(j.h);
    } catch (e: any) { setEng({state: 'error', msg: 'нет связи со страницей-сервером: ' + String(e.message || e)}); }
  };
  const engRes = eng.state === 'done' ? eng.res : engCache[hashOf(th)];

  if (err) return <div className="fan-msg">не загрузилось: {err}</div>;
  if (!U || !sum) return <div className="fan-msg">загрузка набора сетапов…</div>;
  const nz = U.zones.length;
  const hasFree = shown.length < U.axes.length;
  const link = location.origin + location.pathname + '#funnel/' + X.thetaToHash(U, th);
  const names = ['база v1-own', 'NATR выкл.', 'всё выкл.'];
  const presetList: {name: string; th: Theta; own?: number}[] = [
    {name: names[0], th: X.cloneTheta(X.BASE_Q)}, {name: names[1], th: {q: [0, ...X.BASE_Q.q.slice(1)], zone: X.BASE_Q.zone}}, {name: names[2], th: X.emptyTheta(X.BASE_Q.zone)},
    ...presets.map((p, i) => ({...p, own: i})),
  ];
  const pin = () => { if (pins.some(p => thEq(p.th, th))) return; const n = [...pins, {id: Date.now(), name: `набор ${pins.length + 1}`, th: X.cloneTheta(th)}]; setPins(n); lsSet(LS.pins, n); };
  const unpin = (id: number) => { const n = pins.filter(p => p.id !== id); setPins(n); lsSet(LS.pins, n); };
  const savePreset = () => { const name = window.prompt('Имя набора'); if (!name) return; const n = [...presets.filter(p => p.name !== name), {name, th: X.cloneTheta(th)}]; setPresets(n); lsSet(LS.presets, n); };
  const delPreset = (i: number) => { const n = presets.filter((_, j) => j !== i); setPresets(n); lsSet(LS.presets, n); };
  const nSeen = seen.length;
  const tradeList = sum.rows.slice().sort((a, b) => U.R.e[a] - U.R.e[b]);
  const pages = Math.max(1, Math.ceil(tradeList.length / PAGE)), pg = Math.min(page, pages - 1);
  const setupOf = (r: number) => { let lo = 0, hi = U.S.r0.length - 2; while (lo < hi) { const m = (lo + hi + 1) >> 1; if (U.S.r0[m] <= r) lo = m; else hi = m - 1; } return lo; };

  return (
    <div className="space-y-4" data-fn="builder">
      <div className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
        <h3 className="text-base font-semibold">Набор правил</h3>
        <span className="text-xs text-muted-foreground" data-fn="label">{U.label}</span>
      </div>
      <p className="text-sm text-muted-foreground">Все правила — «И». Порог берётся с сетки (шаг виден в подсказке); итог пересчитывается мгновенно: у каждого сетапа заранее посчитан исход сделки на каждой возможной минуте входа. Портфель (занятая монета, пауза, лимит мест) и структурные правила уровня сюда не входят — их показывает кнопка «пересчитать движком».</p>

      <div className="flex flex-wrap items-center gap-1.5" data-fn="presets">
        <span className="text-sm text-muted-foreground">Пресеты:</span>
        {presetList.map((p, i) => <span key={p.name} className="inline-flex"><Btn className={cn(thEq(p.th, th) && 'bg-accent font-semibold', p.own != null && 'rounded-r-none')} onClick={() => apply(p.th)}>{p.name}</Btn>{p.own != null ? <Btn className="rounded-l-none border-l-0" title="удалить набор" onClick={() => delPreset(p.own!)}>×</Btn> : null}</span>)}
        <Btn onClick={savePreset} title="сохранить текущий набор под именем">сохранить как…</Btn>
        <Btn onClick={() => { navigator.clipboard?.writeText(link); }} title={link}>ссылка на набор</Btn>
      </div>

      <div className="space-y-2" data-fn="rules">
        {shown.map(a => {
          const ax = U.axes[a], bin = ax.steps.length === 1 && !ax.unit, q = th.q[a];
          return (
            <div key={a} className="rounded-md border p-2" data-rule={ax.key}>
              <div className="flex flex-wrap items-center gap-2">
                <select className="rounded border bg-card px-1 py-0.5 text-sm" value={a} onChange={e => { const b = Number(e.target.value); if (shown.includes(b)) return; setShown(s => s.map(x => (x === a ? b : x))); setQ(b, Math.max(1, q)); setQ(a, 0); }} data-fn="feature">
                  {U.axes.map((x, i) => <option key={i} value={i} disabled={i !== a && shown.includes(i)}>{x.name}</option>)}
                </select>
                {bin ? <Btn className={cn(q > 0 && 'bg-accent font-semibold')} onClick={() => setQ(a, q > 0 ? 0 : 1)}>{q > 0 ? 'да (нужно)' : 'выкл.'}</Btn> : (
                  <>
                    <span className="text-sm">{X.axSign(U, a)}</span>
                    <Btn onClick={() => setQ(a, Math.max(0, q - 1))} disabled={q === 0} aria-label="меньше">◀</Btn>
                    <select className="rounded border bg-card px-1 py-0.5 text-sm tabular-nums" value={q} onChange={e => setQ(a, Number(e.target.value))} data-fn="thr">
                      {['выкл.', ...ax.steps.map((_, i) => X.stepLabel(U, a, i + 1))].map((t, i) => <option key={i} value={i}>{t}</option>)}
                    </select>
                    <Btn onClick={() => setQ(a, Math.min(ax.steps.length, q + 1))} disabled={q === ax.steps.length} aria-label="больше">▶</Btn>
                  </>
                )}
                {!bin ? <Btn className={cn(lad === a && 'bg-accent font-semibold')} onClick={() => setLad(lad === a ? null : a)} data-fn="ladder-btn" title="Все ступени сетки этого признака при остальных правилах набора">лесенка</Btn> : null}
                <span className="text-xs text-muted-foreground">{offSum[a] ? `без этого правила: ${ints(offSum[a]!.trades)} сд., ${money(offSum[a]!.sum, 2)} $` : ''}</span>
                <Btn className="ml-auto" onClick={() => dropRule(a)} title="убрать правило" aria-label="убрать правило">×</Btn>
              </div>
              {!bin ? <Hist U={U} a={a} th={th} entRelax={offs[a] ?? X.entries(U, th, a)} onSet={q2 => setQ(a, q2)} /> : null}
              {lad === a ? <Ladder U={U} rows={X.ladder(U, th, a, live)} cur={q} label={i => (i === 0 ? 'выкл.' : X.axSign(U, a) + ' ' + X.stepLabel(U, a, i))} onPick={i => setQ(a, i)} /> : null}
            </div>
          );
        })}
        <div className="rounded-md border p-2" data-rule="zone">
          <div className="flex flex-wrap items-center gap-2">
            <span className="text-sm">Зона входа: цена не дальше от уровня, чем</span>
            <Btn onClick={() => setZone(th.zone - 1)} disabled={th.zone === 0} aria-label="уже">◀</Btn>
            <select className="rounded border bg-card px-1 py-0.5 text-sm tabular-nums" value={th.zone} onChange={e => setZone(Number(e.target.value))} data-fn="zone">
              {U.zones.map((_, k) => <option key={k} value={k}>{X.zoneLabel(U, k)}</option>)}
            </select>
            <Btn onClick={() => setZone(th.zone + 1)} disabled={th.zone === nz - 1} aria-label="шире">▶</Btn>
            <Btn className={cn(lad === -1 && 'bg-accent font-semibold')} onClick={() => setLad(lad === -1 ? null : -1)} data-fn="ladder-btn" title="Все ступени зоны при остальных правилах набора">лесенка</Btn>
          </div>
          {lad === -1 ? <Ladder U={U} zone rows={X.zoneLadder(U, th, live)} cur={th.zone} label={i => '≤ ' + X.zoneLabel(U, i)} onPick={setZone} /> : null}
        </div>
        <div className="flex gap-2"><Btn onClick={addRule} disabled={!hasFree} data-fn="add">+ И правило</Btn></div>
      </div>

      <section className="space-y-3 rounded-md border p-3" data-fn="result">
        <div className="flex flex-wrap items-baseline justify-between gap-2">
          <div className="text-sm"><b>Итог набора:</b> {ruleText(U, th)}</div>
          <div className="text-xs text-muted-foreground" data-fn="seen">найдено на этих данных (26.10–24.11) · наборов проверено: <b>{nSeen}</b>{nSeen > 20 ? ' — лучший из многих: ожидай хуже вперёд' : ''}</div>
        </div>
        <Totals U={U} s={sum} />
        <div className="flex flex-wrap items-center gap-2 text-sm" data-fn="engine">
          <span className="text-muted-foreground">независимо (каждый сетап сам): {ints(sum.trades)} сд., {money(sum.sum, 2)} $</span>
          <Btn onClick={runEngine} disabled={eng.state === 'running'} data-fn="recalc">пересчитать движком</Btn>
          <Btn onClick={pin} data-fn="pin">📌 в сравнение</Btn>
          <Btn onClick={() => { setListOpen(o => !o); setPage(0); setOpen(null); }} data-fn="trades-btn">сделки ({ints(sum.trades)})</Btn>
          {eng.state === 'running' ? <span className="text-muted-foreground">{eng.msg}</span> : null}
          {eng.state === 'busy' || eng.state === 'error' ? <span className="text-red-600" data-fn="eng-msg">{eng.msg}</span> : null}
        </div>
        {engRes ? <EngineLine U={U} res={engRes} ent={ent} sum={sum} /> : null}
        <div className="text-xs text-muted-foreground" data-fn="prior">
          {priorSum ? <>раньше (проверка, 01.02–25.10, {ints(priorSum.trades)} сд.): <b>{money(priorSum.sum, 2)} $</b>, среднее {priorSum.mean == null ? '—' : money(priorSum.mean, 2)} $, Шарп {priorSum.sharpe == null ? '—' : num(priorSum.sharpe, 2)}{priorSum.trades < FEW ? ' (мало сделок)' : ''} · вперёд: дней 0.</> : <>раньше (проверка): {priorSt === 'idle' ? <button type="button" className="underline" data-fn="prior-load" onClick={loadPrior}>загрузить (≈ 15 МБ)</button> : priorSt === 'loading' ? 'загрузка…' : 'нет данных'} · вперёд: дней 0.</>}
        </div>
      </section>

      {listOpen ? (
        <section data-fn="trades">
          <div className="mb-1 flex items-center gap-2 text-sm text-muted-foreground">
            <Btn disabled={pg === 0} onClick={() => { setPage(pg - 1); setOpen(null); }}>‹</Btn>
            <span>{tradeList.length ? `${ints(pg * PAGE + 1)}–${ints(Math.min(tradeList.length, (pg + 1) * PAGE))} из ${ints(tradeList.length)}` : '0'}</span>
            <Btn disabled={pg >= pages - 1} onClick={() => { setPage(pg + 1); setOpen(null); }}>›</Btn>
            <span>по времени входа, GMT+4 · клик — график сетапа с отметкой «вход здесь»</span>
          </div>
          <div className="overflow-x-auto rounded-md border">
            <Table>
              <TableHeader><TableRow className="hover:bg-transparent"><TableHead>Монета, вход</TableHead><TableHead className="text-right">Σ $</TableHead><TableHead>выход</TableHead><TableHead className="text-right">мин</TableHead></TableRow></TableHeader>
              <TableBody>
                {tradeList.slice(pg * PAGE, (pg + 1) * PAGE).map(r => {
                  const i = setupOf(r), id = r;
                  return (
                    <Fragment key={id}>
                      <TableRow className="cursor-pointer" onClick={() => setOpen(open === id ? null : id)} data-row={id}>
                        <TableCell className="whitespace-normal"><b>{U.syms[U.S.s[i]].replace(/USDT$/, '')}</b> <span className="text-muted-foreground">{trDT(U.R.e[r] * 1000)}</span></TableCell>
                        <TableCell className="text-right tabular-nums">{money(U.R.n[r] / 10000, 2)}</TableCell>
                        <TableCell>{U.kinds[U.R.x[r]]}</TableCell>
                        <TableCell className="text-right tabular-nums">{ints(U.R.m[r])}</TableCell>
                      </TableRow>
                      {open === id ? <TableRow className="hover:bg-transparent"><TableCell colSpan={4} className="whitespace-normal bg-muted/30 p-0"><SetupView U={U} setup={i} entryMs={U.R.e[r] * 1000} /></TableCell></TableRow> : null}
                    </Fragment>
                  );
                })}
              </TableBody>
            </Table>
          </div>
        </section>
      ) : null}

      <section data-fn="cut">
        <h3 className="mb-1 text-base font-semibold">Срез: что срезало сетапы</h3>
        <p className="mb-2 text-sm text-muted-foreground">«Не прошли» — сетапы, у которых без этого правила вход есть, а с набором — нет (ни одна минута зоны не сдала правило при сданных остальных). Клик по строке — список сетапов.</p>
        <div className="overflow-x-auto rounded-md border">
          <Table>
            <TableHeader><TableRow className="hover:bg-transparent"><TableHead>Правило</TableHead><TableHead className="text-right">не прошли, сетапов</TableHead><TableHead className="text-right">без правила: сделок</TableHead><TableHead className="text-right">без правила: Σ $</TableHead><TableHead className="text-right">к набору, Σ $</TableHead></TableRow></TableHeader>
            <TableBody>
              {shown.filter(a => th.q[a] > 0 && offs[a]).map(a => {
                const o = offSum[a]!, n = X.cutBy(offs[a]!, ent).length;
                return (
                  <TableRow key={a} className={cn('cursor-pointer', cutAxis === a && 'bg-accent font-semibold')} data-cut={U.axes[a].key} onClick={() => { setCutAxis(cutAxis === a ? null : a); setCutPage(0); }}>
                    <TableCell className="whitespace-normal">{U.axes[a].name}{U.axes[a].steps.length > 1 || U.axes[a].unit ? ` ${X.axSign(U, a)} ${X.stepLabel(U, a, th.q[a])}` : ''}</TableCell>
                    <TableCell className="text-right tabular-nums">{ints(n)}</TableCell>
                    <TableCell className="text-right tabular-nums">{ints(o.trades)}</TableCell>
                    <TableCell className="text-right tabular-nums">{money(o.sum, 2)}</TableCell>
                    <TableCell className="text-right tabular-nums">{money(o.sum - sum.sum, 2)}</TableCell>
                  </TableRow>
                );
              })}
            </TableBody>
          </Table>
        </div>
        {cutAxis != null && offs[cutAxis] ? <CutList U={U} th={th} a={cutAxis} off={offs[cutAxis]!} base={ent} page={cutPage} setPage={setCutPage} /> : null}
      </section>

      <section data-fn="pins">
        <h3 className="mb-1 text-base font-semibold">Сравнение закреплённых наборов</h3>
        {pins.length ? (
          <div className="overflow-x-auto rounded-md border">
            <Table>
              <TableHeader><TableRow className="hover:bg-transparent"><TableHead>Набор</TableHead><TableHead className="text-right">сделок</TableHead><TableHead className="text-right">Σ $</TableHead><TableHead className="text-right">среднее</TableHead><TableHead className="text-right">Шарп</TableHead><TableHead className="text-right">просадка, % маржи</TableHead><TableHead className="text-right">половины</TableHead><TableHead className="text-right">раньше Σ $ (сд.)</TableHead><TableHead className="text-right">движок Σ $ (сд.)</TableHead><TableHead /></TableRow></TableHeader>
              <TableBody>
                {pins.map((p, i) => {
                  const s = sumPins[i], pr = priorPins[i], e = engCache[hashOf(p.th)];
                  return (
                    <TableRow key={p.id} data-pin={i} className={cn(s.trades < FEW && 'text-muted-foreground')}>
                      <TableCell className="whitespace-normal"><button type="button" className="text-left underline-offset-2 hover:underline" onClick={() => apply(p.th)} title="вернуть набор в конструктор"><b>{p.name}</b>: {ruleText(U, p.th)}</button></TableCell>
                      <TableCell className="text-right tabular-nums">{ints(s.trades)}</TableCell>
                      <TableCell className="text-right tabular-nums">{money(s.sum, 2)}</TableCell>
                      <TableCell className="text-right tabular-nums">{s.mean == null ? '—' : money(s.mean, 2)}</TableCell>
                      <TableCell className="text-right tabular-nums">{s.sharpe == null ? '—' : num(s.sharpe, 2)}</TableCell>
                      <TableCell className="text-right tabular-nums">{pctS(mPct(s.dd))}</TableCell>
                      <TableCell className="text-right tabular-nums">{money(s.halves[0], 1)} / {money(s.halves[1], 1)}</TableCell>
                      <TableCell className="text-right tabular-nums">{pr ? `${money(pr.sum, 1)} (${ints(pr.trades)})` : '—'}</TableCell>
                      <TableCell className="text-right tabular-nums">{e ? `${money(e.sum, 2)} (${ints(e.n)})` : '—'}</TableCell>
                      <TableCell><Btn onClick={() => unpin(p.id)} title="убрать из сравнения">×</Btn></TableCell>
                    </TableRow>
                  );
                })}
              </TableBody>
            </Table>
          </div>
        ) : <p className="text-sm text-muted-foreground">Пока пусто: «📌 в сравнение» закрепляет набор строкой сюда (можно сколько угодно).</p>}
      </section>
    </div>
  );
}

// строка «движок»: сделки по штатному портфелю против независимых сетапов набора
function EngineLine({U, res, ent, sum}: {U: Uni; res: Row; ent: Int32Array; sum: Summary}) {
  const diff = useMemo(() => {
    const eng = new Map<string, Row>((res.trades as Row[]).map(t => [`${t.w}|${t.sym}|${t.level}`, t]));
    const mine = new Map<string, number>();
    for (let i = 0; i < ent.length; i++) if (ent[i] >= 0) mine.set(`${U.S.w[i]}|${U.syms[U.S.s[i]]}|${U.S.l[i]}`, i);
    const miss = [...mine.keys()].filter(k => !eng.has(k)), extra = [...eng.keys()].filter(k => !mine.has(k));
    const reasons = new Map<string, number>();
    miss.forEach(k => { const r = (res.reasons || {})[k] || 'не вошла в портфель'; reasons.set(r, (reasons.get(r) || 0) + 1); });
    return {miss, extra, reasons};
  }, [U, res, ent]);
  return (
    <div className="space-y-1 text-sm" data-fn="eng-line">
      <div><b>движок:</b> {ints(res.n)} сд., Σ {money(res.sum, 2)} $ · расхождение с независимым: {diff.miss.length ? `−${ints(diff.miss.length)} сд. (${[...diff.reasons].map(([r, n]) => `${r}: ${n}`).join('; ')})` : '0'}{diff.extra.length ? `, +${ints(diff.extra.length)} (другая минута входа или другой уровень)` : ''}; Σ {money(res.sum - sum.sum, 2)} $ к независимому.</div>
      {diff.miss.length ? (
        <details className="text-xs text-muted-foreground"><summary className="cursor-pointer">сделки, которых нет у движка ({diff.miss.length})</summary>
          <div className="mt-1 space-y-0.5">{diff.miss.slice(0, 60).map(k => { const [w, s, l] = k.split('|'); return <div key={k}>{s.replace(/USDT$/, '')} · уровень {l} · {(res.reasons || {})[k] || 'не вошла в портфель'}</div>; })}</div>
        </details>
      ) : null}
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
      if (i == null) throw new Error('у этого сетапа нет минуток в наборе «Воронка» (родился до периода)');
      return fetch(`data/funnel/${i}.json`).then(r => { if (!r.ok) throw new Error(`HTTP ${r.status}`); return r.json(); });
    }).then(j => live && setRaw(j)).catch(e => live && setErr(String(e.message || e)));
    return () => { live = false; };
  }, [U, setup]);
  const meta: SetupMeta = useMemo(() => ({ms: entryMs, level: 0, natrThr: null, entryLabel: 'вход здесь', killLabel: 'убит', endLabel: 'конец жизни'}), [entryMs]);
  return (
    <div className="space-y-2 p-2" data-fn="ex">
      <div className="flex gap-2 text-sm">
        <Btn className={cn(!wide && 'bg-accent font-semibold')} onClick={() => setWide(false)}>минутки ±3 ч</Btn>
        <Btn className={cn(wide && 'bg-accent font-semibold')} onClick={() => setWide(true)}>шире — сутки, 5 мин</Btn>
        <span className="text-muted-foreground">вход {D4(entryMs).toISOString().slice(5, 16).replace('T', ' ')} GMT+4</span>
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
  const pages = Math.max(1, Math.ceil(idx.length / PAGE)), pg = Math.min(page, pages - 1), ax = U.axes[a];
  return (
    <div className="mt-2 space-y-1" data-fn="cut-list">
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <Btn disabled={pg === 0} onClick={() => { setPage(pg - 1); setOpen(null); }}>‹</Btn><span>{idx.length ? `${ints(pg * PAGE + 1)}–${ints(Math.min(idx.length, (pg + 1) * PAGE))} из ${ints(idx.length)}` : '0'}</span><Btn disabled={pg >= pages - 1} onClick={() => { setPage(pg + 1); setOpen(null); }}>›</Btn>
        <span>сетапы, срезанные правилом «{ax.name}»: значение на минуте входа без правила и порог</span>
      </div>
      <div className="overflow-x-auto rounded-md border">
        <Table>
          <TableHeader><TableRow className="hover:bg-transparent"><TableHead>Монета, вход без правила</TableHead><TableHead>Значение / порог</TableHead><TableHead className="text-right">Σ $ без правила</TableHead></TableRow></TableHeader>
          <TableBody>
            {idx.slice(pg * PAGE, (pg + 1) * PAGE).map(i => {
              const r = off[i];
              return (
                <Fragment key={i}>
                  <TableRow className="cursor-pointer" onClick={() => setOpen(open === i ? null : i)}>
                    <TableCell className="whitespace-normal"><b>{U.syms[U.S.s[i]].replace(/USDT$/, '')}</b> <span className="text-muted-foreground">{trDT(U.R.e[r] * 1000)}</span></TableCell>
                    <TableCell className="whitespace-normal">{X.binLabel(U, a, X.unq(U.R.q[r], a))} (нужно {X.stepLabel(U, a, th.q[a])})</TableCell>
                    <TableCell className="text-right tabular-nums">{money(U.R.n[r] / 10000, 2)}</TableCell>
                  </TableRow>
                  {open === i ? <TableRow className="hover:bg-transparent"><TableCell colSpan={3} className="whitespace-normal bg-muted/30 p-0"><SetupView U={U} setup={i} entryMs={U.R.e[r] * 1000} /></TableCell></TableRow> : null}
                </Fragment>
              );
            })}
          </TableBody>
        </Table>
      </div>
    </div>
  );
}
