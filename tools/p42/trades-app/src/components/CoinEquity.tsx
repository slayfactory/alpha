import {useEffect, useMemo, useState} from 'react';
import {Button} from '@/components/ui/button';
import {Table, TableBody, TableCell, TableHead, TableHeader, TableRow} from '@/components/ui/table';
import {ints, money, num, trDT} from '@/lib/fmt';
import {cn} from '@/lib/utils';

// TK-1125 (В-340, В-337, В-334): по каждой монете слоя — эквити (нарастающий чистый результат монеты в % её капитала, ступень на каждом выходе) и таблица метрик в % капитала, доллары последним столбцом.
// Данные — equity.json рядом с index.json слоя (его пишет `alpha-wick equity`, в приложении ничего не считается); нет средней строки и нет сводки по монетам.
type Coin = {
  sym: string; cap: number; cap_src: string; n: number;
  net_pct?: number | null; gross_profit_pct?: number | null; gross_loss_pct?: number | null; max_dd_pct?: number | null; dd_mtm_pct?: number | null; sharpe?: number | null;
  best_pct?: number | null; worst_pct?: number | null; max_loss_run?: number; win_pct?: number | null; forced_n?: number; forced_usd?: number | null; forced_pct?: number | null; usd?: number | null;
  t?: number[]; y?: number[];
};
type Part = {label: string; base: string; cells: Record<string, {coins: Coin[]}>};
export type EqDoc = {month: string; cell: string; beside: string; ms0: number; ms1: number; shown: string; parts: Part[]};
export type EqRef = {file: string; cell: string; beside: string; part: string; month: string};

const DAY = 86400000;
const nz = (v: number | null | undefined) => v == null ? null : v;
const cls = (v: number | null | undefined) => v == null ? '' : v > 0 ? 'text-green-600 dark:text-green-400' : v < 0 ? 'text-red-600 dark:text-red-400' : '';
const BESIDE_NAME = (c: string) => c === 'stk-rgk0.25-offw' ? 'S' : c;

// ticks of the % axis: 0, the minimum and the maximum of the curve, plus 2–3 even ones (a step of 1, 2 or 5 × 10^k) that stay clear of those by 9 % of the span
function yTicks(lo: number, hi: number): {v: number[]; d: number} {
  const sp = hi - lo || 1, raw = sp / 3, p = Math.pow(10, Math.floor(Math.log10(raw))), f = raw / p, st = (f <= 1 ? 1 : f <= 2 ? 2 : f <= 5 ? 5 : 10) * p;
  const all = [0, lo, hi];
  for (let v = Math.ceil(lo / st) * st; v <= hi + 1e-9; v += st) all.push(Math.round(v / st) * st);
  const keep: number[] = [];
  for (const v of all) if (keep.every(k => Math.abs(k - v) > sp * 0.09)) keep.push(v);
  return {v: keep.sort((x, y) => x - y), d: st >= 5 ? 0 : st >= 0.5 ? 1 : 2};
}

