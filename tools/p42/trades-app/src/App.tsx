import {Fragment, memo, useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode} from 'react';
import {Button} from '@/components/ui/button';
import {Card, CardContent, CardHeader, CardTitle} from '@/components/ui/card';
import {Table, TableBody, TableCell, TableHead, TableHeader, TableRow} from '@/components/ui/table';
import {Tooltip, TooltipContent, TooltipProvider, TooltipTrigger} from '@/components/ui/tooltip';
import {BE_TIP, TradeChart, beOf, lineColors} from '@/components/TradeChart';
import {ovColors} from '@/components/overlay';
import {Fills} from '@/components/Fills';
import {Metrics} from '@/components/Metrics';
import {Review} from '@/components/Review';
import {CoinEquity, CoinsTable, capOf, useEqDoc} from '@/components/CoinEquity';
import {CoinPick, chip} from '@/components/CoinPick';
import {stake, tradeMetrics} from '@/lib/metrics';
import {POS, setLev, usd} from '@/lib/position';
import {GRPS, GRP_RU, GRP_TIP, type Grp} from '@/lib/orders';
import {TFS, decode, mergeMinutes, type Minutes} from '@/lib/bars';
import {bookUrl, decodeBook, isTick, type Book} from '@/lib/book';
import {ints, money, num, trDT, trPx} from '@/lib/fmt';
import {cn} from '@/lib/utils';
import {liveOf, same, select, type Sw} from '@/lib/switches';
import {FLT0, XK_RU, dayOf, monthName, monthOf, pass, reviewFits, xkOf, type Flt, type ReviewSet, type Rv} from '@/lib/review';
import {shared, update, useDark, useStore} from '@/store';

// ── вкладка «Сделки» (TK-741 / TK-742): сделки базы шорта без выхода по времени по кластерам сетапа; данные — data/trades/ (tk741_pagedata.py)
const TR_F: [string, string, (v: number) => string][] = [
  ['r15', 'За 15 мин, %', v => num(v, 1, true)], ['r60', 'За час, %', v => num(v, 1, true)], ['r240', 'За 4 ч, %', v => num(v, 1, true)], ['rv60', 'Размах за час, %', v => num(v, 1)],
  ['near', 'У уровня, % минут', v => num(v * 100, 0)], ['touch', 'Касаний за 4 ч', v => String(v)], ['age', 'Возраст уровня, ч', v => num(v, 0)], ['turn', 'Оборот к обычному, ×', v => num(v, 1)],
  ['stab', 'Проколов за час', v => String(v)], ['hi24', 'До максимума суток, %', v => num(v, 1)], ['lo24', 'До минимума суток, %', v => num(v, 1)], ['btc60', 'BTC за час, %', v => num(v, 2, true)]];
// TK-767: набор — прогон review_loop.sh (два месяца, слово владельца 29.11); подпись — даты первой и последней сделки · число
// TK-805: второй период — 01.07–30.09 (R2 живого движка), свой каталог data/trades-q3 (рядом review.json — «Разбор» по каждой сделке)
// пятый элемент — какие файлы есть рядом с index.json (sw.json — переключатели TK-775, review.json — «Разбор»): отсутствующие не запрашиваются (404 в консоли)
// TK-856: первая вкладка (по умолчанию) — база бумажного бота (f190, В-254) 01.01 … последний день (tools/p42/tk856); у сделок описи есть МПП / МПУ (столбцы mfe / mae)
type Per = [string, string, string[], string, {sw: boolean; rv: boolean}];
// TK-891: подпись первой вкладки длиннее экрана 390 px — вкладка переносит текст (whitespace-normal, max-w-full), на широких экранах подписи в одну строку, как были
// TK-891 (В-257): первая вкладка (по умолчанию) — база + ночь + пропуск перегретой монеты (f190c: В-254 + В-255 + В-256 + В-257), стоп 2,5 %, плечо 5, 01.01 … последний день, дни добавляет таймер tk891-c5n (data/trades-c5n); «База + ночь» (снимок TK-887) и остальные вкладки — как были
// TK-887 (В-256): первая вкладка (по умолчанию) — база + ночной фильтр (сигналы 00:00–03:59 GMT+4 пропущены), стоп 2,5 %, плечо 5, 01.01 … 05.12 (data/trades-k0n); остальные вкладки — как были
// TK-861 (В-255): первая вкладка (по умолчанию) — база со стопом 2,5 % на пачку, деньги на плечо 5 (index.json `lev`); «База (бот)» 4 % — второй, как была
const TR_PER: Per[] = [['c5n', 'База + ночь + перегретая · 2,5 % · плечо 5', ['C5N'], 'data/trades-c5n', {sw: false, rv: false}], ['k0n', 'База + ночь · 2,5 % · плечо 5', ['K0N'], 'data/trades-k0n', {sw: false, rv: false}], ['b25', 'База 2,5 % · плечо 5', ['B25'], 'data/trades-b25', {sw: false, rv: false}], ['base', 'База (бот)', ['BASE'], 'data/trades-base', {sw: false, rv: false}], ['d30', '25.09–24.11', ['D30'], 'data/trades', {sw: true, rv: false}], ['q3', '01.07–30.09', ['Q3'], 'data/trades-q3', {sw: false, rv: true}]];
const TR_SHOW = ['c5n'];      // TK-892: «Сделки» show only these periods (owner 06.12 «лишнее убери из сделок»); to restore the others: TR_SHOW = TR_PER.map(p => p[0]) (data stay on the page)
const TR_VIS = TR_PER.filter(p => TR_SHOW.includes(p[0]));
// TK-1125: the wick layers (shpili: data/runs/wk-<слой>/trades, the same files as any run) sit in the same selector as the periods; the texts equal LAYERS of tools/p42/tk1125/wick_trades_export.py (test_wick_trades.py compares)
export const TR_RUNS: [string, string][] = [['wk-pa', 'Фитили · одна позиция · месяц A'], ['wk-pb', 'Фитили · одна позиция · месяц B'], ['wk-ca', 'Фитили · ctrl-live · месяц A'], ['wk-cb', 'Фитили · ctrl-live · месяц B'], ['wk-d4', 'Фитили · D4 · пауза 24 ч после дня −4 R · месяц A'], ['wk-b1', 'Фитили · B1 · стоп-лист −3 R · месяц A'], ['wk-rwb', 'Фитили · stk-rwB · веса ступеней · месяц A'], ['wk-v1', 'Фитили · v1 · выход 600 с'], ['wk-v2a', 'Фитили · v2 · цель a'], ['wk-v2c2', 'Фитили · v2 · затухание c2'], ['wk-v3rung', 'Фитили · v3 · ступени всплеска'], ['wk-v3exit', 'Фитили · v3 · выход на возврате'], ['wk-v3trig', 'Фитили · v3 · вход по триггеру'], ['wk-h2', 'Фитили · H2 · продажи первыми'], ['wk-h3', 'Фитили · H3 · профиль монеты'], ['wk-h1', 'Фитили · H1 · жизнь всплеска'], ['wk-h2b', 'Фитили · H2b · переключатель по монете'], ['wk-h1b', 'Фитили · H1b · блок под водой'], ['wk-h4', 'Фитили · H4 · вход после паузы'], ['wk-h5', 'Фитили · H5 · быстрый центр'], ['wk-h6', 'Фитили · H6 · глубина от хода всплеска'], ['wk-h6c', 'Фитили · H6c · своя граница, без правила ступеней'], ['wk-h7', 'Фитили · H7 · размер по печати'], ['wk-h8', 'Фитили · H8 · глубина H6 + блок H1'], ['wk-h9', 'Фитили · H9 · потолок стопки'], ['wk-k1', 'Фитили · K1 · свой счёт монеты'], ['wk-k23', 'Фитили · K2+K3 · граница и вход по монете'], ['wk-k8', 'Фитили · K8 · тейк и стоп по монете'], ['wk-a9', 'Фитили · A9 · шаг перестановки, один ордер на цену'], ['wk-n1', 'Фитили · N1 · без глупостей'], ['wk-n2', 'Фитили · N2 · одна позиция, без повторного входа'], ['wk-e1', 'Фитили · E1 · база + стоп 4 расстояния'], ['wk-e2', 'Фитили · E2 · база + центр заморожен на 30 с'], ['wk-r1', 'Фитили · R1 · события вместо секундной сетки'], ['wk-r2', 'Фитили · R2 · глубина в %, окно ноги, ворота подхода'], ['wk-rh', 'Фитили · retune · run H best (edge:32) · 01.10 – 18.12.2026'], ['wk-macd-off', 'Фитили · MACD · H-J OFF · 01.10 – 18.12.2026'], ['wk-macd-stop', 'Фитили · MACD · H-J OFF + стоп 0,1 % · 01.10 – 18.12.2026'], ['wk-macd-c2', 'Фитили · MACD · H-J C2 best · 01.10 – 18.12.2026'], ['wk-macd-c4', 'Фитили · MACD · H-J C4 best · 01.10 – 18.12.2026']];
const isWk = (r?: string) => !!r && TR_RUNS.some(x => x[0] === r);
// В-341: the strategy choice — «Текущая: фитили» (the five current layers, each with its month by dates), «Старые опыты фитилей», «Пробои (c5n)»; the layer ids and the hash #trades/<layer>/<i> are the same
const CUR_RUNS: [string, string][] = [['wk-pa', 'одна позиция · 14.10 – 13.11.2026'], ['wk-pb', 'одна позиция · 14.09 – 13.10.2026'], ['wk-ca', 'ctrl-live (старый вид, эпизоды) · 14.10 – 13.11.2026'], ['wk-cb', 'ctrl-live (старый вид, эпизоды) · 14.09 – 13.10.2026'], ['wk-d4', 'D4 · пауза 24 ч после дня −4 R · 14.10 – 13.11.2026'], ['wk-b1', 'B1 · стоп-лист −3 R · 14.10 – 13.11.2026'], ['wk-rwb', 'stk-rwB · веса ступеней · 14.10 – 13.11.2026'], ['wk-rh', 'retune · run H best (edge:32) · 01.10 – 18.12.2026'], ['wk-macd-off', 'MACD · H-J OFF · 01.10 – 18.12.2026'], ['wk-macd-stop', 'MACD · H-J OFF + стоп 0,1 % · 01.10 – 18.12.2026'], ['wk-macd-c2', 'MACD · H-J C2 best (трейл MACD) · 01.10 – 18.12.2026'], ['wk-macd-c4', 'MACD · H-J C4 best (трейл MACD или тейк) · 01.10 – 18.12.2026']];
const OLD_RUNS: [string, string][] = TR_RUNS.filter(r => !CUR_RUNS.some(c => c[0] === r[0])).map(r => [r[0], r[0] === 'wk-v1' ? r[1] + ' — устарело' : r[1]]);
let CAPS: Map<string, number> | null = null;      // В-341: the capital per coin of the shown layer (the sort by % of capital reads it)
const perOf = (k: string) => TR_PER.find(p => p[0] === k) || TR_PER[0];
const ddmm = (ms: number) => new Date(ms + 4 * 3600000).toISOString().slice(5, 10).split('-').reverse().join('.');
const perLabel = (rs: Record<string, any>[], p: Per) => { const e = rs.filter(x => p[2].includes(x.per)).map(x => x.entry_ms), nm = p[0] === 'base' || p[0] === 'b25' || p[0] === 'k0n' || p[0] === 'c5n' ? p[1] + ' · ' : ''; return e.length ? `${nm}${ddmm(Math.min(...e))}–${ddmm(Math.max(...e))} · ${e.length}` : `${p[1]} · 0`; };
// TK-856: МПП / МПУ — лучший и худший P&L позиции между входом и выходом (после комиссий сделки), $ на позицию
const MP_TIP: Record<string, string> = {pct: 'P&L сделки в % от маржи', hold: 'Время от входа до выхода', lot2: 'Исполнилась ли вторая часть входа', mfe: 'МПП — максимальная потенциальная прибыль: лучший P&L позиции между входом и выходом сделки (по каждой сделке ленты Binance и каждому исполнению, части — как исполнились), после комиссий и фандинга сделки, $ на позицию. МПП ≥ P&L ≥ МПУ.',
  mae: 'МПУ — максимальный потенциальный убыток: худший P&L позиции между входом и выходом сделки (тот же путь, что у МПП), после комиссий и фандинга сделки, $ на позицию. МПП ≥ P&L ≥ МПУ.'};
