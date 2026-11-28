import {useLayoutEffect, useMemo, useRef} from 'react';
import {ColorType, CrosshairMode, LineStyle, createChart, type IChartApi, type SeriesMarker, type Time, type UTCTimestamp} from 'lightweight-charts';
import {GMT4, aggregate, aggregateNat, bucket, decode} from '@/lib/bars';
import {num, pad2} from '@/lib/fmt';

// ── график среза (TK-749): минутные свечи сетапа (те же столбцы и тот же набор цветов, что у «Сделок»), уровень по версиям цены от рождения до конца жизни, отметка «здесь был бы вход» на минуте среза,
// NATR под свечами с линией порога. Время — GMT+4; «шире» — сутки на 5-минутных свечах.
const css = (n: string) => getComputedStyle(document.documentElement).getPropertyValue(n).trim();
const utc = (t: number) => new Date(t * 1000);
const fmtTime = (t: number) => { const d = utc(t); return `${pad2(d.getUTCDate())}.${pad2(d.getUTCMonth() + 1)} ${pad2(d.getUTCHours())}:${pad2(d.getUTCMinutes())}`; };

function opts(p: Record<string, string>) {
  return {
    layout: {background: {type: ColorType.Solid, color: p.card}, textColor: p.mfg, fontSize: 11, fontFamily: 'Inter, ui-sans-serif, system-ui, -apple-system, "Segoe UI", Roboto, sans-serif'},
    grid: {vertLines: {color: p.grid}, horzLines: {color: p.grid}},
    crosshair: {mode: CrosshairMode.Normal, vertLine: {color: p.dash, labelBackgroundColor: p.z600}, horzLine: {color: p.dash, labelBackgroundColor: p.z600}},
    rightPriceScale: {borderColor: p.border, minimumWidth: 72},
  };
}

export type SetupRaw = Record<string, any>;
export type SetupMeta = {ms: number; level: number; natrThr: number | null; entryLabel: string; killLabel: string; endLabel: string};

