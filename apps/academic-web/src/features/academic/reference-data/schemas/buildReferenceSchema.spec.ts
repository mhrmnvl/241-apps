import { describe, expect, it } from 'vitest'
import type { ReferenceFieldDescriptor } from '../types'
import {
  buildInitialValues,
  buildReferenceSchema,
  omitReadOnlyOnEditFields,
} from './buildReferenceSchema'

describe('buildReferenceSchema', () => {
  it('validates required and maxLength constraints for text fields', () => {
    const fields: ReferenceFieldDescriptor[] = [
      {
        key: 'name',
        kind: 'text',
        label: 'Nama',
        required: true,
        maxLength: 5,
      },
      {
        key: 'note',
        kind: 'text',
        label: 'Catatan',
        maxLength: 10,
      },
    ]

    const schema = buildReferenceSchema(fields)

    expect(schema.safeParse({ name: '   ' }).success).toBe(false)
    expect(schema.safeParse({ name: '123456' }).success).toBe(false)

    const valid = schema.safeParse({ name: '  Halo  ' })
    expect(valid.success).toBe(true)
    if (valid.success) {
      expect(valid.data.name).toBe('Halo')
      expect(valid.data.note).toBe('')
    }
  })

  it('validates coerced integers, min/max bounds, and required vs optional number fields', () => {
    const fields: ReferenceFieldDescriptor[] = [
      {
        key: 'sequence',
        kind: 'number',
        label: 'Urutan',
        required: true,
        min: 1,
        max: 10,
      },
      {
        key: 'sortOrder',
        kind: 'number',
        label: 'Urutan Tampil',
        min: 0,
        default: 0,
      },
      {
        key: 'optionalRank',
        kind: 'number',
        label: 'Peringkat',
        min: 1,
      },
    ]

    const schema = buildReferenceSchema(fields)

    expect(schema.safeParse({ sequence: '' }).success).toBe(false)
    expect(schema.safeParse({ sequence: 'abc' }).success).toBe(false)
    expect(schema.safeParse({ sequence: '2.5' }).success).toBe(false)
    expect(schema.safeParse({ sequence: '0' }).success).toBe(false)
    expect(schema.safeParse({ sequence: '11' }).success).toBe(false)

    const valid = schema.safeParse({
      sequence: '3',
      sortOrder: '',
      optionalRank: '',
    })
    expect(valid.success).toBe(true)
    if (valid.success) {
      expect(valid.data.sequence).toBe(3)
      expect(valid.data.sortOrder).toBe(0)
      expect(valid.data.optionalRank).toBeUndefined()
    }
  })

  it('applies boolean defaults when omitted and preserves explicit values', () => {
    const fields: ReferenceFieldDescriptor[] = [
      { key: 'isActive', kind: 'boolean', label: 'Status' },
      { key: 'isDefault', kind: 'boolean', label: 'Bawaan', default: false },
    ]

    const schema = buildReferenceSchema(fields)
    const defaulted = schema.safeParse({})
    expect(defaulted.success).toBe(true)
    if (defaulted.success) {
      expect(defaulted.data.isActive).toBe(true)
      expect(defaulted.data.isDefault).toBe(false)
    }

    const explicit = schema.safeParse({ isActive: false, isDefault: true })
    expect(explicit.success).toBe(true)
    if (explicit.success) {
      expect(explicit.data.isActive).toBe(false)
      expect(explicit.data.isDefault).toBe(true)
    }
  })

  it('builds initial values for create and edit states', () => {
    const fields: ReferenceFieldDescriptor[] = [
      { key: 'name', kind: 'text', label: 'Nama', required: true },
      { key: 'sortOrder', kind: 'number', label: 'Urutan', default: 0 },
      { key: 'sequence', kind: 'number', label: 'Nomor' },
      { key: 'isActive', kind: 'boolean', label: 'Status', default: true },
    ]

    expect(buildInitialValues(fields)).toEqual({
      name: '',
      sortOrder: 0,
      sequence: null,
      isActive: true,
    })

    expect(
      buildInitialValues(fields, {
        id: '1',
        name: 'Ganjil',
        sortOrder: 2,
        sequence: 1,
        isActive: false,
      }),
    ).toEqual({
      name: 'Ganjil',
      sortOrder: 2,
      sequence: 1,
      isActive: false,
    })
  })

  it('omits readOnlyOnEdit text fields when building update payloads', () => {
    const fields: ReferenceFieldDescriptor[] = [
      {
        key: 'code',
        kind: 'text',
        label: 'Kode',
        required: true,
        readOnlyOnEdit: true,
      },
      { key: 'name', kind: 'text', label: 'Nama', required: true },
      { key: 'isActive', kind: 'boolean', label: 'Status', default: true },
    ]

    expect(
      omitReadOnlyOnEditFields(fields, {
        code: 'GANJIL',
        name: 'Semester Ganjil',
        isActive: true,
      }),
    ).toEqual({
      name: 'Semester Ganjil',
      isActive: true,
    })
  })
})
