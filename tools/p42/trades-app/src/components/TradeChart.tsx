import {useEffect, useLayoutEffect, useRef} from 'react';
import {ColorType, CrosshairMode, LineStyle, createChart, type IChartApi, type IPriceLine, type ISeriesApi, type SeriesMarker, type Time, type UTCTimestamp} from 'lightweight-charts';
import {GMT4, MACD_GAP, TFS, aggregate, aggregateNat, bucket, natFill, type Bar, type Minutes} from '@/lib/bars';
import {isTick, tickBars, type Book} from '@/lib/book';
import {ints, num, pad2, trPx} from '@/lib/fmt';
import {Overlay, ovColors, type Arrow} from '@/components/overlay';
import {HistPrim, VLinePrim, msAt, type VMark} from '@/components/macdpane';

export type Trade = {lg?: number; i: number; sym: string; entry_ms: number; exit_ms: number; entry_px: number; exit_px: number; lvl: number; kind: string; be_px: number; be?: number | null};
// TK-810: линия «безубыток» — `be` (по вошедшим частям, fill_px.breakeven); `be_px` — прежняя оценка «обе части по цене первой» (страница берёт из неё комиссии сделки)
export const beOf = (x: {[k: string]: any}): number => x.be ?? x.be_px;

// цвета трёх линий: вход / выход / безубыток (уровень и график — нейтральные)
export const lineColors = (dark: boolean) => dark ? {entry: '#60a5fa', exit: '#fb923c', be: '#c084fc'} : {entry: '#2563eb', exit: '#ea580c', be: '#9333ea'};
export const BE_TIP = 'Безубыток — цена, при которой P&L сделки равен нулю после комиссий (шорт: цена выхода вошедших частей, при которой их валовой P&L равен комиссиям). Безубыточного стопа в базе нет (bm=1), поэтому это нулевая линия с учётом комиссий.';
// окно при открытии, по таймфреймам: запас в секундах до входа и после выхода; null — всё загруженное окно
export const RANGE_PAD: Record<string, number | null> = {'1s': 90, '10s': 600, 'tk': 45, '1m': 3600, '5m': 6 * 3600, '15m': 24 * 3600, '30m': 48 * 3600, '1h': null, '4h': null};      // TK-753: 1с / 10с / тики — секунды вокруг входа…выхода

const css = (n: string) => getComputedStyle(document.documentElement).getPropertyValue(n).trim();
function rgba(hex: string, a: number) {
  const m = /^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex);
  return m ? `rgba(${parseInt(m[1], 16)},${parseInt(m[2], 16)},${parseInt(m[3], 16)},${a})` : hex;
}
const utc = (t: number) => new Date(t * 1000);
const fmtTime = (t: number, sec = false) => { const d = utc(t); return `${pad2(d.getUTCDate())}.${pad2(d.getUTCMonth() + 1)} ${pad2(d.getUTCHours())}:${pad2(d.getUTCMinutes())}${sec ? ':' + pad2(d.getUTCSeconds()) : ''}`; };
const CLEAR = 'rgba(0,0,0,0)';
const fixed = (v: number, d: number) => num(v, d);

function palette() {
  const c = {card: css('--card'), fg: css('--fg'), mfg: css('--mfg'), border: css('--border'), grid: css('--grid'), dash: css('--dash'), accent: css('--accent'), z400: css('--z400'), z600: css('--z600'), onfg: css('--onfg')};
  return c;
}
function chartOptions(p: ReturnType<typeof palette>, dark: boolean) {
  return {
    layout: {background: {type: ColorType.Solid, color: p.card}, textColor: p.mfg, fontSize: 11, fontFamily: 'Inter, ui-sans-serif, system-ui, -apple-system, "Segoe UI", Roboto, sans-serif'},
    grid: {vertLines: {color: p.grid}, horzLines: {color: p.grid}},
    crosshair: {mode: CrosshairMode.Normal, vertLine: {color: p.dash, labelBackgroundColor: p.z600}, horzLine: {color: p.dash, labelBackgroundColor: p.z600}},
    rightPriceScale: {borderColor: p.border, minimumWidth: 80},      // одна ширина шкалы у свечей и NATR — оси времени совпадают
    timeScale: {borderColor: p.border},
  };
}

// окно — по логическим номерам свечей (ряд идёт без пропусков, пустые бакеты — пустые точки): время ↔ номер линейно
type Ser = {chart: IChartApi; b0: number; tfSec: number};
const getView = (s: Ser) => { const r = s.chart.timeScale().getVisibleLogicalRange(); return r ? {mid: s.b0 + ((r.from + r.to) / 2 + 0.5) * s.tfSec, span: (r.to - r.from) * s.tfSec} : null; };
const setView = (s: Ser, mid: number, span: number) => s.chart.timeScale().setVisibleLogicalRange({from: (mid - span / 2 - s.b0) / s.tfSec - 0.5, to: (mid + span / 2 - s.b0) / s.tfSec - 0.5});
const setRange = (s: Ser, from: number, to: number) => setView(s, (from + to) / 2, to - from);

