// The panel <-> worker contract, declared once: src/panel.tsx and src/worker.ts both read it.
export {}

/** One running child, ready to draw. */
export interface RunningRow {
  key: string
  /** «исп», «пров», «крит» or the agent type. */
  role: string
  task: string
  model: string
  /** Epoch ms the child started; the table cell ticks by itself. */
  startedAt: number
}

export interface ChildrenSummary {
  running: RunningRow[]
  /** Children that finished since local midnight. */
  doneToday: number
  /** The latest of them: local «HH:MM» and the first word of its final report. */
  last: { time: string; result: string } | null
}

declare module 'orca' {
  interface PluginRequests {
    /** Reads ~/.alpha/children.json (written by the SubagentStart / SubagentStop hooks) and sums it up. */
    'children.list': { output: ChildrenSummary }
  }
  interface PluginPanelEvents {
    /** Posted to every open panel when the summary changes (the worker checks the file every few seconds). */
    'children.changed': ChildrenSummary
  }
}