const hasMp = (idx: any) => idx.cols.includes('mfe');

const WIN_TIP = 'Прибыльных сделок из всех (P&L после комиссий > 0). Сделка с P&L = 0 (безубыток) и убыточные — не прибыльные.';
const sub = (idx?: any) => idx?.sub ? idx.sub + ' · после комиссий · ' + POS.label : 'шорт, база без выхода по времени · после комиссий · ' + POS.label + ' · время GMT+4 · кластеры найдены на этих данных';      // TK-1125: у прогона с `sub` в описи — свой подзаголовок (фитили: лонг и шорт)      // TK-861: на момент показа (плечо прогона)
type Row = Record<string, any>;
// В-238: строка сделки из описи (index.json / sw.json, $ движка на номинал 500 $) — P&L сразу в $ на позицию 1 500 $ (× POS.scale); дальше страница считает только в них
const rowOf = (cols: string[], a: any[]): Row => { const R: Row = {}; cols.forEach((c, k) => { R[c] = a[k]; }); R.pnl = usd(R.pnl); if (R.mfe != null) { R.mfe = usd(R.mfe); R.mae = usd(R.mae); } return R; };
const cellLab = 'mob:before:mb-px mob:before:block mob:before:text-[11.5px] mob:before:font-normal mob:before:text-muted-foreground mob:before:content-[attr(data-lab)]';
const mobRow = 'mob:grid mob:grid-cols-2 mob:gap-x-3 mob:gap-y-1 mob:py-2.5';
const mobCell = 'mob:whitespace-normal mob:p-0 mob:text-left';

function agg(rs: Row[]) {
  const v = rs.map(x => x.pnl), w = v.filter(x => x > 0), l = v.filter(x => x < 0), st = rs.filter(x => x.kind === 'stop').map(x => x.pnl), s = (a: number[]) => a.reduce((x, y) => x + y, 0);
  return {n: v.length, wins: w.length, sum: s(v), mean: v.length ? s(v) / v.length : null, rr: w.length && l.length ? (s(w) / w.length) / Math.abs(s(l) / l.length) : null, stops: st.length, lps: st.length ? s(st) / st.length : null};
}

// TK-856: «База (бот)» — итоги как плитки вкладки «Бот» (те же формулы): P&L $ и % маржи, Шарп по дням, винрейт, средние плюс / минус отдельно, R:R, просадка, стопы
const posCls = (v: number | null) => v == null ? '' : v > 0 ? 'text-green-600 dark:text-green-400' : v < 0 ? 'text-red-600 dark:text-red-400' : '';
const DAY = 864e5;
function baseStats(idx: any, rs: Row[]) {
  const s = (a: number[]) => a.reduce((x, y) => x + y, 0), isLoss = (x: Row) => x.pnl < 0 || x.kind === 'stop';
  const W = rs.filter(x => !isLoss(x) && x.pnl > 0), L = rs.filter(isLoss), st = rs.filter(x => x.kind === 'stop');
  const sum = s(rs.map(x => x.pnl)), aw = W.length ? s(W.map(x => x.pnl)) / W.length : null, al = L.length ? s(L.map(x => x.pnl)) / L.length : null;
  const lo = Date.parse((idx.lo || '2026-01-01') + 'T00:00:00Z'), d0 = Math.floor(lo / DAY), d1 = Math.max(d0, ...rs.map(x => Math.floor(x.exit_ms / DAY))), nd = d1 - d0 + 1, S = new Array(nd).fill(0);
  rs.forEach(x => { const d = Math.floor(x.exit_ms / DAY) - d0; if (d >= 0 && d < nd) S[d] += x.pnl; });
  const mean = s(S) / nd, sd = nd > 1 ? Math.sqrt(s(S.map(q => (q - mean) ** 2)) / (nd - 1)) : 0;
  let eq = POS.margin, peak = eq, dd = 0, ddp = 0;
  for (const x of rs.slice().sort((a, b) => a.exit_ms - b.exit_ms)) { eq += x.pnl; peak = Math.max(peak, eq); dd = Math.max(dd, peak - eq); ddp = Math.max(ddp, (peak - eq) / peak * 100); }
  return {n: rs.length, sum, w: W.length, l: L.length, aw, al, rr: aw != null && al ? aw / Math.abs(al) : null, sh: sd > 0 ? mean / sd * Math.sqrt(365) : null, nd, dd, ddp, ns: st.length, s$: s(st.map(x => x.pnl))};
}
const baseSum = (): [string, string][] => [['Сделок', ''], ['P&L, $', 'Сумма P&L сделок после комиссий, $ на позицию ' + POS.label],
  ['% маржи', 'P&L в % от маржи ' + POS.margin + ' $'], ['Шарп', 'Как на вкладках «Эквити» и «Бот»: суммы P&L по дням UTC выхода (все календарные дни периода, пустые — 0), среднее / ст. откл. × √365'],
  ['Винрейт', 'Сделок в плюс (P&L > 0, не стоп) из всех'], ['Ср. плюс, $', 'Средний P&L прибыльных сделок'], ['Ср. минус, $', 'Средний P&L убыточных сделок (P&L < 0 или стоп)'],
  ['R:R', 'Средний плюс / |средний минус|'], ['Макс. просадка', 'Наибольшее падение счёта от пика: маржа ' + POS.margin + ' $ + накопленный P&L по времени выхода, позиция постоянная; % — от пика счёта'],
  ['Стопов', 'Число сделок, закрытых стопом, и их сумма, $']];
