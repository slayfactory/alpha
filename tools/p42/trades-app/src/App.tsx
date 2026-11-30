import {memo, useEffect, useMemo, useRef, useState} from 'react';
import {Button} from '@/components/ui/button';
import {Card, CardContent, CardHeader, CardTitle} from '@/components/ui/card';
import {Table, TableBody, TableCell, TableHead, TableHeader, TableRow} from '@/components/ui/table';
import {Tabs, TabsList, TabsTrigger} from '@/components/ui/tabs';
import {Tooltip, TooltipContent, TooltipProvider, TooltipTrigger} from '@/components/ui/tooltip';
import {BE_TIP, TradeChart, lineColors} from '@/components/TradeChart';
import {ovColors} from '@/components/overlay';
import {Fills} from '@/components/Fills';
import {Metrics} from '@/components/Metrics';
import {Review} from '@/components/Review';
import {STAKE, tradeMetrics} from '@/lib/metrics';
import {POS, usd} from '@/lib/position';
import {GRPS, GRP_RU, GRP_TIP, type Grp} from '@/lib/orders';
import {TFS, decode, type Minutes} from '@/lib/bars';
import {bookUrl, decodeBook, isTick, type Book} from '@/lib/book';
import {ints, money, num, trDT, trPx} from '@/lib/fmt';
import {cn} from '@/lib/utils';
import {liveOf, same, select, type Sw} from '@/lib/switches';
import {shared, update, useDark, useStore} from '@/store';

// ── вкладка «Сделки» (TK-741 / TK-742): сделки базы шорта без выхода по времени по кластерам сетапа; данные — data/trades/ (tk741_pagedata.py)
const TR_F: [string, string, (v: number) => string][] = [
  ['r15', 'За 15 мин, %', v => num(v, 1, true)], ['r60', 'За час, %', v => num(v, 1, true)], ['r240', 'За 4 ч, %', v => num(v, 1, true)], ['rv60', 'Размах за час, %', v => num(v, 1)],
  ['near', 'У уровня, % минут', v => num(v * 100, 0)], ['touch', 'Касаний за 4 ч', v => String(v)], ['age', 'Возраст уровня, ч', v => num(v, 0)], ['turn', 'Оборот к обычному, ×', v => num(v, 1)],
  ['stab', 'Проколов за час', v => String(v)], ['hi24', 'До максимума суток, %', v => num(v, 1)], ['lo24', 'До минимума суток, %', v => num(v, 1)], ['btc60', 'BTC за час, %', v => num(v, 2, true)]];
// TK-767: один набор — прогон review_loop.sh (два месяца, слово владельца 29.11); подпись — даты первой и последней сделки
const TR_PER: [string, string, string[]][] = [['d30', '', ['D30']]];
const ddmm = (ms: number) => new Date(ms + 4 * 3600000).toISOString().slice(5, 10).split('-').reverse().join('.');

const WIN_TIP = 'Прибыльных сделок из всех (P&L после комиссий > 0). Сделка с P&L = 0 (безубыток) и убыточные — не прибыльные.';
const SUB = 'шорт, база без выхода по времени · после комиссий · ' + POS.label + ' · время GMT+4 · кластеры найдены на этих данных';
type Row = Record<string, any>;
// В-238: строка сделки из описи (index.json / sw.json, $ движка на номинал 500 $) — P&L сразу в $ на позицию 1 500 $ (× POS.scale); дальше страница считает только в них
const rowOf = (cols: string[], a: any[]): Row => { const R: Row = {}; cols.forEach((c, k) => { R[c] = a[k]; }); R.pnl = usd(R.pnl); return R; };
const cellLab = 'mob:before:mb-px mob:before:block mob:before:text-[11.5px] mob:before:font-normal mob:before:text-muted-foreground mob:before:content-[attr(data-lab)]';
const mobRow = 'mob:grid mob:grid-cols-2 mob:gap-x-3 mob:gap-y-1 mob:py-2.5';
const mobCell = 'mob:whitespace-normal mob:p-0 mob:text-left';

function agg(rs: Row[]) {
  const v = rs.map(x => x.pnl), w = v.filter(x => x > 0), l = v.filter(x => x < 0), st = rs.filter(x => x.kind === 'stop').map(x => x.pnl), s = (a: number[]) => a.reduce((x, y) => x + y, 0);
  return {n: v.length, wins: w.length, sum: s(v), mean: v.length ? s(v) / v.length : null, rr: w.length && l.length ? (s(w) / w.length) / Math.abs(s(l) / l.length) : null, stops: st.length, lps: st.length ? s(st) / st.length : null};
}

