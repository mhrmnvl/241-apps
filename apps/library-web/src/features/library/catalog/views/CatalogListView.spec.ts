import { describe, expect, it } from 'vitest'
import { createTitleColumns } from '../components/titleColumns'
import type { BookTitle } from '../types'

const SAMPLE_TITLE: BookTitle = {
  id: 'title-1',
  categoryId: 'cat-1',
  categoryName: 'Fiqih',
  title: 'Fiqih Sunnah',
  author: 'Sayyid Sabiq',
  publisher: 'Pena',
  publishYear: 2024,
  isbn: '978-1',
  ddcCode: '2X4',
  shelfLocation: 'A-1',
  language: 'id',
  description: null,
  totalCopies: 3,
  availableCopies: 2,
  createdAt: '2026-12-08T00:00:00Z',
  updatedAt: '2026-12-08T00:00:00Z',
}

describe('catalog title columns RBAC gating', () => {
  it('renders ActionCell when canManage is true and Detail button when read-only', () => {
    const managerCols = createTitleColumns({
      canManage: true,
      onView: () => undefined,
      onEdit: () => undefined,
      onDelete: () => Promise.resolve(),
    })
    const readerCols = createTitleColumns({
      canManage: false,
      onView: () => undefined,
      onEdit: () => undefined,
      onDelete: () => Promise.resolve(),
    })

    const actionColManager = managerCols.find((col) => col.id === 'actions')
    const actionColReader = readerCols.find((col) => col.id === 'actions')

    expect(actionColManager?.cell).toBeDefined()
    expect(actionColReader?.cell).toBeDefined()

    const managerNode = actionColManager?.cell?.({
      row: { original: SAMPLE_TITLE, index: 0 },
    })
    const readerNode = actionColReader?.cell?.({
      row: { original: SAMPLE_TITLE, index: 0 },
    })

    expect(managerNode).toBeTruthy()
    expect(readerNode).toBeTruthy()
    expect(JSON.stringify(managerNode)).toContain('Eksemplar')
    expect(JSON.stringify(readerNode)).not.toContain('Hapus')
  })
})
