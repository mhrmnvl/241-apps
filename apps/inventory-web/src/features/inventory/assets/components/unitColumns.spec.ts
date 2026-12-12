// @vitest-environment happy-dom
import { describe, expect, it, vi } from 'vitest'
import type { InventoryStatus } from '../../reference-data/types'
import type { InventoryAssetUnit } from '../types'
import { createUnitColumns } from './unitColumns'

const STATUSES: InventoryStatus[] = [
  {
    id: 'st-avail',
    code: 'AVAILABLE',
    name: 'Tersedia',
    allowTransactions: true,
    systemKey: 'AVAILABLE',
    createdAt: '2026-01-01T00:00:00Z',
  },
  {
    id: 'st-loaned',
    code: 'LOANED',
    name: 'Dipinjam',
    allowTransactions: false,
    systemKey: 'LOANED',
    createdAt: '2026-01-01T00:00:00Z',
  },
]

function makeUnit(statusId: string): InventoryAssetUnit {
  return {
    id: 'u-1',
    assetId: 'a-1',
    unitNumber: 'AST-ELK/2026/001-01',
    barcode: null,
    currentBookValue: 1000000,
    conditionId: 'cond-1',
    statusId,
    locationId: 'loc-1',
    custodianId: null,
    notes: null,
    version: 1,
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
  }
}

describe('createUnitColumns delete confirmation', () => {
  it('uses ActionCell built-in AlertDialog delete instead of unconfirmed menu item', () => {
    const onDelete = vi.fn()
    const cols = createUnitColumns({
      statuses: STATUSES,
      isSaving: false,
      canUpdate: true,
      canDelete: true,
      onPrint: vi.fn(),
      onEdit: vi.fn(),
      onDelete,
    })
    const actionsCol = cols.find((col) => col.id === 'actions')
    expect(actionsCol).toBeDefined()
    const cellFn = actionsCol?.cell as (ctx: {
      row: { original: InventoryAssetUnit }
    }) => { props?: Record<string, unknown> }

    const availableVNode = cellFn({ row: { original: makeUnit('st-avail') } })
    expect(availableVNode.props?.hideDelete).toBe(false)
    expect(availableVNode.props?.deleteTitle).toBe('Hapus Unit?')
    expect(typeof availableVNode.props?.onDelete).toBe('function')
    const menuItems = (availableVNode.props?.items as { label: string }[]) ?? []
    expect(menuItems.some((item) => item.label === 'Hapus')).toBe(false)

    const loanedVNode = cellFn({ row: { original: makeUnit('st-loaned') } })
    expect(loanedVNode.props?.hideDelete).toBe(true)
  })
})
