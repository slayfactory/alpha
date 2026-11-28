// TK-748: разбор уровня сетапа под графиком — строки `dg` файла сделки (TK-747: пивоты, основной / внутренний, возраст, тик и допуск, касание, проторговка), по одной строке; владелец сверяет правила по ним.
// Есть только у сделок, посчитанных с ключом `lm` (v1); у прежних наборов блока нет.
import type {Dg} from '@/lib/orders';
import {fmtMin, fmtMs} from '@/lib/orders';
import {num, trPx} from '@/lib/fmt';

const n1 = (v: string | undefined, d: number) => v == null || v === '' ? '—' : num(Number(v), d);
const tm = (v: string | undefined) => v == null ? '—' : fmtMin(Number(v));
const tms = (v: string | undefined) => v == null ? '—' : fmtMs(Number(v));
const e8 = (v: string | undefined) => v == null ? '—' : Number(v) === 0 ? '0' : trPx(Number(v) / 1e8);

export function lineOf(r: Dg): [string, string] {
  const k = r.kv;
  switch (r.role) {
    case 'touch': return ['пивот ' + trPx(r.px), `бар ${fmtMin(r.a as number)}, экстремум ${tm(k.extremum_ms)}, подтверждён ${tm(k.confirm_ms)}`];
    case 'main_pierce': return ['основной ' + trPx(r.px), `проколов ${k.pierce_minutes ?? '—'} мин, наибольший фитиль ${e8(k.max_wick_e8)}`];
    case 'inner': return ['внутренний ' + trPx(r.px), `проколов ${k.pierce_minutes ?? '—'} мин, наибольший фитиль ${e8(k.max_wick_e8)}`];
    case 'age': return ['возраст набора', `${k.setup_age_min ?? '—'} мин от первого подтверждения (${tm(k.first_confirm_ms)}), старший экстремум ${tm(k.oldest_extremum_ms)} (${k.oldest_age_min ?? '—'} мин), членов ${k.members ?? '—'}, ширина каскада ${n1(k.cascade_width_pct, 3)} %, от постановки ${k.min_from_set ?? '—'} мин, наибольший разрыв ${k.max_gap_min ?? '—'} мин`];
    case 'tick': return ['тик и допуск', `тик ${e8(k.tick_e8)} (${n1(k.tick_pct, 4)} %), допуск ${e8(k.tol_e8)} (${n1(k.tol_pct, 4)} %)`];
    case 'first_touch': return ['касание уровня', `первое ${tms(k.first_ms)} (${k.first_dist_ticks ?? '—'} тиков, ${n1(k.first_dist_pct, 3)} % от уровня), последнее ${tms(k.last_ms)} (${k.last_age_min ?? '—'} мин до сигнала), минут с касанием ${k.touch_minutes ?? '—'}`];
    case 'consol': return ['проторговка', `окно ${k.window_min ?? '—'} мин, с данными ${k.data_min ?? '—'}, в полосе ${k.in_band ?? '—'} (${n1(k.share_pct, 1)} %), полоса ${k.band_pm == null ? '—' : num(Number(k.band_pm) / 1000, 2)} %, ближайшее закрытие ${n1(k.nearest_close_gap_pct, 3)} % от уровня (${tm(k.nearest_close_ms)})`];
    default: return [r.role, JSON.stringify(k)];
  }
}

const ORDER = ['touch', 'main_pierce', 'inner', 'age', 'tick', 'first_touch', 'consol'];

export function Review({dg}: {dg: Dg[]}) {
  if (!dg.length) return null;
  const rows = dg.slice().sort((a, b) => ORDER.indexOf(a.role) - ORDER.indexOf(b.role) || a.px - b.px);
  return (
    <div data-f="review" className="mt-3 grid grid-cols-[max-content_1fr] gap-x-3 gap-y-0.5 text-xs mob:grid-cols-1">
      {rows.map((r, i) => { const [a, b] = lineOf(r); return <div key={i} data-dg={r.role} className="contents mob:block"><span className="whitespace-nowrap font-medium mob:mr-1.5">{a}</span><span className="text-muted-foreground">{b}</span></div>; })}
    </div>
  );
}
