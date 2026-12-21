import { describe, expect, it, vi } from 'vitest'
import type { VNode } from 'vue'
import { buildRoomColumns } from './roomColumns'
import type { ExamRoom } from '../types'

const room = (overrides: Partial<ExamRoom> = {}): ExamRoom => ({
  id: 'r1',
  eventId: 'e1',
  code: 'R01',
  name: 'Ruang 01',
  building: null,
  capacity: 30,
  technicianUserId: 'tech-1',
  tokenRotation: 0,
  ...overrides,
})

function actionProps(
  options: Parameters<typeof buildRoomColumns>[0],
  target = room(),
) {
  const column = buildRoomColumns(options).find(
    (candidate) => candidate.id === 'actions',
  )
  const cell = column?.cell as (context: unknown) => VNode
  const node = cell({ row: { original: target } }) as VNode & {
    component?: { props: Record<string, unknown> }
    props?: Record<string, unknown>
  }
  return (node.props ?? node.component?.props ?? {}) as {
    items: { label: string }[]
    hideEdit: boolean
  }
}

const base = {
  canManage: false,
  technicianName: () => 'Teknisi',
  onEdit: vi.fn(),
}

describe('buildRoomColumns', () => {
  it('lists no, code, name, building, capacity, technician and actions', () => {
    expect(buildRoomColumns(base).map((column) => column.id)).toEqual([
      'no',
      'code',
      'name',
      'building',
      'capacity',
      'technician',
      'actions',
    ])
  })

  it('keeps room setup free of live exam token or time actions', () => {
    expect(actionProps({ ...base, canManage: true }).items).toEqual([])
  })

  it('keeps edit behind exam-events.manage', () => {
    expect(actionProps(base).hideEdit).toBe(true)
    expect(actionProps({ ...base, canManage: true }).hideEdit).toBe(false)
  })
})
