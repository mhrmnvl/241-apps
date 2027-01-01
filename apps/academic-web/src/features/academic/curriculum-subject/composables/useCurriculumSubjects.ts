import {
  readFailure,
  readServiceError,
} from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import type { Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { curriculumApi } from '@/features/academic/curriculum'
import {
  academicSettingApi,
  ACADEMIC_SETTING_QUERY_KEY,
} from '@/features/academic/academic-setting'
import { curriculumSubjectApi } from '../api/curriculumSubjectApi'
import type { CurriculumSubject, CurriculumSubjectChange } from '../types'
import { queryKeys } from '@/shared/queryKeys'

export const CURRICULUM_SUBJECTS_QUERY_KEY = [
  'academic',
  'curriculum-subjects',
] as const

export function useCurriculumSubjects(
  curriculumId: Ref<string>,
  loadSubjects: Ref<boolean>,
) {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()

  const canRead = computed(
    () => can('curriculum-subjects.read') && Boolean(curriculumId.value),
  )
  const canReadCurriculum = computed(
    () => can('curricula.read') && Boolean(curriculumId.value),
  )
  const canReadSubjects = computed(() => can('subjects.read'))

  const itemsKey = computed(() => [
    ...CURRICULUM_SUBJECTS_QUERY_KEY,
    curriculumId.value,
  ])
  const canReadSettings = computed(() => can('academic-settings.read'))
  const settingsQuery = useQuery({
    queryKey: ACADEMIC_SETTING_QUERY_KEY,
    queryFn: academicSettingApi.getAcademicSetting,
    enabled: computed(() => canReadSettings.value && loadSubjects.value),
  })

  const itemsQuery = useQuery({
    queryKey: itemsKey,
    queryFn: () => curriculumSubjectApi.list(curriculumId.value),
    enabled: canRead,
  })

  const curriculumQuery = useQuery({
    queryKey: computed(() => [
      'academic',
      'curricula',
      'detail',
      curriculumId.value,
    ]),
    queryFn: () => curriculumApi.getById(curriculumId.value),
    enabled: canReadCurriculum,
  })

  const subjectsQuery = useQuery({
    queryKey: queryKeys.subjectsAll,
    queryFn: () => curriculumSubjectApi.listSubjects(),
    enabled: computed(() => canReadSubjects.value && loadSubjects.value),
  })

  function invalidate() {
    void queryClient.invalidateQueries({
      queryKey: itemsKey.value,
    })
  }

  const updateMutation = useMutation({
    mutationFn: ({
      items,
    }: {
      items: CurriculumSubjectChange[]
      key: string[]
    }) => curriculumSubjectApi.bulkUpdate(items),
    onSuccess: async ({ updated }, { items, key }) => {
      await queryClient.cancelQueries({ queryKey: key })
      const changes = new Map(items.map((item) => [item.id, item]))
      queryClient.setQueryData<CurriculumSubject[]>(key, (rows) =>
        rows?.map((row) => {
          const change = changes.get(row.id)
          return change
            ? {
                ...row,
                hoursPerWeek: change.hoursPerWeek ?? row.hoursPerWeek,
                passingScore: change.passingScore ?? row.passingScore,
              }
            : row
        }),
      )
      void queryClient.invalidateQueries({ queryKey: key })
      toast.success(`${updated} mata pelajaran berhasil diperbarui.`)
    },
    onError: (_error, { key }) => {
      void queryClient.invalidateQueries({ queryKey: key })
    },
  })

  const bulkCreateMutation = useMutation({
    mutationFn: (subjectIds: string[]) =>
      curriculumSubjectApi.bulkCreate(
        subjectIds.map((subjectId) => ({
          curriculumId: curriculumId.value,
          subjectId,
        })),
      ),
    onSuccess: invalidate,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => curriculumSubjectApi.remove(id),
    onSuccess: invalidate,
  })

  async function bulkCreateCurriculumSubjects(
    subjectIds: string[],
  ): Promise<boolean> {
    try {
      const result = await bulkCreateMutation.mutateAsync(subjectIds)
      if (result.skipped > 0) {
        toast.success(
          `${result.created} mata pelajaran berhasil ditambahkan, ${result.skipped} sudah ada sebelumnya.`,
        )
      } else {
        toast.success(`${result.created} mata pelajaran berhasil ditambahkan.`)
      }
      return true
    } catch (error: unknown) {
      toast.error(
        readServiceError(error, 'Gagal menambahkan mata pelajaran kurikulum.'),
      )
      return false
    }
  }

  async function deleteCurriculumSubject(id: string): Promise<boolean> {
    try {
      await deleteMutation.mutateAsync(id)
      toast.success('Mata pelajaran kurikulum berhasil dihapus.')
      return true
    } catch (error: unknown) {
      toast.error(
        readServiceError(error, 'Gagal menghapus mata pelajaran kurikulum.'),
      )
      return false
    }
  }

  return {
    items: computed(() => itemsQuery.data.value ?? []),
    subjects: computed(() => subjectsQuery.data.value ?? []),
    canReadSubjects,
    defaultPassingScore: computed(() => {
      if (!canReadSettings.value) return undefined
      if (
        readFailure(settingsQuery.error.value).code ===
        'ACADEMIC_SETTINGS_NOT_FOUND'
      )
        return 75
      return settingsQuery.data.value?.defaultPassingScore
    }),
    curriculumName: computed(() => curriculumQuery.data.value?.name ?? ''),
    curriculumAcademicYear: computed(
      () => curriculumQuery.data.value?.academicYear.name ?? '',
    ),
    isLoading: computed(() => itemsQuery.isPending.value && canRead.value),
    isLoadingSubjects: computed(
      () =>
        subjectsQuery.isPending.value &&
        canReadSubjects.value &&
        loadSubjects.value,
    ),
    isError: computed(() => itemsQuery.isLoadingError.value),
    isFetching: computed(() => itemsQuery.isFetching.value),
    isSaving: computed(
      () =>
        updateMutation.isPending.value || bulkCreateMutation.isPending.value,
    ),
    refetch: () => itemsQuery.refetch(),
    bulkUpdateCurriculumSubjects: (items: CurriculumSubjectChange[]) =>
      updateMutation.mutateAsync({ items, key: itemsKey.value }),
    bulkCreateCurriculumSubjects,
    deleteCurriculumSubject,
  }
}