function BaseSummary({idx, rows}: {idx: any; rows: Row[]}) {
  const a = baseStats(idx, rows), td = 'text-right tabular-nums';
  return (
    <Table data-trs="1" data-base="1">
      <TableHeader className="mob:hidden"><TableRow className="hover:bg-transparent">{baseSum().map(([t, tip]) => <TableHead key={t} title={tip || undefined} className="whitespace-normal text-right">{t}</TableHead>)}</TableRow></TableHeader>
      <TableBody><TableRow className={mobRow}>
        <TableCell data-f="n" data-lab="Сделок" className={cn(td, cellLab, mobCell)}>{ints(a.n)}</TableCell>
        <TableCell data-f="sum" data-lab="P&L, $" className={cn(td, posCls(a.sum), cellLab, mobCell)}>{money(a.sum, 2)}</TableCell>
        <TableCell data-f="sump" data-lab="% маржи" className={cn(td, posCls(a.sum), cellLab, mobCell)}>{money(a.sum / POS.margin * 100, 1)} %</TableCell>
        <TableCell data-f="sh" data-lab="Шарп" title={`по дням UTC, ${a.nd} дн.`} className={cn(td, posCls(a.sh), cellLab, mobCell)}>{a.sh == null ? '—' : num(a.sh, 2)}</TableCell>
        <TableCell data-f="win" data-lab="Винрейт" className={cn(td, cellLab, mobCell)}>{a.n ? `${num(a.w / a.n * 100, 0)} % · ${a.w} из ${a.n}` : '—'}</TableCell>
        <TableCell data-f="aw" data-lab="Ср. плюс, $" className={cn(td, posCls(a.aw), cellLab, mobCell)}>{a.aw == null ? '—' : `${money(a.aw, 2)} · ${a.w}`}</TableCell>
        <TableCell data-f="al" data-lab="Ср. минус, $" className={cn(td, posCls(a.al), cellLab, mobCell)}>{a.al == null ? '—' : `${money(a.al, 2)} · ${a.l}`}</TableCell>
        <TableCell data-f="rr" data-lab="R:R" className={cn(td, cellLab, mobCell)}>{a.rr == null ? '—' : num(a.rr, 2)}</TableCell>
        <TableCell data-f="dd" data-lab="Макс. просадка" className={cn(td, a.dd > 0 && posCls(-1), cellLab, mobCell)}>{a.dd > 0 ? `${money(-a.dd, 2)} $ · ${num(a.ddp, 1)} %` : '0'}</TableCell>
        <TableCell data-f="stops" data-lab="Стопов" className={cn(td, a.ns > 0 && posCls(-1), cellLab, mobCell)}>{a.ns ? `${a.ns} · ${money(a.s$, 2)} $` : '0'}</TableCell>
      </TableRow></TableBody>
    </Table>
  );
}