export type ChartApi = {
  tf: string; bars: (Bar | null)[]; markers: any[]; lines: {k: string; price: number; color: string}[]; orders: Record<string, number>;
  book: {n: number; bk: boolean; tick: boolean};
  ov: {xms: (ms: number) => number | null; bookAt: (ms: number) => ReturnType<Overlay['bookAt']>; counts: () => ReturnType<Overlay['counts']>; drawn: () => Overlay['drawn']; hit: (px: number, py: number) => string[][]; prices: () => number[]; coord: (t: number, price: number) => {x: number; y: number} | null}; visible: () => {from: number; to: number} | null;
  nat: {values: (number | null)[]; sig: {time: number; value: number} | null; cross: () => number | null; visible: () => {from: number; to: number} | null; pix: (x: number, y: number, w: number, h: number, rgb: number[] | null, tol: number) => number; box: () => {w: number; h: number}};
  macd?: {n: number; per: number[]; marks: number; drawn: () => HistPrim['drawn']; vdrawn: () => {frames: number; marks: number}; box: () => {w: number; h: number}; visible: () => {from: number; to: number} | null};      // MACD: the histogram pane (layers wk-macd-*)
  coord: (t: number, price: number) => {x: number; y: number} | null; ready: boolean; price: () => {hi: number; lo: number} | null;      // price — цены у верха и низа области свечей (клик-тест TK-752)
  pix: (x: number, y: number, w: number, h: number, rgb: number[] | null, tol: number) => number;      // для клик-теста: сколько точек цвета rgb в прямоугольнике снимка графика
};
export const chartRef: {cur: ChartApi | null} = {cur: null};