function Summary({idx, rows, cl}: {idx: any; rows: Row[]; cl: number}) {
  const all = agg(rows);
  const line = (cid: number, name: string, sub: string, a: ReturnType<typeof agg>) => (
    <TableRow key={cid} data-cl={cid} className={cn('cursor-pointer', cl === cid && 'sel bg-hi', mobRow)} onClick={() => update({cl: cl === cid ? 0 : cid, open: null})}>
      <TableCell data-f="name" className={cn('whitespace-normal mob:col-span-full', mobCell)}><b>{name}</b>{sub ? <div className="text-xs text-muted-foreground">{sub}</div> : null}</TableCell>
      <TableCell data-f="n" data-lab="Сделок" className={cn('text-right', cellLab, mobCell)}>{ints(a.n)}</TableCell>
      <TableCell data-f="share" data-lab="Доля, %" className={cn('text-right', cellLab, mobCell)}>{rows.length ? num(a.n / rows.length * 100, 0) : '—'}</TableCell>
      <TableCell data-f="sum" data-lab="Сумма, $" className={cn('text-right', cellLab, mobCell)}>{money(a.sum, 2)}</TableCell>
      <TableCell data-f="mean" data-lab="На сделку, $" className={cn('text-right', cellLab, mobCell)}>{a.mean == null ? '—' : money(a.mean, 2)}</TableCell>
      <TableCell data-f="win" data-lab="Винрейт" className={cn('text-right', cellLab, mobCell)}>{a.n ? `${a.wins} из ${a.n}` : '—'}</TableCell>
      <TableCell data-f="rr" data-lab="R:R" className={cn('text-right', cellLab, mobCell)}>{a.rr == null ? '—' : num(a.rr, 2)}</TableCell>
      <TableCell data-f="stops" data-lab="Стопов" className={cn('text-right', cellLab, mobCell)}>{String(a.stops)}</TableCell>
      <TableCell data-f="lps" data-lab="$ на стоп" className={cn('text-right', cellLab, mobCell)}>{a.lps == null ? '—' : money(a.lps, 2)}</TableCell>
    </TableRow>
  );
  return (
    <Table data-trs="1">
      <TableHeader className="mob:hidden">
        <TableRow className="hover:bg-transparent">
          <TableHead>Кластер</TableHead>
          {['Сделок', 'Доля, %', 'Сумма, $', 'На сделку, $', 'Винрейт', 'R:R', 'Стопов', '$ на стоп'].map(t => <TableHead key={t} title={t === 'Винрейт' ? WIN_TIP : undefined} className="whitespace-normal text-right">{t}</TableHead>)}
        </TableRow>
      </TableHeader>
      <TableBody>
        {line(0, 'Все кластеры', '', all)}
        {idx.clusters.map((c: any) => {
          const m = c.med;
          return line(c.id, `К${c.id} · ${c.name}`, `медианы: за час ${num(m.r60, 1, true)} %, оборот ×${num(m.turn, 1)}, уровню ${num(m.age, 0)} ч, до минимума суток ${num(m.lo24, 1)} %`, agg(rows.filter(x => x.cluster === c.id)));
        })}
      </TableBody>
    </Table>
  );
}

function sortVal(idx: any, x: Row, k: string) {
  return k === 'time' ? x.entry_ms : k === 'sym' ? x.sym : k === 'pnl' ? x.pnl : k === 'cl' ? x.cluster : k === 'kind' ? x.kind : k === 'ep' ? x.entry_px : k === 'xp' ? x.exit_px : TR_F.some(f => f[0] === k) ? x.f[idx.feats.indexOf(k)] : x.entry_ms;
}

const sortRows = (idx: any, rows: Row[], sk: string, sd: string) => { const dir = sd === 'a' ? 1 : -1; return rows.slice().sort((a, b) => { const x = sortVal(idx, a, sk), y = sortVal(idx, b, sk); return (x < y ? -1 : x > y ? 1 : 0) * dir || a.entry_ms - b.entry_ms; }); };

// TK-758: строка таблицы перерисовывается, только если сменилась её сделка или выделение (смена открытой сделки не перерисовывает все строки);
// наведение / нажатие заранее качает минутки сделки (к клику файл уже идёт или в памяти)
const NEW_I = 100000;      // TK-775: сделки, которых нет в наборе движка (графика нет)
const openTrade = (i: number) => { if (i < NEW_I) update({open: i}); };
let hoverT: ReturnType<typeof setTimeout> | undefined;      // наведение качает файл, только если курсор задержался на строке 120 мс: проход мышью по списку не ставит в очередь десятки файлов впереди нужного
const hoverOn = (i: number, v: number) => { clearTimeout(hoverT); hoverT = setTimeout(() => prefetch(i, v), 120); }, hoverOff = () => clearTimeout(hoverT);
const TrRow = memo(function TrRow({idx, x, sel}: {idx: any; x: Row; sel: boolean}) {
  const ix = (k: string) => idx.feats.indexOf(k);
  return (
    <TableRow data-i={x.i} data-cl={x.cluster} className={cn(x.i < NEW_I ? 'cursor-pointer' : 'opacity-80', sel && 'sel bg-hi', mobRow)} onClick={() => openTrade(x.i)} onPointerEnter={() => x.i < NEW_I && hoverOn(x.i, idx.v)} onPointerLeave={hoverOff} onPointerDown={() => x.i < NEW_I && prefetch(x.i, idx.v)}>
      <TableCell data-f="time" data-lab="Время (GMT+4)" className={cn(cellLab, mobCell)}>{trDT(x.entry_ms)}</TableCell>
      <TableCell data-f="sym" data-lab="Монета" className={cn(cellLab, mobCell)}>{x.sym.replace(/USDT$/, '')}</TableCell>
      <TableCell data-f="ep" data-lab="Вход" className={cn('text-right', cellLab, mobCell)}>{trPx(x.entry_px)}</TableCell>
      <TableCell data-f="xp" data-lab="Выход" className={cn('text-right', cellLab, mobCell)}>{trPx(x.exit_px)}</TableCell>
      <TableCell data-f="kind" data-lab="Как вышли" className={cn(cellLab, mobCell)}>{idx.kinds[x.kind] || x.kind}</TableCell>
      <TableCell data-f="pnl" data-lab="$" className={cn('text-right', cellLab, mobCell)}>{money(x.pnl, 2)}</TableCell>
      <TableCell data-f="cl" data-lab="Кластер" className={cn('text-right', cellLab, mobCell)}>{x.cluster ? 'К' + x.cluster : '—'}</TableCell>
      {TR_F.map(([k, t, f]) => <TableCell key={k} data-f={k} data-lab={t} className="text-right mob:hidden">{x.f[ix(k)] == null ? '—' : f(x.f[ix(k)])}</TableCell>)}
    </TableRow>
  );
});

