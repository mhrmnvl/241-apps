import { computed, toValue } from 'vue'
import type { MaybeRefOrGetter } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import {
  useEmployeesQuery,
  useSemestersQuery,
} from '@/features/counseling/references/composables/useCounselingReferences'
import { extractCounselingError } from '@/shared/format'
import { activitiesService } from '../services/activitiesService'
import type { UpdateActivityInput, UploadActivityDocumentInput } from '../types'

export function useActivityDetail(activityId: MaybeRefOrGetter<string>) {
  const queryClient = useQueryClient()
  const { hasPermission } = useAuthSession()
  const resolvedId = computed(() => toValue(activityId).trim())
  const canReadDashboard = computed(() =>
    hasPermission('counseling-dashboard.read'),
  )
  const canManage = computed(() =>
    hasPermission('counseling-activities.manage'),
  )

  const detailQuery = useQuery({
    queryKey: ['counseling', 'activity', resolvedId],
    queryFn: () => activitiesService.getById(resolvedId.value),
    enabled: computed(() => resolvedId.value.length > 0),
  })

  const semestersQuery = useSemestersQuery({
    enabled: canReadDashboard,
  })
  const employeesQuery = useEmployeesQuery({
    enabled: computed(() => canReadDashboard.value && canManage.value),
  })

  async function invalidate() {
    await Promise.all([
      queryClient.invalidateQueries({
        queryKey: ['counseling', 'activity', resolvedId.value],
      }),
      queryClient.invalidateQueries({ queryKey: ['counseling', 'activities'] }),
      queryClient.invalidateQueries({ queryKey: ['counseling', 'dashboard'] }),
    ])
  }

  const updateMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateActivityInput }) =>
      activitiesService.update(id, data),
    onSuccess: async () => {
      toast.success('Data kegiatan berhasil diperbarui.')
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(
        extractCounselingError(err, 'Gagal memperbarui data kegiatan.'),
      )
    },
  })

  const uploadDocumentMutation = useMutation({
    mutationFn: (input: UploadActivityDocumentInput) =>
      activitiesService.uploadDocument(resolvedId.value, input),
    onSuccess: async () => {
      toast.success('Dokumen arsip kegiatan berhasil diunggah.')
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(extractCounselingError(err, 'Gagal mengunggah dokumen.'))
    },
  })

  const deleteDocumentMutation = useMutation({
    mutationFn: (docId: string) =>
      activitiesService.deleteDocument(resolvedId.value, docId),
    onSuccess: async () => {
      toast.success('Dokumen arsip kegiatan berhasil dihapus.')
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(extractCounselingError(err, 'Gagal menghapus dokumen.'))
    },
  })

  return {
    activity: computed(() => detailQuery.data.value ?? null),
    isPending: detailQuery.isPending,
    isError: detailQuery.isError,
    refetch: detailQuery.refetch,
    semesters: computed(() => semestersQuery.data.value ?? []),
    employees: computed(() => employeesQuery.data.value ?? []),
    updateMutation,
    uploadDocumentMutation,
    deleteDocumentMutation,
  }
}
