import * as z from 'zod'
import { errorSentence } from './error-sentences'

type FieldName = 'nik' | 'nisn' | 'npsn' | 'phone' | 'email' | 'postalCode'
type StoredValue = () => string | null | undefined

interface Rule {
  code: string
  parse: (trimmed: string) => string | undefined
}

const EMAIL =
  /^(?!\.)(?!.*\.\.)[a-z\d_'+.-]*[a-z\d_'+-]@(?:[a-z\d](?:[a-z\d-]*[a-z\d])?\.)+[a-z]{2,}$/

function digits(length: number): Rule['parse'] {
  const pattern = new RegExp(`^[0-9]{${length}}$`)
  return (value) => (pattern.test(value) ? value : undefined)
}

function parsePhone(value: string): string | undefined {
  const local = /^(?:\+62|0)(8[0-9]{8,11})$/.exec(
    value.replace(/[\s-]/g, ''),
  )?.[1]
  return local && `0${local}`
}

function parseEmail(value: string): string | undefined {
  const email = value.toLowerCase()
  return email.length <= 255 && EMAIL.test(email) ? email : undefined
}

const RULES: Record<FieldName, Rule> = {
  nik: { code: 'NIK_INVALID', parse: digits(16) },
  nisn: { code: 'NISN_INVALID', parse: digits(10) },
  npsn: { code: 'NPSN_INVALID', parse: digits(8) },
  postalCode: { code: 'POSTAL_CODE_INVALID', parse: digits(5) },
  phone: { code: 'PHONE_INVALID', parse: parsePhone },
  email: { code: 'EMAIL_INVALID', parse: parseEmail },
}

function check(name: FieldName, required: boolean, stored?: StoredValue) {
  return (raw: string, ctx: z.RefinementCtx): string => {
    const value = raw.trim()
    if (value === '' && !required) return ''
    if (value !== '' && value === stored?.()) return value
    const parsed = RULES[name].parse(value)
    if (parsed !== undefined) return parsed
    const code = value === '' ? 'FIELD_REQUIRED' : RULES[name].code
    ctx.addIssue({
      code: 'custom',
      message: errorSentence(code, { field: name }) ?? code,
    })
    return z.NEVER
  }
}

export function requiredField(name: FieldName, stored?: StoredValue) {
  return z.string().transform(check(name, true, stored))
}

export function optionalField(name: FieldName, stored?: StoredValue) {
  return z
    .string()
    .optional()
    .default('')
    .transform(check(name, false, stored))
}

export const nikSchema = requiredField('nik')
export const nisnSchema = requiredField('nisn')
export const npsnSchema = requiredField('npsn')
export const phoneSchema = requiredField('phone')
export const emailSchema = requiredField('email')
export const postalCodeSchema = requiredField('postalCode')
