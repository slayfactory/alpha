// The pure part: state file rows -> table rows and the «закончили сегодня» line.
import { assert, test } from 'orca/testing'
import { roleAndTask, summarize, STALE_MS } from './children'

const at = (h: number, m: number) => new Date(2026, 11, 11, h, m, 0).getTime()
const now = at(15, 0)

test('splits the title «роль · TK · тема · vN» and falls back to the type', () => {
  assert.deepEqual(roleAndTask({ desc: 'исп · TK-1009 · children-panel · v1' }), { role: 'исп', task: 'TK-1009 · children-panel · v1' })
  assert.deepEqual(roleAndTask({ type: 'general-purpose', desc: 'Translate cards' }), { role: 'общий', task: 'Translate cards' })
  assert.deepEqual(roleAndTask({ type: 'Explore' }), { role: 'Explore', task: '—' })
})

test('running = no end and not stale; sorted by start', () => {
  const s = summarize(
    {
      late: { type: 'critic', desc: 'крит · TK-2 · b · v1', start: at(14, 50), end: null },
      early: { type: 'executor', desc: 'исп · TK-1 · a · v1', model: 'Sonnet 5.5', start: at(14, 0), end: null },
      lost: { type: 'executor', desc: 'исп · TK-0 · old · v1', start: now - STALE_MS - 1, end: null }
    },
    now
  )
  assert.deepEqual(s.running.map((r) => r.key), ['early', 'late'])
  assert.equal(s.running[0].model, 'Sonnet 5.5')
})

test('finished today: count, the latest time and its first word; yesterday is not counted', () => {
  const s = summarize(
    {
      a: { start: at(9, 0), end: at(10, 5), result: 'PASS' },
      b: { start: at(11, 0), end: at(14, 32), result: 'LAND' },
      y: { start: at(1, 0) - 86_400_000, end: at(2, 0) - 86_400_000, result: 'FIX' }
    },
    now
  )
  assert.equal(s.doneToday, 2)
  assert.deepEqual(s.last, { time: '14:32', result: 'LAND' })
})

test('empty or missing state', () => {
  assert.deepEqual(summarize(undefined, now), { running: [], doneToday: 0, last: null })
})
