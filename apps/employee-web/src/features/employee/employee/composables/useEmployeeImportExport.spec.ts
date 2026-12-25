import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import type { BulkImportEmployeeRow } from '../types'
import { useEmployeeImportExport } from './useEmployeeImportExport'

const { api, toast } = vi.hoisted(() => ({
  api: { bulkImport: vi.fn(), resolveBulkImport: vi.fn() },
  toast: { success: vi.fn(), warning: vi.fn(), error: vi.fn() },
}))

vi.mock('../api/employeeApi', () => ({ employeeApi: api }))
vi.mock('vue-sonner', () => ({ toast }))

function employee(name: string): BulkImportEmployeeRow {
  return { name } as BulkImportEmployeeRow
}

const good = employee('Ahmad')
const refused = employee('Budi')

async function openedImport() {
  const onImportSuccess = vi.fn()
  const state = useEmployeeImportExport({
    exportParams: ref({}),
    onImportSuccess,
  })
  api.bulkImport.mockResolvedValue({
    total: 2,
    results: [
      { row: 2, status: 'NEW', data: good, issues: [] },
      { row: 3, status: 'NEW', data: refused, issues: [] },
    ],
  })
  await state.handleFileUpload(new File([], 'pegawai.xlsx'))
  return { state, onImportSuccess }
}

const decisions = [
  { action: 'update' as const, data: good },
  { action: 'update' as const, data: refused },
]

describe('useEmployeeImportExport', () => {
  beforeEach(() => vi.clearAllMocks())

  it('keeps the dialog open and marks the refused row', async () => {
    const { state, onImportSuccess } = await openedImport()
    api.resolveBulkImport.mockResolvedValue({
      updated: 1,
      skipped: 0,
      failed: 1,
      errors: [
        { index: 1, existingId: 'NEW_ROW', error: { code: 'NIP_TAKEN' } },
      ],
    })

    await state.handleResolveConflicts(decisions)

    expect(state.isConflictDialogOpen.value).toBe(true)
    expect(state.conflictRows.value.map((row) => row.status)).toEqual([
      'NEW',
      'FAILED',
    ])
    expect(onImportSuccess).toHaveBeenCalledOnce()
    expect(toast.warning).toHaveBeenCalledOnce()
  })

  it('closes the dialog when every row is saved', async () => {
    const { state } = await openedImport()
    api.resolveBulkImport.mockResolvedValue({
      updated: 2,
      skipped: 0,
      failed: 0,
      errors: [],
    })

    await state.handleResolveConflicts(decisions)

    expect(state.isConflictDialogOpen.value).toBe(false)
    expect(toast.success).toHaveBeenCalledOnce()
  })
})
