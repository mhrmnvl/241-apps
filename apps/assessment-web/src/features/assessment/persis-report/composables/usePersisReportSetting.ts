import { computed, ref, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { persisReportApi } from '../api/persisReportApi'
import { persisReportKeys } from '../queryKeys'
import type { PersisReportSettingDto } from '../types'

function editableCopy(setting: PersisReportSettingDto): PersisReportSettingDto {
  return {
    ...setting,
    subjectMapping: setting.subjectMapping.map((entry) => ({ ...entry })),
    bandDescriptions: setting.bandDescriptions.map((entry) => ({
      ...entry,
      descriptions: [...entry.descriptions],
    })),
  }
}

export function usePersisReportSetting() {
  const queryClient = useQueryClient()
  const draft = ref<PersisReportSettingDto | null>(null)

  const query = useQuery({
    queryKey: persisReportKeys.setting(),
    queryFn: () => persisReportApi.getSetting(),
  })
  watch(
    query.data,
    (setting) => {
      if (setting) draft.value = editableCopy(setting)
    },
    { immediate: true },
  )

  const mutation = useMutation({
    mutationFn: persisReportApi.updateSetting,
    onSuccess: (saved) => {
      queryClient.setQueryData(persisReportKeys.setting(), saved)
      toast.success('Pengaturan Rapor Digital disimpan.')
    },
  })

  const subjects = computed(() =>
    (draft.value?.subjectMapping ?? []).map((mapping) => ({
      mapping,
      bands: draft.value?.bandDescriptions.find(
        (entry) => entry.persisName === mapping.persisName,
      ),
    })),
  )

  const error = computed(() => {
    if (mutation.error.value) {
      return readServiceError(
        mutation.error.value,
        'Gagal menyimpan pengaturan Rapor Digital.',
      )
    }
    return query.error.value
      ? readServiceError(
          query.error.value,
          'Gagal memuat pengaturan Rapor Digital.',
        )
      : null
  })

  return {
    draft,
    subjects,
    loading: query.isPending,
    saving: mutation.isPending,
    error,
    save: () => {
      if (draft.value) mutation.mutate(draft.value)
    },
  }
}
