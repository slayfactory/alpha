import {useEffect, useRef, useState} from 'react';
import {cn} from '@/lib/utils';

// В-341: chips of the filter bar and the searchable multi-select of coins (a count beside every coin = the trades left by the other filters)
export const chip = (on: boolean) => cn('h-8 rounded-md border px-2.5 text-[13px] tabular-nums transition-colors', on ? 'border-primary bg-primary text-primary-foreground' : 'bg-card hover:bg-hi');

export function CoinPick({coins, sel, onChange}: {coins: [string, number][]; sel: string[]; onChange: (s: string[]) => void}) {
  const [open, setOpen] = useState(false), [q, setQ] = useState(''), ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const h = (e: MouseEvent) => { if (ref.current && !ref.current.contains(e.target as Node)) setOpen(false); };
    document.addEventListener('mousedown', h);
    return () => document.removeEventListener('mousedown', h);
  }, [open]);
  const shown = coins.filter(([s]) => s.toUpperCase().includes(q.trim().toUpperCase()));
  const tog = (s: string) => onChange(sel.includes(s) ? sel.filter(x => x !== s) : [...sel, s]);
  const short = (s: string) => s.replace(/USDT$/, '');
  const label = sel.length === 0 ? 'все' : sel.length <= 2 ? sel.map(short).join(', ') : `${sel.length} из ${coins.length}`;
  return (
    <div ref={ref} className="relative inline-flex items-center gap-1" data-flt="coins">
      <span className="text-muted-foreground">Монеты</span>
      <button type="button" className={chip(sel.length > 0)} aria-expanded={open} onClick={() => setOpen(!open)}>{label} ▾</button>
      {open ? <div className="absolute left-0 top-10 z-30 w-64 rounded-md border bg-card p-2 text-[13px] shadow-lg">
        <input data-flt="coin-q" autoFocus type="search" placeholder="поиск монеты" className="h-7 w-full rounded border bg-card px-2 text-[13px]" value={q} onChange={e => setQ(e.target.value)} />
        <div className="mt-1 max-h-64 overflow-y-auto">
          {shown.map(([s, n]) => <label key={s} data-coin={s} className="flex cursor-pointer items-center gap-2 px-1 py-0.5 hover:bg-hi">
            <input type="checkbox" checked={sel.includes(s)} onChange={() => tog(s)} /><span className="flex-1">{short(s)}</span><span className="tabular-nums text-muted-foreground">{n}</span>
          </label>)}
          {shown.length === 0 ? <div className="px-1 py-2 text-muted-foreground">нет такой монеты</div> : null}
        </div>
        <div className="mt-2 flex gap-2">
          <button type="button" className={chip(false)} onClick={() => onChange([...new Set([...sel, ...shown.map(x => x[0])])])}>все показанные</button>
          <button type="button" className={chip(false)} onClick={() => onChange([])}>очистить</button>
        </div>
      </div> : null}
    </div>
  );
}
