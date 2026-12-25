import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { downloadBlob } from '@mts241alikhlash/web-shared/utils/download'
import { ref, type Ref } from 'vue'
import { toast } from 'vue-sonner'
import {
  markFailedRows,
  type ImportPreviewRow,
  type ImportResolveDecision,
} from '@mts241alikhlash/platform/import-preview'
import { studentApi } from '../api/studentApi'
import type { BulkImportStudentRow, ResolveBulkImportError } from '../types'

const BATCH_SIZE = 25

export function useStudentImportExport(options: {
  search: Ref<string>
  classroomId: Ref<string>
  gradeId: Ref<string>
  onImportSuccess: () => void
}) {
  const isImportExportOpen = ref(false)
  const isImporting = ref(false)
  const isConflictDialogOpen = ref(false)
  const isResolvingConflicts = ref(false)
  const conflictRows = ref<ImportPreviewRow<BulkImportStudentRow>[]>([])
  const resolveProgress = ref(0)

  async function downloadTemplate() {
    try {
      const blob = await studentApi.getImportTemplate()
      downloadBlob(blob, 'template_import_siswa.xlsx')
    } catch (err) {
      toast.error(
        readServiceError(err, 'Gagal mengunduh template import siswa.'),
      )
    }
  }

  async function exportData() {
    try {
      const blob = await studentApi.exportStudents({
        search: options.search.value.trim() || undefined,
        classroomId:
          options.classroomId.value === 'all'
            ? undefined
            : options.classroomId.value,
        gradeId:
          options.gradeId.value === 'all' ? undefined : options.gradeId.value,
      })
      const dateStr = new Date().toISOString().split('T')[0] ?? 'export'
      downloadBlob(blob, `Data_Siswa_${dateStr}.xlsx`)
    } catch (err) {
      toast.error(readServiceError(err, 'Gagal mengekspor data siswa.'))
    }
  }

  async function handleFileUpload(file: File) {
    isImporting.value = true
    try {
      const result = await studentApi.bulkImport(file)
      if (typeof result?.total === 'undefined') {
        toast.error('Berkas tidak dapat dibaca. Periksa formatnya.')
        return
      }
      conflictRows.value = result.results
      isImportExportOpen.value = false
      isConflictDialogOpen.value = true
    } catch (err) {
      toast.error(
        readServiceError(err, 'Terjadi kesalahan saat mengunggah file import.'),
      )
    } finally {
      isImporting.value = false
    }
  }

  async function handleResolveConflicts(
    decisions: ImportResolveDecision<BulkImportStudentRow>[],
  ) {
    isResolvingConflicts.value = true
    resolveProgress.value = 0

    let updated = 0
    let skipped = 0
    let failed = 0
    const errors: ResolveBulkImportError[] = []
    let sent = 0

    try {
      for (let offset = 0; offset < decisions.length; offset += BATCH_SIZE) {
        const batch = decisions.slice(offset, offset + BATCH_SIZE).map((d) => ({
          existingId: d.existingId ?? null,
          action: d.action,
          data: d.data,
        }))
        const result = await studentApi.resolveBulkImport(batch)
        updated += result.updated
        skipped += result.skipped
        failed += result.failed
        for (const error of result.errors) {
          errors.push({ ...error, index: offset + error.index })
        }
        sent += batch.length
        resolveProgress.value = Math.round((sent / decisions.length) * 100)
      }
    } catch (err) {
      isResolvingConflicts.value = false
      toast.error(
        readServiceError(err, 'Terjadi kesalahan saat memperbarui data.'),
        {
          description:
            sent > 0
              ? `${sent} dari ${decisions.length} baris sudah terkirim sebelum ini berhenti. Tutup dan impor ulang sisanya.`
              : undefined,
          duration: 10000,
        },
      )
      options.onImportSuccess()
      return
    }

    isResolvingConflicts.value = false
    const parts: string[] = []
    if (updated > 0) parts.push(`${updated} diproses`)
    if (skipped > 0) parts.push(`${skipped} dilewati`)
    if (failed > 0) parts.push(`${failed} gagal`)
    const summary = `Selesai: ${parts.join(', ') || 'tidak ada perubahan'}.`
    options.onImportSuccess()

    if (failed > 0) {
      conflictRows.value = markFailedRows(conflictRows.value, decisions, errors)
      toast.warning(summary, {
        description: `${failed} baris ditandai merah di tabel. Perbaiki datanya, lalu impor ulang baris itu saja.`,
        duration: 10000,
      })
      return
    }

    toast.success(summary)
    isConflictDialogOpen.value = false
    isImportExportOpen.value = false
  }

  return {
    isImportExportOpen,
    isImporting,
    isConflictDialogOpen,
    isResolvingConflicts,
    resolveProgress,
    conflictRows,
    downloadTemplate,
    exportData,
    handleFileUpload,
    handleResolveConflicts,
  }
}