// порядок строк таблицы приходит готовым (sorted): им же пользуется переход «предыдущая / следующая сделка» на полном экране
function TradesTable({idx, sorted, open, sk, sd, onSort}: {idx: any; sorted: Row[]; open: number | null; sk: string; sd: string; onSort: (k: string) => void}) {
  const cols: [string, string][] = [['time', 'Время (GMT+4)'], ['sym', 'Монета'], ['ep', 'Вход'], ['xp', 'Выход (ср.)'], ['kind', 'Как вышли'], ['pnl', '$'], ['cl', 'Кластер'], ...TR_F.map(f => [f[0], f[1]] as [string, string])];
  const left = (k: string) => k === 'time' || k === 'sym' || k === 'kind';
  return (
    <Table data-trt="1">
      <TableHeader>
        <TableRow className="hover:bg-transparent mob:flex mob:flex-wrap mob:gap-x-3.5 mob:gap-y-1 mob:pb-2">
          {cols.map(([k, t]) => (
            <TableHead key={k} data-sort={k} onClick={() => onSort(k)} className={cn('cursor-pointer select-none whitespace-normal', left(k) ? '' : 'text-right', 'mob:h-auto mob:p-0')}>{t + (sk === k ? (sd === 'a' ? ' ↑' : ' ↓') : '')}</TableHead>
          ))}
        </TableRow>
      </TableHeader>
      <TableBody>
        {sorted.map(x => <TrRow key={x.i} idx={idx} x={x} sel={open === x.i} />)}
      </TableBody>
    </Table>
  );
}

// минутки сделки: один файл на сделку, подгрузка по клику; запомненные не качаются повторно
// TK-758: в памяти — обещание (наведение, клик и соседи не качают один файл дважды) и готовые минутки (открытие из памяти — без кадра «загрузка минуток…»)
// TK-776 M2: каталог сделок — data/trades («Сделки») или data/runs/<метка>/trades (прогон «Конструктора», #trades/<метка>); ключ памяти — каталог + №
export const tradesBase = (run?: string) => (run ? `data/runs/${run}/trades` : 'data/trades');
const minutesCache = new Map<string, Promise<Minutes>>(), minutesDone = new Map<string, Minutes>();
const mk = (i: number) => tradesBase(shared.state.run) + '/' + i;
let TF = '1m';                                           // выбранный таймфрейм переживает смену сделки
function loadMinutes(i: number, v: number): Promise<Minutes> {
  const k = mk(i), hit = minutesCache.get(k);
  if (hit) return hit;
  const p = fetch(`${k}.json?v=${v}`).then(async r => {
    if (!r.ok) throw new Error(`${i}.json: HTTP ${r.status}`);
    const m = decode(await r.json());
    minutesDone.set(k, m);
    return m;
  });
  minutesCache.set(k, p);
  p.catch(() => { minutesCache.delete(k); });      // сбой — следующая попытка качает заново
  return p;
}
const prefetch = (i: number, v: number) => { loadMinutes(i, v).catch(() => {}); };

// TK-753: тики и bid/ask окна сделки (Binance): один файл на сделку, подгрузка при выборе 1с / 10с / тики; 404 — файла нет ('none')
const bookCache = new Map<string, Book | 'none'>();
async function loadBook(sym: string, entryMs: number, v: number): Promise<Book | 'none'> {
  const key = `${sym}-${entryMs}`, hit = bookCache.get(key);
  if (hit) return hit;
  const r = await fetch(bookUrl(sym, entryMs, v));
  if (r.status === 404) { bookCache.set(key, 'none'); return 'none'; }
  if (!r.ok) throw new Error(`${key}.json: HTTP ${r.status}`);
  const b = decodeBook(await r.json());
  bookCache.set(key, b);
  return b;
}

