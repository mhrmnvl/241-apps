import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { onMounted, ref } from 'vue'
import { toast } from 'vue-sonner'
import { isInSeb, readSebProof, SebOutdatedError } from '@/shared/seb'
import { examSebApi, type SebConfig } from '../api/examSebApi'

const OUTSIDE_SEB = 'Buka halaman ini dari Safe Exam Browser.'
const NO_MATCH = 'Tidak cocok dengan konfigurasi aktif mana pun.'
const OUTDATED = 'Perbarui Safe Exam Browser ke versi terbaru.'

export function useSebSettings() {
  const configs = ref<SebConfig[]>([])
  const loading = ref(false)
  const error = ref<string | null>(null)

  const addOpen = ref(false)
  const generateOpen = ref(false)

  const deleteTarget = ref<SebConfig | null>(null)
  const deleting = ref(false)

  const testing = ref(false)
  const testMessage = ref<string | null>(null)

  async function load(): Promise<void> {
    loading.value = true
    error.value = null
    try {
      configs.value = await examSebApi.list()
    } catch (err: unknown) {
      error.value = readServiceError(
        err,
        'Gagal memuat konfigurasi Safe Exam Browser.',
      )
    } finally {
      loading.value = false
    }
  }

  function onSaved(created: SebConfig): void {
    configs.value = [...configs.value, created]
  }

  async function toggleActive(
    item: SebConfig,
    isActive: boolean,
  ): Promise<void> {
    try {
      const updated = await examSebApi.update(item.id, { isActive })
      configs.value = configs.value.map((row) =>
        row.id === item.id ? updated : row,
      )
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Status konfigurasi gagal diubah.'))
    }
  }

  async function confirmDelete(): Promise<void> {
    const target = deleteTarget.value
    if (target === null || deleting.value) return
    deleting.value = true
    try {
      await examSebApi.remove(target.id)
      configs.value = configs.value.filter((row) => row.id !== target.id)
      deleteTarget.value = null
      toast.success(`Konfigurasi ${target.name} dihapus.`)
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Konfigurasi gagal dihapus.'))
    } finally {
      deleting.value = false
    }
  }

  async function runTest(): Promise<void> {
    if (testing.value) return
    testing.value = true
    testMessage.value = null
    if (!isInSeb()) {
      testMessage.value = OUTSIDE_SEB
      testing.value = false
      return
    }
    try {
      const proof = await readSebProof()
      if (proof === null) {
        testMessage.value = OUTSIDE_SEB
        return
      }
      const result = await examSebApi.check({ seb: proof })
      testMessage.value = result.matched
        ? (result.configName ?? NO_MATCH)
        : NO_MATCH
    } catch (err: unknown) {
      testMessage.value =
        err instanceof SebOutdatedError
          ? OUTDATED
          : readServiceError(err, 'Uji konfigurasi gagal.')
    } finally {
      testing.value = false
    }
  }

  onMounted(load)

  return {
    configs,
    loading,
    error,
    addOpen,
    generateOpen,
    deleteTarget,
    deleting,
    testing,
    testMessage,
    load,
    onSaved,
    toggleActive,
    confirmDelete,
    runTest,
  }
}
