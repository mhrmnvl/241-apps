import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { semesterApi } from '@/features/lookup/semester'
import { loadFailure } from '@/shared/api/loadFailure'
import { extracurricularApi } from '../api/extracurricularApi'
import { extracurricularQueryKeys } from '../queryKeys'
import type { ExtracurricularScore } from '../types'

export function useExtracurricularScores(
  lockedId?: Ref<string>,
  initialSemesterId?: Ref<string>,
) {
  const { can } = useRoleGuard()
  const queryClient = useQueryClient()

  const canSemesters = computed(() => can('semesters.read'))
  const canManageMembersPermission = computed(() =>
    can('extracurriculars.manage', 'extracurricular-members.manage'),
  )

  const semesterId = ref(initialSemesterId?.value ?? '')
  const selectedId = ref(lockedId?.value ?? '')
  const members = ref<ExtracurricularScore[]>([])
  const dirty = ref(false)

  if (initialSemesterId) {
    watch(initialSemesterId, (next) => {
      if (next) semesterId.value = next
    })
  }

  if (lockedId) {
    watch(
      lockedId,
      (next) => {
        if (next) selectedId.value = next
      },
      { immediate: true },
    )
  }

  const semestersQuery = useQuery({
    queryKey: extracurricularQueryKeys.semesters,
    queryFn: () => semesterApi.listAll(),
    enabled: canSemesters,
  })
  const semesters = computed(() => semestersQuery.data.value ?? [])

  watch(
    semesters,
    (list) => {
      if (list.length === 0 || semesterId.value) return
      const active = findActive(list)
      if (active) semesterId.value = active.id
    },
    { immediate: true },
  )

  const semesterReady = computed(
    () => !canSemesters.value || semesterId.value.length > 0,
  )

  const listQuery = useQuery({
    queryKey: computed(() => extracurricularQueryKeys.list(semesterId.value)),
    queryFn: () => extracurricularApi.list(semesterId.value || undefined),
    enabled: semesterReady,
  })
  const items = computed(() =>
    [...(listQuery.data.value ?? [])].sort((a, b) =>
      a.name.localeCompare(b.name, 'id', { numeric: true }),
    ),
  )

  watch(
    items,
    (list) => {
      if (lockedId?.value) return
      if (!list.some((item) => item.id === selectedId.value)) {
        selectedId.value = list.length === 1 && list[0] ? list[0].id : ''
      }
    },
    { immediate: true },
  )

  const scoresQuery = useQuery({
    queryKey: computed(() =>
      extracurricularQueryKeys.scores(selectedId.value, semesterId.value),
    ),
    queryFn: () =>
      extracurricularApi.scores(
        selectedId.value,
        semesterId.value || undefined,
      ),
    enabled: computed(() => selectedId.value.length > 0 && semesterReady.value),
  })

  watch([semesterId, selectedId], () => {
    dirty.value = false
    if (!selectedId.value || !semesterReady.value) members.value = []
  })

  watch(
    () => scoresQuery.data.value,
    (list) => {
      members.value = (list ?? []).map((item) => ({ ...item }))
      dirty.value = false
    },
    { immediate: true },
  )

  const selected = computed(
    () => items.value.find((item) => item.id === selectedId.value) ?? null,
  )
  const canManage = computed(() => selected.value?.canManage ?? false)
  const canManageMembers = computed(
    () =>
      Boolean(selected.value) &&
      canManage.value &&
      canManageMembersPermission.value,
  )
  const gradedCount = computed(
    () =>
      members.value.filter((m) => m.grade !== null && m.grade !== undefined)
        .length,
  )

  function updateRow(
    enrollmentId: string,
    patch: Partial<ExtracurricularScore>,
  ) {
    members.value = members.value.map((row) =>
      row.enrollmentId === enrollmentId ? { ...row, ...patch } : row,
    )
    dirty.value = true
  }

  const saveMutation = useMutation({
    mutationFn: async () =>
      extracurricularApi.save(
        selectedId.value,
        members.value.map((m) => ({
          enrollmentId: m.enrollmentId,
          grade: m.grade ?? null,
          description: m.description ?? null,
        })),
        semesterId.value || undefined,
      ),
    onSuccess: async (updated) => {
      members.value = updated.map((item) => ({ ...item }))
      dirty.value = false
      queryClient.setQueryData(
        extracurricularQueryKeys.scores(selectedId.value, semesterId.value),
        updated,
      )
      toast.success('Nilai ekstrakurikuler disimpan ke rapor.')
      await queryClient.invalidateQueries({
        queryKey: extracurricularQueryKeys.list(semesterId.value),
      })
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal menyimpan nilai ekstrakurikuler.'),
      )
    },
  })

  async function refreshAfterMembersSaved() {
    await Promise.all([
      queryClient.invalidateQueries({
        queryKey: extracurricularQueryKeys.list(semesterId.value),
      }),
      queryClient.invalidateQueries({
        queryKey: extracurricularQueryKeys.scores(
          selectedId.value,
          semesterId.value,
        ),
      }),
    ])
  }

  return {
    failure: loadFailure(semestersQuery, listQuery, scoresQuery),
    semesters,
    semesterId,
    selectedId,
    items,
    selected,
    members,
    dirty,
    canManage,
    canManageMembers,
    gradedCount,
    loading: computed(
      () =>
        (semesterReady.value && listQuery.isFetching.value) ||
        (selectedId.value.length > 0 && scoresQuery.isFetching.value),
    ),
    saving: saveMutation.isPending,
    updateRow,
    save: () => saveMutation.mutateAsync(),
    refreshAfterMembersSaved,
  }
}