// заявки и уровни сетапа (TK-745): видимость групп переживает смену сделки; данные — в файле сделки (`ord`, `lv`)
const SHOW: Record<string, boolean> = {e1: true, e2: true, take: true, stop: true, rt: true, other: true, lv: true};
const SHORT: Record<string, string> = {e1: 'e1', e2: 'e2', take: 'тейки', stop: 'стоп', rt: 'rt', other: 'прочие'};      // подписи кнопок заявок в шапке графика (полные — в подсказке)

function OrdLegend({m, dark, show, onToggle}: {m: Minutes | null; dark: boolean; show: Record<string, boolean>; onToggle: (k: string) => void}) {
  if (!m) return null;
  const c = ovColors(dark), n = (g: Grp) => m.ords.filter(o => o.grp === g).length;
  const btn = (k: string, label: string, color: string, count: number, tip: string, dash?: boolean) => (
    <Tooltip key={k}>
      <TooltipTrigger asChild>
        <button data-og={k} data-n={count} aria-pressed={!!show[k]} onClick={() => onToggle(k)} style={{borderLeft: `3px ${dash ? 'dashed' : 'solid'} ${color}`}}
          className={cn('inline-flex h-7 items-center gap-1 rounded-md border py-0 pl-1.5 pr-1 text-xs transition-colors', show[k] ? 'bg-hi text-foreground' : 'text-muted-foreground opacity-60')}>
          {label} <b>{count}</b>
        </button>
      </TooltipTrigger>
      <TooltipContent className="max-w-[300px]">{tip}</TooltipContent>
    </Tooltip>);
  return (
    <div data-f="olegend" role="group" aria-label="Заявки" className="flex shrink-0 items-center gap-0.5">
      {GRPS.filter(g => g !== 'other' || n(g) > 0).map(g => btn(g, SHORT[g] || GRP_RU[g], c.grp[g], n(g), GRP_TIP[g]))}
      {btn('lv', 'уровни', c.pivot, m.lvs.length, 'Торгуемый уровень и версии его цены, зона входа, каждый пивот-член (своя цена, от времени пивота), следующий уровень и прочие уровни монеты на сигнале с причиной (жив / убит проколом, сделкой на уровне, запретом / уже торговался).', true)}
    </div>
  );
}

function Legend({x, dark}: {x: Row; dark: boolean}) {
  // значения линий графика: чёрточка цвета линии + цена; слова — для скринридера и в подсказке (на самом графике линии подписаны на оси цен); вид выхода — в метке выхода на графике
  const c = lineColors(dark), sw = (color: string, dash?: boolean) => <i className="mr-1 inline-block w-3 align-middle" style={dash ? {borderTop: `2px dashed ${color}`} : {height: 2, background: color}} />;
  const it = (k: string, color: string, label: string, px: number, dash?: boolean, tip?: string) => <span data-lg={k} title={tip || label} tabIndex={tip ? 0 : undefined} className={tip ? 'cursor-help' : undefined}>{sw(color, dash)}<span className="sr-only">{label} </span><b className="text-foreground">{trPx(px)}</b></span>;
  return (
    <div data-f="legend" className="flex shrink-0 items-center gap-x-1.5 text-xs text-muted-foreground">
      {it('entry', c.entry, 'вход', x.entry_px)}
      {it('exit', c.exit, 'выход (ср.)', x.exit_px)}
      <Tooltip>
        <TooltipTrigger asChild>{it('be', c.be, 'безубыток', x.be_px, false, BE_TIP)}</TooltipTrigger>
        <TooltipContent className="max-w-[300px]">{BE_TIP}</TooltipContent>
      </Tooltip>
      {it('level', 'var(--mfg)', 'уровень', x.lvl, true)}
    </div>
  );
}

