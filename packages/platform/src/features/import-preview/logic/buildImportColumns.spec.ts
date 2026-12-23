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
  { key: 'name', header: 'Nama', align: 'left' },
  {
    key: 'gender',
    header: 'Jenis Kelamin',
    align: 'left',
    valueMap: { MALE: 'Laki-laki', FEMALE: 'Perempuan' },
  },
]

const GENDER_REQUIRED = {
  code: 'FIELD_REQUIRED',
  message: 'Field required',
  data: { field: 'gender' },
}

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
  it('orders columns as row -> username -> data columns -> password -> actions', () => {
    const columns = buildImportColumns<Row>({
      descriptors,
      actions: {},
      loading: false,
      onActionChange: vi.fn(),
    })

    expect(columns.map(columnId)).toEqual([
      'row',
      'username',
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

  it('shows an issue in the column of its field', () => {
    const columns = buildImportColumns<Row>({
      descriptors,
      actions: {},
      loading: false,
      onActionChange: vi.fn(),
    })
    const vnode = renderCell(columns, 'gender', {
      row: 1,
      status: 'FAILED',
      issues: [GENDER_REQUIRED],
      data: { name: 'Budi' },
    })

    expect(typeof vnode.children).not.toBe('string')
  })

  it('keeps the other columns plain', () => {
    const columns = buildImportColumns<Row>({
      descriptors,
      actions: {},
      loading: false,
      onActionChange: vi.fn(),
    })
    const vnode = renderCell(columns, 'name', {
      row: 1,
      status: 'FAILED',
      issues: [GENDER_REQUIRED],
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
