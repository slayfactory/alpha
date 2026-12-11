// `orca plugin check` renders the panel once per scenario; `orca plugin shot --scenario demo` draws the second one.
// `demo` is read by the worker instead of ~/.alpha/children.json (two fake running rows + one finished today).
import { defineCheck } from 'orca/testing'

const now = Date.now()
const min = 60_000
const midnight = new Date(now).setHours(0, 0, 0, 0)
const finished = midnight + (now - midnight) / 2 // always «today», whatever the clock says

export default defineCheck({
  empty: {},
  demo: {
    storage: {
      demo: {
        a1: { id: 'a1', type: 'executor', desc: 'исп · TK-1009 · children-panel · v1', model: 'Sonnet 5.5', start: now - 17 * min, end: null },
        a2: { id: 'a2', type: 'critic', desc: 'крит · TK-1006 · rules-and-tokens · v2', model: 'Fable 5.2', start: now - 4 * min, end: null },
        a3: { id: 'a3', type: 'verifier', desc: 'пров · TK-1006 · rules-rebuild · v3', model: 'Opus 5.5', start: finished - 30 * min, end: finished, result: 'LAND' }
      }
    }
  }
})