function Detail({idx, x, dark, nav, fs, setFs}: {idx: any; x: Row; dark: boolean; nav: {pos: number; total: number; go: (d: number) => void; at: (d: number) => number | null}; fs: boolean; setFs: (v: boolean) => void}) {
  const [, bump2] = useState(0), show = SHOW;
  const [tf, setTf] = useState(TF), [reset, setReset] = useState(0), [mins, setMins] = useState<Minutes | null>(() => minutesDone.get(mk(x.i)) ?? null), [err, setErr] = useState('');
  const bkey = `${x.sym}-${x.entry_ms}`, [book, setBook] = useState<Book | 'none' | null>(() => bookCache.get(bkey) ?? null), [berr, setBerr] = useState('');
  const [menu, setMenu] = useState(false);      // меню коротких таймфреймов (TK-753)
  useEffect(() => {
    if (!menu) return;
    const down = (e: Event) => { if (!(e.target as HTMLElement).closest('[data-tfmenu]')) setMenu(false); };
    const key = (e: KeyboardEvent) => { if (e.key === 'Escape') { setMenu(false); e.stopPropagation(); } };      // Esc закрывает меню, а не полный экран
    document.addEventListener('pointerdown', down); document.addEventListener('keydown', key, true);
    return () => { document.removeEventListener('pointerdown', down); document.removeEventListener('keydown', key, true); };
  }, [menu]);
  const wantBook = isTick(tf), gotBook = book !== null && book !== 'none', ctf = wantBook && !gotBook ? '1m' : tf;      // тики ещё не пришли (или их нет) — график остаётся на минутках
  const kind = idx.kinds[x.kind] || x.kind;
  const mt = useMemo(() => mins ? tradeMetrics(mins, x.pnl, (1 - x.be_px / x.entry_px) * STAKE) : null, [mins, x]);      // комиссии сделки — из безубытка: be = вход × (1 − комиссии / ставка)
  useEffect(() => {
    let live = true;
    const near = () => { for (const d of [1, -1, 2]) { const y = nav.at(d); if (y != null) prefetch(y, idx.v); } };      // TK-758: соседи по таблице — заранее (← → на полном экране, клик по соседней строке)
    if (minutesDone.has(mk(x.i))) { near(); return; }
    setMins(null); setErr('');
    loadMinutes(x.i, idx.v).then(m => { if (live) { setMins(m); near(); } }).catch(e => { if (live) setErr(String(e.message || e)); });
    return () => { live = false; };
  }, [x.i]);
  useEffect(() => {      // TK-753: тики — только когда выбран секундный таймфрейм
    if (!wantBook || book) return;
    let live = true;
    setBerr('');
    loadBook(x.sym, x.entry_ms, idx.v).then(b => { if (live) setBook(b); }).catch(e => { if (live) setBerr(String(e.message || e)); });
    return () => { live = false; };
  }, [x.i, wantBook]);
  const navBtn = (d: number, label: string, dis: boolean) => (
    <Button size="icon" variant="outline" data-nav={d < 0 ? 'prev' : 'next'} aria-label={label} title={label + ' (' + (d < 0 ? '←' : '→') + ')'} disabled={dis} className="h-8 w-8 shrink-0 text-lg leading-none mob:h-10 mob:w-10" onClick={() => nav.go(d)}>{d < 0 ? '‹' : '›'}</Button>);
  // TK-752: вся шапка графика — одна строка (на 390 переносится): [‹ N из M ›] заголовок · таймфреймы · ⌖ ⤢ · кнопки заявок и значения линий · ×; TK-753: 1с / 10с / тики — одна кнопка-меню (на 390 во второй строке, шапка по-прежнему две строки)
  return (
    <Card id="tr-detail" data-i={x.i} data-fs={fs ? '1' : '0'} className={cn('mt-5', fs && 'fixed inset-0 z-50 m-0 overflow-y-auto rounded-none border-0')}>
      <CardHeader data-f="toolbar" className={cn("relative items-center gap-x-1.5 gap-y-1.5 pb-0", fs && "pr-9")}>
        {fs ? <div data-f="nav" className="inline-flex items-center gap-1.5 mob:order-0">{navBtn(-1, 'предыдущая сделка', nav.pos <= 0)}<span data-f="navpos" className="min-w-[64px] text-center text-[13px] tabular-nums">{nav.pos >= 0 ? `${nav.pos + 1} из ${nav.total}` : '—'}</span>{navBtn(1, 'следующая сделка', nav.pos < 0 || nav.pos >= nav.total - 1)}</div> : null}
        <CardTitle data-f="title" className="whitespace-nowrap mob:order-1 mob:min-w-0 mob:flex-1 mob:basis-0 mob:truncate mob:text-[13px]">{x.sym.replace(/USDT$/, '')}{x.sym.endsWith('USDT') ? <span className="mob:hidden">USDT</span> : null}{` · ${trDT(x.entry_ms)}`}</CardTitle>
        <div className="relative mob:order-4" data-tfmenu="1">      {/* TK-753: 1с / 10с / тики — одна кнопка-меню (8 кнопок не влезали в шапку); на 390 — во второй строке, чтобы шапка осталась в две */}
          <Button size="sm" variant={wantBook ? 'default' : 'outline'} data-tf-group="tick" aria-haspopup="menu" aria-expanded={menu} aria-pressed={wantBook} title="Короче минуты: 1 с, 10 с, тики (Binance)" className="h-7 min-w-6 px-1 text-xs mob:h-8 mob:min-w-7" onClick={() => setMenu(m => !m)}>{TFS.find(t => t[0] === tf && isTick(t[0]))?.[1] ?? 'тики'}<span aria-hidden className="ml-0.5 text-[9px] leading-none">▾</span></Button>
          {menu ? <div role="menu" data-f="tfmenu" className="absolute left-0 top-full z-30 mt-1 flex flex-col gap-1 rounded-md border bg-popover p-1 shadow-md">
            {TFS.filter(t => isTick(t[0])).map(([k, t]) => <Button key={k} role="menuitem" size="sm" variant={tf === k ? 'default' : 'outline'} data-tf={k} aria-pressed={tf === k} className="h-7 min-w-12 px-2 text-xs mob:h-8" onClick={() => { TF = k; setTf(k); setMenu(false); }}>{t}</Button>)}
          </div> : null}
        </div>
        <div role="group" aria-label="Таймфрейм" className="inline-flex gap-0.5 mob:order-2" data-tfs="1">
          {TFS.filter(t => !isTick(t[0])).map(([k, t]) => (
            <Button key={k} size="sm" variant={tf === k ? 'default' : 'outline'} data-tf={k} aria-pressed={tf === k} className="h-7 min-w-6 px-1 text-xs mob:h-8 mob:min-w-7" onClick={() => { TF = k; setTf(k); }}>{t}</Button>
          ))}
        </div>
        <Tooltip>
          <TooltipTrigger asChild><Button size="icon" variant="outline" data-act="center" aria-label="К сделке" className="h-7 w-7 mob:order-5 mob:h-8 mob:w-8" onClick={() => setReset(r => r + 1)}>⌖</Button></TooltipTrigger>
          <TooltipContent>К сделке: вернуть масштаб и центр на сделку</TooltipContent>
        </Tooltip>
        <Tooltip>
          <TooltipTrigger asChild><Button size="icon" variant="outline" data-act="fs" aria-pressed={fs} aria-label={fs ? 'свернуть' : 'на весь экран'} className="h-7 w-7 mob:order-6 mob:h-8 mob:w-8" onClick={() => setFs(!fs)}>{fs ? '⤡' : '⤢'}</Button></TooltipTrigger>
          <TooltipContent>{fs ? 'свернуть (Esc)' : 'на весь экран: ← → — предыдущая / следующая сделка'}</TooltipContent>
        </Tooltip>
        <div className="hidden h-0 basis-full mob:order-3 mob:block" />
        <div data-f="strip" className={cn('relative flex min-w-0 flex-1 items-center gap-x-1.5 overflow-x-auto mob:order-7 whitespace-nowrap [scrollbar-width:none] [&::-webkit-scrollbar]:hidden', fs ? 'basis-auto' : 'basis-0')}>
          <OrdLegend m={mins} dark={dark} show={show} onToggle={k => { SHOW[k] = !SHOW[k]; bump2(v => v + 1); }} />
          <Legend x={x} dark={dark} />
        </div>
        <Tooltip>
          <TooltipTrigger asChild><button className="tr-x absolute right-0.5 top-2 px-1 text-[22px] leading-none text-muted-foreground hover:text-foreground" aria-label="закрыть" onClick={() => { setFs(false); update({open: null}); }}>×</button></TooltipTrigger>
          <TooltipContent>закрыть</TooltipContent>
        </Tooltip>
      </CardHeader>
      <CardContent className="pt-1.5">
        {wantBook && !gotBook ? <div data-f="book-status" className="mb-1.5 text-[12px] text-muted-foreground">{berr ? 'тики не загрузились: ' + berr : book === 'none' ? 'тиков нет: для этой сделки файл не построен' : 'загрузка тиков…'}</div> : null}
        {mins ? <TradeChart key={x.i} x={x as any} minutes={mins} book={gotBook ? (book as Book) : null} tf={ctf} dark={dark} resetKey={reset} show={{...show}} tall={fs} />
          : <div className="my-4 text-[13px] text-muted-foreground" data-f="chart">{err ? 'минутки не загрузились: ' + err : 'загрузка минуток…'}</div>}
        {mins ? <Fills ords={mins.ords} pnl={x.pnl} fees={(1 - x.be_px / x.entry_px) * STAKE} /> : null}
        <Metrics pnl={x.pnl} mt={mt} />
        {mins ? <Review dg={mins.dg} /> : null}
      </CardContent>
    </Card>
  );
}

