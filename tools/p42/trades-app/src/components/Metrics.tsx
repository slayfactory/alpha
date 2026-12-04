// TK-748: метрики сделки под графиком (вместо пояснений и блока признаков сетапа): P&L, R:R, МПП, МПУ — $ на позицию 1 500 $ и % от маржи 500 $ (В-238); метод — в подсказке.
import {Tooltip, TooltipContent, TooltipTrigger} from '@/components/ui/tooltip';
import {type TradeMetrics} from '@/lib/metrics';
import {POS} from '@/lib/position';
import {money, num} from '@/lib/fmt';

const MP_TIP = 'Кривая сделки = закрытые части + плавающее открытых, до комиссий, от первого исполнения входа до последнего выхода, на фактически открытом размере в каждый момент (e1, затем e2; тейки уменьшают размер). Путь — минутные минимум / максимум (минута целиком внутри неизменной позиции; на неполной минуте — открытие / закрытие внутри интервала) и цены исполнений; не тики.';
const pct = (v: number) => num(v / POS.margin * 100, 2, true) + ' %';
const of = () => ` $ — на ${POS.label}; % — от маржи ${POS.margin} $.`;      // TK-861: на момент показа (плечо прогона)

// TK-856: у сделок с МПП / МПУ в описи (база бота: лента Binance и исполнения, после комиссий) плитки показывают их — те же числа, что столбцы таблицы
const MP_TIP2 = 'Лучший / худший P&L позиции между входом и выходом: по каждой сделке ленты Binance и каждому исполнению, части — как исполнились, после комиссий и фандинга сделки (как столбцы МПП / МПУ таблицы).';
export function Metrics({pnl, mt, mfe, mae}: {pnl: number; mt: TradeMetrics | null; mfe?: number; mae?: number}) {
  const own = mfe != null && mae != null, mpp = own ? mfe : mt?.mpp, mpu = own ? mae : mt?.mpu;
  const tile = (k: string, label: string, val: string, sub: string, tip: string) => (
    <Tooltip key={k}>
      <TooltipTrigger asChild>
        <div data-f={k} tabIndex={0} className="flex cursor-help flex-col"><span className="text-xs text-muted-foreground">{label}</span><b data-v="1">{val}</b>{sub ? <span data-v="2" className="text-xs text-muted-foreground">{sub}</span> : null}</div>
      </TooltipTrigger>
      <TooltipContent className="max-w-[300px]">{tip}</TooltipContent>
    </Tooltip>);
  return (
    <div data-f="metrics" className="mt-3 grid grid-cols-[repeat(auto-fill,minmax(150px,1fr))] gap-x-4 gap-y-2 mob:grid-cols-2">
      {tile('pnl', 'P&L', money(pnl, 2) + ' $', pct(pnl), 'Результат сделки после комиссий;' + of())}
      {tile('rrp', 'R:R план', mt?.rrPlan == null ? '—' : num(mt.rrPlan, 2), '', 'Плановое: средняя дистанция тейков лестницы от входа (веса — доли заявок) к дистанции начального стопа (веса — размеры частей).')}
      {tile('rr', 'R:R факт', mt?.rr == null ? '—' : num(mt.rr, 2), '', 'Фактическое: P&L сделки (после комиссий) к убытку на стопе.')}
      {tile('sl', 'Убыток на стопе', mt?.risk == null ? '—' : money(-mt.risk, 2) + ' $', mt?.risk == null ? '' : pct(-mt.risk), 'Что стоила бы сделка, если бы обе части вышли по начальным стопам: убыток частей на стопах плюс комиссии;' + of())}
      {tile('mpp', 'МПП', mpp != null ? money(mpp, 2) + ' $' : '—', mpp != null ? pct(mpp) : '', (own ? MP_TIP2 : MP_TIP) + ' МПП — наибольшее значение кривой (максимальная плавающая прибыль).' + of())}
      {tile('mpu', 'МПУ', mpu != null ? money(mpu, 2) + ' $' : '—', mpu != null ? pct(mpu) : '', (own ? MP_TIP2 : MP_TIP) + ' МПУ — наименьшее значение кривой (максимальный плавающий убыток).' + of())}
    </div>
  );
}
