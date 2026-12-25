import { describe, expect, it } from 'vitest'
import { createReferenceSchema } from './referenceSchema'

describe('createReferenceSchema', () => {
  it('needs a code of at most the given length when the table has codes', () => {
    const schema = createReferenceSchema(3)
    const accepts = (code: string) =>
      schema.safeParse({ code, name: 'Guru Tetap' }).success
    expect(accepts('GTY')).toBe(true)
    expect(accepts(' ')).toBe(false)
    expect(accepts('GTYX')).toBe(false)
  })

  it('ignores the code when the table has none, but still needs a name', () => {
    const schema = createReferenceSchema(null)
    expect(schema.safeParse({ code: '', name: 'Islam' }).success).toBe(true)
    expect(schema.safeParse({ code: '', name: ' ' }).success).toBe(false)
  })
})
