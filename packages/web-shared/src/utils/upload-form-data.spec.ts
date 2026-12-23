import { describe, expect, it } from 'vitest'
import { uploadFormData } from './upload-form-data'

describe('uploadFormData', () => {
  const file = new File(['x'], 'kop.png', { type: 'image/png' })

  it('sends the file and describes it by name', () => {
    const { body, bodySerializer } = uploadFormData(file)
    expect(body).toEqual({ file: 'kop.png' })
    expect(bodySerializer().get('file')).toBe(file)
  })

  it('sends filled fields and repeats a list', () => {
    const { body, bodySerializer } = uploadFormData(file, {
      kind: 'A',
      size: 0,
      draft: false,
      note: undefined,
      empty: null,
      ids: ['1', '2'],
    })
    const form = bodySerializer()
    expect(body.kind).toBe('A')
    expect(form.get('size')).toBe('0')
    expect(form.get('draft')).toBe('false')
    expect(form.has('note')).toBe(false)
    expect(form.has('empty')).toBe(false)
    expect(form.getAll('ids')).toEqual(['1', '2'])
  })
})
