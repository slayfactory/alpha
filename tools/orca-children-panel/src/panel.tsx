// Sidebar panel «Дети»: running child agents of the coordinator + how many finished today.
// The worker pushes a new summary within ~3 s of a change; the «Идёт» cell ticks by itself (RelativeTime).
import { atom, plugin, read, Row, set, Stack, Table, Text, type PanelContext } from 'orca'
import type { ChildrenSummary } from './protocol'

const EMPTY: ChildrenSummary = { running: [], doneToday: 0, last: null }
const state = atom<ChildrenSummary>(EMPTY)

export function setup(ctx: PanelContext): void {
  // the worker polls the hook's file and posts every change; this asks once so the first draw is not empty
  ctx.subscriptions.push(plugin.on('children.changed', (s) => set(state, s)))
  void plugin.request('children.list').then((s) => set(state, s), () => {})
}

export default function Panel() {
  const { running, doneToday, last } = read(state)
  const tail = last === null ? '' : ` (последний ${last.time}${last.result ? ', ' + last.result : ''})`
  return (
    <Stack gap="md">
      <Row gap="xs" align="center">
        <Text weight="semibold">Идут сейчас</Text>
        <Text weight="semibold" tone="accent">{running.length}</Text>
      </Row>
      <Table
        label="Дети координатора"
        emptyText="Сейчас никто не идёт"
        columns={[
          { key: 'role', label: 'Роль', width: 'xs' },
          { key: 'task', label: 'Задача', minWidth: 'md' },
          { key: 'model', label: 'Модель', width: 'sm', hideBelow: 'sm' },
          { key: 'since', label: 'Идёт', width: 'xs', align: 'end' }
        ]}
        rows={running.map((r) => ({
          key: r.key,
          cells: {
            role: r.role,
            task: r.task,
            model: r.model,
            since: { type: 'relative', at: r.startedAt, format: 'duration' }
          }
        }))}
      />
      <Text muted size="sm">{`закончили сегодня: ${doneToday}${tail}`}</Text>
    </Stack>
  )
}
