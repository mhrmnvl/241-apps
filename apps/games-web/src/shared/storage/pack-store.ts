import { createSeedPacks } from '@/features/question-bank/domain/seed-packs'
import { questionPackSchema } from '@/features/question-bank/domain/types'
import type { QuestionPack } from '@/features/question-bank/domain/types'

const DB_NAME = 'mts241-games-bank'
const STORE_NAME = 'packs'
const DB_VERSION = 1

export interface QuestionPackStore {
  list(): Promise<QuestionPack[]>
  get(id: string): Promise<QuestionPack | null>
  save(pack: QuestionPack): Promise<void>
  remove(id: string): Promise<void>
}

function sortPacks(packs: QuestionPack[]): QuestionPack[] {
  return [...packs].sort((a, b) => b.updatedAt.localeCompare(a.updatedAt))
}

function clonePack(pack: QuestionPack): QuestionPack {
  const plain: unknown = JSON.parse(JSON.stringify(pack))
  return questionPackSchema.parse(plain)
}

function parseStoredPack(value: unknown): QuestionPack | null {
  const parsed = questionPackSchema.safeParse(value)
  return parsed.success ? parsed.data : null
}

function openDatabase(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(DB_NAME, DB_VERSION)
    request.onupgradeneeded = () => {
      const db = request.result
      if (!db.objectStoreNames.contains(STORE_NAME)) {
        db.createObjectStore(STORE_NAME, { keyPath: 'id' })
      }
    }
    request.onsuccess = () => resolve(request.result)
    request.onerror = () =>
      reject(request.error ?? new Error('Gagal membuka IndexedDB'))
  })
}

export function executeIdbTransaction<T>(
  db: IDBDatabase,
  mode: IDBTransactionMode,
  execute: (store: IDBObjectStore) => IDBRequest<T>,
): Promise<T> {
  return new Promise<T>((resolve, reject) => {
    let settled = false
    let capturedResult: T | undefined
    const closeOnce = () => {
      try {
        db.close()
      } catch {
        return
      }
    }
    const fail = (err: Error) => {
      if (settled) return
      settled = true
      closeOnce()
      reject(err)
    }

    try {
      const tx = db.transaction(STORE_NAME, mode)
      const store = tx.objectStore(STORE_NAME)
      const request = execute(store)
      request.onsuccess = () => {
        capturedResult = request.result
      }
      request.onerror = () =>
        fail(request.error ?? new Error('Permintaan IndexedDB gagal'))
      tx.oncomplete = () => {
        if (settled) return
        settled = true
        closeOnce()
        resolve(capturedResult as T)
      }
      tx.onerror = () =>
        fail(tx.error ?? new Error('Transaksi IndexedDB gagal'))
      tx.onabort = () =>
        fail(tx.error ?? new Error('Transaksi IndexedDB dibatalkan'))
    } catch (err) {
      fail(err instanceof Error ? err : new Error('Transaksi IndexedDB gagal'))
    }
  })
}

function runTransaction<T>(
  mode: IDBTransactionMode,
  execute: (store: IDBObjectStore) => IDBRequest<T>,
): Promise<T> {
  return openDatabase().then((db) => executeIdbTransaction(db, mode, execute))
}

export function createIndexedDbPackStore(): QuestionPackStore {
  return {
    async list() {
      const rows = await runTransaction<unknown[]>('readonly', (store) =>
        store.getAll(),
      )
      const valid: QuestionPack[] = []
      for (const row of rows) {
        const parsed = parseStoredPack(row)
        if (parsed) valid.push(parsed)
      }
      return sortPacks(valid)
    },
    async get(id) {
      const row = await runTransaction<unknown>('readonly', (store) =>
        store.get(id),
      )
      return parseStoredPack(row)
    },
    async save(pack) {
      const plain = clonePack(pack)
      await runTransaction('readwrite', (store) => store.put(plain))
    },
    async remove(id) {
      await runTransaction('readwrite', (store) => store.delete(id))
    },
  }
}

export function createMemoryPackStore(
  initial: QuestionPack[] = [],
): QuestionPackStore {
  const map = new Map<string, QuestionPack>()
  for (const pack of initial) map.set(pack.id, clonePack(pack))
  return {
    list() {
      return Promise.resolve(sortPacks([...map.values()].map(clonePack)))
    },
    get(id) {
      const found = map.get(id)
      return Promise.resolve(found ? clonePack(found) : null)
    },
    save(pack) {
      const plain = clonePack(pack)
      map.set(plain.id, plain)
      return Promise.resolve()
    },
    remove(id) {
      map.delete(id)
      return Promise.resolve()
    },
  }
}

let cachedDefaultStore: QuestionPackStore | null = null

export function getDefaultPackStore(): QuestionPackStore {
  if (cachedDefaultStore) return cachedDefaultStore
  cachedDefaultStore =
    typeof indexedDB !== 'undefined'
      ? createIndexedDbPackStore()
      : createMemoryPackStore()
  return cachedDefaultStore
}

export async function ensureSeededPacks(
  store: QuestionPackStore,
): Promise<QuestionPack[]> {
  const existing = await store.list()
  if (existing.length > 0) return existing
  const seeds = createSeedPacks()
  for (const pack of seeds) await store.save(pack)
  return store.list()
}

export async function restoreSeedPacks(
  store: QuestionPackStore,
): Promise<number> {
  const existing = await store.list()
  const existingIds = new Set(existing.map((p) => p.id))
  const seeds = createSeedPacks()
  let added = 0
  for (const pack of seeds) {
    if (!existingIds.has(pack.id)) {
      await store.save(pack)
      added += 1
    }
  }
  return added
}