export function TradeChart({x, minutes, book, tf, dark, resetKey, show, tall}: {x: Trade; minutes: Minutes; book: Book | null; tf: string; dark: boolean; resetKey: number; show: Record<string, boolean>; tall?: boolean}) {
  const box = useRef<HTMLDivElement>(null), nbox = useRef<HTMLDivElement>(null), hbox = useRef<HTMLDivElement>(null), hlab = useRef<HTMLSpanElement>(null), tipRef = useRef<HTMLDivElement>(null);
  const st = useRef<{chart: IChartApi; candles: ISeriesApi<'Candlestick'>; vol: ISeriesApi<'Histogram'>; mkE: ISeriesApi<'Line'>; lines: IPriceLine[]; ov: Overlay; nchart: IChartApi; hchart: IChartApi | null; hs: ISeriesApi<'Line'> | null; hist: HistPrim | null; vl: VLinePrim; nat: ISeriesApi<'Line'>; natv: (number | null)[]; natLine: IPriceLine | null; natXT: number | null; xsync: boolean; mk: SeriesMarker<Time>[]; ar: Arrow[]; bars: (Bar | null)[]; tick: boolean; tfSec: number; b0: number; view: {mid: number; span: number} | null; inited: boolean} | null>(null);
  const tfSec = TFS.find(t => t[0] === tf)![2], tick = isTick(tf) && !!book;      // TK-753: секундные таймфреймы — из сделок ленты Binance
  const secRef = useRef(false);      // подписи времени с секундами, пока таймфрейм короче минуты
  const candleOpts = (p: ReturnType<typeof palette>, clear: boolean) => clear ? {upColor: CLEAR, downColor: CLEAR, borderUpColor: CLEAR, borderDownColor: CLEAR, wickUpColor: CLEAR, wickDownColor: CLEAR}
    : {upColor: p.card, downColor: p.z600, borderUpColor: p.z600, borderDownColor: p.z600, wickUpColor: p.z600, wickDownColor: p.z600};
  // окно по умолчанию для таймфрейма: [вход − запас, выход + запас] или всё загруженное
  const defRange = (s: {b0: number; tfSec: number; bars: unknown[]}, tfk: string) => {
    const pad = RANGE_PAD[tfk];
    return pad == null ? {from: s.b0, to: s.b0 + s.bars.length * s.tfSec} : {from: x.entry_ms / 1000 + GMT4 - pad, to: x.exit_ms / 1000 + GMT4 + pad};
  };
  const step = minutes.step, prec = Math.max(0, Math.ceil(-Math.log10(step) - 1e-9));

  // создание графика (раз на сделку)
  useLayoutEffect(() => {
    const el = box.current!;
    const p = palette();
    const chart = createChart(el, {
      width: el.clientWidth || 600, height: el.clientHeight || 576,
      ...chartOptions(p, dark),
      timeScale: {borderColor: p.border, timeVisible: true, secondsVisible: false, rightOffset: 0, fixLeftEdge: true, fixRightEdge: true, minBarSpacing: 0.4,
        tickMarkFormatter: (t: number, type: number) => { const d = utc(t); return type === 4 ? `${pad2(d.getUTCHours())}:${pad2(d.getUTCMinutes())}:${pad2(d.getUTCSeconds())}` : type === 3 ? `${pad2(d.getUTCHours())}:${pad2(d.getUTCMinutes())}` : `${pad2(d.getUTCDate())}.${pad2(d.getUTCMonth() + 1)}`; }},
      localization: {timeFormatter: (t: number) => fmtTime(t, secRef.current), priceFormatter: (v: number) => fixed(v, prec)},
      handleScroll: {mouseWheel: true, pressedMouseMove: true, horzTouchDrag: true, vertTouchDrag: false},
      handleScale: {mouseWheel: true, pinch: true, axisPressedMouseMove: true},
      kineticScroll: {touch: true, mouse: false},
    } as any);
    const pf = {type: 'custom' as const, formatter: (v: number) => fixed(v, prec), minMove: step};
    const extra = [x.lvl, x.entry_px, x.exit_px, beOf(x)], ov = new Overlay();
    const candles = chart.addCandlestickSeries({
      upColor: p.card, downColor: p.z600, borderUpColor: p.z600, borderDownColor: p.z600, wickUpColor: p.z600, wickDownColor: p.z600, priceFormat: pf, lastValueVisible: false, priceLineVisible: false,
      autoscaleInfoProvider: (orig: () => any) => {
        const r = orig(); if (!r) return r;
        const vr = chart.timeScale().getVisibleRange(), a = x.entry_ms / 1000 + GMT4, b = x.exit_ms / 1000 + GMT4;
        if (!vr || (+vr.from <= b && +vr.to >= a)) { const ex = extra.concat(ov.prices()); r.priceRange.minValue = Math.min(r.priceRange.minValue, ...ex); r.priceRange.maxValue = Math.max(r.priceRange.maxValue, ...ex); }
        return r;
      },
    });
    candles.attachPrimitive(ov);
    chart.priceScale('right').applyOptions({scaleMargins: {top: 0.07, bottom: 0.2}});
    const vol = chart.addHistogramSeries({priceFormat: {type: 'volume'}, priceScaleId: 'vol', lastValueVisible: false, priceLineVisible: false});
    chart.priceScale('vol').applyOptions({scaleMargins: {top: 0.84, bottom: 0}});
    // стрелка входа — на своём ряду, созданном позже свечей: маркеры рядов рисуются поверх примитива заявок (одна точка — вход у максимума свечи); TK-771: единственная «средняя цена выхода» убрана — выходы по исполнениям рисует примитив заявок
    const mkOpt = {color: p.mfg, lineWidth: 1 as const, lastValueVisible: false, priceLineVisible: false, crosshairMarkerVisible: false};
    const mkE = chart.addLineSeries(mkOpt);
    const lc = lineColors(dark);
    const lines = [      // порядок = chartRef.lines
      candles.createPriceLine({price: x.lvl, color: p.mfg, lineWidth: 1, lineStyle: LineStyle.Dashed, axisLabelVisible: true, title: 'уровень'}),
      candles.createPriceLine({price: x.entry_px, color: lc.entry, lineWidth: 2, lineStyle: LineStyle.Solid, axisLabelVisible: true, title: (x as any).nf > 1 ? 'вход (ср.)' : 'вход'}),
      candles.createPriceLine({price: x.exit_px, color: lc.exit, lineWidth: 2, lineStyle: LineStyle.Solid, axisLabelVisible: true, title: 'выход (ср.)'}),
      candles.createPriceLine({price: beOf(x), color: lc.be, lineWidth: 2, lineStyle: LineStyle.Solid, axisLabelVisible: true, title: 'безубыток'}),
    ];
    // NATR30 — отдельный график под свечами (lightweight-charts v4 без панелей): та же ширина шкалы, окно по времени и перекрестие синхронизированы
    const nel = nbox.current!;
    const nchart = createChart(nel, {
      width: nel.clientWidth || 600, height: nel.clientHeight || 92,
      ...chartOptions(p, dark),
      timeScale: {borderColor: p.border, visible: false, rightOffset: 0, fixLeftEdge: true, fixRightEdge: true, minBarSpacing: 0.4},
      localization: {timeFormatter: (t: number) => fmtTime(t, secRef.current), priceFormatter: (v: number) => fixed(v, 2)},
      handleScroll: {mouseWheel: true, pressedMouseMove: true, horzTouchDrag: true, vertTouchDrag: false},
      handleScale: {mouseWheel: true, pinch: true, axisPressedMouseMove: false},
      kineticScroll: {touch: true, mouse: false},
    } as any);
    nchart.priceScale('right').applyOptions({scaleMargins: {top: 0.16, bottom: 0.1}});
    const nat = nchart.addLineSeries({color: p.z600, lineWidth: 2, priceFormat: {type: 'custom', formatter: (v: number) => fixed(v, 2), minMove: 0.001}, lastValueVisible: false, priceLineVisible: false, crosshairMarkerVisible: true});
    // TK-1125 (MACD layers): the histogram of the engine's 0.25-s series under the price: its own chart (the same width of the price scale, the same window in time), the bars are drawn by `HistPrim` in ms
    const hel = hbox.current, mc = minutes.macd;
    let hchart: IChartApi | null = null, hs: ISeriesApi<'Line'> | null = null, hist: HistPrim | null = null;
    const sci = (v: number) => v === 0 ? '0' : Math.abs(v) >= 0.01 ? v.toPrecision(3) : v.toExponential(1);
    if (hel && mc) {
      hchart = createChart(hel, {
        width: hel.clientWidth || 600, height: hel.clientHeight || 150,
        ...chartOptions(p, dark),
        timeScale: {borderColor: p.border, visible: false, rightOffset: 0, fixLeftEdge: true, fixRightEdge: true, minBarSpacing: 0.4},
        localization: {timeFormatter: (t: number) => fmtTime(t, secRef.current), priceFormatter: sci},
        handleScroll: {mouseWheel: true, pressedMouseMove: true, horzTouchDrag: true, vertTouchDrag: false},
        handleScale: {mouseWheel: true, pinch: true, axisPressedMouseMove: false},
        kineticScroll: {touch: true, mouse: false},
      } as any);
      hchart.priceScale('right').applyOptions({scaleMargins: {top: 0.14, bottom: 0.14}});
      let hmax = 0; for (let i = 0; i < mc.n; i++) if (mc.h[i] !== MACD_GAP) hmax = Math.max(hmax, Math.abs(mc.h[i]));
      const R = (hmax > 0 ? hmax * mc.sc : 1) * 1.1;      // ± the largest bar of the lot: zero in the middle
      hs = hchart.addLineSeries({color: 'rgba(0,0,0,0)', lineWidth: 1, priceFormat: {type: 'custom', formatter: sci, minMove: 1e-12}, lastValueVisible: false, priceLineVisible: false, crosshairMarkerVisible: false,
        autoscaleInfoProvider: () => ({priceRange: {minValue: -R, maxValue: R}})});
      hist = new HistPrim(); hs.attachPrimitive(hist);
      const lab = hlab.current, hp = hist;
      hchart.subscribeCrosshairMove(param => {      // the numbers of the 0.25-s bar under the cursor (the cursor's x -> ms on the pane's axis)
        const s = st.current;
        if (!lab || !s) return;
        const base = `MACD ${mc.per.join(' / ')} · гистограмма, свечи 0,25 с`;
        const ms = param.point && param.point.x >= 0 ? msAt(hp.p, s.b0, s.tfSec, param.point.x) : null;
        const i = ms == null ? -1 : Math.floor((ms - mc.t0) / 250);
        if (i < 0 || i >= mc.n || mc.h[i] === MACD_GAP) { lab.textContent = base; return; }
        const f = (v: number) => sci(v * mc.sc), d = new Date(mc.t0 + i * 250 + 4 * 3600 * 1000);
        const hms = `${pad2(d.getUTCHours())}:${pad2(d.getUTCMinutes())}:${pad2(d.getUTCSeconds())}.${String(d.getUTCMilliseconds()).padStart(3, '0')}`;
        lab.textContent = `${base} · ${hms} GMT+4 · гист ${f(mc.h[i])} · macd ${f(mc.m[i])} · сигнал ${f(mc.s[i])}`;
      });
    }
    const vl = new VLinePrim(); candles.attachPrimitive(vl);
    // one window in time for all the charts: any chart's change goes to the others (the guard stops the echo)
    let rs = false;
    const all = [chart, nchart, ...(hchart ? [hchart] : [])];
    all.forEach(a => a.timeScale().subscribeVisibleLogicalRangeChange(r => { if (rs || !r) return; rs = true; try { all.forEach(b => { if (b !== a) b.timeScale().setVisibleLogicalRange(r); }); } finally { rs = false; } }));
    st.current = {chart, candles, vol, mkE, lines, ov, nchart, hchart, hs, hist, vl, nat, natv: [], natLine: null, natXT: null, xsync: false, mk: [], ar: [], bars: [], tick: false, tfSec: 0, b0: 0, view: null, inited: false};
    nchart.subscribeCrosshairMove(param => {      // перекрестие с NATR → на свечи (цена — закрытие свечи под курсором)
      const s = st.current;
      if (!s || s.xsync) return;
      s.xsync = true;
      try {
        if (param.time == null || !param.point) { chart.clearCrosshairPosition(); return; }
        const b = s.bars[Math.round((+param.time - s.b0) / s.tfSec)];
        chart.setCrosshairPosition(b ? b.close : x.entry_px, param.time, candles);
      } finally { s.xsync = false; }
    });
    chart.subscribeCrosshairMove(param => {
      const tip = tipRef.current, s = st.current;
      if (!tip || !s) return;
      if (!s.xsync) {      // перекрестие со свечей → на NATR
        s.xsync = true;
        try {
          if (param.time == null || !param.point) { nchart.clearCrosshairPosition(); s.natXT = null; }
          else { const v = s.natv[Math.round((+param.time - s.b0) / s.tfSec)]; nchart.setCrosshairPosition(v ?? 0, param.time, nat); s.natXT = +param.time; }
        } finally { s.xsync = false; }
      }
      if (!param.point || param.time == null || param.point.x < 0 || param.point.y < 0) { tip.style.display = 'none'; return; }
      const k = Math.round((+param.time - s.b0) / s.tfSec), b = s.bars[k];
      const set = (key: string, v: string) => { const n = tip.querySelector(`[data-k="${key}"]`); if (n) n.textContent = v; };
      set('time', fmtTime(+param.time, s.tfSec < 60) + ' GMT+4');
      const pr = s.candles.coordinateToPrice(param.point.y); set('px', pr == null ? '—' : fixed(pr as number, prec));
      tip.querySelector('[data-rows]')!.toggleAttribute('hidden', !b);
      tip.querySelector('[data-none]')!.toggleAttribute('hidden', !!b);
      const nv = s.natv[k]; set('natr', nv == null ? '—' : fixed(nv, 2) + ' %');
      if (b) { set('open', fixed(b.open, prec)); set('high', fixed(b.high, prec)); set('low', fixed(b.low, prec)); set('close', fixed(b.close, prec)); set('q', ints(Math.round(b.q)) + ' $'); }
      {      // TK-753: bid / ask на конец секундной свечи под курсором (только если у коллектора есть записи за окно)
        const bkEl = tip.querySelector('[data-bk]') as HTMLElement, q = s.tick && s.tfSec < 60 ? s.ov.bookAt((+param.time - GMT4 + s.tfSec) * 1000 - 1) : null;
        bkEl.toggleAttribute('hidden', !q);
        if (q) { set('bid', fixed(q.bid, prec) + ' × ' + num(q.bs, 0)); set('ask', fixed(q.ask, prec) + ' × ' + num(q.as, 0)); }
      }
      {      // заявки и уровни сетапа под курсором (TK-745)
        const box2 = tip.querySelector('[data-ord]') as HTMLElement, hs = s.ov.hit(param.point.x, param.point.y);
        box2.textContent = '';
        hs.slice(0, el.clientWidth <= 640 ? 3 : 6).forEach(h => { const d = document.createElement('div'); d.className = 'mt-1 border-t pt-1'; h.title.forEach((t, k) => { const r = document.createElement('div'); r.textContent = t; if (k === 0) r.className = 'font-semibold'; d.appendChild(r); }); box2.appendChild(d); });
        if (hs.length > (el.clientWidth <= 640 ? 3 : 6)) { const d = document.createElement('div'); d.className = 'mt-1 text-muted-foreground'; d.textContent = 'ещё ' + (hs.length - (el.clientWidth <= 640 ? 3 : 6)); box2.appendChild(d); }
        box2.toggleAttribute('hidden', !hs.length);
      }
      tip.style.display = 'block';
      const W = el.clientWidth, H = el.clientHeight;
      tip.style.maxHeight = Math.max(80, H - 8) + 'px'; tip.style.overflow = 'hidden';      // подсказка с заявками не выходит за график (на узком экране — не закрывает панель NATR)
      const tw = tip.offsetWidth, th = tip.offsetHeight;
      let lx = param.point.x + 14, ly = param.point.y + 14;
      if (lx + tw > W - 60) lx = param.point.x - tw - 14;
      if (ly + th > H - 24) ly = Math.max(4, param.point.y - th - 14);
      tip.style.left = Math.max(4, lx) + 'px'; tip.style.top = Math.max(4, ly) + 'px';
    });
    el.addEventListener('mouseleave', () => { if (tipRef.current) tipRef.current.style.display = 'none'; });
    nel.addEventListener('mouseleave', () => { if (tipRef.current) tipRef.current.style.display = 'none'; });
    // размер — по контейнеру; при изменении ширины окно по времени сохраняется (иначе lightweight-charts держит ширину свечи и сдвигает окно)
    const ro = new ResizeObserver(() => {
      const w = el.clientWidth, h = el.clientHeight, s = st.current;
      if (!s || !w || !h || (w === lastW && h === lastH)) return;
      const vr = s.inited ? getView(s) : null;
      lastW = w; lastH = h; s.chart.resize(w, h); s.nchart.resize(w, nel.clientHeight || 92); if (s.hchart && hel) s.hchart.resize(w, hel.clientHeight || 150);
      if (vr) setView(s, vr.mid, vr.span);
    });
    let lastW = el.clientWidth, lastH = el.clientHeight;
    ro.observe(el);
    return () => { ro.disconnect(); chart.remove(); nchart.remove(); hchart?.remove(); st.current = null; chartRef.cur = null; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [x.i]);

  // заявки движка и уровни сетапа (TK-745): примитив на холсте графика; цвета — по теме, видимость групп — из легенды
  function paintOv(s: NonNullable<typeof st.current>) {
    const p = palette(), c = ovColors(dark);
    s.ov.set({ords: minutes.ords, lvs: minutes.lvs, show, b0: s.b0, tfSec: s.tfSec, exitMs: x.exit_ms, book, tick, dots: tick && tf === 'tk', arrows: s.ar, ctr: minutes.ctr, bd: minutes.bd, kal: minutes.kal, sigs: minutes.sigs, lims: minutes.lims, colors: {...c, setup: p.mfg || c.setup, card: p.card, fg: p.fg}});
    s.mkE.setMarkers(s.mk);      // стрелка входа сделки (прежняя, поверх заявок); в секундных таймфреймах её рисует примитив заявок по времени в мс (s.ar)
    // TK-752: масштаб (окно времени и цен) здесь не трогаем — кнопки групп заявок его не двигают; автомасштаб включают только смена таймфрейма / сделки и «К сделке»
  }

  // NATR: линия сигнала (значение движка на минуте сигнала) и отметка на свече сигнала текущего таймфрейма
  function paintNat(s: NonNullable<typeof st.current>) {
    if (s.natLine) { s.nat.removePriceLine(s.natLine); s.natLine = null; }
    const sv = natSig(s);
    if (!sv) { s.nat.setMarkers([]); return; }
    const col = lineColors(dark).entry;
    s.natLine = s.nat.createPriceLine({price: sv.value, color: col, lineWidth: 1, lineStyle: LineStyle.Dotted, axisLabelVisible: true, title: 'сигнал'});
    s.nat.setMarkers([{time: sv.time as UTCTimestamp, position: 'inBar', color: col, shape: 'circle', text: 'сигнал ' + fixed(sv.value, 2) + ' %'}]);
  }
  // MACD: the histogram bars, the marks of the lot (entry, exit, the end of the stop's grace window) in the pane; the grace ends on the price chart too
  function paintHist(s: NonNullable<typeof st.current>) {
    const mc = minutes.macd;
    if (!mc) { s.vl.set(null); return; }
    const p = palette(), c = ovColors(dark), lc = lineColors(dark), gc = dark ? '#fbbf24' : '#b45309';
    const gr: VMark[] = mc.gr.map((g, i) => ({ms: g, color: gc, label: i === 0 ? 'конец окна без стопа' : '', dash: [2, 3]}));
    const marks: VMark[] = [{ms: x.entry_ms, color: lc.entry, label: 'вход', dash: [4, 3]}, {ms: x.exit_ms, color: lc.exit, label: 'выход', dash: [4, 3]}, ...gr];
    s.hist?.set({macd: mc, b0: s.b0, tfSec: s.tfSec, marks, colors: {up: c.buy, down: c.sell, zero: p.border, fg: p.mfg}});
    s.vl.set(gr.length ? {b0: s.b0, tfSec: s.tfSec, marks: gr, fg: p.mfg} : null);
  }
  const natSig = (s: {b0: number; tfSec: number; bars: unknown[]}) => {
    const k = Math.round((minutes.sig - (minutes.t0 / 1000 + GMT4)) / 60), v = minutes.nat[k];
    if (v == null || !s.bars.length) return null;
    return {time: Math.min(s.b0 + (s.bars.length - 1) * s.tfSec, Math.max(s.b0, Math.floor(minutes.sig / s.tfSec) * s.tfSec)), value: v};
  };

  // данные: таймфрейм и минутки
  useEffect(() => {
    const s = st.current; if (!s) return;
    const bars = tick ? tickBars(book!, tfSec) : aggregate(minutes, tfSec);
    const first = bars.findIndex(b => b), b0 = bars.length ? (bars.find(b => b) as Bar).time - first * tfSec : 0;
    s.bars = bars; s.tfSec = tfSec; s.b0 = b0; s.tick = tick;
    const p = palette(), lc = lineColors(dark);
    secRef.current = tfSec < 60;
    s.chart.applyOptions({timeScale: {secondsVisible: tfSec < 60}} as any);
    s.candles.applyOptions(candleOpts(p, tick && tf === 'tk'));      // «тики»: свечи прозрачные, остаётся автомасштаб; точки рисует примитив
    const data: any[] = bars.map((b, k) => b ? {time: b.time as UTCTimestamp, open: b.open, high: b.high, low: b.low, close: b.close} : {time: (b0 + k * tfSec) as UTCTimestamp});
    s.candles.setData(data);
    s.vol.setData(bars.map((b, k) => b ? {time: b.time as UTCTimestamp, value: b.q, color: rgba(b.close >= b.open ? p.z400 : p.mfg, 0.5)} : {time: (b0 + k * tfSec) as UTCTimestamp}) as any);
    const near = (ms: number) => { let k = Math.min(bars.length - 1, Math.max(0, (bucket(ms, tfSec) - b0) / tfSec)); while (k > 0 && !bars[k]) k--; return bars[k] ? bars[k]!.time : null; };
    const te = near(x.entry_ms);
    const mk: SeriesMarker<Time>[] = [], ar: Arrow[] = [];
    const barAt = (t: number | null) => t == null ? undefined : bars.find(b => b && b.time === t);
    const entryText = 'вход ' + trPx(x.entry_px);
    if (tick) {      // TK-1125 (owner: «у нас вход по секундным агрегатам? или че»): в секундных таймфреймах стрелка входа — по мс первого исполнения (маркер серии стоял бы в середине секундной свечи); y — кромка свечи этой секунды
      const bt = te != null ? barAt(te) : undefined;
      if (bt) ar.push({ms: x.entry_ms, px: x.lg ? bt.low : bt.high, lg: !!x.lg, text: entryText, color: lc.entry});
      s.mkE.setData([]);
    } else {
      if (te != null) mk.push({time: te as UTCTimestamp, position: x.lg ? 'belowBar' : 'aboveBar', color: lc.entry, shape: x.lg ? 'arrowUp' : 'arrowDown', text: entryText});      // TK-1125: лонг — стрелка вверх под свечой
      s.mkE.setData(te != null && barAt(te) ? [{time: te as UTCTimestamp, value: x.lg ? barAt(te)!.low : barAt(te)!.high}] : []);
    }
    s.mk = mk; s.ar = ar; paintOv(s);
    s.natv = tick ? natFill(minutes, tfSec, b0, bars.length) : aggregateNat(minutes, tfSec, b0, bars.length);
    s.nat.setData(s.natv.map((v, k) => v == null ? {time: (b0 + k * tfSec) as UTCTimestamp} : {time: (b0 + k * tfSec) as UTCTimestamp, value: v}) as any);
    paintNat(s);
    if (s.hs && minutes.macd) { s.hs.setData(bars.map((_b, k) => ({time: (b0 + k * tfSec) as UTCTimestamp, value: 0}))); paintHist(s); }
    s.inited = true;
    const dr = defRange(s, tf); setRange(s, dr.from, dr.to);      // каждый таймфрейм открывается со своим окном
    s.chart.priceScale('right').applyOptions({autoScale: true});
    const ca = (t: number, price: number) => {
      const cx = s.chart.timeScale().timeToCoordinate(t as UTCTimestamp), cy = s.candles.priceToCoordinate(price);
      return cx == null || cy == null ? null : {x: cx, y: cy};
    };
    chartRef.cur = {tf, bars, markers: mk.map(m => ({time: +m.time, position: m.position, shape: m.shape, text: m.text})).concat(ar.map(a => ({time: a.ms / 1000 + GMT4, position: a.lg ? 'belowBar' : 'aboveBar', shape: a.lg ? 'arrowUp' : 'arrowDown', text: a.text}))), lines: [{k: 'level', price: x.lvl, color: p.mfg}, {k: 'entry', price: x.entry_px, color: lc.entry}, {k: 'exit', price: x.exit_px, color: lc.exit}, {k: 'breakeven', price: beOf(x), color: lc.be}], orders: s.ov.counts().seg,
      book: {n: book ? book.tr.n : 0, bk: !!(book && book.bk), tick},
      ov: {xms: (ms: number) => s.ov.xms(ms), bookAt: (ms: number) => s.ov.bookAt(ms), counts: () => s.ov.counts(), drawn: () => s.ov.drawn, hit: (px: number, py: number) => s.ov.hit(px, py).map(h => h.title), prices: () => s.ov.prices(), coord: ca},
      visible: () => { const r = s.chart.timeScale().getVisibleRange(); return r ? {from: +r.from, to: +r.to} : null; }, coord: ca, ready: true,
      macd: s.hist && minutes.macd ? {n: minutes.macd.n, per: minutes.macd.per, marks: minutes.macd.gr.length, drawn: () => s.hist!.drawn, vdrawn: () => s.vl.drawn, box: () => ({w: hbox.current!.clientWidth, h: hbox.current!.clientHeight}),
        visible: () => { const r = s.hchart!.timeScale().getVisibleRange(); return r ? {from: +r.from, to: +r.to} : null; }} : undefined,
      price: () => { const h = box.current!.clientHeight - 26, hi = s.candles.coordinateToPrice(0), lo = s.candles.coordinateToPrice(h); return hi == null || lo == null ? null : {hi: hi as number, lo: lo as number}; },
      nat: {values: s.natv, sig: natSig(s), cross: () => s.natXT, visible: () => { const r = s.nchart.timeScale().getVisibleRange(); return r ? {from: +r.from, to: +r.to} : null; }, box: () => ({w: nbox.current!.clientWidth, h: nbox.current!.clientHeight}),
        pix: (x0, y0, w0, h0, rgb, tol) => {
          const cv = s.nchart.takeScreenshot(), k = cv.width / nbox.current!.clientWidth, g = cv.getContext('2d')!;
          const d = g.getImageData(Math.max(0, Math.round(x0 * k)), Math.max(0, Math.round(y0 * k)), Math.max(1, Math.round(w0 * k)), Math.max(1, Math.round(h0 * k))).data;
          const ref = rgb ?? Array.from(g.getImageData(1, 1, 1, 1).data);
          let n = 0; for (let q = 0; q < d.length; q += 4) { const m = Math.abs(d[q] - ref[0]) <= tol && Math.abs(d[q + 1] - ref[1]) <= tol && Math.abs(d[q + 2] - ref[2]) <= tol; if (rgb ? m : !m) n++; }
          return n;
        }},
      pix: (x0, y0, w0, h0, rgb, tol) => {
        const cv = s.chart.takeScreenshot(), k = cv.width / box.current!.clientWidth, g = cv.getContext('2d')!;
        const d = g.getImageData(Math.max(0, Math.round(x0 * k)), Math.max(0, Math.round(y0 * k)), Math.max(1, Math.round(w0 * k)), Math.max(1, Math.round(h0 * k))).data;
        const ref = rgb ?? Array.from(g.getImageData(1, 1, 1, 1).data);      // rgb = null: считать точки, отличные от фона графика
        let n = 0; for (let q = 0; q < d.length; q += 4) { const m = Math.abs(d[q] - ref[0]) <= tol && Math.abs(d[q + 1] - ref[1]) <= tol && Math.abs(d[q + 2] - ref[2]) <= tol; if (rgb ? m : !m) n++; }
        return n;
      }};
    box.current!.dataset.ready = '1'; box.current!.dataset.tf = tf; box.current!.dataset.n = String(bars.filter(b => b).length);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [tf, minutes, book]);

  // видимость групп заявок и уровней (легенда)
  useEffect(() => {
    const s = st.current; if (!s || !s.inited) return;
    paintOv(s);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [show]);

  // «К сделке»: центр и масштаб как при открытии
  useEffect(() => {
    const s = st.current; if (!s || !resetKey) return;
    const dr = defRange(s, tf); setRange(s, dr.from, dr.to);
    s.chart.priceScale('right').applyOptions({autoScale: true});
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [resetKey]);

  // тема
  const themed = useRef(dark);
  useEffect(() => {
    const s = st.current; if (!s || themed.current === dark) return;      // первая отрисовка уже в цветах темы
    themed.current = dark;
    const p = palette();
    s.chart.applyOptions(chartOptions(p, dark) as any); s.nchart.applyOptions(chartOptions(p, dark) as any); s.hchart?.applyOptions(chartOptions(p, dark) as any); s.nat.applyOptions({color: p.z600}); paintNat(s); paintHist(s);
    s.candles.applyOptions(candleOpts(p, tick && tf === 'tk'));
    const vr = getView(s);      // setData сбрасывает окно к правому краю — вернуть
    s.vol.setData(s.bars.map((b, k) => b ? {time: b.time as UTCTimestamp, value: b.q, color: rgba(b.close >= b.open ? p.z400 : p.mfg, 0.5)} : {time: (s.b0 + k * s.tfSec) as UTCTimestamp}) as any);
    if (vr) setView(s, vr.mid, vr.span);
    const lc = lineColors(dark);
    s.lines[0].applyOptions({color: p.mfg}); s.lines[1].applyOptions({color: lc.entry}); s.lines[2].applyOptions({color: lc.exit}); s.lines[3].applyOptions({color: lc.be});
    s.mk = s.mk.map(m => ({...m, color: lc.entry})); s.ar = s.ar.map(a => ({...a, color: lc.entry}));
    paintOv(s);
  }, [dark]);

  return (
    <div className="relative">
      <div ref={box} data-chart="trade" className={tall ? 'h-[calc(100dvh-300px)] min-h-[300px] w-full overflow-hidden rounded-md border' : 'h-[576px] w-full overflow-hidden rounded-md border mob:h-[512px]'} />
      {tick ? <div data-f="book-note" className="mt-1.5 text-[11px] leading-snug text-muted-foreground">{book!.bk
        ? 'лента — Binance aggTrades (склад тиков движка) · bid/ask — Binance, лучшие цены живого коллектора'
        : 'лента — Binance aggTrades (склад тиков движка) · bid/ask — нет записей: коллектор Binance пишет с 28.11.2026'}</div> : null}
      {minutes.macd ? <div className="relative mt-1.5">
        <div ref={hbox} data-chart="trade.macd" className="h-[150px] w-full overflow-hidden rounded-md border mob:h-[120px]" />
        <span ref={hlab} data-f="macd-label" className="pointer-events-none absolute left-2 top-1 z-10 text-[11px] text-muted-foreground">{`MACD ${minutes.macd.per.join(' / ')} · гистограмма, свечи 0,25 с`}</span>
      </div> : null}
      <div className="relative mt-1.5">
        <div ref={nbox} data-chart="trade.natr" className="h-[92px] w-full overflow-hidden rounded-md border mob:h-[80px]" />
        <span data-f="natr-label" className="pointer-events-none absolute left-2 top-1 z-10 text-[11px] text-muted-foreground">NATR30, %</span>
      </div>
      <div ref={tipRef} data-chart="trade.tip" style={{display: 'none'}} className="pointer-events-none absolute z-10 min-w-[150px] max-w-[min(340px,86vw)] rounded-md border bg-popover px-2.5 py-1.5 text-xs leading-snug text-popover-foreground shadow-md">
        <div data-k="time" className="font-semibold" />
        <div className="flex justify-between gap-4"><span className="text-muted-foreground">цена</span><span data-k="px" /></div>
        <div data-none hidden className="text-muted-foreground">нет сделок</div>
        <div data-rows>
          {[['open', 'открытие'], ['high', 'максимум'], ['low', 'минимум'], ['close', 'закрытие'], ['q', 'оборот'], ['natr', 'NATR30']].map(([k, t]) => (
            <div key={k} className="flex justify-between gap-4"><span className="text-muted-foreground">{t}</span><span data-k={k} /></div>
          ))}
        </div>
        <div data-bk hidden>
          {[['bid', 'bid × объём'], ['ask', 'ask × объём']].map(([k, t]) => (
            <div key={k} className="flex justify-between gap-4"><span className="text-muted-foreground">{t}</span><span data-k={k} /></div>
          ))}
        </div>
        <div data-ord hidden className="mt-1 max-w-[320px] text-[11px] leading-snug" />
      </div>
    </div>
  );
}
