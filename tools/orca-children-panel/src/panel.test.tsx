// `orca plugin test .` runs this in Node with the same runtime and checks Orca uses.
import { assert, mockHost, mount, test } from 'orca/testing'
import * as panel from './panel'

const now = Date.now()
const answer = {
  running: [
    { key: 'a1', role: 'исп', task: 'TK-1009 · children-panel · v1', model: 'Sonnet 5.5', startedAt: now - 17 * 60_000 },
    { key: 'a2', role: 'крит', task: 'TK-1006 · rules · v2', model: 'Fable 5.2', startedAt: now - 4 * 60_000 }
  ],
  doneToday: 3,
  last: { time: '14:32', result: 'LAND' }
}

test('draws the running children and the finished-today line', async () => {
  const host = mockHost({ requests: { 'children.list': () => answer } })
  const view = await mount(panel, { host })
  assert.deepEqual(view.rowsOf({ label: 'Дети координатора' }), ['a1', 'a2'])
  assert.deepEqual(view.columnsOf({ label: 'Дети координатора' }), ['role', 'task', 'model', 'since'])
  assert.ok(view.find({ text: 'Идут сейчас' }))
  assert.ok(view.find({ text: 'закончили сегодня: 3 (последний 14:32, LAND)' }))
  assert.deepEqual(view.errors, [])
  assert.deepEqual(view.refusals, [])
  await view.unmount()
})

test('a push from the worker redraws the table', async () => {
  const host = mockHost({ requests: { 'children.list': () => ({ running: [], doneToday: 0, last: null }) } })
  const view = await mount(panel, { host })
  assert.deepEqual(view.rowsOf({ label: 'Дети координатора' }), [])
  await view.post('children.changed', answer)
  assert.deepEqual(view.rowsOf({ label: 'Дети координатора' }), ['a1', 'a2'])
  await view.unmount()
})

test('nobody running: empty text and zero', async () => {
  const host = mockHost({ requests: { 'children.list': () => ({ running: [], doneToday: 0, last: null }) } })
  const view = await mount(panel, { host })
  assert.ok(view.find({ text: 'закончили сегодня: 0' }))
  assert.deepEqual(view.errors, [])
  await view.unmount()
})
