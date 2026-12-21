import { ref } from 'vue'
import {
  makePackFilename,
  parseImportedPackJson,
  serializeQuestionPack,
} from '../domain/json-codec'
import type {
  ImportPackResult,
  QuestionItem,
  QuestionPack,
} from '../domain/types'
import {
  ensureSeededPacks,
  getDefaultPackStore,
  restoreSeedPacks,
} from '@/shared/storage/pack-store'
import type { QuestionPackStore } from '@/shared/storage/pack-store'

let storeOverride: QuestionPackStore | null = null

export function setQuestionBankStoreForTesting(
  store: QuestionPackStore | null,
): void {
  storeOverride = store
}

function resolveStore(explicit?: QuestionPackStore): QuestionPackStore {
  return explicit ?? storeOverride ?? getDefaultPackStore()
}

export function triggerTextDownload(
  filename: string,
  content: string,
  mimeType: string,
): void {
  const blob = new Blob([content], { type: mimeType })
  const url = URL.createObjectURL(blob)
  const link = document.createElement('a')
  link.href = url
  link.download = filename
  link.click()
  URL.revokeObjectURL(url)
}

export function useQuestionBank(explicitStore?: QuestionPackStore) {
  const store = resolveStore(explicitStore)
  const packs = ref<QuestionPack[]>([])
  const loading = ref(false)

  async function loadPacks(): Promise<QuestionPack[]> {
    loading.value = true
    try {
      const list = await ensureSeededPacks(store)
      packs.value = list
      return list
    } finally {
      loading.value = false
    }
  }

  async function getPack(id: string): Promise<QuestionPack | null> {
    await ensureSeededPacks(store)
    return store.get(id)
  }

  async function createPack(meta: {
    title: string
    subject: string
    description: string
  }): Promise<QuestionPack> {
    const now = new Date().toISOString()
    const pack: QuestionPack = {
      schemaVersion: 1,
      id: crypto.randomUUID(),
      title: meta.title.trim(),
      subject: meta.subject.trim(),
      description: meta.description.trim(),
      createdAt: now,
      updatedAt: now,
      questions: [],
    }
    await store.save(pack)
    await loadPacks()
    return pack
  }

  async function updatePack(pack: QuestionPack): Promise<QuestionPack> {
    const updated: QuestionPack = {
      ...pack,
      updatedAt: new Date().toISOString(),
    }
    await store.save(updated)
    await loadPacks()
    return updated
  }

  async function duplicatePack(id: string): Promise<QuestionPack | null> {
    const original = await store.get(id)
    if (!original) return null
    const now = new Date().toISOString()
    const copy: QuestionPack = {
      ...original,
      id: crypto.randomUUID(),
      title: `${original.title} (Salinan)`,
      createdAt: now,
      updatedAt: now,
      questions: original.questions.map((q) => ({
        ...q,
        id: crypto.randomUUID(),
      })),
    }
    await store.save(copy)
    await loadPacks()
    return copy
  }

  async function deletePack(id: string): Promise<void> {
    await store.remove(id)
    packs.value = await store.list()
  }

  function exportPackJson(pack: QuestionPack): void {
    triggerTextDownload(
      makePackFilename(pack.title),
      serializeQuestionPack(pack),
      'application/json;charset=utf-8',
    )
  }

  async function importJsonFile(raw: string): Promise<ImportPackResult> {
    const current = await store.list()
    const parsed = parseImportedPackJson(raw, new Set(current.map((p) => p.id)))
    if (!parsed.ok) return parsed
    await store.save(parsed.pack)
    await loadPacks()
    return parsed
  }

  async function importCsvPack(
    meta: { title: string; subject: string },
    questions: QuestionItem[],
  ): Promise<QuestionPack> {
    const now = new Date().toISOString()
    const pack: QuestionPack = {
      schemaVersion: 1,
      id: crypto.randomUUID(),
      title: meta.title.trim() || 'Paket Impor CSV',
      subject: meta.subject.trim(),
      description: `Diimpor dari CSV (${questions.length} soal)`,
      createdAt: now,
      updatedAt: now,
      questions,
    }
    await store.save(pack)
    await loadPacks()
    return pack
  }

  async function restoreSeeds(): Promise<number> {
    const added = await restoreSeedPacks(store)
    await loadPacks()
    return added
  }

  return {
    packs,
    loading,
    loadPacks,
    getPack,
    createPack,
    updatePack,
    duplicatePack,
    deletePack,
    exportPackJson,
    importJsonFile,
    importCsvPack,
    restoreSeeds,
  }
}