function Curve({c, b, days, dark, shown, beside}: {c: Coin | undefined; b: Coin | undefined; days: number; dark: boolean; shown: string; beside: string}) {
  const W = 340, H = 196, L = 50, R = 8, T = 8, B = 20;
  const st = (x: Coin | undefined): [number, number][] => { if (!x || !x.n || !x.t || !x.y) return []; const p: [number, number][] = [[0, 0]]; let last = 0; x.t.forEach((t, i) => { const d = Math.max(0, (t - ms0Of.v) / DAY), y = x.y![i]; p.push([d, last], [d, y]); last = y; }); p.push([days, last]); return p; };
  const pa = st(c), pb = st(b), all = [...pa, ...pb];
  const lo = Math.min(0, ...all.map(p => p[1])), hi = Math.max(0, ...all.map(p => p[1])), sp = hi - lo || 1;
  const X = (d: number) => L + d / days * (W - L - R), Y = (v: number) => T + (hi - v) / sp * (H - T - B);
  const poly = (p: [number, number][]) => p.map(q => `${X(q[0]).toFixed(1)},${Y(q[1]).toFixed(1)}`).join(' ');
  const gc = dark ? '#334155' : '#e2e8f0', tc = dark ? '#94a3b8' : '#64748b', own = dark ? '#60a5fa' : '#2563eb', bg = dark ? '#0f172a' : '#ffffff';
  const yt = yTicks(lo, hi), xt: number[] = [];
  for (let d = 0; d <= days + 1e-9; d += 5) xt.push(d);
  return (
    <svg viewBox={`0 0 ${W} ${H}`} className="w-full" role="img" aria-label={`эквити ${c?.sym ?? b?.sym}`}>
      {yt.v.map((v, i) => <g key={i}><line x1={L} x2={W - R} y1={Y(v)} y2={Y(v)} stroke={v === 0 ? tc : gc} strokeWidth={v === 0 ? 0.8 : 0.6} /><text x={L - 4} y={Y(v) + 3.5} textAnchor="end" fontSize="11" fill={tc}>{`${num(v, yt.d)} %`}</text></g>)}
      <line x1={L} x2={L} y1={T} y2={H - B} stroke={gc} strokeWidth="0.6" />
      {xt.map(d => <g key={d}><line x1={X(d)} x2={X(d)} y1={H - B} y2={H - B + 3} stroke={tc} strokeWidth="0.6" /><text x={X(d)} y={H - 4} textAnchor="middle" fontSize="11" fill={tc}>{d}</text></g>)}
      <text x={L - 4} y={H - 4} textAnchor="end" fontSize="11" fill={tc}>дни</text>
      {pb.length ? <polyline points={poly(pb)} fill="none" stroke={dark ? '#9ca3af' : '#6b7280'} strokeWidth="1.3" strokeDasharray="4 3" /> : null}
      {pa.length ? <polyline points={poly(pa)} fill="none" stroke={own} strokeWidth="1.8" /> : null}
      {c && c.n && c.t && c.y ? c.t.map((t, i) => { const y = c.y![i], step = y - (i ? c.y![i - 1] : 0), cx = X(Math.max(0, (t - ms0Of.v) / DAY)), cy = Y(y); return (
        <g key={i}><title>{`${trDT(t)} · ${num(step, 2, true)} % капитала монеты · накопленно ${num(y, 2, true)} %`}</title><circle cx={cx} cy={cy} r="6" fill="transparent" /><circle cx={cx} cy={cy} r="2.6" fill={own} stroke={bg} strokeWidth="0.9" /></g>); }) : null}
      {!pa.length && !pb.length ? <text x={W / 2} y={H / 2} textAnchor="middle" fontSize="12" fill={tc}>нет сделок</text> : null}
      <title>{`${shown}: ${c && c.n ? num(c.net_pct ?? null, 2, true) + ' %' : 'нет сделок'} · ${beside}: ${b && b.n ? num(b.net_pct ?? null, 2, true) + ' %' : 'нет сделок'}`}</title>
    </svg>
  );
}

// the start of the month of the document (ms), read by the chart builder: one module-level cell instead of a prop on every curve
const ms0Of = {v: 0};

/** equity.json of a layer (the app loads it once: the summary line needs the capital too) */
export function useEqDoc(tbase: string, v: number | undefined, eq: EqRef | undefined) {
  const [doc, setDoc] = useState<EqDoc | null>(null), [err, setErr] = useState('');
  useEffect(() => {
    setDoc(null); setErr('');
    if (!eq || v == null) return;
    let live = true;
    fetch(`${tbase}/${eq.file}?v=${v}`, {cache: 'no-cache'}).then(r => { if (!r.ok) throw new Error('equity.json: HTTP ' + r.status); return r.json(); }).then(j => { if (live) setDoc(j); }).catch(e => { if (live) setErr(String(e.message || e)); });
    return () => { live = false; };
  }, [tbase, v, eq?.file]);
  return {doc, err};
}
/** the capital of each coin of the shown part and cell (the part the trades of the tab belong to) */
export const capOf = (doc: EqDoc | null, eq: EqRef | undefined): Map<string, number> | null => {
  const cs = doc && eq ? doc.parts.find(x => x.label === doc.shown)?.cells[eq.cell]?.coins : undefined;
  return cs ? new Map(cs.map(c => [c.sym, c.cap] as [string, number])) : null;
};

