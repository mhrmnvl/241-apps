import { describe, expect, it } from 'vitest'
import {
  normalizePublishYear,
  titleFormSchema,
  toCreateTitleInput,
  toUpdateCopyInput,
  toUpdateTitleInput,
} from './catalogSchemas'

describe('catalogSchemas nullable PATCH payload builders', () => {
  it('normalizes cleared FormattedNumberInput values for publishYear to null', async () => {
    expect(normalizePublishYear(0)).toBeNull()
    expect(normalizePublishYear('')).toBeNull()
    expect(normalizePublishYear(null)).toBeNull()
    expect(normalizePublishYear(2025)).toBe(2025)

    const base = {
      categoryId: 'cat-1',
      title: 'Fiqih',
      author: 'Penulis',
      publisher: '',
      isbn: '',
      ddcCode: '',
      shelfLocation: '',
      language: 'id',
      description: '',
    }

    const validNull = await titleFormSchema.parse({
      ...base,
      publishYear: null,
    })
    expect(validNull.errors).toEqual([])

    const invalidLow = await titleFormSchema.parse({
      ...base,
      publishYear: 1800,
    })
    expect(invalidLow.errors.length).toBeGreaterThan(0)
  })

  it('sends explicit null for cleared optional fields on title update', () => {
    const payload = toUpdateTitleInput({
      categoryId: 'cat-1',
      title: '  Fiqih Dasar  ',
      author: ' Ustadz A ',
      publisher: '   ',
      publishYear: null,
      isbn: '',
      ddcCode: '',
      shelfLocation: ' A-1 ',
      language: 'id',
      description: '   ',
    })

    expect(payload).toEqual({
      categoryId: 'cat-1',
      title: 'Fiqih Dasar',
      author: 'Ustadz A',
      publisher: null,
      publishYear: null,
      isbn: null,
      ddcCode: null,
      shelfLocation: 'A-1',
      language: 'id',
      description: null,
    })
  })

  it('normalizes create title payload and copy update notes to null when blank', () => {
    const created = toCreateTitleInput({
      categoryId: 'cat-1',
      title: 'Tafsir',
      author: 'Penulis',
      publisher: '',
      publishYear: 2026,
      isbn: '978-602-1',
      ddcCode: '',
      shelfLocation: '',
      language: 'id',
      description: '',
    })
    expect(created.publisher).toBeNull()
    expect(created.isbn).toBe('978-602-1')

    const copyPatch = toUpdateCopyInput({
      condition: 'GOOD',
      status: 'AVAILABLE',
      notes: '   ',
    })
    expect(copyPatch.notes).toBeNull()
  })
})
