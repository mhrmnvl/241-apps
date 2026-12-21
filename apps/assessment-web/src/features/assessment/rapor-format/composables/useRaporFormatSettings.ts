import { ref, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { raporFormatApi } from '../api/raporFormatApi'
import { raporFormatKeys } from '../queryKeys'
import type { RaporFormatSettingsDto, ScaleBand } from '../types'

export type SettingsSection = 'identity' | 'conductScale'
export type SettingsTextField = 'printPlace' | 'printDate'

const cloneSettings = (
  data: RaporFormatSettingsDto,
): RaporFormatSettingsDto => ({
  printPlace: data.printPlace ?? null,
  printDate: data.printDate ?? null,
  conductScale: data.conductScale.map((band) => ({ ...band })),
})

export function useRaporFormatSettings() {
  const queryClient = useQueryClient()
  const settings = ref<RaporFormatSettingsDto | null>(null)
  const snapshot = ref<RaporFormatSettingsDto | null>(null)
  const editing = ref<SettingsSection | null>(null)
  const error = ref<string | null>(null)
  const saved = ref(false)

  const settingsQuery = useQuery({
    queryKey: raporFormatKeys.settings(),
    queryFn: () => raporFormatApi.getSettings(),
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

  function addBand() {
    if (!settings.value) return
    settings.value.conductScale.push({ minScore: 0, letter: 'D', label: '' })
  }

  function removeBand(index: number) {
    if (!settings.value) return
    settings.value.conductScale.splice(index, 1)
  }

  function updateBands(next: ScaleBand[]) {
    if (!settings.value) return
    settings.value = { ...settings.value, conductScale: next }
  }

  const saveMutation = useMutation({
    mutationFn: async () => {
      if (!settings.value) return null
      return raporFormatApi.saveSettings({
        printPlace: settings.value.printPlace?.trim() || null,
        printDate: settings.value.printDate?.trim() || null,
        conductScale: settings.value.conductScale,
      })
    },
    onSuccess: (updated) => {
      if (updated) {
        settings.value = cloneSettings(updated)
        queryClient.setQueryData(raporFormatKeys.settings(), updated)
      }
      snapshot.value = null
      editing.value = null
      error.value = null
      saved.value = true
      toast.success('Pengaturan rapor berhasil disimpan.')
    },
    onError: () => {
      error.value =
        'Pengaturan gagal disimpan. Periksa skala nilai (mulai 0, urut dari nilai tertinggi).'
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
    addBand,
    removeBand,
    updateBands,
    save: () => saveMutation.mutateAsync(),
  }
}