function Summary({idx, rows, cl}: {idx: any; rows: Row[]; cl: number}) {
  if (hasMp(idx)) return <BaseSummary idx={idx} rows={rows} />;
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

function sortVal(idx: any, x: Row, k: string, rv?: Rv) {
  if (k === 'xk') return rv ? rv.xk : x.kind;
  if (k === 'cls') return rv ? rv.cls || '' : '';
  if (k === 'pct') return x.pnl;
  if (k === 'mfe' || k === 'mae') return x[k];      // TK-856
  if (k === 'hold') return x.exit_ms - x.entry_ms;
  if (k === 'lot2') return x.lots;
  if (k === 'side') return x.lg ? 1 : 0;
  if (k === 'close') return x.exit_ms;
  if (k === 'nf') return x.nf;
  if (k === 'maxsz') return x.maxsz;
  if (k === 'pcap') return CAPS?.get(x.sym) ? x.pnl / CAPS.get(x.sym)! : 0;
  return k === 'time' ? x.entry_ms : k === 'sym' ? x.sym : k === 'pnl' ? x.pnl : k === 'cl' ? x.cluster : k === 'kind' ? x.kind : k === 'ep' ? x.entry_px : k === 'xp' ? x.exit_px : TR_F.some(f => f[0] === k) ? x.f[idx.feats.indexOf(k)] : x.entry_ms;
}

type RvMap = Map<number, Rv> | null;
const sortRows = (idx: any, rows: Row[], sk: string, sd: string, rvm: RvMap) => { const dir = sd === 'a' ? 1 : -1; return rows.slice().sort((a, b) => { const x = sortVal(idx, a, sk, rvm?.get(a.i)), y = sortVal(idx, b, sk, rvm?.get(b.i)); return (x < y ? -1 : x > y ? 1 : 0) * dir || a.entry_ms - b.entry_ms; }); };

// TK-758: строка таблицы перерисовывается, только если сменилась её сделка или выделение (смена открытой сделки не перерисовывает все строки);
// наведение / нажатие заранее качает минутки сделки (к клику файл уже идёт или в памяти)
const NEW_I = 100000;      // TK-775: сделки, которых нет в наборе движка (графика нет)
// TK-1125 UX (owner: «выбор сделок отвратительный. не выпадание из строчки сделки а перенос вверх»): the trade opens INLINE under its row (accordion), a second click closes it; the clicked row keeps its place on the screen (anchor, see App's layout effect)
let anchor: {el?: Element | null; sel?: string; top: number} | null = null;
const openTrade = (i: number, el?: Element | null) => { if (i >= NEW_I) return; anchor = el ? {el, top: el.getBoundingClientRect().top} : null; update({open: shared.state.open === i ? null : i}); };
let hoverT: ReturnType<typeof setTimeout> | undefined;      // наведение качает файл, только если курсор задержался на строке 120 мс: проход мышью по списку не ставит в очередь десятки файлов впереди нужного
const hoverOn = (i: number, v: number) => { clearTimeout(hoverT); hoverT = setTimeout(() => prefetch(i, v), 120); }, hoverOff = () => clearTimeout(hoverT);
const pctOf = (v: number) => v / POS.margin * 100;      // В-238: % от маржи 500 $
const pnlCls = (v: number) => v < 0 ? 'text-red-700 dark:text-red-400' : '';
// TK-805: строка набора с «Разбором» — по макету: время, монета, выход, $, %, класс минуса, первая строка текста (полный — в открытой сделке над графиком)
const RvRow = memo(function RvRow({x, rv, cls, sel, v}: {x: Row; rv: Rv; cls: Record<string, string>; sel: boolean; v: number}) {
  return (
    <TableRow data-i={x.i} data-cl={x.cluster} data-rv="1" className={cn('cursor-pointer', sel && 'sel bg-hi', mobRow)} onClick={ev => openTrade(x.i, ev.currentTarget)} onPointerEnter={() => hoverOn(x.i, v)} onPointerLeave={hoverOff} onPointerDown={() => prefetch(x.i, v)}>
      <TableCell data-f="time" data-lab="Время (GMT+4)" className={cn(cellLab, mobCell)}>{trDT(x.entry_ms)}</TableCell>
      <TableCell data-f="sym" data-lab="Монета" className={cn(cellLab, mobCell)}>{x.sym.replace(/USDT$/, '')}</TableCell>
      <TableCell data-f="xk" data-lab="Выход" className={cn(cellLab, mobCell)}>{XK_RU[rv.xk] || rv.xk}</TableCell>
      <TableCell data-f="pnl" data-lab="$" className={cn('text-right tabular-nums', pnlCls(x.pnl), cellLab, mobCell)}>{money(x.pnl, 2)}</TableCell>
      <TableCell data-f="pct" data-lab="% маржи" className={cn('text-right tabular-nums', pnlCls(x.pnl), cellLab, mobCell)}>{money(pctOf(x.pnl), 2)}</TableCell>
      <TableCell data-f="cls" data-lab="Класс" title={rv.cls ? cls[rv.cls] : undefined} className={cn(cellLab, mobCell)}>{rv.cls || '—'}</TableCell>
      <TableCell data-f="rv" data-lab="Разбор" title={rv.t} className={cn('max-w-[560px] truncate text-muted-foreground mob:col-span-full mob:max-w-none mob:line-clamp-2', cellLab, mobCell)}>{rv.t}</TableCell>
    </TableRow>
  );
});
const holdOf = (ms: number) => { const m = Math.round(ms / 60000); return m < 1 ? '< 1 мин' : m < 60 ? `${m} мин` : m < 1440 ? `${Math.floor(m / 60)} ч ${m % 60} мин` : `${Math.floor(m / 1440)} д ${Math.floor(m % 1440 / 60)} ч`; };
const BaseRow = memo(function BaseRow({idx, x, sel}: {idx: any; x: Row; sel: boolean}) {      // TK-856: строка «Базы (бот)» — без кластера и признаков; цвет плюс / минус
  const td = (f: string, lab: string, v: number, t: string) => <TableCell data-f={f} data-lab={lab} data-v={v} className={cn('text-right tabular-nums', posCls(v), cellLab, mobCell)}>{t}</TableCell>;
  return (
    <TableRow data-i={x.i} className={cn('cursor-pointer', sel && 'sel bg-hi', mobRow)} onClick={ev => openTrade(x.i, ev.currentTarget)} onPointerEnter={() => hoverOn(x.i, idx.v)} onPointerLeave={hoverOff} onPointerDown={() => prefetch(x.i, idx.v)}>
      <TableCell data-f="time" data-lab="Время (GMT+4)" title={x.live ? 'день без архива, заменится архивом ~11:00 GMT+4' : undefined} className={cn(cellLab, mobCell)}>{trDT(x.entry_ms)}</TableCell>
      <TableCell data-f="sym" data-lab="Монета" className={cn(cellLab, mobCell)}>{x.sym.replace(/USDT$/, '')}</TableCell>
      <TableCell data-f="ep" data-lab="Вход" className={cn('text-right', cellLab, mobCell)}>{trPx(x.entry_px)}</TableCell>
      <TableCell data-f="xp" data-lab="Выход" className={cn('text-right', cellLab, mobCell)}>{trPx(x.exit_px)}</TableCell>
      <TableCell data-f="kind" data-lab="Как вышли" className={cn(x.kind === 'stop' && posCls(-1), cellLab, mobCell)}>{idx.kinds[x.kind] || x.kind}</TableCell>
      {td('pnl', '$', x.pnl, money(x.pnl, 2))}
      {td('pct', '% маржи', x.pnl, money(x.pnl / POS.margin * 100, 2))}
      {td('mfe', 'МПП', x.mfe, money(x.mfe, 2))}
      {td('mae', 'МПУ', x.mae, money(x.mae, 2))}
      <TableCell data-f="hold" data-lab="Удержание" className={cn('text-right tabular-nums', cellLab, mobCell)}>{holdOf(x.exit_ms - x.entry_ms)}</TableCell>
      <TableCell data-f="lot2" data-lab="2-я часть" className={cn('text-right', cellLab, mobCell)}>{x.lots > 1 ? 'да' : 'нет'}</TableCell>
    </TableRow>
  );
});
const TrRow = memo(function TrRow({idx, x, sel}: {idx: any; x: Row; sel: boolean}) {
  const ix = (k: string) => idx.feats.indexOf(k);
  if (hasMp(idx)) return <BaseRow idx={idx} x={x} sel={sel} />;
  return (
    <TableRow data-i={x.i} data-cl={x.cluster} className={cn(x.i < NEW_I ? 'cursor-pointer' : 'opacity-80', sel && 'sel bg-hi', mobRow)} onClick={ev => openTrade(x.i, ev.currentTarget)} onPointerEnter={() => x.i < NEW_I && hoverOn(x.i, idx.v)} onPointerLeave={hoverOff} onPointerDown={() => x.i < NEW_I && prefetch(x.i, idx.v)}>
      <TableCell data-f="time" data-lab="Время (GMT+4)" title={x.live ? 'день без архива, заменится архивом ~11:00 GMT+4' : undefined} className={cn(cellLab, mobCell)}>{trDT(x.entry_ms)}</TableCell>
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
// TK-1125 UX: the opened trade's detail is one more table row right under the trade's row; the box has width 0 / min-width 100% so a fixed-size chart canvas never widens the table
const InlineRow = ({children}: {children: ReactNode}) => <TableRow data-f="inline" className="hover:bg-transparent mob:block"><TableCell colSpan={99} className="p-0 mob:block"><div id="tr-detail-box" className="w-0 min-w-full">{children}</div></TableCell></TableRow>;
function TradesTable({idx, sorted, open, sk, sd, onSort, rv, detail}: {idx: any; sorted: Row[]; open: number | null; sk: string; sd: string; onSort: (k: string) => void; rv: ReviewSet | null; detail: ReactNode}) {
  const cols: [string, string][] = rv ? [['time', 'Время (GMT+4)'], ['sym', 'Монета'], ['xk', 'Выход'], ['pnl', '$'], ['pct', '% маржи'], ['cls', 'Класс'], ['rv', 'Разбор']]
    : hasMp(idx) ? [['time', 'Время (GMT+4)'], ['sym', 'Монета'], ['ep', 'Вход'], ['xp', 'Выход (ср.)'], ['kind', 'Как вышли'], ['pnl', '$'], ['pct', '% маржи'], ['mfe', 'МПП'], ['mae', 'МПУ'], ['hold', 'Удержание'], ['lot2', '2-я часть']]
    : [['time', 'Время (GMT+4)'], ['sym', 'Монета'], ['ep', 'Вход'], ['xp', 'Выход (ср.)'], ['kind', 'Как вышли'], ['pnl', '$'], ['cl', 'Кластер'], ...TR_F.map(f => [f[0], f[1]] as [string, string])];
  const left = (k: string) => k === 'time' || k === 'sym' || k === 'kind' || k === 'xk' || k === 'cls' || k === 'rv';
  return (
    <Table data-trt="1">
      <TableHeader>
        <TableRow className="hover:bg-transparent mob:flex mob:flex-wrap mob:gap-x-3.5 mob:gap-y-1 mob:pb-2">
          {cols.map(([k, t]) => (
            <TableHead key={k} data-sort={k} title={MP_TIP[k]} onClick={() => k !== 'rv' && onSort(k)} className={cn('cursor-pointer select-none whitespace-normal', left(k) ? '' : 'text-right', 'mob:h-auto mob:p-0')}>{t + (sk === k ? (sd === 'a' ? ' ↑' : ' ↓') : '')}</TableHead>
          ))}
        </TableRow>
      </TableHeader>
      <TableBody>
        {sorted.map(x => <Fragment key={x.i}>{rv ? <RvRow x={x} rv={rv.trades[String(x.i)]} cls={rv.cls} sel={open === x.i} v={idx.v} /> : <TrRow idx={idx} x={x} sel={open === x.i} />}{open === x.i && detail ? <InlineRow>{detail}</InlineRow> : null}</Fragment>)}
      </TableBody>
    </Table>
  );
}

// минутки сделки: один файл на сделку, подгрузка по клику; запомненные не качаются повторно
// TK-758: в памяти — обещание (наведение, клик и соседи не качают один файл дважды) и готовые минутки (открытие из памяти — без кадра «загрузка минуток…»)
// TK-776 M2: каталог сделок — data/trades («Сделки») или data/runs/<метка>/trades (прогон «Конструктора», #trades/<метка>); ключ памяти — каталог + №
// В-341: a wick layer's table — one row per position episode (net flat to net flat); a row opens to its fills (the adds / reduces of the position), a fill opens its chart; every column sorts
function EpTable({idx, sorted, byI, open, sk, sd, onSort, detail}: {idx: any; sorted: Row[]; byI: Map<number, Row>; open: number | null; sk: string; sd: string; onSort: (k: string) => void; detail: ReactNode}) {
  const [ex, setEx] = useState<Set<number>>(() => new Set());
  const cols: [string, string, string][] = [['time', 'Открыта (GMT+4)', 'Время первой заявки позиции'], ['sym', 'Монета', ''], ['side', 'Сторона', 'Лонг или шорт'], ['close', 'Закрыта (GMT+4)', 'Время, когда позиция вернулась в ноль (или сменила знак)'],
    ['nf', 'Заявок', 'Сколько заявок (покупок / продаж) вошло в позицию; строка раскрывается'], ['maxsz', 'Макс. размер, $', 'Наибольший размер чистой позиции, $ номинала'], ['ep', 'Вход (средн.)', 'Средняя цена входа, взвешенная по количеству монет'],
    ['xp', 'Выход (средн.)', 'Средняя цена выхода, взвешенная по количеству монет'], ['kind', 'Как вышли', 'Выход последней заявки'], ['hold', 'Удержание', ''], ['pcap', '% капитала монеты', 'Чистый результат / капитал монеты (наибольшее число позиций одновременно × 500 $)'], ['pnl', '$', 'Чистый результат позиции, $ (сумма заявок)']];
  const left = (k: string) => k === 'time' || k === 'sym' || k === 'side' || k === 'close' || k === 'kind';
  const pc = (x: Row) => CAPS?.get(x.sym) ? money(x.pnl / CAPS.get(x.sym)! * 100, 2) : '—';
  const cell = (k: string, x: Row, sub: boolean) => {
    const t = (v: any, c = '') => <TableCell key={k} data-f={k} data-lab={cols.find(c => c[0] === k)?.[1]} className={cn(left(k) ? '' : 'text-right tabular-nums', c, cellLab, mobCell)}>{v}</TableCell>;
    switch (k) {
      case 'time': return t(<>{sub ? <span className="mr-1 text-muted-foreground">↳</span> : <span data-f="chev" className="mr-1 inline-block w-3 text-muted-foreground" onClick={x.nf > 1 ? ev => { ev.stopPropagation(); setEx(p => { const n = new Set(p); if (n.has(x.ep)) n.delete(x.ep); else n.add(x.ep); return n; }); } : undefined}>{x.nf > 1 ? (ex.has(x.ep) ? '▾' : '▸') : ''}</span>}{trDT(x.entry_ms)}</>);
      case 'sym': return t(x.sym.replace(/USDT$/, ''));
      case 'side': return t(x.lg ? 'лонг' : 'шорт');
      case 'close': return t(trDT(x.exit_ms));
      case 'nf': return t(sub ? '1' : ints(x.nf));
      case 'maxsz': return t(sub ? '' : ints(Math.round(x.maxsz)));
      case 'ep': return t(trPx(x.entry_px));
      case 'xp': return t(trPx(x.exit_px));
      case 'kind': return t((idx.kinds[x.kind] || x.kind) + (x.nforced ? ' · принудительно' : ''), x.kind === 'stop' || x.nstop ? posCls(-1) : '');
      case 'hold': return t(holdOf(x.exit_ms - x.entry_ms));
      case 'pcap': return t(pc(x), posCls(x.pnl));
      default: return t(money(x.pnl, 2), posCls(x.pnl));
    }
  };
  return (
    <Table data-trt="1" data-ep="1">
      <TableHeader>
        <TableRow className="hover:bg-transparent mob:flex mob:flex-wrap mob:gap-x-3.5 mob:gap-y-1 mob:pb-2">
          {cols.map(([k, t, tip]) => <TableHead key={k} data-sort={k} title={tip || undefined} onClick={() => onSort(k)} className={cn('cursor-pointer select-none whitespace-normal', left(k) ? '' : 'text-right', 'mob:h-auto mob:p-0')}>{t + (sk === k ? (sd === 'a' ? ' ↑' : ' ↓') : '')}</TableHead>)}
        </TableRow>
      </TableHeader>
      <TableBody>
        {sorted.flatMap(e => {
          const isOpen = ex.has(e.ep), single = e.nf === 1;
          const head = <TableRow key={'e' + e.ep} data-ep-row={e.ep} data-nf={e.nf} className={cn('cursor-pointer', (open != null && e.fills.includes(open)) && 'sel bg-hi', mobRow)}
            onClick={ev => openTrade(e.fills[0], ev.currentTarget)} onPointerEnter={() => hoverOn(e.fills[0], idx.v)} onPointerLeave={hoverOff}>{cols.map(c => cell(c[0], e, false))}</TableRow>;
          const kids = isOpen && !single ? e.fills.map((i: number) => byI.get(i)).filter(Boolean).map((f: Row) => <TableRow key={'f' + f.i} data-i={f.i} data-fill="1" className={cn('bg-muted/30 text-[13px]', mobRow)}>{cols.map(c => cell(c[0], {...f, ep: e.ep, nf: 1, nstop: f.kind === 'stop' ? 1 : 0}, true))}</TableRow>) : [];
          return [head, ...(open != null && e.fills.includes(open) && detail ? [<InlineRow key={'d' + e.ep}>{detail}</InlineRow>] : []), ...kids];
        })}
      </TableBody>
    </Table>
  );
}

export const tradesBase = (run?: string, per?: string) => (run ? `data/runs/${run}/trades` : perOf(per || TR_PER[0][0])[3]);
const minutesCache = new Map<string, Promise<Minutes>>(), minutesDone = new Map<string, Minutes>();
const mk = (i: number) => tradesBase(shared.state.run, shared.state.per) + '/' + i;
let TF = 'tk';                                           // выбранный таймфрейм переживает смену сделки; TK-1125 UX (owner: «на графике по дефолту сразу выбраны должны быть тики»): по умолчанию — тики для любого слоя (нет файла тиков — график остаётся на минутках с пометкой)
function loadMinutes(i: number, v: number): Promise<Minutes> {
  const k = mk(i), hit = minutesCache.get(k), sc = POS.scale;      // TK-861: размеры исполнений — в $ позиции прогона, с которого качаем (его плечо)
  if (hit) return hit;
  const p = fetch(`${k}.json?v=${v}`).then(async r => {
    if (!r.ok) throw new Error(`${i}.json: HTTP ${r.status}`);
    const m = decode(await r.json(), sc);
    minutesDone.set(k, m);
    return m;
  });
  minutesCache.set(k, p);
  p.catch(() => { minutesCache.delete(k); });      // сбой — следующая попытка качает заново
  return p;
}
const prefetch = (i: number, v: number) => { loadMinutes(i, v).catch(() => {}); };
// В-341: the minutes of a position episode = the minutes of all its fills merged into one chart (remembered per episode)
const epDone = new Map<string, Minutes>(), epKey = (ep: Row) => tradesBase(shared.state.run, shared.state.per) + ':' + ep.fills.join(',');
const loadEpMinutes = (ep: Row, v: number): Promise<Minutes> => Promise.all((ep.fills as number[]).map(i => loadMinutes(i, v))).then(ms => { const m = mergeMinutes(ms); epDone.set(epKey(ep), m); return m; });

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
const SHOW: Record<string, boolean> = {e1: true, e2: true, take: true, stop: true, rt: true, other: true, lv: true, ctr: true, bd: true, kal: true, sig: true, lim: true};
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
      {m.ctr ? btn('ctr', 'центр', c.ctr, m.ctr.v.length, (m.ctr.lab ? m.ctr.lab + ' ' : 'Живой центр движка (фильтр Калмана на последней цене, шаг 1 с, усиление 0,05; уровень, решённый на секунде, действует до следующей): та же линия, по которой движок ставил ступени и цель выхода. ') + 'Рисуется на окне сделки: 5 мин до входа … 2 мин после выхода.') : null}
      {m.bd ? btn('bd', 'диапазоны', c.band, m.bd.armed, m.bd.lab + ' Покупки — ниже центра, продажи — выше; ступень этой сделки толще и подписана' + (m.bd.kind === 'P' ? ', лестница этой сделки ярче. Число на кнопке — лестниц в окне сделки.' : '. Число на кнопке — секунды окна, в которые ступени стояли.')) : null}
      {m.kal ? btn('kal', 'Калман', c.kal, m.kal.length, 'Живой центр Калмана движка: линия по точкам [время, цена] файла сделки.') : null}
      {m.sigs ? btn('sig', 'сигнал', c.sig, m.sigs.filter(q => q.kind !== 'disarm').length, 'Вертикаль «сигнал» — момент, когда сигнал сработал (arm); бледная пунктирная «снят» — сигнал снят (disarm). Время GMT+4.') : null}
      {m.lims ? btn('lim', 'лимитки', c.buy, m.lims.length, 'Лимитные заявки: отрезок от выставления до снятия по своей цене, зелёные — на покупку, красные — на продажу; сплошной — исполнена, пунктир — нет; кружок — где исполнена; точка слева — где выставлена. Наведи курсор на отрезок — ступень и времена.') : null}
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
        <TooltipTrigger asChild>{it('be', c.be, 'безубыток', beOf(x), false, BE_TIP)}</TooltipTrigger>
        <TooltipContent className="max-w-[300px]">{BE_TIP}</TooltipContent>
      </Tooltip>
      {it('level', 'var(--mfg)', 'уровень', x.lvl, true)}
    </div>
  );
}

function Detail({idx, x, ep, rv, dark, nav, fs, setFs}: {idx: any; x: Row; ep?: Row; rv?: Rv; dark: boolean; nav: {pos: number; total: number; go: (d: number) => void; at: (d: number) => number | null}; fs: boolean; setFs: (v: boolean) => void}) {
  const [, bump2] = useState(0), show = SHOW;
  const [tf, setTf] = useState(TF), [reset, setReset] = useState(0), [mins, setMins] = useState<Minutes | null>(() => ep ? epDone.get(epKey(ep)) ?? null : minutesDone.get(mk(x.i)) ?? null), [err, setErr] = useState('');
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
  const mt = useMemo(() => mins && !ep ? tradeMetrics(mins, x.pnl, (1 - x.be_px / x.entry_px) * stake(), !!x.lg) : null, [mins, x]);      // комиссии сделки — из безубытка: be = вход × (1 − комиссии / ставка)
  useEffect(() => {
    let live = true;
    const near = () => { for (const d of [1, -1, 2]) { const y = nav.at(d); if (y != null) prefetch(y, idx.v); } };      // TK-758: соседи по таблице — заранее (← → на полном экране, клик по соседней строке)
    if (ep) {
      if (epDone.has(epKey(ep))) { near(); return; }
      setMins(null); setErr('');
      loadEpMinutes(ep, idx.v).then(m => { if (live) { setMins(m); near(); } }).catch(e => { if (live) setErr(String(e.message || e)); });
      return () => { live = false; };
    }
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
    <Button size="icon" variant="outline" data-nav={d < 0 ? 'prev' : 'next'} aria-label={label} title={label + ' (' + (fs ? (d < 0 ? '←' : '→') : (d < 0 ? '↑' : '↓')) + ')'} disabled={dis} className="h-8 w-8 shrink-0 text-lg leading-none mob:h-10 mob:w-10" onClick={() => nav.go(d)}>{d < 0 ? '‹' : '›'}</Button>);
  // TK-752: вся шапка графика — одна строка (на 390 переносится): [‹ N из M ›] заголовок · таймфреймы · ⌖ ⤢ · кнопки заявок и значения линий · ×; TK-753: 1с / 10с / тики — одна кнопка-меню (на 390 во второй строке, шапка по-прежнему две строки)
  return (
    <Card id="tr-detail" data-i={x.i} data-fs={fs ? '1' : '0'} className={cn('my-2 shadow-sm', fs && 'fixed inset-0 z-50 m-0 overflow-y-auto rounded-none border-0')}>
      <CardHeader data-f="toolbar" className={cn("relative items-center gap-x-1.5 gap-y-1.5 pb-0", fs && "pr-9")}>
        <div data-f="nav" className="inline-flex items-center gap-1.5 mob:order-0">{navBtn(-1, 'предыдущая сделка', nav.pos <= 0)}<span data-f="navpos" className="min-w-[64px] text-center text-[13px] tabular-nums">{nav.pos >= 0 ? `${nav.pos + 1} из ${nav.total}` : '—'}</span>{navBtn(1, 'следующая сделка', nav.pos < 0 || nav.pos >= nav.total - 1)}</div>
        <CardTitle data-f="title" className="whitespace-nowrap mob:order-1 mob:min-w-0 mob:flex-1 mob:basis-0 mob:truncate mob:text-[13px]">{x.sym.replace(/USDT$/, '')}{x.sym.endsWith('USDT') ? <span className="mob:hidden">USDT</span> : null}{` · ${trDT(x.entry_ms)}`}{ep && ep.nf > 1 ? <span data-f="nf" className="ml-2 text-xs font-normal text-muted-foreground">{`${ints(ep.nf)} заявок`}</span> : null}</CardTitle>
        <div className="relative mob:order-4" data-tfmenu="1">      {/* TK-753: 1с / 10с / тики — одна кнопка-меню (8 кнопок не влезали в шапку); на 390 — во второй строке, чтобы шапка осталась в две */}
          <Button size="sm" variant={wantBook ? 'default' : 'outline'} data-tf-group="tick" aria-haspopup="menu" aria-expanded={menu} aria-pressed={wantBook} title="Короче минуты: 1 с, 10 с, тики (Binance)" className="h-7 min-w-5 px-0.5 text-xs tracking-tighter mob:h-8 mob:min-w-7 mob:px-1 mob:tracking-normal" onClick={() => setMenu(m => !m)}>{TFS.find(t => t[0] === tf && isTick(t[0]))?.[1] ?? 'тики'}<span aria-hidden className="ml-0.5 text-[9px] leading-none">▾</span></Button>
          {menu ? <div role="menu" data-f="tfmenu" className="absolute left-0 top-full z-30 mt-1 flex flex-col gap-1 rounded-md border bg-popover p-1 shadow-md">
            {TFS.filter(t => isTick(t[0])).map(([k, t]) => <Button key={k} role="menuitem" size="sm" variant={tf === k ? 'default' : 'outline'} data-tf={k} aria-pressed={tf === k} className="h-7 min-w-12 px-2 text-xs mob:h-8" onClick={() => { TF = k; setTf(k); setMenu(false); }}>{t}</Button>)}
          </div> : null}
        </div>
        <div role="group" aria-label="Таймфрейм" className="inline-flex gap-0.5 mob:order-2" data-tfs="1">
          {TFS.filter(t => !isTick(t[0])).map(([k, t]) => (
            <Button key={k} size="sm" variant={tf === k ? 'default' : 'outline'} data-tf={k} aria-pressed={tf === k} className="h-7 min-w-5 px-0.5 text-xs tracking-tighter mob:h-8 mob:min-w-7 mob:px-1 mob:tracking-normal" onClick={() => { TF = k; setTf(k); }}>{t}</Button>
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
        {rv ? <div data-f="rv-text" className="mb-2 border-l-[3px] border-primary bg-muted/50 px-3 py-2 text-[13.5px] leading-snug">
          <b>{`${x.sym.replace(/USDT$/, '')} · ${trDT(x.entry_ms)} · ${XK_RU[rv.xk] || rv.xk} · ${money(x.pnl, 2)} $ (${money(pctOf(x.pnl), 2)} %)`}</b>
          <div>{rv.t}</div>
        </div> : null}
        {wantBook && !gotBook ? <div data-f="book-status" className="mb-1.5 text-[12px] text-muted-foreground">{berr ? 'тики не загрузились: ' + berr : book === 'none' ? 'тиков нет: для этой сделки файл не построен' : 'загрузка тиков…'}</div> : null}
        {mins ? <TradeChart key={x.i} x={x as any} minutes={mins} book={gotBook ? (book as Book) : null} tf={ctf} dark={dark} resetKey={reset} show={{...show}} tall={fs} />
          : <div className="my-4 text-[13px] text-muted-foreground" data-f="chart">{err ? 'минутки не загрузились: ' + err : 'загрузка минуток…'}</div>}
        {mins && !ep ? <Fills ords={mins.ords} pnl={x.pnl} fees={(1 - x.be_px / x.entry_px) * stake()} lg={!!x.lg} /> : null}
        {ep ? null : <Metrics pnl={x.pnl} mt={mt} mfe={x.mfe} mae={x.mae} />}
        {mins && !ep ? <Review dg={mins.dg} /> : null}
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

// TK-805 + В-341: ONE filter bar — month, result ±, side, exit kind, forced close, coin (searchable multi-select), date range, «сбросить»; a count beside every option (the trades left by the other filters); the summary line counts the rows shown (episodes in a wick layer)
function Filters({rows, rvm, rv, f, set, wk, kinds, caps, ep, lead}: {rows: Row[]; rvm: RvMap; rv: ReviewSet | null; f: Flt; set: (f: Flt) => void; wk: boolean; kinds: Record<string, string>; caps: Map<string, number> | null; ep: boolean; lead?: ReactNode}) {
  const cnt = (k: keyof Flt, v: any) => rows.filter(x => pass({...f, [k]: v}, x, rvm?.get(x.i))).length;
  const months = [...new Set(rows.map(x => monthOf(x, rvm?.get(x.i))))].sort((a, b) => a - b);
  const xks = ['stop', 'rt', 'trail', 'take', 'other'].filter(k => k === f.x || rows.some(x => xkOf(x, rvm?.get(x.i)) === k));
  const kks = Object.keys(kinds).filter(k => k === f.k || rows.some(x => x.kind === k));
  // TK-1125 UX (owner: «верхняя навигация хуета»): every filter is one compact drop-down in the one row (label, value, the trades left by the other filters beside each option); a filter with nothing to choose is not shown
  const short: Record<string, string> = {fc: 'Принуд.'}, FLT_W: Record<string, string> = {m: 'w-[96px]', s: 'w-[84px]', side: 'w-[104px]', k: 'w-[112px]', x: 'w-[112px]', fc: 'w-[112px]'};
  const grp = (lab: string, key: keyof Flt, opts: [any, string][]) => opts.length < 2 ? null : (
    <select data-flt={key} data-f={'flt-' + key} aria-label={lab} title={lab} className={cn('h-8 rounded-md border bg-card px-1.5 text-[13px]', FLT_W[key] || 'w-[110px]', f[key] !== FLT0[key] && 'border-primary')} value={String(f[key])}
      onChange={e => { const o = opts.find(q => String(q[0]) === e.target.value); if (o) set({...f, [key]: o[0]}); }}>
      {opts.map(([v, t]) => <option key={String(v)} value={String(v)}>{v === FLT0[key] ? `${short[key] || lab}: все` : `${t} · ${cnt(key, v)}`}</option>)}
    </select>);
  const byCoin = new Map<string, number>();
  rows.forEach(x => { if (pass(f, x, rvm?.get(x.i), 'coins')) byCoin.set(x.sym, (byCoin.get(x.sym) || 0) + 1); });
  const coinList: [string, number][] = [...new Set(rows.map(x => x.sym))].sort().map(s => [s, byCoin.get(s) || 0]);
  const sel = rows.filter(x => pass(f, x, rvm?.get(x.i))), a = agg(sel);
  const stops = sel.filter(x => x.kind === 'stop' || (x.nstop || 0) > 0), sst = stops.reduce((z, x) => z + x.pnl, 0);
  const syms = new Set(sel.map(x => x.sym)), cap = caps ? [...syms].reduce((z, s) => z + (caps.get(s) || 0), 0) : 0;
  const dirty = JSON.stringify(f) !== JSON.stringify(FLT0);
  const days = rows.map(dayOf).sort(), d0 = days[0] || '', d1 = days[days.length - 1] || '';
  return (
    <Card className="mt-2" data-f="flt">
      <CardContent className="p-2.5 text-[13px]">
        <div className="flex flex-wrap items-center gap-x-2 gap-y-1.5">
          {lead}
          {grp('Месяц', 'm', [[0, 'все'], ...months.map(m => [m, monthName(m)] as [number, string])])}
          {grp('Итог', 's', [['', 'все'], ['+', '+'], ['-', '−']])}
          {wk ? grp('Сторона', 'side', [['', 'все'], ['l', 'лонг'], ['s', 'шорт']]) : null}
          {wk ? grp('Выход', 'k', [['', 'все'], ...kks.map(k => [k, kinds[k]] as [string, string])]) : grp('Выход', 'x', [['', 'все'], ...xks.map(k => [k, XK_RU[k]] as [string, string])])}
          {wk ? grp('Принудительное закрытие', 'fc', [['', 'все'], ['y', 'да'], ['n', 'нет']]) : null}
          {rv ? <label className="inline-flex items-center gap-1"><span className="text-muted-foreground">Класс минуса</span>
            <select data-flt="c" className="h-8 max-w-[260px] rounded-md border bg-card px-1.5 text-[13px]" value={f.c} onChange={e => set({...f, c: e.target.value})}>
              <option value="">все</option>
              <option value="+">{`плюс или ноль · ${cnt('c', '+')}`}</option>
              {Object.entries(rv.cls).map(([k, t]) => <option key={k} value={k}>{`${k} — ${t} · ${cnt('c', k)}`}</option>)}
            </select></label> : null}
          <CoinPick coins={coinList} sel={f.coins} onChange={c => set({...f, coins: c})} />
          <DateRange f={f} set={set} d0={d0} d1={d1} />
          {dirty ? <Button size="sm" variant="outline" data-flt="reset" title="Сбросить все фильтры" aria-label="сбросить" className="h-8 w-8 px-0" onClick={() => set(FLT0)}>✕</Button> : null}
        </div>
      </CardContent>
    </Card>
  );
}

// TK-1125 UX: the date range is one button («Даты» / «18.12 – …») with the two inputs in a drop-down, like the coin pick: the filter row stays one row
function DateRange({f, set, d0, d1}: {f: Flt; set: (f: Flt) => void; d0: string; d1: string}) {
  const [open, setOpen] = useState(false), ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const h = (e: MouseEvent) => { if (ref.current && !ref.current.contains(e.target as Node)) setOpen(false); };
    document.addEventListener('mousedown', h);
    return () => document.removeEventListener('mousedown', h);
  }, [open]);
  const dm = (d: string) => d ? d.slice(8, 10) + '.' + d.slice(5, 7) : '…', on = !!(f.from || f.to);
  const inp = (key: 'from' | 'to', lab: string) => <label className="flex items-center justify-between gap-2"><span className="text-muted-foreground">{lab}</span>
    <input data-flt={key} type="date" min={d0} max={d1} className="h-8 rounded-md border bg-card px-1.5 text-[13px]" value={f[key]} onChange={e => set({...f, [key]: e.target.value})} /></label>;
  return (
    <div ref={ref} className="relative inline-flex" data-flt="dates">
      <button type="button" className={chip(on)} aria-expanded={open} title="Диапазон дат открытия (GMT+4)" onClick={() => setOpen(!open)}>{on ? `${dm(f.from)} – ${dm(f.to)}` : 'Даты'} ▾</button>
      {open ? <div className="absolute left-0 top-10 z-30 flex w-56 flex-col gap-2 rounded-md border bg-card p-2 text-[13px] shadow-lg">{inp('from', 'С')}{inp('to', 'по')}
        <button type="button" className={chip(false)} onClick={() => set({...f, from: '', to: ''})}>очистить</button></div> : null}
    </div>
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
  if (!TR_VIS.some(p => p[0] === S.per)) S.per = TR_VIS[0][0];      // TK-767: старые хеши #trades/main/… — к набору d30
  const tbase = tradesBase(S.run, S.per);
  useEffect(() => {
    const w = window as any, pre: Promise<any> | undefined = w.P42TradesIdxBase === tbase ? w.P42TradesIdx : undefined;      // TK-758: опись уже качается мостом страницы (tk741_trades.js) вместе с приложением
    w.P42TradesIdx = undefined;
    setIdx(null); setErr('');
    let live = true;
    (pre || fetch(tbase + '/index.json', {cache: 'no-cache'}).then(r => { if (!r.ok) throw new Error('index.json: HTTP ' + r.status); return r.json(); }))
      .then(x => { if (live) setIdx(x); }).catch(e => { if (live) setErr(String(e.message || e)); });
    return () => { live = false; };
  }, [tbase]);
  const base: Row[] = useMemo(() => { if (idx) setLev(idx.lev); return idx ? idx.trades.map((a: any[]) => rowOf(idx.cols, a)) : []; }, [idx]);      // TK-861: плечо прогона — до пересчёта строк в $
  // В-341: a wick layer's trade = one position episode (Rust: `alpha-wick equity` writes the episodes, the app only shows them); the fills stay in `base` and open from the expanded episode
  const epRows: Row[] | null = useMemo(() => {
    if (!idx || !idx.episodes) return null;
    const ec: string[] = idx.episodes.cols;
    return idx.episodes.rows.map((a: any[]) => { const R: Row = {}; ec.forEach((c, k) => { R[c] = a[k]; }); return {i: R.fills[0], ep: R.ep, per: 'C5N', sym: R.sym, lg: R.lg, entry_ms: R.open_ms, exit_ms: R.close_ms, nf: R.nf, maxsz: R.maxsz, entry_px: R.avg_in, exit_px: R.avg_out, pnl: usd(R.pnl), kind: R.kind, nforced: R.n_forced, nstop: R.n_stop, fills: R.fills, cluster: 0, lots: R.nf}; });
  }, [idx]);
  const {doc: eqDoc, err: eqErr} = useEqDoc(tbase, idx?.v, idx?.eq);
  const [tab, setTab] = useState<'all' | 'coins' | 'eq'>('all'), [fltC, setFltC] = useState<Flt>(FLT0), [eqCoins, setEqCoins] = useState<string[]>([]);      // В-341: three tabs — all trades (own filters), per coin (own filters), equity (its own coin pick)
  // TK-805: подписи вкладок периодов — даты первой–последней сделки · число; другой период — по его index.json (качается один раз)
  const [labs, setLabs] = useState<Record<string, string>>({});
  useEffect(() => {
    if (S.run) return;
    let live = true;
    if (idx && base.some(x => perOf(S.per)[2].includes(x.per))) setLabs(l => ({...l, [S.per]: perLabel(base, perOf(S.per))}));      // подпись своего периода помнится: после смены вкладки не ждёт загрузки
    for (const [k, , , dir] of TR_VIS) if (k !== S.per && !labs[k]) fetch(dir + '/index.json', {cache: 'no-cache'}).then(r => r.ok ? r.json() : null).then(j => { if (live && j) setLabs(l => ({...l, [k]: perLabel(j.trades.map((a: any[]) => rowOf(j.cols, a)), perOf(k))})); }).catch(() => {});
    return () => { live = false; };
  }, [tbase, base]);
  const [rv, setRv] = useState<ReviewSet | null>(null), [flt, setFlt] = useState<Flt>(FLT0);
  useEffect(() => {      // TK-805: «Разбор» набора — review.json рядом с index.json; нет файла или не тот набор — без класса и текста
    setRv(null); setFlt(FLT0);
    if (!idx || S.run || !perOf(S.per)[4].rv) return;
    let live = true;
    fetch(`${tbase}/review.json?v=${idx.v}`, {cache: 'no-cache'}).then(r => r.ok ? r.json() : null).then(j => { if (live && reviewFits(j, base)) setRv(j); }).catch(() => {});
    return () => { live = false; };
  }, [idx, base]);
  const rvm: RvMap = useMemo(() => rv ? new Map(Object.entries(rv.trades).map(([k, v]) => [Number(k), v] as [number, Rv])) : null, [rv]);
  const [SW, setSW] = useState<any>(null), [sw, setSw] = useState<Sw | null>(null);
  useEffect(() => {
    setSW(null); setSw(null);
    if (!idx || S.run || !perOf(S.per)[4].sw) return;      // TK-805: у периода без sw.json — без запроса; TK-776 M2: у прогона «Конструктора» (data/runs/<метка>/trades) sw.json нет — без запроса (404 в консоли)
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
  useLayoutEffect(() => {      // TK-1125 UX: the row the owner clicked (or the arrow key moved to) keeps its screen position when the detail above it collapses; a row too close to the bottom edge (or above the top) is brought to 90 px from the top
    const a = anchor; anchor = null;
    const det = document.getElementById('tr-detail');
    if (S.open !== wasOpen.current && !fs) {
      if (a) {
        const el = a.el && a.el.isConnected ? a.el : a.sel ? document.querySelector(a.sel) : null;
        if (el) {
          let d = el.getBoundingClientRect().top - a.top; if (Math.abs(d) > 1) window.scrollBy(0, d);
          if (S.open != null) { d = el.getBoundingClientRect().top; if (d < 60 || d > window.innerHeight - 220) window.scrollBy(0, d - 90); }
        }
      } else if (det) {      // opened by the link #trades/<layer>/<cl>/<i> (or back / forward): the row of the opened trade to 90 px from the top
        const row = det.closest('tr')?.previousElementSibling; if (row) window.scrollBy(0, row.getBoundingClientRect().top - 90);
      }
    }
    if (S.open == null || det) wasOpen.current = S.open;      // while the table is still loading the open trade has no detail yet: keep the change pending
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
  useEffect(() => {      // TK-1125 UX: ↑ / ↓ — previous / next trade of the table while a trade is open (not in a field, not with a modifier; the detail's × gives the arrows back to the page scroll)
    const kd = (e: KeyboardEvent) => {
      if ((e.key !== 'ArrowUp' && e.key !== 'ArrowDown') || e.altKey || e.ctrlKey || e.metaKey || e.shiftKey || shared.state.open == null) return;
      const t = e.target as HTMLElement | null;
      if (t && /^(input|textarea|select|button)$/i.test(t.tagName)) return;
      goRef.current(e.key === 'ArrowUp' ? -1 : 1); e.preventDefault();
    };
    window.addEventListener('keydown', kd);
    return () => window.removeEventListener('keydown', kd);
  }, []);
  if (!idx) return <div className="my-4 text-[13px] text-muted-foreground"><div className="flex flex-wrap items-baseline justify-between gap-x-2.5 gap-y-1"><h2 className="text-xl font-bold tracking-tight text-foreground">Сделки</h2><span className="text-xs">{sub()}</span></div><div className="mt-4">{err ? 'не загрузилось: ' + err : 'загрузка…'}</div></div>;
  const unit: Row[] = epRows || rows, per = unit.filter(x => perOf(S.per)[2].includes(x.per)), flr = per.filter(x => pass(flt, x, rvm?.get(x.i))), view = S.cl ? flr.filter(x => x.cluster === S.cl) : flr;
  if (S.open != null && !rows.some(r => r.i === S.open)) S.open = null;
  const open = S.open != null ? rows.find(r => r.i === S.open) : null;
  CAPS = capOf(eqDoc, idx.eq);
  const sorted = sortRows(idx, view, sk, sd, rvm), byI = new Map(rows.map(x => [x.i, x] as [number, Row]));
  const navRows: Row[] = sorted, tabbed = !!epRows, tb = tabbed ? tab : 'all';      // order of the table = order of the full-screen steps (a position = one step)
  const openEp: Row | undefined = open && epRows ? epRows.find(e => e.fills.includes(open.i)) : undefined;
  const xOpen: Row | null = !open ? null : openEp ? {...open, i: openEp.i, entry_ms: openEp.entry_ms, exit_ms: openEp.exit_ms, entry_px: openEp.entry_px, exit_px: openEp.exit_px, be_px: openEp.entry_px * open.be_px / open.entry_px, pnl: openEp.pnl, kind: openEp.kind, nf: openEp.nf, lg: openEp.lg} : open;
  const perC = per.filter(x => pass(fltC, x, rvm?.get(x.i))), coinsC = new Set(perC.map(x => x.sym)).size;
  const eqList: [string, number][] = [...new Set(per.map(x => x.sym))].sort().map(c => [c, per.filter(x => x.sym === c).length]);
  const pos = open ? navRows.findIndex(r => r.i === open.i || (r.fills && r.fills.includes(open.i))) : -1;
  const rowSel = (r: Row) => tabbed ? `tr[data-ep-row="${r.ep}"]` : `tr[data-i="${r.i}"]`;
  goRef.current = d => {
    const j = pos + d; if (!(pos >= 0 && j >= 0 && j < navRows.length)) return;
    const cur = document.querySelector(rowSel(navRows[pos]));
    anchor = cur ? {sel: rowSel(navRows[j]), top: cur.getBoundingClientRect().top} : null;
    update({open: navRows[j].i});
  };
  atRef.current = d => { const j = pos + d; return pos >= 0 && j >= 0 && j < navRows.length ? navRows[j].i : null; };
  // TK-1125 UX (owner: «верхняя навигация хуета»): ONE row — layer, tabs, filters (period = month and date range), then reset; the long subtitle is the layer select's tooltip (it stays in the DOM as #tr-sub for the checks)
  const subTxt = sub(idx);
  const layerSel = S.run && !isWk(S.run)
    ? <span id="tr-run" data-run={S.run} className="text-[13px] text-muted-foreground">прогон {S.run} · <a className="underline" href="#trades/d30/0" onClick={() => update({run: '', open: null, cl: 0})}>к «Сделкам»</a></span>
    : <select id="tr-strategy" data-sel="strategy" aria-label="Слой" title={subTxt} className="h-8 w-[190px] max-w-full rounded-md border bg-card px-2 text-[13px]" value={S.run || S.per}
      onChange={e => { const k = e.target.value; update(isWk(k) ? {run: k, open: null, cl: 0} : {run: '', per: k, open: null, cl: 0}); }}>
      <optgroup label="Текущая: фитили">{CUR_RUNS.map(r => <option key={r[0]} value={r[0]}>{r[1]}</option>)}</optgroup>
      <optgroup label="Старые опыты фитилей">{OLD_RUNS.map(r => <option key={r[0]} value={r[0]}>{r[1]}</option>)}</optgroup>
      <optgroup label="Пробои (c5n)">{TR_VIS.map(p => <option key={p[0]} value={p[0]}>{p[0] === S.per && !S.run ? perLabel(base, p) : labs[p[0]] || p[1]}</option>)}</optgroup>
    </select>;
  const tabsEl = tabbed ? <div id="tr-tabs" role="tablist" className="inline-flex gap-1">
    {([['all', 'Сделки', ints(view.length)], ['coins', 'Монеты', ints(coinsC)], ...(idx.eq ? [['eq', 'Эквити', '']] : [])] as [string, string, string][]).map(([k, t, n]) =>
      <Button key={k} role="tab" size="sm" variant={tb === k ? 'default' : 'outline'} className="h-8" aria-selected={tb === k} data-tab={k} data-n={n || undefined} onClick={() => { setTab(k as 'all' | 'coins' | 'eq'); if (S.open != null) update({open: null}); }}>{t}{n ? <span className="ml-1.5 tabular-nums opacity-80">{n}</span> : null}</Button>)}
  </div> : null;
  const lead = <>{layerSel}{tabsEl}<span id="tr-sub" className="sr-only">{subTxt}</span></>;
  const detailEl = xOpen ? <Detail key={xOpen.i} idx={idx} x={xOpen} ep={openEp} rv={rvm?.get(xOpen.i)} dark={dark} nav={{pos, total: navRows.length, go: d => goRef.current(d), at: d => atRef.current(d)}} fs={fs} setFs={setFs} /> : null;
  return (
    <TooltipProvider delayDuration={250}>
      {SW && sw ? <Switches SW={SW} s={sw} set={v => { setSw(v); update({open: null}); }} rows={per} base={base} /> : null}
      {tb === 'all' ? <>
        <Filters rows={per} rvm={rvm} rv={rv} f={flt} wk={isWk(S.run)} kinds={idx.kinds || {}} caps={CAPS} ep={tabbed} lead={lead} set={v => { setFlt(v); if (S.open != null) update({open: null}); }} />
        {tabbed ? null : <Card className="mt-5"><CardContent><Summary idx={idx} rows={flr} cl={S.cl} /></CardContent></Card>}
        {tabbed ? null : idx.eq ? <CoinEquity eq={idx.eq} dark={dark} doc={eqDoc} err={eqErr} coins={[]} /> : null}
        <Card className="mt-5">
          {tabbed && !S.cl ? null : <CardHeader>
            <CardTitle>{S.cl ? `К${S.cl} · ${idx.clusters.find((c: any) => c.id === S.cl).name}` : 'Все сделки'}</CardTitle>
            {tabbed ? null : <span id="tr-cnt" className="text-xs text-muted-foreground">{`${ints(view.length)} сделок`}</span>}
          </CardHeader>}
          <CardContent className={tabbed ? 'pt-4' : undefined}>
            {epRows ? <EpTable idx={idx} sorted={sorted} byI={byI} open={S.open} detail={detailEl} sk={sk} sd={sd} onSort={k => { if (sk === k) setSd(sd === 'a' ? 'd' : 'a'); else { setSk(k); setSd(k === 'sym' || k === 'kind' || k === 'side' ? 'a' : 'd'); } }} /> : <TradesTable idx={idx} sorted={sorted} open={S.open} detail={detailEl} sk={sk} sd={sd} rv={rv}
              onSort={k => { if (sk === k) setSd(sd === 'a' ? 'd' : 'a'); else { setSk(k); setSd(k === 'sym' || k === 'kind' ? 'a' : 'd'); } }} />}
          </CardContent>
        </Card>
      </> : null}
      {tb === 'coins' ? <>
        <Filters rows={per} rvm={rvm} rv={rv} f={fltC} wk={isWk(S.run)} kinds={idx.kinds || {}} caps={CAPS} ep={tabbed} lead={lead} set={setFltC} />
        <Card className="mt-5"><CardContent className="pt-4"><CoinsTable rows={perC} doc={eqDoc} eq={idx.eq} caps={CAPS} /></CardContent></Card>
      </> : null}
      {tb === 'eq' && idx.eq ? <>
        <Card className="mt-2" data-f="flt"><CardContent className="flex flex-wrap items-center gap-x-2 gap-y-1.5 p-2.5 text-[13px]">{lead}<CoinPick coins={eqList} sel={eqCoins} onChange={setEqCoins} /></CardContent></Card>
        <Card className="mt-5"><CardContent className="pt-4"><CoinEquity eq={idx.eq} dark={dark} doc={eqDoc} err={eqErr} coins={eqCoins} /></CardContent></Card>
      </> : null}
    </TooltipProvider>
  );
}
