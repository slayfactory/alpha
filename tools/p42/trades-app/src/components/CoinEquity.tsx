import {useEffect, useMemo, useState} from 'react';
import {Button} from '@/components/ui/button';
import {Card, CardContent, CardHeader, CardTitle} from '@/components/ui/card';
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

type Col = {k: string; t: string; tip: string; get: (c: Coin) => number | string | null; fmt: (c: Coin) => string; col?: (c: Coin) => string};
const pc = (get: (c: Coin) => number | null | undefined, d = 2, sign = true) => (c: Coin) => c.n ? num(nz(get(c)), d, sign) : '—';

function cols(beside: string, byBeside: Map<string, Coin>): Col[] {
  const b = (c: Coin) => byBeside.get(c.sym);
  return [
    {k: 'sym', t: 'Монета', tip: 'Символ', get: c => c.sym, fmt: c => c.sym},
    {k: 'cap', t: 'Капитал, $', tip: 'Капитал монеты: наибольшее число позиций, открытых одновременно (ctrl-live, по частям), × 500 $; «own» — посчитан по первой ячейке этой части', get: c => c.cap, fmt: c => ints(Math.round(c.cap)) + (c.cap_src === 'own' ? '*' : '')},
    {k: 'n', t: 'Сделок', tip: 'Число сделок слоя у монеты', get: c => c.n, fmt: c => ints(c.n)},
    {k: 'net', t: 'Нетто, %', tip: 'Чистый результат в % капитала монеты (после комиссий)', get: c => c.net_pct ?? null, fmt: pc(c => c.net_pct), col: c => cls(c.net_pct)},
    {k: 'sh', t: 'Sharpe', tip: 'Среднее / стандартное отклонение дневной доходности монеты (% капитала за день UTC, нулевые дни включены) × √365', get: c => c.sharpe ?? null, fmt: pc(c => c.sharpe, 2)},
    {k: 'dd', t: 'Просадка, %', tip: 'Наибольшее падение нарастающего результата выходов от его вершины, % капитала', get: c => c.max_dd_pct ?? null, fmt: pc(c => c.max_dd_pct, 2, false)},
    {k: 'ddm', t: 'Просадка MTM, %', tip: 'Хранимая просадка ходка по 1-секундным отметкам с открытыми позициями (m.f64), % капитала', get: c => c.dd_mtm_pct ?? null, fmt: pc(c => c.dd_mtm_pct, 2, false)},
    {k: 'best', t: 'Лучшая, %', tip: 'Лучшая сделка, % её позиции', get: c => c.best_pct ?? null, fmt: pc(c => c.best_pct), col: c => cls(c.best_pct)},
    {k: 'worst', t: 'Худшая, %', tip: 'Худшая сделка, % её позиции', get: c => c.worst_pct ?? null, fmt: pc(c => c.worst_pct), col: c => cls(c.worst_pct)},
    {k: 'win', t: 'Побед, %', tip: 'Доля сделок с результатом > 0', get: c => c.win_pct ?? null, fmt: pc(c => c.win_pct, 0, false)},
    {k: 'run', t: 'Убытков подряд', tip: 'Самая длинная серия убыточных сделок по порядку выходов', get: c => c.max_loss_run ?? null, fmt: c => c.n ? String(c.max_loss_run ?? 0) : '—'},
    {k: 'gp', t: 'Валовая +, %', tip: 'Сумма прибыльных сделок, % капитала', get: c => c.gross_profit_pct ?? null, fmt: pc(c => c.gross_profit_pct)},
    {k: 'gl', t: 'Валовая −, %', tip: 'Сумма убыточных сделок, % капитала', get: c => c.gross_loss_pct ?? null, fmt: pc(c => c.gross_loss_pct)},
    {k: 'fn', t: 'Принуд. закрытий', tip: 'Сделки, закрытые тейкером в конце ленты окна (конец окна + 660 с): скрытый тайм-аут (В-333)', get: c => c.forced_n ?? null, fmt: c => c.n ? ints(c.forced_n ?? 0) : '—'},
    {k: 'fp', t: 'Принуд., % капитала', tip: 'Результат принудительных закрытий, % капитала монеты', get: c => c.forced_pct ?? null, fmt: pc(c => c.forced_pct), col: c => cls(c.forced_pct)},
    {k: 'bn', t: `${BESIDE_NAME(beside)}: нетто, %`, tip: `Та же монета в ячейке ${beside}: чистый результат, % того же капитала`, get: c => b(c)?.net_pct ?? null, fmt: c => { const x = b(c); return x && x.n ? num(nz(x.net_pct), 2, true) : '—'; }, col: c => cls(b(c)?.net_pct)},
    {k: 'bd', t: `${BESIDE_NAME(beside)}: просадка, %`, tip: `Та же монета в ячейке ${beside}: просадка результата выходов, % капитала`, get: c => b(c)?.max_dd_pct ?? null, fmt: c => { const x = b(c); return x && x.n ? num(nz(x.max_dd_pct), 2, false) : '—'; }},
    {k: 'bf', t: `${BESIDE_NAME(beside)}: принуд., %`, tip: `Та же монета в ячейке ${beside}: результат принудительных закрытий, % капитала`, get: c => b(c)?.forced_pct ?? null, fmt: c => { const x = b(c); return x && x.n ? num(nz(x.forced_pct), 2, true) : '—'; }},
    {k: 'usd', t: '$', tip: 'Чистый результат монеты в долларах (последним столбцом: В-337)', get: c => c.usd ?? null, fmt: c => c.n ? money(c.usd ?? 0, 2) : '—', col: c => cls(c.usd)},
  ];
}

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
  const [part, setPart] = useState(eq.part), [sk, setSk] = useState('sym'), [sd, setSd] = useState<'a' | 'd'>('a');
  useEffect(() => { if (doc) setPart(doc.shown); }, [doc]);
  const p = doc?.parts.find(x => x.label === part) ?? null;
  const own = (p?.cells[eq.cell]?.coins ?? []).filter(c => !coins.length || coins.includes(c.sym)), oth = p?.cells[eq.beside]?.coins ?? [];
  const byBeside = useMemo(() => new Map(oth.map(c => [c.sym, c] as [string, Coin])), [p]);
  const cs = useMemo(() => cols(eq.beside, byBeside), [byBeside, eq.beside]);
  const rows = useMemo(() => {
    const col = cs.find(c => c.k === sk) ?? cs[0], s = [...own];
    s.sort((a, b) => { const x = col.get(a), y = col.get(b); if (x == null && y == null) return a.sym.localeCompare(b.sym); if (x == null) return 1; if (y == null) return -1; const r = typeof x === 'string' ? x.localeCompare(String(y)) : (x as number) - (y as number); return (sd === 'a' ? r : -r) || a.sym.localeCompare(b.sym); });
    return s;
  }, [own, cs, sk, sd]);
  if (err) return <Card className="mt-5"><CardContent className="text-sm text-muted-foreground">эквити по монетам не загрузилось: {err}</CardContent></Card>;
  if (!doc || !p) return <Card className="mt-5"><CardContent className="text-sm text-muted-foreground">эквити по монетам: загрузка…</CardContent></Card>;
  ms0Of.v = doc.ms0;
  const days = (doc.ms1 - doc.ms0) / DAY, bymap = byBeside, order = [...own].sort((a, b) => a.sym.localeCompare(b.sym)), forced = own.reduce((z, c) => z + (c.forced_n ?? 0), 0);
  return (
    <Card className="mt-5" id="tr-eq">
      <CardHeader>
        <CardTitle>По каждой монете · эквити и таблица в % капитала монеты</CardTitle>
        <span className="text-xs text-muted-foreground">{`${own.length} монет${coins.length ? ' (выбраны фильтром)' : ''} · часть ${part} · слой ${eq.cell} (синяя), рядом ${eq.beside} (серая, штрих) · принудительных закрытий слоя ${forced}`}</span>
      </CardHeader>
      <CardContent>
        <div className="mb-3 flex flex-wrap gap-1.5" id="tr-eq-parts">
          {doc.parts.map(x => <Button key={x.label} size="sm" variant={x.label === part ? 'default' : 'outline'} data-part={x.label} onClick={() => setPart(x.label)}>{x.label}</Button>)}
        </div>
        <div className="mb-1 text-xs text-muted-foreground">Эквити: нарастающий чистый результат монеты, % её капитала (макс. одновременных позиций × 500 $), ось X — дни месяца; ступень на каждом выходе; у каждой монеты своя шкала Y. Монеты по алфавиту, без рейтинга и без средних.</div>
        <div id="tr-eq-legend" className="mb-2 flex flex-wrap items-center gap-x-1 text-xs text-muted-foreground" title={`S = ${eq.beside}: ячейка-хозяин (та же монета, те же окна)`}>
          <svg width="30" height="8" aria-hidden="true"><line x1="0" x2="30" y1="4" y2="4" stroke={dark ? '#60a5fa' : '#2563eb'} strokeWidth="2" /></svg>
          <span>сплошная — {eq.cell},</span>
          <svg width="30" height="8" aria-hidden="true" className="ml-2"><line x1="0" x2="30" y1="4" y2="4" stroke={dark ? '#9ca3af' : '#6b7280'} strokeWidth="1.5" strokeDasharray="4 3" /></svg>
          <span>пунктир — {BESIDE_NAME(eq.beside)} (та же монета), </span>
          <svg width="10" height="10" aria-hidden="true" className="ml-2"><circle cx="5" cy="5" r="2.6" fill={dark ? '#60a5fa' : '#2563eb'} /></svg>
          <span>точка — выход сделки</span>
        </div>
        <div id="tr-eq-grid" className="grid grid-cols-1 gap-x-4 gap-y-4 md:grid-cols-2 lg:grid-cols-3">
          {order.map(c => <div key={c.sym} data-sym={c.sym} className="rounded border border-border p-2">
            <div className="flex items-baseline justify-between gap-2 px-1 text-sm"><span><b>{c.sym.replace('USDT', '')}</b> <span className="text-xs text-muted-foreground">{`${ints(c.n)} ${c.n % 10 === 1 && c.n % 100 !== 11 ? 'сделка' : c.n % 10 >= 2 && c.n % 10 <= 4 && (c.n % 100 < 10 || c.n % 100 >= 20) ? 'сделки' : 'сделок'}`}</span></span><span className="text-xs text-muted-foreground" title="Капитал монеты: наибольшее число позиций, открытых одновременно, × 500 $">{`капитал ${ints(Math.round(c.cap))} $`}</span></div>
            <Curve c={c} b={bymap.get(c.sym)} days={days} dark={dark} shown={eq.cell} beside={eq.beside} />
            <div className="flex justify-between px-1 text-xs"><span className={cls(c.net_pct)}>{c.n ? `${num(c.net_pct ?? null, 2, true)} %` : '—'}</span><span className="text-muted-foreground">{bymap.get(c.sym)?.n ? `${BESIDE_NAME(eq.beside)} ${num(bymap.get(c.sym)?.net_pct ?? null, 2, true)} %` : ''}</span></div>
          </div>)}
        </div>
        <div className="mt-4 overflow-x-auto">
          <Table data-eq="1">
            <TableHeader>
              <TableRow className="hover:bg-transparent">
                {cs.map(c => <TableHead key={c.k} title={c.tip} className={cn('cursor-pointer whitespace-normal', c.k !== 'sym' && 'text-right')} onClick={() => { if (sk === c.k) setSd(sd === 'a' ? 'd' : 'a'); else { setSk(c.k); setSd(c.k === 'sym' ? 'a' : 'd'); } }}>{c.t}{sk === c.k ? (sd === 'a' ? ' ↑' : ' ↓') : ''}</TableHead>)}
              </TableRow>
            </TableHeader>
            <TableBody>
              {rows.map(c => <TableRow key={c.sym} data-sym={c.sym}>
                {cs.map(k => <TableCell key={k.k} data-f={k.k} className={cn(k.k !== 'sym' && 'text-right tabular-nums', k.col?.(c))}>{k.fmt(c)}</TableCell>)}
              </TableRow>)}
            </TableBody>
          </Table>
        </div>
        <div className="mt-2 text-xs text-muted-foreground">Капитал со звёздочкой — свой: у монеты нет сохранённого капитала, взят по числу одновременных позиций первой ячейки части. Просадка — по выходам; «Просадка MTM» — хранимая, по 1-секундным отметкам. Принудительное закрытие — тейкер на конце ленты окна (+ 660 с), скрытый тайм-аут (В-333). Таблица не содержит средней строки.</div>
      </CardContent>
    </Card>
  );
}
