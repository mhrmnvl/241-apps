import { computed, ref, type Ref } from 'vue'
import { examBankService } from '@/features/exam-bank/services/examBankService'
import type { ImportPreview, ImportResult } from '@/features/exam-bank/types'

const MAX_BYTES = 10 * 1024 * 1024

export function usePackageImport(packageId: Ref<string>) {
  const file = ref<File | null>(null)
  const preview = ref<ImportPreview | null>(null)
  const confirmDuplicates = ref(false)
  const previewOpen = ref(false)
  const previewing = ref(false)
  let picks = 0
  const importing = ref(false)
  const problem = ref<string | null>(null)
  const fileProblem = ref(false)
  const result = ref<ImportResult | null>(null)

  const canSubmit = computed(
    () =>
      preview.value !== null &&
      (preview.value.canSave ||
        (preview.value.errors.length === 0 && confirmDuplicates.value)),
  )

  async function pickFile(event: Event) {
    const input = event.target instanceof HTMLInputElement ? event.target : null
    const chosen = input?.files?.[0] ?? null
    const pick = ++picks
    problem.value = null
    result.value = null
    file.value = null
    preview.value = null
    previewing.value = false
    confirmDuplicates.value = false
    fileProblem.value = false
    if (!chosen) return
    if (!/\.(xlsx|docx)$/i.test(chosen.name)) {
      problem.value = 'Berkas harus .xlsx atau .docx.'
      fileProblem.value = true
      return
    }
    if (chosen.size > MAX_BYTES) {
      problem.value = 'Ukuran berkas maksimal 10 MB.'
      fileProblem.value = true
      return
    }
    file.value = chosen
    previewing.value = true
    const response = await examBankService.previewImport({
      file: chosen,
      packageId: packageId.value,
    })
    if (pick !== picks) return
    previewing.value = false
    if (response.success) {
      preview.value = response.data
      previewOpen.value = true
    } else {
      file.value = null
      problem.value = response.error
    }
  }

  function clearFile() {
    picks++
    fileProblem.value = false
    previewOpen.value = false
    previewing.value = false
    file.value = null
    preview.value = null
    confirmDuplicates.value = false
  }

  async function submit() {
    if (!file.value) {
      problem.value = 'Pilih berkas Excel atau Word dahulu.'
      return
    }
    importing.value = true
    problem.value = null
    result.value = null
    const response = await examBankService.importQuestions({
      file: file.value,
      packageId: packageId.value,
      confirmDuplicates: confirmDuplicates.value,
    })
    importing.value = false
    if (response.success) {
      result.value = response.data
      file.value = null
      preview.value = null
      confirmDuplicates.value = false
      previewOpen.value = false
    } else {
      problem.value = response.error
    }
  }

  return {
    file,
    preview,
    confirmDuplicates,
    previewOpen,
    previewing,
    importing,
    problem,
    fileProblem,
    result,
    canSubmit,
    pickFile,
    clearFile,
    submit,
  }
}
