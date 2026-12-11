// Pure part of the panel: the hook's state file -> what the table shows. No I/O, so tests run it on fixtures.
import type { ChildrenSummary, RunningRow } from './protocol'

/** One row of ~/.alpha/children.json (alpha_hooks.py, track_start / track_stop). */
export interface StateRow {
  id?: string
  type?: string
  desc?: string
  model?: string
  start?: number
  end?: number | null
  result?: string
}

/** A child with no SubagentStop for this long is a lost one (crashed, killed): not shown as running. */
export const STALE_MS = 12 * 3600 * 1000

const ROLE_BY_TYPE: Record<string, string> = {
  executor: 'исп',
  verifier: 'пров',
  critic: 'крит',
  light: 'лёгк',
  reader: 'чит',
  'general-purpose': 'общий'
}
// «исп · TK-1009 · children-panel · v1» — the Agent call's title (preferences 17)
const TITLE = /^(исп|пров|крит|чит)\s*·\s*(.+)$/

export function roleAndTask(row: StateRow): { role: string; task: string } {
  const desc = (row.desc ?? '').trim()
  const m = TITLE.exec(desc)
  if (m) return { role: m[1], task: m[2] }
  const type = row.type ?? ''
  return { role: ROLE_BY_TYPE[type] ?? (type || '?'), task: desc || '—' }
}

export function hhmm(at: number): string {
  const d = new Date(at)
  return String(d.getHours()).padStart(2, '0') + ':' + String(d.getMinutes()).padStart(2, '0')
}

export function summarize(agents: Record<string, StateRow> | undefined, now: number): ChildrenSummary {
  const midnight = new Date(now)
  midnight.setHours(0, 0, 0, 0)
  const running: RunningRow[] = []
  let doneToday = 0
  let latest: StateRow | null = null
  for (const [id, row] of Object.entries(agents ?? {})) {
    const start = typeof row.start === 'number' ? row.start : 0
    if (typeof row.end !== 'number') {
      if (start > 0 && now - start < STALE_MS) {
        const { role, task } = roleAndTask(row)
        running.push({ key: id, role, task, model: row.model ?? '', startedAt: start })
      }
    } else if (row.end >= midnight.getTime()) {
      doneToday += 1
      if (latest === null || row.end > (latest.end as number)) latest = row
    }
  }
  running.sort((a, b) => a.startedAt - b.startedAt)
  const last = latest === null ? null : { time: hhmm(latest.end as number), result: latest.result ?? '' }
  return { running, doneToday, last }
}
