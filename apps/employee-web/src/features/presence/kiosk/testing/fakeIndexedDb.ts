import { vi } from 'vitest'
import type { QueuedScan } from '../types'

export function createFakeIndexedDb() {
  const storeMap = new Map<string, QueuedScan>()
  const makeRequest = <T>(getValue: () => T) => {
    const req: {
      result?: T
      onsuccess: (() => void) | null
      onerror: (() => void) | null
    } = {
      onsuccess: null,
      onerror: null,
    }
    queueMicrotask(() => {
      req.result = getValue()
      req.onsuccess?.()
    })
    return req
  }
  const fakeDb = {
    objectStoreNames: { contains: () => true },
    createObjectStore: vi.fn(),
    transaction: () => {
      const tx = {
        oncomplete: null as (() => void) | null,
        onabort: null as (() => void) | null,
        onerror: null as (() => void) | null,
        objectStore: () => ({
          put: (item: QueuedScan) => {
            storeMap.set(item.clientEventId, item)
            const req = makeRequest(() => item.clientEventId)
            queueMicrotask(() => tx.oncomplete?.())
            return req
          },
          getAll: () => makeRequest(() => Array.from(storeMap.values())),
          delete: (id: string) => {
            storeMap.delete(id)
            const req = makeRequest(() => undefined)
            queueMicrotask(() => tx.oncomplete?.())
            return req
          },
          count: () => makeRequest(() => storeMap.size),
        }),
      }
      return tx
    },
  }
  return {
    open: () => {
      const req = {
        result: fakeDb,
        onupgradeneeded: null as (() => void) | null,
        onsuccess: null as (() => void) | null,
        onerror: null as (() => void) | null,
      }
      queueMicrotask(() => {
        req.onupgradeneeded?.()
        req.onsuccess?.()
      })
      return req
    },
  }
}
