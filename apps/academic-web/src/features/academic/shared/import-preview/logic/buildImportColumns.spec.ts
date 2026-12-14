import type { VNode } from 'vue'
import { describe, expect, it, vi } from 'vitest'
import type { ImportColumnDescriptor, ImportPreviewRow } from '../types'
import { buildImportColumns } from './buildImportColumns'

interface Row {
  name: string
  gender?: string
  password?: string
}

const descriptors: ImportColumnDescriptor[] = [
  { key: 'name', header: 'Nama', align: 'left', messageLabel: 'nama' },
  {
    key: 'gender',
    header: 'Jenis Kelamin',
    align: 'left',
    errorAliases: ['gender', 'jenis kelamin'],
    messageLabel: 'jenis kelamin',
    valueMap: { MALE: 'Laki-laki', FEMALE: 'Perempuan' },
  },
]

function columnId(column: {
  id?: string
  accessorKey?: string
}): string | undefined {
  return column.id ?? column.accessorKey
}

function renderCell<TData extends object>(
  columns: ReturnType<typeof buildImportColumns<TData>>,
  id: string,
  original: ImportPreviewRow<TData>,
): VNode {
  const column = columns.find((c) => columnId(c) === id)
  if (!column || typeof column.cell !== 'function') {
    throw new Error(`Missing cell renderer for column ${id}`)
  }
  const fn = column.cell as (ctx: {
    row: { original: ImportPreviewRow<TData> }
  }) => VNode
  return fn({ row: { original } })
}

describe('buildImportColumns', () => {
  it('orders columns as row -> identifier -> data columns -> password -> actions', () => {
    const columns = buildImportColumns<Row>({
      descriptors,
      actions: {},
      loading: false,
      onActionChange: vi.fn(),
    })

    expect(columns.map(columnId)).toEqual([
      'row',
      'identifier',
      'name',
      'gender',
      'password',
      'actions',
    ])
  })

  it('renders plain text for a data column with no error', () => {
    const columns = buildImportColumns<Row>({
      descriptors,
      actions: {},
      loading: false,
      onActionChange: vi.fn(),
    })
    const vnode = renderCell(columns, 'name', {
      row: 1,
      status: 'SUCCESS',
      data: { name: 'Budi' },
    })

    expect(vnode.children).toBe('Budi')
  })

  it('translates a value through valueMap before rendering', () => {
    const columns = buildImportColumns<Row>({
      descriptors,
      actions: {},
      loading: false,
      onActionChange: vi.fn(),
    })
    const vnode = renderCell(columns, 'gender', {
      row: 1,
      status: 'SUCCESS',
      data: { name: 'Budi', gender: 'MALE' },
    })

    expect(vnode.children).toBe('Laki-laki')
  })

  it('shows an error tooltip for a column matched by its aliases', () => {
    const columns = buildImportColumns<Row>({
      descriptors,
      actions: {},
      loading: false,
      onActionChange: vi.fn(),
    })
    const vnode = renderCell(columns, 'gender', {
      row: 1,
      status: 'FAILED',
      error: 'gender must be one of the following values: MALE, FEMALE',
      data: { name: 'Budi' },
    })

    expect(typeof vnode.children).not.toBe('string')
  })

  it('ignores a column whose aliases do not match the error text', () => {
    const columns = buildImportColumns<Row>({
      descriptors,
      actions: {},
      loading: false,
      onActionChange: vi.fn(),
    })
    const vnode = renderCell(columns, 'name', {
      row: 1,
      status: 'FAILED',
      error: 'gender must be one of the following values: MALE, FEMALE',
      data: { name: 'Budi' },
    })

    expect(vnode.children).toBe('Budi')
  })

  it('masks the password of a non-SUCCESS row instead of showing its value', () => {
    const columns = buildImportColumns<Row>({
      descriptors: [],
      actions: {},
      loading: false,
      onActionChange: vi.fn(),
    })
    const vnode = renderCell(columns, 'password', {
      row: 1,
      status: 'CONFLICT',
      existingId: 'id-1',
      data: { name: 'Budi', password: 'secret' },
    })

    expect(typeof vnode.children).not.toBe('string')
  })
})
