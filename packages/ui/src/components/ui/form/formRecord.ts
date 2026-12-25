import type { FormValue } from './injectionKeys'

type PathToken = string | number
export type FormRecord = Record<string, FormValue>

function parsePath(path: string): PathToken[] {
  const tokens: PathToken[] = []
  for (const match of path.matchAll(/([^.[\]]+)|\[(\d+)\]/g)) {
    if (match[2] !== undefined) tokens.push(Number(match[2]))
    else if (match[1] !== undefined) tokens.push(match[1])
  }
  return tokens
}

export function getByPath(source: FormRecord, path: string): FormValue {
  if (!path.includes('.') && !path.includes('[')) return source[path]
  let current: FormValue = source
  for (const token of parsePath(path)) {
    if (
      current === null ||
      current === undefined ||
      typeof current !== 'object'
    )
      return undefined
    current = (current as Record<PathToken, FormValue>)[token]
  }
  return current
}

export function setByPath(
  target: FormRecord,
  path: string,
  value: FormValue,
): void {
  if (!path.includes('.') && !path.includes('[')) {
    target[path] = value
    return
  }
  const tokens = parsePath(path)
  let current: Record<PathToken, FormValue> = target
  for (let i = 0; i < tokens.length - 1; i += 1) {
    const token = tokens[i]
    const nextToken = tokens[i + 1]
    const existing = current[token]
    if (
      existing === null ||
      existing === undefined ||
      typeof existing !== 'object'
    ) {
      current[token] = typeof nextToken === 'number' ? [] : {}
    }
    current = current[token] as Record<PathToken, FormValue>
  }
  const leaf = tokens[tokens.length - 1]
  if (leaf !== undefined) current[leaf] = value
}

export function cloneRecord<T extends FormRecord>(source: T): T {
  const result: FormRecord = {}
  for (const [key, value] of Object.entries(source)) {
    if (Array.isArray(value)) {
      result[key] = value.map((item: FormValue) =>
        item && typeof item === 'object'
          ? cloneRecord(item as FormRecord)
          : item,
      )
    } else if (value instanceof Date) {
      result[key] = new Date(value.getTime())
    } else if (value && typeof value === 'object') {
      result[key] = cloneRecord(value as FormRecord)
    } else {
      result[key] = value
    }
  }
  return result as T
}

export function replaceRecord(target: FormRecord, next: FormRecord): void {
  for (const key of Object.keys(target)) {
    if (!(key in next)) delete target[key]
  }
  for (const [key, value] of Object.entries(next)) {
    target[key] = value
  }
}