export function CoinEquity({eq, dark, doc, err, coins}: {eq: EqRef; dark: boolean; doc: EqDoc | null; err: string; coins: string[]}) {
  const [part, setPart] = useState(eq.part);
  useEffect(() => { if (doc) setPart(doc.shown); }, [doc]);
  if (err) return <div className="text-sm text-muted-foreground">{err}</div>;
  const p = doc?.parts.find(x => x.label === part) ?? null;
  if (!doc || !p) return <div className="text-sm text-muted-foreground">…</div>;
  ms0Of.v = doc.ms0;
  const own = (p.cells[eq.cell]?.coins ?? []).filter(c => !coins.length || coins.includes(c.sym)), bymap = new Map((p.cells[eq.beside]?.coins ?? []).map(c => [c.sym, c] as [string, Coin]));
  const days = (doc.ms1 - doc.ms0) / DAY, order = [...own].sort((a, b) => a.sym.localeCompare(b.sym)), own1 = dark ? '#60a5fa' : '#2563eb', oth1 = dark ? '#9ca3af' : '#6b7280';
  return (
    <div id="tr-eq">
      <div className="mb-3 flex flex-wrap items-center gap-x-5 gap-y-2 text-xs text-muted-foreground">
        <div className="flex flex-wrap gap-1.5" id="tr-eq-parts">
          {doc.parts.map(x => <Button key={x.label} size="sm" variant={x.label === part ? 'default' : 'outline'} data-part={x.label} onClick={() => setPart(x.label)}>{x.label}</Button>)}
        </div>
        <span id="tr-eq-legend" className="inline-flex items-center gap-1.5" title={`S = ${eq.beside}`}>
          <svg width="26" height="8" aria-hidden="true"><line x1="0" x2="26" y1="4" y2="4" stroke={own1} strokeWidth="2" /></svg>{eq.cell}
          {eq.beside ? <><svg width="26" height="8" aria-hidden="true" className="ml-2"><line x1="0" x2="26" y1="4" y2="4" stroke={oth1} strokeWidth="1.5" strokeDasharray="4 3" /></svg>{BESIDE_NAME(eq.beside)}</> : null}
        </span>
      </div>
      <div id="tr-eq-grid" className="grid grid-cols-1 gap-x-4 gap-y-4 md:grid-cols-2 lg:grid-cols-3">
        {order.map(c => <div key={c.sym} data-sym={c.sym} className="rounded border border-border p-2">
          <div className="flex items-baseline justify-between gap-2 px-1 text-sm"><span><b>{c.sym.replace('USDT', '')}</b> <span className="text-xs text-muted-foreground">{`${ints(c.n)} ${c.n % 10 === 1 && c.n % 100 !== 11 ? 'сделка' : c.n % 10 >= 2 && c.n % 10 <= 4 && (c.n % 100 < 10 || c.n % 100 >= 20) ? 'сделки' : 'сделок'}`}</span></span><span className="text-xs text-muted-foreground" title="Капитал монеты: наибольшее число позиций, открытых одновременно, × 500 $">{`капитал ${ints(Math.round(c.cap))} $`}</span></div>
          <Curve c={c} b={bymap.get(c.sym)} days={days} dark={dark} shown={eq.cell} beside={eq.beside} />
          <div className="flex justify-between px-1 text-xs"><span className={cls(c.net_pct)}>{c.n ? `${num(c.net_pct ?? null, 2, true)} %` : '—'}</span><span className="text-muted-foreground">{bymap.get(c.sym)?.n ? `${BESIDE_NAME(eq.beside)} ${num(bymap.get(c.sym)?.net_pct ?? null, 2, true)} %` : ''}</span></div>
        </div>)}
      </div>
    </div>
  );
}

