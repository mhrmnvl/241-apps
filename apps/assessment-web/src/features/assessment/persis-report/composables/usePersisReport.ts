import { computed, ref, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { homeroomApi } from '@/features/assessment/homeroom'
import { persisReportApi } from '../api/persisReportApi'
import { persisReportKeys } from '../queryKeys'

export function usePersisReport() {
  const queryClient = useQueryClient()
  const classroomId = ref('')

  const classroomsQuery = useQuery({
    queryKey: persisReportKeys.classrooms(),
    queryFn: () => homeroomApi.getClassrooms(),
  })
  const classrooms = computed(() => classroomsQuery.data.value ?? [])
  watch(
    classrooms,
    (list) => {
      if (!classroomId.value) classroomId.value = list[0]?.id ?? ''
    },
    { immediate: true },
  )

  const statusQuery = useQuery({
    queryKey: computed(() => persisReportKeys.status(classroomId.value)),
    queryFn: () => persisReportApi.getStatus(classroomId.value),
    enabled: computed(() => classroomId.value.length > 0),
  })

  const roster = useMutation({ mutationFn: persisReportApi.downloadRoster })
  const filled = useMutation({ mutationFn: persisReportApi.downloadFilled })
  const upload = useMutation({
    mutationFn: (input: { classroomId: string; file: File }) =>
      persisReportApi.uploadPackage(input.classroomId, input.file),
    onSuccess: (status, input) =>
      queryClient.setQueryData(
        persisReportKeys.status(input.classroomId),
        status,
      ),
  })
  const actions = [roster, filled, upload]
  watch(classroomId, () => actions.forEach((action) => action.reset()))

  const error = computed(() => {
    for (const [failure, fallback] of [
      [upload.error.value, 'Gagal mengunggah paket.'],
      [filled.error.value, 'Gagal menyiapkan Excel terisi.'],
      [roster.error.value, 'Gagal mengunduh daftar siswa.'],
      [statusQuery.error.value, 'Gagal memuat status Rapor Digital.'],
      [classroomsQuery.error.value, 'Gagal memuat kelas.'],
    ] as const) {
      if (failure) return readServiceError(failure, fallback)
    }
    return null
  })

  function start(action: () => void) {
    actions.forEach((entry) => entry.reset())
    action()
  }

  return {
    classrooms,
    classroomId,
    status: statusQuery.data,
    loading: computed(
      () => classroomsQuery.isPending.value || statusQuery.isLoading.value,
    ),
    error,
    busy: computed(() => actions.some((action) => action.isPending.value)),
    downloadingRoster: roster.isPending,
    downloadingFilled: filled.isPending,
    uploading: upload.isPending,
    downloadRoster: () => start(() => roster.mutate(classroomId.value)),
    downloadFilled: () => start(() => filled.mutate(classroomId.value)),
    uploadPackage: (file: File) =>
      start(() => upload.mutate({ classroomId: classroomId.value, file })),
  }
}
