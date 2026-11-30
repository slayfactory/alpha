// TK-748 / TK-752: разбор уровня сетапа под графиком — строки `dg` файла сделки (TK-747: пивоты, основной / внутренний, возраст, тик и допуск, касание, проторговка), одна строка на запись;
// владелец сверяет правила по ним. Один раскрываемый блок «Статус»: закрыт — одна строка-итог, открыт — все строки в две колонки (подпись | значение). Состояние (открыт / закрыт) помнится
// при смене сделки и на полном экране. Правило выключено (в файле у строки нет значений) — «не используется», не прочерки.
// Есть только у сделок, посчитанных с ключом `lm` (v1); у прежних наборов блока нет.
import {useState} from 'react';
import type {Dg} from '@/lib/orders';
import {fmtMin, fmtMs} from '@/lib/orders';
import {cn} from '@/lib/utils';
import {num, trPx} from '@/lib/fmt';

const has = (v: string | undefined) => v != null && v !== '';
const n1 = (v: string | undefined, d: number) => has(v) ? num(Number(v), d) : null;
const tm = (v: string | undefined) => has(v) ? fmtMin(Number(v)) : null;
const tms = (v: string | undefined) => has(v) ? fmtMs(Number(v)) : null;
const e8 = (v: string | undefined) => !has(v) ? null : Number(v) === 0 ? '0' : trPx(Number(v) / 1e8);
const NOT_USED = 'не используется';

// фрагмент «текст со значением»: пропускается, если значения нет (никаких «—»); строка без фрагментов — «не используется»
type Frag = string | null;
const join = (fr: Frag[]) => { const a = fr.filter((x): x is string => x != null); return a.length ? a.join(', ') : NOT_USED; };
const w = (v: string | null | undefined, f: (s: string) => string): Frag => v == null || v === '' ? null : f(v);

export function lineOf(r: Dg): [string, string] {
  const k = r.kv;
  switch (r.role) {
    case 'touch': return ['пивот ' + trPx(r.px), join([`бар ${fmtMin(r.a as number)}`, w(tm(k.extremum_ms), s => `экстремум ${s}`), w(tm(k.confirm_ms), s => `подтверждён ${s}`)])];
    case 'main_pierce': return ['основной ' + trPx(r.px), join([w(k.pierce_minutes, s => `проколов ${s} мин`), w(e8(k.max_wick_e8), s => `наибольший фитиль ${s}`)])];
    case 'inner': return ['внутренний ' + trPx(r.px), join([w(k.pierce_minutes, s => `проколов ${s} мин`), w(e8(k.max_wick_e8), s => `наибольший фитиль ${s}`)])];
    case 'age': return ['возраст набора', join([w(k.setup_age_min, s => `${s} мин от первого подтверждения` + (tm(k.first_confirm_ms) ? ` (${tm(k.first_confirm_ms)})` : '')), w(tm(k.oldest_extremum_ms), s => `старший экстремум ${s}` + (has(k.oldest_age_min) ? ` (${k.oldest_age_min} мин)` : '')),
      w(k.members, s => `членов ${s}`), w(n1(k.cascade_width_pct, 3), s => `ширина каскада ${s} %`), w(k.min_from_pivot, s => `от пивота ${s} мин`), w(k.min_from_set, s => `от постановки ${s} мин`), w(k.max_gap_min, s => `наибольший разрыв ${s} мин`)])];
    case 'tick': return ['тик и допуск', join([w(e8(k.tick_e8), s => `тик ${s}` + (n1(k.tick_pct, 4) ? ` (${n1(k.tick_pct, 4)} %)` : '')), w(e8(k.tol_e8), s => `допуск ${s}` + (n1(k.tol_pct, 4) ? ` (${n1(k.tol_pct, 4)} %)` : ''))])];
    case 'first_touch': return ['касание уровня', join([w(tms(k.first_ms), s => `первое ${s}` + (has(k.first_dist_ticks) || n1(k.first_dist_pct, 3) ? ` (${[has(k.first_dist_ticks) ? `${k.first_dist_ticks} тиков` : null, n1(k.first_dist_pct, 3) ? `${n1(k.first_dist_pct, 3)} % от уровня` : null].filter(Boolean).join(', ')})` : '')),
      w(tms(k.last_ms), s => `последнее ${s}` + (has(k.last_age_min) ? ` (${k.last_age_min} мин до сигнала)` : '')), w(k.touch_minutes, s => `минут с касанием ${s}`)])];
    case 'consol': return ['проторговка', join([w(k.window_min, s => `окно ${s} мин`), w(k.data_min, s => `с данными ${s}`), w(k.in_band, s => `в полосе ${s}` + (n1(k.share_pct, 1) ? ` (${n1(k.share_pct, 1)} %)` : '')),
      w(k.band_pm, s => `полоса ${num(Number(s) / 1000, 2)} %`), w(n1(k.nearest_close_gap_pct, 3), s => `ближайшее закрытие ${s} % от уровня` + (tm(k.nearest_close_ms) ? ` (${tm(k.nearest_close_ms)})` : ''))])];
    default: return [r.role, JSON.stringify(k)];
  }
}