// TK-775: переключатели правил входа — набор сделок пересчитывается в браузере (lib/switches.ts); на значениях прогона — ровно набор движка
const numIn = 'h-7 w-14 rounded border bg-card px-1 text-right text-sm tabular-nums';
function Switches({SW, s, set, rows, base}: {SW: any; s: Sw; set: (s: Sw) => void; rows: Row[]; base: Row[]}) {
  const live = liveOf(SW), on = !same(s, live), a = agg(rows), b = agg(base);
  const n = (k: keyof Sw, min: number, max: number, step = 1, ph?: string) => (
    <input type="number" data-sw={k} className={numIn} min={min} max={max} step={step} placeholder={ph} value={s[k] || (ph ? '' : 0)}
      onChange={e => { const v = e.target.value === '' ? 0 : Number(e.target.value); if (Number.isFinite(v)) set({...s, [k]: Math.max(min, Math.min(max, v))}); }} />);
  return (
    <Card className="mt-5" data-f="sw">
      <CardContent className="flex flex-wrap items-center gap-x-5 gap-y-2 pt-4 text-[13px]">
        <span className="inline-flex items-center gap-1">от пивота, мин {n('fw', 1, 100000)} – {n('fx', 0, 100000, 1, '∞')}</span>
        <span className="inline-flex items-center gap-1">
          <input type="checkbox" data-sw="ra-on" checked={s.ra > 0} onChange={e => set({...s, ra: e.target.checked ? (live.ra || 3) : 0})} />
          подход за <select data-sw="raw" className="h-7 rounded border bg-card px-1 text-sm" value={s.raw} onChange={e => set({...s, raw: Number(e.target.value)})}>{SW.raw.map((w: number) => <option key={w} value={w}>{w}</option>)}</select> мин &lt; {n('ra', 0, 100, 0.5)} %
        </span>
        <span className="inline-flex items-center gap-1">проторговка ≥ {n('fq', 0, SW.fq_cap)} мин ±{num(SW.fqb, 1)} %</span>
        <Button size="sm" variant="outline" data-sw="reset" className="h-7" disabled={!on} onClick={() => set(live)}>как в прогоне</Button>
        <span data-f="sw-sum" className="tabular-nums"><b>{ints(a.n)}</b> сд. · <b>{money(a.sum, 2)}</b> ${on ? <span className="text-muted-foreground"> (прогон {ints(b.n)} · {money(b.sum, 2)} $)</span> : null}</span>
        <EqLine rows={rows} base={on ? base : null} />
      </CardContent>
    </Card>
  );
}

