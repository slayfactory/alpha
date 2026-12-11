// The plugin's own worker: reads the hook's state file every few seconds and pushes the summary to the open panels and the
// status bar item. 0 model tokens: the file is written by .claude/hooks/alpha_hooks.py (SubagentStart / SubagentStop).
// The worker is kept running while the plugin is enabled because the plugin has a status bar item (host API: statusBar.update).
import { readFile } from 'node:fs/promises'
import { homedir } from 'node:os'
import { join } from 'node:path'
import type { OrcaWorkerApi } from 'orca/worker'
import { summarize, type StateRow } from './children'
import type { ChildrenSummary } from './protocol'

const FILE = process.env.ALPHA_CHILDREN_FILE || join(homedir(), '.alpha', 'children.json')
const POLL_MS = 3000

async function readState(orca: OrcaWorkerApi): Promise<Record<string, StateRow>> {
  // `demo` in storage is for `orca plugin check` / `shot --scenario` only: fake rows without touching the real file.
  const demo = await orca.storage.get('demo')
  if (demo && typeof demo === 'object') return demo as Record<string, StateRow>
  try {
    const parsed = JSON.parse(await readFile(FILE, 'utf8'))
    return parsed && typeof parsed.agents === 'object' && parsed.agents ? parsed.agents : {}
  } catch {
    return {} // no file yet or half-written: an empty list, the next poll tries again
  }
}

let timer: ReturnType<typeof setInterval> | undefined

export default function activate(orca: OrcaWorkerApi): void {
  const read = async (): Promise<ChildrenSummary> => summarize(await readState(orca), Date.now())
  orca.panels.handle('children.list', read)

  let sent = ''
  const tick = async (): Promise<void> => {
    const s = await read()
    const key = JSON.stringify(s)
    if (key === sent) return
    sent = key
    orca.panels.post('children.changed', s)
    const n = s.running.length
    void orca.host.call('statusBar.update', { id: 'running', text: `дети: ${n}`, tone: n > 0 ? 'accent' : 'neutral' }).catch(() => {})
  }
  void tick()
  timer = setInterval(() => void tick(), POLL_MS)
}

export function deactivate(): void {
  if (timer) clearInterval(timer)
  timer = undefined
}
