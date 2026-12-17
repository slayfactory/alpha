// TK-771: «Исполнения» — таблица под графиком: каждое исполнение сделки (время · что · цена · доля ставки · $ части после комиссий); строки выходов в сумме дают P&L сделки.
import {Table, TableBody, TableCell, TableHead, TableHeader, TableRow} from '@/components/ui/table';
import {stake} from '@/lib/metrics';
import {POS} from '@/lib/position';
import {fillRows, fmtSec, stopInfo, type Ord} from '@/lib/orders';
import {money, num, trPxF} from '@/lib/fmt';

export function Fills({ords, pnl, fees, lg}: {ords: Ord[]; pnl: number; fees: number; lg?: boolean}) {
  const {rows, sum} = fillRows(ords, fees, stake(), lg), stops = stopInfo(ords), ok = Math.abs(sum - pnl) <= 0.01 * POS.scale;      // допуск — 1 цент движка в $ позиции
  if (!rows.length) return null;
  const same = stops.length > 1 && stops.every(s => s.px === stops[0].px && s.hit === stops[0].hit);      // обе части на одной цене и с одним исходом — одна строка
  const sl = (same ? [stops[0]] : stops).map(s => `${stops.length > 1 && !same ? `лот ${s.lot + 1}: ` : ''}${trPxF(s.px)}${s.last !== s.px ? ' → ' + trPxF(s.last) : ''} — ${s.hit ? 'сработал' : 'не сработал'}`);
  const cell = 'px-1.5 py-1 mob:px-1';
  return (
    <div data-f="fills" data-ok={ok ? '1' : '0'} data-sum={sum.toFixed(4)} className="mt-3 rounded-md border text-xs">
      <div className="px-2.5 pb-0.5 pt-1.5 text-[13px] font-semibold">Исполнения</div>
      <Table className="mob:table text-xs">
        <TableHeader className="mob:table-header-group">
          <TableRow className="hover:bg-transparent mob:table-row">
            {['Время (GMT+4)', 'Что', 'Цена', 'Доля, %', '$'].map((t, k) => <TableHead key={t} className={`h-7 text-xs ${k >= 2 ? 'text-right' : ''} ${cell}`}>{t}</TableHead>)}
          </TableRow>
        </TableHeader>
        <TableBody className="mob:table-row-group">
          {rows.map((r, k) => (
            <TableRow key={k} data-fill={r.entry ? 'in' : 'out'} className="mob:table-row">
              <TableCell className={`${cell} whitespace-nowrap`}>{fmtSec(r.t)}</TableCell>
              <TableCell className={`${cell} whitespace-normal`}>{r.what}</TableCell>
              <TableCell className={`${cell} text-right`}>{trPxF(r.px)}</TableCell>
              <TableCell className={`${cell} text-right`}>{num(r.share, 1)}</TableCell>
              <TableCell data-v="usd" className={`${cell} text-right`}>{r.usd == null ? '—' : money(r.usd, 3)}</TableCell>
            </TableRow>
          ))}
          <TableRow data-f="fills-sum" className="border-b-0 font-semibold hover:bg-transparent mob:table-row">
            <TableCell className={cell} colSpan={4}>Итого</TableCell>
            <TableCell data-v="sum" className={`${cell} text-right`}>{money(sum, 3)}</TableCell>
          </TableRow>
        </TableBody>
      </Table>
      {sl.length ? <div data-f="stop-line" className="border-t px-2.5 py-1.5">Стоп: {sl.join('; ')}</div> : null}
    </div>
  );
}
