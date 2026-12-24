import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { reportFormatApi } from '../api/reportFormatApi'
import { reportFormatKeys } from '../queryKeys'
import type { RaporFormatSettingsDto } from '../types'

export type SettingsSection = 'identity' | 'conductScale'
export type SettingsTextField = 'printPlace' | 'printDate'

const cloneSettings = (
  data: RaporFormatSettingsDto,
): RaporFormatSettingsDto => ({
  printPlace: data.printPlace ?? null,
  printDate: data.printDate ?? null,
  conductScale: data.conductScale.map((word) => ({ ...word })),
})

export function useRaporFormatSettings() {
  const queryClient = useQueryClient()
  const settings = ref<RaporFormatSettingsDto | null>(null)
  const snapshot = ref<RaporFormatSettingsDto | null>(null)
  const editing = ref<SettingsSection | null>(null)
  const error = ref<string | null>(null)
  const saved = ref(false)

  const settingsQuery = useQuery({
    queryKey: reportFormatKeys.settings(),
    queryFn: () => reportFormatApi.getSettings(),
  })

  watch(
    () => settingsQuery.data.value,
    (data) => {
      if (data && editing.value === null) {
        settings.value = cloneSettings(data)
      }
    },
    { immediate: true },
  )

  watch(
    () => settingsQuery.error.value,
    (err) => {
      if (err) error.value = 'Pengaturan rapor tidak dapat dimuat.'
    },
  )

  function startEdit(section: SettingsSection) {
    if (!settings.value) return
    snapshot.value = cloneSettings(settings.value)
    editing.value = section
    error.value = null
    saved.value = false
  }

  function cancelEdit() {
    if (snapshot.value) settings.value = snapshot.value
    snapshot.value = null
    editing.value = null
  }

  function updateField(field: SettingsTextField, value: string | number) {
    if (!settings.value) return
    settings.value = { ...settings.value, [field]: String(value) }
  }

  const saveMutation = useMutation({
    mutationFn: async () => {
      if (!settings.value) return null
      return reportFormatApi.saveSettings({
        printPlace: settings.value.printPlace?.trim() || null,
        printDate: settings.value.printDate?.trim() || null,
        conductScale: settings.value.conductScale,
      })
    },
    onSuccess: (updated) => {
      if (updated) {
        settings.value = cloneSettings(updated)
        queryClient.setQueryData(reportFormatKeys.settings(), updated)
      }
      snapshot.value = null
      editing.value = null
      error.value = null
      saved.value = true
      toast.success('Pengaturan rapor berhasil disimpan.')
    },
    onError: (err) => {
      error.value = readServiceError(err, 'Pengaturan gagal disimpan.')
    },
  })

  return {
    settings,
    editing,
    error,
    saved,
    loading: settingsQuery.isPending,
    saving: saveMutation.isPending,
    startEdit,
    cancelEdit,
    updateField,
    save: () => saveMutation.mutateAsync(),
  }
}
