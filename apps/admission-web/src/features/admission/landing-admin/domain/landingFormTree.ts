import type { LandingField } from '../data/landingFormConfig'
import type { LandingJson, LandingRecord } from '../types'

export function isLandingRecord(value: LandingJson): value is LandingRecord {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

export function cloneLandingRecord<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T
}

export function readPath(root: LandingRecord, path: string): LandingJson {
  let cursor: LandingJson = root
  for (const seg of path.split('.')) {
    if (Array.isArray(cursor)) {
      cursor = cursor[Number(seg)]
    } else if (isLandingRecord(cursor)) {
      cursor = cursor[seg]
    } else {
      return undefined
    }
  }
  return cursor
}

export function writePath(
  root: LandingRecord,
  path: string,
  value: LandingJson,
): void {
  const segs = path.split('.')
  let cursor: LandingJson = root
  for (let i = 0; i < segs.length - 1; i += 1) {
    const seg = segs[i] ?? ''
    const nextSeg = segs[i + 1] ?? ''
    const nextIsIndex = /^\d+$/.test(nextSeg)
    if (Array.isArray(cursor)) {
      const idx = Number(seg)
      cursor[idx] ??= nextIsIndex ? [] : {}
      cursor = cursor[idx]
    } else if (isLandingRecord(cursor)) {
      cursor[seg] ??= nextIsIndex ? [] : {}
      cursor = cursor[seg]
    }
  }
  const leaf = segs[segs.length - 1]
  if (leaf === undefined) return
  if (Array.isArray(cursor)) {
    cursor[Number(leaf)] = value
  } else if (isLandingRecord(cursor)) {
    cursor[leaf] = value
  }
}

function validateField(
  field: LandingField,
  value: LandingJson,
  prefix: string,
  errors: Record<string, string>,
  defaults: LandingRecord,
): void {
  const key = prefix ? `${prefix}.${field.name}` : field.name
  if (field.kind === 'text') {
    const text = typeof value === 'string' ? value.trim() : ''
    if (!field.optional && !text) errors[key] = `${field.label} wajib diisi`
    else if (text.length > field.max) {
      errors[key] = `Maksimal ${field.max} karakter`
    }
    return
  }
  if (field.kind === 'lines') {
    const arr = Array.isArray(value)
      ? value.filter(
          (v): v is string => typeof v === 'string' && v.trim() !== '',
        )
      : []
    if (arr.length === 0) errors[key] = `${field.label} wajib diisi`
    else if (arr.length > field.maxLines) {
      errors[key] = `Maksimal ${field.maxLines} baris`
    } else if (arr.some((line) => line.length > field.max)) {
      errors[key] = `Tiap baris maksimal ${field.max} karakter`
    }
    return
  }
  if (field.kind === 'tags') {
    const arr = Array.isArray(value)
      ? value.filter(
          (v): v is string => typeof v === 'string' && v.trim() !== '',
        )
      : []
    if (arr.length > field.maxItems) {
      errors[key] = `Maksimal ${field.maxItems} label`
    } else if (arr.some((tag) => tag.length > field.max)) {
      errors[key] = `Tiap label maksimal ${field.max} karakter`
    }
    return
  }
  if (field.kind === 'image') {
    if (!field.optional && !isLandingRecord(value)) {
      errors[key] = `${field.label} wajib dipilih`
    }
    return
  }
  if (field.kind === 'group') {
    const rec = isLandingRecord(value) ? value : {}
    for (const child of field.fields) {
      validateField(child, rec[child.name], key, errors, defaults)
    }
    return
  }
  const items = Array.isArray(value) ? value : []
  if (items.length < field.min) {
    errors[key] = `Minimal ${field.min} ${field.itemNoun}`
  }
  if (items.length > field.max) {
    errors[key] = `Maksimal ${field.max} ${field.itemNoun}`
  }
  items.forEach((item, index) => {
    const itemRec = isLandingRecord(item) ? item : {}
    const itemPrefix = `${key}.${index}`
    for (const child of field.fields) {
      validateField(child, itemRec[child.name], itemPrefix, errors, defaults)
    }
    const check = field.itemCheck?.(itemRec, defaults)
    if (check) errors[`${itemPrefix}.${check.path}`] = check.message
  })
}

export function validateLandingFields(
  fields: LandingField[],
  state: LandingRecord,
  defaults: LandingRecord,
): Record<string, string> {
  const errors: Record<string, string> = {}
  for (const field of fields) {
    validateField(field, state[field.name], '', errors, defaults)
  }
  return errors
}