function EqLine({rows, base}: {rows: Row[]; base: Row[] | null}) {
  const W = 320, H = 44, line = (rs: Row[]) => { const v = rs.slice().sort((x, y) => x.exit_ms - y.exit_ms); let c = 0; return [{t: 0, y: 0}, ...v.map(x => ({t: x.exit_ms, y: (c += x.pnl)}))]; };
  const L = line(rows), B = base ? line(base) : [], all = [...L, ...B], ts = all.filter(p => p.t).map(p => p.t);
  if (!ts.length) return null;
  const t0 = Math.min(...ts), t1 = Math.max(...ts), y0 = Math.min(0, ...all.map(p => p.y)), y1 = Math.max(0, ...all.map(p => p.y));
  const X = (t: number) => ((t ? t : t0) - t0) / Math.max(1, t1 - t0) * W, Y = (y: number) => H - 2 - (y - y0) / Math.max(1e-9, y1 - y0) * (H - 4);
  const pts = (P: {t: number; y: number}[]) => P.map(p => `${X(p.t).toFixed(1)},${Y(p.y).toFixed(1)}`).join(' ');
  return (
    <svg data-f="sw-eq" viewBox={`0 0 ${W} ${H}`} className="h-11 w-80 max-w-full" preserveAspectRatio="none">
      <line x1={0} x2={W} y1={Y(0)} y2={Y(0)} stroke="var(--mfg)" strokeOpacity={0.3} strokeDasharray="3 3" />
      {B.length ? <polyline points={pts(B)} fill="none" stroke="var(--mfg)" strokeOpacity={0.6} strokeWidth={1.5} vectorEffect="non-scaling-stroke" /> : null}
      <polyline points={pts(L)} fill="none" stroke="hsl(var(--primary))" strokeWidth={2} vectorEffect="non-scaling-stroke" />
    </svg>
  );
}