type Row = Record<string, any>;
/** the per-coin table: the shown (filtered) episodes grouped by coin; Sharpe / drawdowns are the Rust metrics of the whole layer (the filter does not recompute them) */
export function CoinsTable({rows, doc, eq, caps}: {rows: Row[]; doc: EqDoc | null; eq: EqRef | undefined; caps: Map<string, number> | null}) {
  const [sk, setSk] = useState('sym'), [sd, setSd] = useState<'a' | 'd'>('a');
  const rust = useMemo(() => new Map<string, Coin>((doc?.parts.find(x => x.label === doc.shown)?.cells[eq?.cell ?? '']?.coins ?? []).map(c => [c.sym, c] as [string, Coin])), [doc, eq]);
  const data = useMemo(() => {
    const g = new Map<string, Row[]>();
    for (const x of rows) { const a = g.get(x.sym); if (a) a.push(x); else g.set(x.sym, [x]); }
    return [...g].map(([sym, xs]) => {
      xs.sort((a, b) => a.exit_ms - b.exit_ms);
      let run = 0, best = 0, net = 0, gp = 0, gl = 0, wins = 0, forced = 0, nf = 0;
      const pc: number[] = [];
      for (const x of xs) { net += x.pnl; nf += x.nf; forced += x.nforced || 0; if (x.pnl > 0) { gp += x.pnl; wins++; run = 0; } else if (x.pnl < 0) { gl += x.pnl; run++; best = Math.max(best, run); } else run = 0; if (x.maxsz) pc.push(x.pnl / x.maxsz * 100); }
      const cap = caps?.get(sym) || 0, r = rust.get(sym), pct = (v: number) => cap ? v / cap * 100 : null;
      return {sym, n: xs.length, nf, win: wins / xs.length * 100, net: pct(net), best: pc.length ? Math.max(...pc) : null, worst: pc.length ? Math.min(...pc) : null, run: best, gp: pct(gp), gl: pct(gl), forced, sharpe: r?.sharpe ?? null, dd: r?.max_dd_pct ?? null, ddm: r?.dd_mtm_pct ?? null, cap, usd: net};
    });
  }, [rows, caps, rust]);
  const cols: [string, string, string, (r: any) => string, ((r: any) => string)?][] = [
    ['sym', 'Монета', '', r => r.sym.replace(/USDT$/, '')], ['n', 'Сделок', 'Позиций (эпизодов)', r => ints(r.n)], ['nf', 'Заявок', '', r => ints(r.nf)], ['win', 'Побед, %', '', r => num(r.win, 0)],
    ['net', 'Нетто, % капитала', 'Σ $ / капитал монеты', r => num(r.net, 2, true), r => cls(r.net)], ['best', 'Лучшая, %', '% размера позиции', r => num(r.best, 2, true)], ['worst', 'Худшая, %', '% размера позиции', r => num(r.worst, 2, true)],
    ['run', 'Убытков подряд', '', r => String(r.run)], ['gp', 'Валовая +, %', '', r => num(r.gp, 2, true)], ['gl', 'Валовая −, %', '', r => num(r.gl, 2, true)], ['forced', 'Принуд.', 'Принудительные закрытия (конец ленты + 660 с)', r => ints(r.forced)],
    ['sharpe', 'Sharpe', 'По всем сделкам слоя (фильтр не пересчитывает)', r => num(r.sharpe, 2)], ['dd', 'Просадка, %', 'По всем сделкам слоя', r => num(r.dd, 2, false)], ['ddm', 'Просадка MTM, %', 'По всем сделкам слоя', r => num(r.ddm, 2, false)],
    ['cap', 'Капитал, $', 'Наибольшее число позиций одновременно × 500 $', r => ints(Math.round(r.cap))], ['usd', '$', '', r => money(r.usd, 2), r => cls(r.usd)]];
  const sorted = [...data].sort((a: any, b: any) => { const x = a[sk], y = b[sk]; const r = x == null && y == null ? 0 : x == null ? 1 : y == null ? -1 : typeof x === 'string' ? x.localeCompare(y) : x - y; return (sd === 'a' ? r : -r) || a.sym.localeCompare(b.sym); });
  return (
    <div className="overflow-x-auto">
      <Table data-coins="1">
        <TableHeader><TableRow className="hover:bg-transparent">
          {cols.map(([k, t, tip]) => <TableHead key={k} data-sort={k} title={tip || undefined} className={cn('cursor-pointer select-none whitespace-normal', k !== 'sym' && 'text-right')}
            onClick={() => { if (sk === k) setSd(sd === 'a' ? 'd' : 'a'); else { setSk(k); setSd(k === 'sym' ? 'a' : 'd'); } }}>{t + (sk === k ? (sd === 'a' ? ' ↑' : ' ↓') : '')}</TableHead>)}
        </TableRow></TableHeader>
        <TableBody>
          {sorted.map((r: any) => <TableRow key={r.sym} data-sym={r.sym}>{cols.map(([k, , , f, c]) => <TableCell key={k} data-f={k} className={cn(k !== 'sym' && 'text-right tabular-nums', c?.(r))}>{f(r)}</TableCell>)}</TableRow>)}
        </TableBody>
      </Table>
    </div>
  );
}