export function SetupChart({raw, meta, wide, dark}: {raw: SetupRaw; meta: SetupMeta; wide: boolean; dark: boolean}) {
  const box = useRef<HTMLDivElement>(null), nbox = useRef<HTMLDivElement>(null);
  const tf = wide ? 300 : 60;
  const m = useMemo(() => decode(raw as any), [raw]);
  const bars = useMemo(() => (tf === 60 ? m.bars : aggregate(m, tf)), [m, tf]);
  const t0s = m.t0 / 1000 + GMT4, b0 = Math.floor(t0s / tf) * tf;
  const nat = useMemo(() => (tf === 60 ? m.nat : aggregateNat(m, tf, b0, bars.length)), [m, tf, b0, bars.length]);
  const prec = Math.max(0, Math.ceil(-Math.log10(m.step) - 1e-9));
  const timeAt = (min: number) => bucket(m.t0 + min * 60000, tf);

  useLayoutEffect(() => {
    const el = box.current!, nel = nbox.current!;
    const p = Object.fromEntries(['--card', '--fg', '--mfg', '--border', '--grid', '--dash', '--accent', '--z400', '--z600'].map(k => [k.slice(2), css(k)]));
    const common = {
      handleScroll: {mouseWheel: true, pressedMouseMove: true, horzTouchDrag: true, vertTouchDrag: false},
      handleScale: {mouseWheel: true, pinch: true, axisPressedMouseMove: true},
      kineticScroll: {touch: true, mouse: false},
    };
    const chart: IChartApi = createChart(el, {
      width: el.clientWidth || 600, height: el.clientHeight || 360, ...opts(p), ...common,
      timeScale: {borderColor: p.border, timeVisible: true, secondsVisible: false, rightOffset: 0, fixLeftEdge: true, fixRightEdge: true, minBarSpacing: 0.4,
        tickMarkFormatter: (t: number, type: number) => { const d = utc(t); return type >= 3 ? `${pad2(d.getUTCHours())}:${pad2(d.getUTCMinutes())}` : `${pad2(d.getUTCDate())}.${pad2(d.getUTCMonth() + 1)}`; }},
      localization: {timeFormatter: fmtTime, priceFormatter: (v: number) => num(v, prec)},
    } as any);
    const candles = chart.addCandlestickSeries({
      upColor: p.card, downColor: p.z600, borderUpColor: p.z600, borderDownColor: p.z600, wickUpColor: p.z600, wickDownColor: p.z600, lastValueVisible: false, priceLineVisible: false,
      priceFormat: {type: 'custom', formatter: (v: number) => num(v, prec), minMove: m.step},
    });
    chart.priceScale('right').applyOptions({scaleMargins: {top: 0.1, bottom: 0.2}});
    const vol = chart.addHistogramSeries({priceFormat: {type: 'volume'}, priceScaleId: 'vol', lastValueVisible: false, priceLineVisible: false, color: p.z400});
    chart.priceScale('vol').applyOptions({scaleMargins: {top: 0.84, bottom: 0}});
    const cd = bars.map((b, i) => (b ? {time: (b0 + i * tf) as UTCTimestamp, open: b.open, high: b.high, low: b.low, close: b.close} : {time: (b0 + i * tf) as UTCTimestamp}));
    candles.setData(cd as any);
    vol.setData(bars.map((b, i) => (b ? {time: (b0 + i * tf) as UTCTimestamp, value: b.q, color: p.z400 + '99'} : {time: (b0 + i * tf) as UTCTimestamp})) as any);
    // уровень: ступени цены версий — от рождения (или начала файла) до конца жизни
    const lvs: [number, number][] = raw.lvs || [];
    const t1 = raw.end != null ? timeAt(raw.end) : b0 + (bars.length - 1) * tf, tb = raw.born != null ? timeAt(raw.born) : b0;
    const lvl = chart.addLineSeries({color: p.fg, lineWidth: 2, lineStyle: LineStyle.Dashed, lastValueVisible: true, priceLineVisible: false, crosshairMarkerVisible: false, title: 'уровень',
      priceFormat: {type: 'custom', formatter: (v: number) => num(v, prec), minMove: m.step}});
    const ld: {time: UTCTimestamp; value: number}[] = [];
    for (let i = 0; i < bars.length; i++) {
      const t = b0 + i * tf;
      if (t < tb || t > t1) continue;
      let v = lvs.length ? lvs[0][1] : meta.level;
      for (const [mm, pr] of lvs) { if (timeAt(mm) <= t) v = pr; }
      ld.push({time: t as UTCTimestamp, value: v});
    }
    lvl.setData(ld);
    if (raw.zlo) candles.createPriceLine({price: raw.zlo, color: p.accent, lineWidth: 1, lineStyle: LineStyle.Dotted, axisLabelVisible: true, title: 'граница зоны'});
    // отметки: рождён, убит, конец жизни, «здесь был бы вход»
    const mk: SeriesMarker<Time>[] = [];
    if (raw.born != null && raw.born >= 0) mk.push({time: timeAt(raw.born) as UTCTimestamp, position: 'belowBar', shape: 'circle', color: p.mfg, text: 'рождён'});
    if (raw.kill != null) mk.push({time: timeAt(raw.kill) as UTCTimestamp, position: 'belowBar', shape: 'square', color: '#ef4444', text: meta.killLabel});
    if (raw.end != null) mk.push({time: timeAt(raw.end) as UTCTimestamp, position: 'belowBar', shape: 'square', color: '#a855f7', text: meta.endLabel});
    if (raw.zone != null) mk.push({time: timeAt(raw.zone) as UTCTimestamp, position: 'aboveBar', shape: 'arrowDown', color: dark ? '#60a5fa' : '#2563eb', text: meta.entryLabel});
    mk.sort((a, b) => +a.time - +b.time);
    candles.setMarkers(mk);
    // NATR — отдельный график под свечами (порог — линия)
    const nchart: IChartApi = createChart(nel, {
      width: nel.clientWidth || 600, height: nel.clientHeight || 96, ...opts(p), ...common,
      handleScale: {mouseWheel: true, pinch: true, axisPressedMouseMove: false},
      timeScale: {borderColor: p.border, visible: false, rightOffset: 0, fixLeftEdge: true, fixRightEdge: true, minBarSpacing: 0.4},
      localization: {timeFormatter: fmtTime, priceFormatter: (v: number) => num(v, 2)},
    } as any);
    const nl = nchart.addLineSeries({color: p.z600, lineWidth: 2, lastValueVisible: false, priceLineVisible: false, priceFormat: {type: 'custom', formatter: (v: number) => num(v, 2), minMove: 0.001}});
    nl.setData(nat.map((v, i) => (v == null ? {time: (b0 + i * tf) as UTCTimestamp} : {time: (b0 + i * tf) as UTCTimestamp, value: v})) as any);
    if (meta.natrThr != null) nl.createPriceLine({price: meta.natrThr, color: '#ef4444', lineWidth: 1, lineStyle: LineStyle.Dashed, axisLabelVisible: true, title: 'порог'});
    nchart.priceScale('right').applyOptions({scaleMargins: {top: 0.16, bottom: 0.1}});
    let rs = false;
    const link = (a: IChartApi, b: IChartApi) => a.timeScale().subscribeVisibleLogicalRangeChange(r => { if (rs || !r) return; rs = true; try { b.timeScale().setVisibleLogicalRange(r); } finally { rs = false; } });
    link(chart, nchart); link(nchart, chart);
    // окно: ±3 ч от минуты среза на минутках, всё окно (сутки) на 5-минутных
    const tc = timeAt(raw.sg);
    if (wide) chart.timeScale().fitContent();
    else chart.timeScale().setVisibleRange({from: (tc - 3 * 3600) as UTCTimestamp, to: (tc + 3 * 3600) as UTCTimestamp});
    const ro = new ResizeObserver(() => { chart.applyOptions({width: el.clientWidth}); nchart.applyOptions({width: nel.clientWidth}); });
    ro.observe(el);
    return () => { ro.disconnect(); chart.remove(); nchart.remove(); };
  }, [raw, wide, dark]);   // eslint-disable-line react-hooks/exhaustive-deps

  return (
    <div className="space-y-1" data-fn="chart">
      <div ref={box} className="h-[340px] w-full mob:h-[280px]" />
      <div ref={nbox} className="h-[96px] w-full" />
    </div>
  );
}