const ORDER = ['touch', 'main_pierce', 'inner', 'age', 'tick', 'first_touch', 'consol'];

/** одна строка-итог закрытого блока: «пивотов 2 · основной 0,07133 · проколов 0 · от пивота 320 мин» */
export function summaryOf(dg: Dg[]): string {
  const main = dg.find(r => r.role === 'main_pierce'), age = dg.find(r => r.role === 'age');
  const piv = dg.filter(r => r.role === 'touch').length;
  const pierce = dg.filter(r => (r.role === 'main_pierce' || r.role === 'inner') && has(r.kv.pierce_minutes)).reduce((a, r) => a + Number(r.kv.pierce_minutes), 0);
  const anyPierce = dg.some(r => (r.role === 'main_pierce' || r.role === 'inner') && has(r.kv.pierce_minutes));
  return [piv ? `пивотов ${piv}` : null, main ? `основной ${trPx(main.px)}` : null, anyPierce ? `проколов ${pierce}` : null, age && has(age.kv.min_from_pivot) ? `от пивота ${age.kv.min_from_pivot} мин` : age && has(age.kv.min_from_set) ? `от постановки ${age.kv.min_from_set} мин` : null].filter(Boolean).join(' · ') || 'строки разбора';
}

let OPEN = false;      // состояние блока переживает смену сделки (Detail перемонтируется) и полный экран

export function Review({dg}: {dg: Dg[]}) {
  const [open, setOpen] = useState(OPEN);
  if (!dg.length) return null;
  const rows = dg.slice().sort((a, b) => ORDER.indexOf(a.role) - ORDER.indexOf(b.role) || a.px - b.px);
  return (
    <div data-f="review" data-open={open ? '1' : '0'} className="mt-3 rounded-md border text-xs">
      <button data-act="status" aria-expanded={open} onClick={() => { OPEN = !open; setOpen(!open); }} className="flex w-full items-baseline gap-2 px-2.5 py-1.5 text-left hover:bg-accent mob:flex-wrap">
        <span aria-hidden className="w-3 text-muted-foreground">{open ? '▾' : '▸'}</span>
        <b className="text-[13px] font-semibold">Статус</b>
        {open ? null : <span data-f="status-sum" className="min-w-0 text-muted-foreground">{summaryOf(dg)}</span>}
      </button>
      {open ? (
        <div data-f="status-rows" className="grid grid-cols-[max-content_1fr] gap-x-3 gap-y-0.5 border-t px-2.5 py-2 mob:grid-cols-1">
          {rows.map((r, i) => { const [a, b] = lineOf(r); return <div key={i} data-dg={r.role} className="contents mob:block"><span className="whitespace-nowrap font-medium mob:mr-1.5">{a}</span><span className={cn(b === NOT_USED ? 'text-muted-foreground/70 italic' : 'text-muted-foreground')}>{b}</span></div>; })}
        </div>
      ) : null}
    </div>
  );
}
