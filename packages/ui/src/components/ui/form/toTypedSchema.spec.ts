import { describe, expect, it } from 'vitest'
import { z } from 'zod'
import { toTypedSchema } from './toTypedSchema'

const schema = toTypedSchema(
  z.object({
    name: z.string().min(1, 'Nama wajib diisi'),
    isActive: z.boolean().default(true),
    parents: z.array(
      z.object({ phone: z.string().min(8, 'Nomor terlalu pendek') }),
    ),
  }),
)

describe('toTypedSchema', () => {
  it('returns the parsed value when the input is valid', async () => {
    const result = await schema.parse({ name: 'Ali', parents: [] })

    expect(result).toEqual({
      value: { name: 'Ali', isActive: true, parents: [] },
      errors: [],
    })
  })

  it('groups the messages by vee-validate field path', async () => {
    const result = await schema.parse({
      name: '',
      parents: [{ phone: '1' }],
    })

    expect(result.value).toBeUndefined()
    expect(result.errors).toEqual([
      { path: 'name', errors: ['Nama wajib diisi'] },
      { path: 'parents[0].phone', errors: ['Nomor terlalu pendek'] },
    ])
  })

  it('reports an error on the whole form under an empty path', async () => {
    const refined = toTypedSchema(
      z.object({ a: z.string() }).refine(() => false, 'Tidak valid'),
    )

    const result = await refined.parse({ a: 'x' })

    expect(result.errors).toEqual([{ path: '', errors: ['Tidak valid'] }])
  })

  it('casts a valid value and leaves an invalid one as given', () => {
    expect(schema.cast!({ name: 'Ali', parents: [] })).toEqual({
      name: 'Ali',
      isActive: true,
      parents: [],
    })
    expect(schema.cast!({ name: '' })).toEqual({ name: '' })
  })
})
