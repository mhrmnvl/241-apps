import { uploadFormData } from '@mts241alikhlash/web-shared/utils/upload-form-data'
import { describe, expect, it } from 'vitest'

describe('uploadFormData', () => {
  it('appends file, scalar fields, and repeated array entries while skipping nullish values', () => {
    const file = new File(['xlsx'], 'template.xlsx', {
      type: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
    })

    const payload = uploadFormData(file, {
      teachingAssignmentId: 'ta-1',
      itemIds: ['item-1', 'item-2'],
      optionalNote: undefined,
      nullableNote: null,
    })

    const form = payload.bodySerializer()
    expect(form.get('file')).toBe(file)
    expect(form.get('teachingAssignmentId')).toBe('ta-1')
    expect(form.getAll('itemIds')).toEqual(['item-1', 'item-2'])
    expect(form.has('optionalNote')).toBe(false)
    expect(form.has('nullableNote')).toBe(false)
    expect(payload.body.file).toBe('template.xlsx')
  })
})