export function App() {
  useStore();
  const S = shared.state, dark = useDark();
  const [idx, setIdx] = useState<any>(null), [err, setErr] = useState(''), [sk, setSk] = useState('time'), [sd, setSd] = useState('d');
  const tbase = tradesBase(S.run);
  useEffect(() => {
    const w = window as any, pre: Promise<any> | undefined = w.P42TradesIdxBase === tbase ? w.P42TradesIdx : undefined;      // TK-758: опись уже качается мостом страницы (tk741_trades.js) вместе с приложением
    w.P42TradesIdx = undefined;
    setIdx(null); setErr('');
    let live = true;
    (pre || fetch(tbase + '/index.json', {cache: 'no-cache'}).then(r => { if (!r.ok) throw new Error('index.json: HTTP ' + r.status); return r.json(); }))
      .then(x => { if (live) setIdx(x); }).catch(e => { if (live) setErr(String(e.message || e)); });
    return () => { live = false; };
  }, [tbase]);
  const base: Row[] = useMemo(() => idx ? idx.trades.map((a: any[]) => rowOf(idx.cols, a)) : [], [idx]);
  const [SW, setSW] = useState<any>(null), [sw, setSw] = useState<Sw | null>(null);
  useEffect(() => {
    setSW(null); setSw(null);
    if (!idx || S.run) return;      // TK-776 M2: у прогона «Конструктора» (data/runs/<метка>/trades) sw.json нет — без запроса (404 в консоли)
    fetch(`${tbase}/sw.json?v=${idx.v}`, {cache: 'no-cache'}).then(r => r.ok ? r.json() : null).then(j => { if (j && j.gate && j.gate.ok && j.gate.n === base.length && Math.abs(usd(j.gate.sum) - base.reduce((z, x) => z + x.pnl, 0)) < 0.01 * POS.scale) { setSW(j); setSw(liveOf(j)); } }).catch(() => {});
  }, [idx, base]);      // sw.json другого прогона, чем набор страницы (n, Σ не совпали), — переключатели не показываются
  const rows: Row[] = useMemo(() => {
    if (!SW || !sw || same(sw, liveOf(SW))) return base;
    const byI = new Map(base.map(x => [x.i, x]));
    return select(SW, sw).map(k => { const a = SW.trades[k]; return byI.get(a[0]) || rowOf(idx.cols, a); });
  }, [SW, sw, base]);
  const wasOpen = useRef<number | null>(null);
  const [fs, setFs] = useState(false);      // TK-752: график на весь экран (фиксированный слой поверх страницы; живёт здесь, чтобы переживать смену сделки)
  const goRef = useRef<(d: number) => void>(() => {}), atRef = useRef<(d: number) => number | null>(() => null);
  useEffect(() => { document.documentElement.style.overflowAnchor = 'none'; }, []);      // TK-752: карточка на миг сжимается при смене сделки (загрузка минуток) — якорение прокрутки обрывало плавный переход к ней, и она оставалась выше окна
  useEffect(() => {
    if (S.open != null && S.open !== wasOpen.current && !fs) requestAnimationFrame(() => document.getElementById('tr-detail')?.scrollIntoView({block: 'start', behavior: 'auto'}));
    wasOpen.current = S.open;
    if (S.open == null && fs) setFs(false);      // сделка закрыта или период сменился — выйти с полного экрана
  });
  useEffect(() => {      // клавиши полного экрана: ← предыдущая, → следующая сделка по порядку таблицы, Esc — выход
    document.body.style.overflow = fs ? 'hidden' : '';
    if (!fs) return;
    const kd = (e: KeyboardEvent) => {
      const t = e.target as HTMLElement | null;
      if (t && /^(input|textarea|select)$/i.test(t.tagName)) return;
      if (e.key === 'Escape') { setFs(false); e.preventDefault(); }
      else if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') { goRef.current(e.key === 'ArrowLeft' ? -1 : 1); e.preventDefault(); }
    };
    window.addEventListener('keydown', kd);
    return () => { window.removeEventListener('keydown', kd); document.body.style.overflow = ''; };
  }, [fs]);
  if (!idx) return <div className="my-4 text-[13px] text-muted-foreground"><div className="flex flex-wrap items-baseline justify-between gap-x-2.5 gap-y-1"><h2 className="text-xl font-bold tracking-tight text-foreground">Сделки</h2><span className="text-xs">{SUB}</span></div><div className="mt-4">{err ? 'не загрузилось: ' + err : 'загрузка…'}</div></div>;
  S.per = 'd30';      // TK-767: других наборов нет (старые хеши #trades/main/… ведут сюда)
  const per = rows.filter(x => (TR_PER.find(p => p[0] === S.per) as any)[2].includes(x.per)), view = S.cl ? per.filter(x => x.cluster === S.cl) : per;
  if (S.open != null && !rows.some(r => r.i === S.open)) S.open = null;
  const open = S.open != null ? rows.find(r => r.i === S.open) : null;
  const sorted = sortRows(idx, view, sk, sd), pos = open ? sorted.findIndex(r => r.i === open.i) : -1;      // порядок таблицы = порядок перехода на полном экране
  goRef.current = d => { const j = pos + d; if (pos >= 0 && j >= 0 && j < sorted.length) update({open: sorted[j].i}); };
  atRef.current = d => { const j = pos + d; return pos >= 0 && j >= 0 && j < sorted.length ? sorted[j].i : null; };
  return (
    <TooltipProvider delayDuration={250}>
      <div className="flex flex-wrap items-baseline justify-between gap-x-2.5 gap-y-1">
        <h2 className="text-xl font-bold tracking-tight">Сделки{S.run ? <span id="tr-run" data-run={S.run} className="ml-2 text-sm font-normal text-muted-foreground">прогон {S.run} · <a className="underline" href="#trades/d30/0" onClick={() => update({run: '', open: null, cl: 0})}>к «Сделкам»</a></span> : null}</h2>
        <span id="tr-sub" className="text-xs text-muted-foreground">{SUB}</span>
      </div>
      <Tabs value={S.per} onValueChange={k => update({per: k, open: null})} className="my-3">
        <TabsList id="tr-per" aria-label="Период">
          {TR_PER.map(([k, t, set]) => <TabsTrigger key={k} value={k} data-per={k}>{(() => { const xs = base.filter(x => set.includes(x.per)), e = xs.map(x => x.entry_ms); return xs.length ? `${ddmm(Math.min(...e))}–${ddmm(Math.max(...e))} · ${xs.length}` : `${t} · 0`; })()}</TabsTrigger>)}
        </TabsList>
      </Tabs>
      {SW && sw ? <Switches SW={SW} s={sw} set={v => { setSw(v); update({open: null}); }} rows={per} base={base} /> : null}
      <Card className="mt-5"><CardContent><Summary idx={idx} rows={per} cl={S.cl} /></CardContent></Card>
      <div id="tr-detail-box">{open ? <Detail key={open.i} idx={idx} x={open} dark={dark} nav={{pos, total: sorted.length, go: d => goRef.current(d), at: d => atRef.current(d)}} fs={fs} setFs={setFs} /> : null}</div>
      <Card className="mt-5">
        <CardHeader>
          <CardTitle>{S.cl ? `К${S.cl} · ${idx.clusters.find((c: any) => c.id === S.cl).name}` : 'Все сделки'}</CardTitle>
          <span id="tr-cnt" className="text-xs text-muted-foreground">{`${ints(view.length)} сделок`}</span>
        </CardHeader>
        <CardContent>
          <TradesTable idx={idx} sorted={sorted} open={S.open} sk={sk} sd={sd}
            onSort={k => { if (sk === k) setSd(sd === 'a' ? 'd' : 'a'); else { setSk(k); setSd(k === 'sym' || k === 'kind' ? 'a' : 'd'); } }} />
        </CardContent>
      </Card>
    </TooltipProvider>
  );
}
