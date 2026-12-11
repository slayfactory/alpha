// Runs src/worker.ts's activate(orca) over a mock host; the state comes through the `demo` storage key.
import { assert, mockHost, mountWorker, test } from 'orca/testing'
import * as main from './worker'

const now = Date.now()

test('lists running children and counts the finished ones', async () => {
  const host = mockHost({
    storage: {
      demo: {
        a: { type: 'executor', desc: 'исп · TK-1 · x · v1', model: 'Sonnet 5.5', start: now - 60_000, end: null },
        b: { type: 'critic', desc: 'крит · TK-2 · y · v1', model: 'Fable 5.2', start: now - 30_000, end: null }
      }
    }
  })
  const worker = await mountWorker(main, { host })
  const answer = (await worker.request('children.list')) as { running: { key: string; role: string }[]; doneToday: number; last: null }
  assert.deepEqual(answer.running.map((r) => [r.key, r.role]), [['a', 'исп'], ['b', 'крит']])
  assert.equal(answer.doneToday, 0)
  assert.equal(answer.last, null)
  assert.equal(worker.posts[0]?.event, 'children.changed') // the first poll pushes without a panel asking
  assert.deepEqual(worker.refusals, [])
  await worker.deactivate()
})
