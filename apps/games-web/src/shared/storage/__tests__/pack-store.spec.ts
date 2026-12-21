import { reactive } from 'vue'
import { describe, expect, it, vi } from 'vitest'
import { createSeedPacks } from '@/features/question-bank/domain/seed-packs'
import {
  createMemoryPackStore,
  ensureSeededPacks,
  executeIdbTransaction,
  restoreSeedPacks,
} from '../pack-store'

describe('pack-store', () => {
  it('seeds 2 demo packs when empty and does not duplicate on second call', async () => {
    const store = createMemoryPackStore()
    const first = await ensureSeededPacks(store)
    expect(first).toHaveLength(2)
    const second = await ensureSeededPacks(store)
    expect(second).toHaveLength(2)
  })

  it('restoreSeedPacks adds missing seeds without deleting custom teacher packs', async () => {
    const base = createSeedPacks()[0]
    expect(base).toBeDefined()
    if (!base) return
    const customPack = { ...base, id: 'custom-1', title: 'UAS Fiqih' }
    const store = createMemoryPackStore([customPack])
    const added = await restoreSeedPacks(store)
    expect(added).toBe(2)
    const all = await store.list()
    expect(all.some((p) => p.id === 'custom-1')).toBe(true)
    expect(all).toHaveLength(3)
  })

  it('saves Vue reactive Proxy packs without DataCloneError', async () => {
    const base = createSeedPacks()[0]
    expect(base).toBeDefined()
    if (!base) return
    const reactivePack = reactive(structuredClone(base))
    const store = createMemoryPackStore()
    await expect(
      store.save({ ...reactivePack, title: 'Diubah dari Vue Ref' }),
    ).resolves.toBeUndefined()
    const saved = await store.get(base.id)
    expect(saved?.title).toBe('Diubah dari Vue Ref')
  })

  it('resolves IndexedDB transaction only on tx.oncomplete and closes DB on abort or throw', async () => {
    const close = vi.fn()
    const req: {
      result: string
      error: Error | null
      onsuccess: (() => void) | null
      onerror: (() => void) | null
    } = { result: 'ok', error: null, onsuccess: null, onerror: null }
    const tx: {
      error: Error | null
      oncomplete: (() => void) | null
      onerror: (() => void) | null
      onabort: (() => void) | null
      objectStore: () => Record<string, never>
    } = {
      error: null,
      oncomplete: null,
      onerror: null,
      onabort: null,
      objectStore: () => ({}),
    }
    const db = {
      transaction: () => tx,
      close,
    } as unknown as IDBDatabase

    let settled = false
    const promise = executeIdbTransaction<string>(db, 'readwrite', () => {
      return req as unknown as IDBRequest<string>
    }).then((val) => {
      settled = true
      return val
    })

    req.onsuccess?.()
    await Promise.resolve()
    expect(settled).toBe(false)
    tx.oncomplete?.()
    await expect(promise).resolves.toBe('ok')
    expect(close).toHaveBeenCalledTimes(1)

    const abortClose = vi.fn()
    const abortTx = {
      error: new Error('QuotaExceededError'),
      oncomplete: null as (() => void) | null,
      onerror: null as (() => void) | null,
      onabort: null as (() => void) | null,
      objectStore: () => ({}),
    }
    const abortDb = {
      transaction: () => abortTx,
      close: abortClose,
    } as unknown as IDBDatabase
    const abortPromise = executeIdbTransaction<string>(
      abortDb,
      'readwrite',
      () => req as unknown as IDBRequest<string>,
    )
    abortTx.onabort?.()
    await expect(abortPromise).rejects.toThrow(/QuotaExceededError|dibatalkan/i)
    expect(abortClose).toHaveBeenCalledTimes(1)

    const throwClose = vi.fn()
    const throwDb = {
      transaction: () => {
        throw new Error('sync fail')
      },
      close: throwClose,
    } as unknown as IDBDatabase
    await expect(
      executeIdbTransaction<string>(
        throwDb,
        'readwrite',
        () => req as unknown as IDBRequest<string>,
      ),
    ).rejects.toThrow('sync fail')
    expect(throwClose).toHaveBeenCalledTimes(1)
  })
})
