import { describe, expect, it } from 'vitest'
import examples from '../../../../docs/standards/field-rules.json'
import {
  emailSchema,
  nikSchema,
  nisnSchema,
  npsnSchema,
  optionalField,
  phoneSchema,
  postalCodeSchema,
  requiredField,
} from './fields'

const SCHEMAS = {
  nik: nikSchema,
  nisn: nisnSchema,
  npsn: npsnSchema,
  phone: phoneSchema,
  email: emailSchema,
  postalCode: postalCodeSchema,
}

function messageOf(schema: typeof nikSchema, value: string) {
  return schema.safeParse(value).error?.issues[0]?.message
}

describe('field rules', () => {
  it.each(examples)('$field "$input" gives $value', (example) => {
    const schema = SCHEMAS[example.field as keyof typeof SCHEMAS]
    const result = schema.safeParse(example.input)
    expect(result.success).toBe(example.ok)
    expect(result.data).toBe(example.value)
  })

  it('uses the sentence of the server', () => {
    expect(messageOf(nikSchema, 'ABC')).toBe('NIK harus 16 digit angka.')
    expect(messageOf(nikSchema, ' ')).toBe('NIK wajib diisi.')
    expect(messageOf(phoneSchema, '0221234567')).toBe(
      'Nomor telepon harus nomor seluler yang diawali 08 atau +628.',
    )
  })

  it('lets an optional field stay empty', () => {
    expect(optionalField('phone').parse('  ')).toBe('')
    expect(optionalField('phone').parse(undefined)).toBe('')
    expect(optionalField('phone').parse('+6281234567890')).toBe('081234567890')
    expect(optionalField('phone').safeParse('123').success).toBe(false)
  })

  it('keeps an old invalid value until it is changed', () => {
    let stored: string | null = 'ABC'
    const schema = requiredField('nik', () => stored)
    expect(schema.parse('ABC')).toBe('ABC')
    expect(schema.safeParse('ABD').success).toBe(false)
    stored = null
    expect(schema.safeParse('ABC').success).toBe(false)
  })
})
