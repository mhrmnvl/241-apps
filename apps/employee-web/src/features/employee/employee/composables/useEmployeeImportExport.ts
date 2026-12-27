import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { ref, shallowRef, type Ref } from 'vue'
import { toast } from 'vue-sonner'
import { notifyEmployeeError } from '@/shared/api/errorMessage'
import {
  markFailedRows,
  type ImportPreviewRow,
  type ImportResolveDecision,
} from '@mts241alikhlash/platform/import-preview'
import { downloadBlob } from '@mts241alikhlash/web-shared/utils/download'
import { employeeApi } from '../api/employeeApi'
import type { BulkImportEmployeeRow, EmployeeExportParams } from '../types'

export function useEmployeeImportExport(options: {
  exportParams: Ref<EmployeeExportParams>
  onImportSuccess: () => void
}) {
  const isImportExportOpen = ref(false)
  const isImporting = ref(false)
  const isConflictDialogOpen = ref(false)
  const isResolvingConflicts = ref(false)
  const conflictRows = shallowRef<ImportPreviewRow<BulkImportEmployeeRow>[]>([])

  async function downloadTemplate() {
    try {
      const blob = await employeeApi.downloadTemplate()
      downloadBlob(blob, 'template_import_pegawai.xlsx')
    } catch (error: unknown) {
      notifyEmployeeError(error, 'Gagal mengunduh template impor pegawai')
    }
  }

  async function exportData() {
    try {
      const blob = await employeeApi.exportExcel(options.exportParams.value)
      downloadBlob(blob, `Data_Pegawai_${todayWib()}.xlsx`)
    } catch (error: unknown) {
      notifyEmployeeError(error, 'Gagal mengekspor data pegawai')
    }
  }

  async function handleFileUpload(file: File) {
    isImporting.value = true
    try {
      const result = await employeeApi.bulkImport(file)
      if (typeof result?.total === 'undefined') {
        toast.error('Berkas tidak dapat dibaca. Periksa formatnya.')
        return
      }
      conflictRows.value = result.results
      isImportExportOpen.value = false
      isConflictDialogOpen.value = true
    } catch (error: unknown) {
      toast.error(
        readServiceError(
          error,
          'Terjadi kesalahan saat mengunggah file impor.',
        ),
      )
    } finally {
      isImporting.value = false
    }
  }

  async function handleResolveConflicts(
    decisions: ImportResolveDecision<BulkImportEmployeeRow>[],
  ) {
    isResolvingConflicts.value = true
    try {
      const result = await employeeApi.resolveBulkImport(
        decisions.map((d) => ({
          existingId: d.existingId ?? null,
          action: d.action,
          data: d.data,
        })),
      )
      const parts: string[] = []
      if (result.updated > 0) parts.push(`${result.updated} diproses`)
      if (result.skipped > 0) parts.push(`${result.skipped} dilewati`)
      if (result.failed > 0) parts.push(`${result.failed} gagal`)
      const summary = `Selesai: ${parts.join(', ') || 'tidak ada perubahan'}.`
      options.onImportSuccess()
      if (result.failed > 0) {
        conflictRows.value = markFailedRows(
          conflictRows.value,
          decisions,
          result.errors,
        )
        toast.warning(summary, {
          description: `${result.failed} baris ditandai merah di tabel. Perbaiki datanya, lalu impor ulang baris itu saja.`,
          duration: 10000,
        })
        return
      }
      toast.success(summary)
      isConflictDialogOpen.value = false
      isImportExportOpen.value = false
    } catch (error: unknown) {
      notifyEmployeeError(error, 'Terjadi kesalahan saat memperbarui data.')
    } finally {
      isResolvingConflicts.value = false
    }
  }

  return {
    isImportExportOpen,
    isImporting,
    isConflictDialogOpen,
    isResolvingConflicts,
    conflictRows,
    downloadTemplate,
    exportData,
    handleFileUpload,
    handleResolveConflicts,
  }
}
