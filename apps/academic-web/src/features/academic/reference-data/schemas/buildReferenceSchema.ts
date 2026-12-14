import { z } from 'zod'
import type {
  ReferenceFieldDescriptor,
  ReferenceFormValues,
  ReferenceNumberField,
  ReferenceRecord,
  ReferenceTextField,
} from '../types'

function normalizeTextInput(value: unknown): unknown {
  if (value === null || value === undefined) return ''
  return value
}

function normalizeNumberInput(value: unknown): unknown {
  if (value === '' || value === null || value === undefined) return undefined
  if (typeof value === 'string') {
    const trimmed = value.trim()
    if (trimmed === '') return undefined
    const parsed = Number(trimmed)
    return Number.isNaN(parsed) ? value : parsed
  }
  return value
}

function buildTextSchema(field: ReferenceTextField): z.ZodType {
  let schema = z.string({ error: `${field.label} wajib diisi.` }).trim()

  if (field.required) {
    schema = schema.min(1, `${field.label} wajib diisi.`)
  }
  if (field.maxLength !== undefined) {
    schema = schema.max(
      field.maxLength,
      `${field.label} maksimal ${field.maxLength} karakter.`,
    )
  }

  return field.required
    ? z.preprocess(normalizeTextInput, schema)
    : z.preprocess(normalizeTextInput, schema.optional().default(''))
}

function buildNumberSchema(field: ReferenceNumberField): z.ZodType {
  let schema = z
    .number({
      error: (issue) =>
        issue.input === undefined
          ? `${field.label} wajib diisi.`
          : `${field.label} harus berupa angka.`,
    })
    .int(`${field.label} harus bilangan bulat.`)

  if (field.min !== undefined) {
    schema = schema.min(field.min, `${field.label} minimal ${field.min}.`)
  }
  if (field.max !== undefined) {
    schema = schema.max(field.max, `${field.label} maksimal ${field.max}.`)
  }

  if (field.required) {
    return z.preprocess(normalizeNumberInput, schema)
  }
  if (field.default !== undefined) {
    return z.preprocess(
      normalizeNumberInput,
      schema.optional().default(field.default),
    )
  }
  return z.preprocess(normalizeNumberInput, schema.optional())
}

export function buildReferenceSchema(
  fields: readonly ReferenceFieldDescriptor[],
): z.ZodObject<Record<string, z.ZodType>> {
  const shape: Record<string, z.ZodType> = {}

  for (const field of fields) {
    if (field.kind === 'text') {
      shape[field.key] = buildTextSchema(field)
    } else if (field.kind === 'number') {
      shape[field.key] = buildNumberSchema(field)
    } else {
      shape[field.key] = z.boolean().default(field.default ?? true)
    }
  }

  return z.object(shape)
}

export function buildInitialValues(
  fields: readonly ReferenceFieldDescriptor[],
  record?: ReferenceRecord | null,
): ReferenceFormValues {
  const values: ReferenceFormValues = {}

  for (const field of fields) {
    const existing = record?.[field.key]
    if (field.kind === 'text') {
      values[field.key] = typeof existing === 'string' ? existing : ''
    } else if (field.kind === 'number') {
      values[field.key] =
        typeof existing === 'number' ? existing : (field.default ?? null)
    } else {
      values[field.key] =
        typeof existing === 'boolean' ? existing : (field.default ?? true)
    }
  }

  return values
}

export function omitReadOnlyOnEditFields(
  fields: readonly ReferenceFieldDescriptor[],
  values: ReferenceFormValues,
): ReferenceFormValues {
  const payload: ReferenceFormValues = {}

  for (const field of fields) {
    if (field.kind === 'text' && field.readOnlyOnEdit) continue
    payload[field.key] = values[field.key]
  }

  return payload
}

export function toReferenceFormValues(
  fields: readonly ReferenceFieldDescriptor[],
  raw: Record<string, unknown>,
): ReferenceFormValues {
  const result: ReferenceFormValues = {}

  for (const field of fields) {
    const candidate: unknown = raw[field.key]
    if (
      typeof candidate === 'string' ||
      typeof candidate === 'number' ||
      typeof candidate === 'boolean' ||
      candidate === null ||
      candidate === undefined
    ) {
      result[field.key] = candidate
    }
  }

  return result
}
