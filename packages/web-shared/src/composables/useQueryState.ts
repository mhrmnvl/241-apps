import { PAGINATION } from '../constants/pagination'
import { computed, ref } from 'vue'
import type { Ref, WritableComputedRef } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import type { LocationQueryValue, Router } from 'vue-router'

export interface QueryCodec<T> {
  defaultValue: T
  parse: (raw: string | null) => T
  serialize: (value: T) => string | undefined
  equals?: (a: T, b: T) => boolean
}

export interface SortQueryValue {
  id: string
  desc: boolean
}

interface PendingBatch {
  updates: Map<string, string | undefined>
  scheduled: boolean
  version: Ref<number>
}

const batches = new WeakMap<Router, PendingBatch>()

function getBatch(router: Router): PendingBatch {
  let batch = batches.get(router)
  if (!batch) {
    batch = { updates: new Map(), scheduled: false, version: ref(0) }
    batches.set(router, batch)
  }
  return batch
}

function firstValue(
  raw: LocationQueryValue | LocationQueryValue[] | undefined,
): string | null {
  if (Array.isArray(raw)) {
    const head = raw[0]
    return typeof head === 'string' ? head : null
  }
  return typeof raw === 'string' ? raw : null
}

function sameQuery(
  left: Record<string, LocationQueryValue | LocationQueryValue[]>,
  right: Record<string, LocationQueryValue | LocationQueryValue[]>,
): boolean {
  const leftKeys = Object.keys(left)
  const rightKeys = Object.keys(right)
  if (leftKeys.length !== rightKeys.length) return false
  return leftKeys.every((key) => left[key] === right[key])
}

export function queryString(defaultValue = ''): QueryCodec<string> {
  return {
    defaultValue,
    parse: (raw) => raw ?? defaultValue,
    serialize: (value) => (value === defaultValue ? undefined : value),
  }
}

export function queryInt(defaultValue: number, min = 1): QueryCodec<number> {
  return {
    defaultValue,
    parse: (raw) => {
      if (raw === null || !/^-?\d+$/.test(raw)) return defaultValue
      const parsed = Number(raw)
      return Number.isSafeInteger(parsed) && parsed >= min
        ? parsed
        : defaultValue
    },
    serialize: (value) => (value === defaultValue ? undefined : String(value)),
  }
}

export function queryPageSize(): QueryCodec<number> {
  const codec = queryInt(PAGINATION.DEFAULT_PAGE_SIZE)
  return {
    ...codec,
    parse: (raw) => {
      const size = codec.parse(raw)
      return size <= PAGINATION.FETCH_PAGE_SIZE ? size : codec.defaultValue
    },
  }
}

export function queryBoolean(defaultValue = false): QueryCodec<boolean> {
  return {
    defaultValue,
    parse: (raw) => {
      if (raw === 'true' || raw === '1') return true
      if (raw === 'false' || raw === '0') return false
      return defaultValue
    },
    serialize: (value) => (value === defaultValue ? undefined : String(value)),
  }
}

export function queryEnum<const T extends string>(
  allowed: readonly T[],
  defaultValue: T,
): QueryCodec<T> {
  return {
    defaultValue,
    parse: (raw) =>
      raw !== null && allowed.includes(raw as T) ? (raw as T) : defaultValue,
    serialize: (value) => (value === defaultValue ? undefined : value),
  }
}

export function querySort(
  defaultValue: SortQueryValue | null,
): QueryCodec<SortQueryValue | null> {
  const equals = (a: SortQueryValue | null, b: SortQueryValue | null) =>
    a === b || (a !== null && b !== null && a.id === b.id && a.desc === b.desc)
  return {
    defaultValue,
    equals,
    parse: (raw) => {
      if (raw === null) return defaultValue
      if (raw === 'none') return null
      const sep = raw.lastIndexOf(':')
      if (sep <= 0) return defaultValue
      const id = raw.slice(0, sep)
      const dir = raw.slice(sep + 1)
      if (dir !== 'asc' && dir !== 'desc') return defaultValue
      return { id, desc: dir === 'desc' }
    },
    serialize: (value) => {
      if (equals(value, defaultValue)) return undefined
      if (value === null) return 'none'
      return `${value.id}:${value.desc ? 'desc' : 'asc'}`
    },
  }
}

export function useQueryState<T>(
  key: string,
  codec: QueryCodec<T>,
): WritableComputedRef<T> | Ref<T> {
  const route = useRoute()
  const router = useRouter()
  if (!route || !router) {
    return ref(codec.defaultValue) as Ref<T>
  }

  const batch = getBatch(router)

  return computed<T>({
    get() {
      void batch.version.value
      if (batch.updates.has(key)) {
        const queued = batch.updates.get(key)
        return codec.parse(queued ?? null)
      }
      return codec.parse(firstValue(route.query[key]))
    },
    set(nextValue) {
      const equals = codec.equals ?? Object.is
      const current = batch.updates.has(key)
        ? codec.parse(batch.updates.get(key) ?? null)
        : codec.parse(firstValue(route.query[key]))
      if (equals(current, nextValue)) return

      batch.updates.set(key, codec.serialize(nextValue))
      batch.version.value += 1

      if (batch.scheduled) return
      batch.scheduled = true
      queueMicrotask(() => {
        const pending = new Map(batch.updates)
        batch.updates.clear()
        batch.scheduled = false
        const nextQuery: Record<
          string,
          LocationQueryValue | LocationQueryValue[]
        > = { ...route.query }
        for (const [paramKey, paramValue] of pending) {
          if (paramValue === undefined) delete nextQuery[paramKey]
          else nextQuery[paramKey] = paramValue
        }
        if (!sameQuery(route.query, nextQuery)) {
          void router.replace({ query: nextQuery })
        }
      })
    },
  })
}
