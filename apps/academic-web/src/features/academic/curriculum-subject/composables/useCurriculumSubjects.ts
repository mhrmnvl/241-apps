import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import type { Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { curriculumApi } from '@/features/academic/curriculum'
import { curriculumSubjectApi } from '../api/curriculumSubjectApi'
import { toCurriculumSubjectUpdatePayload } from '../schemas/curriculumSubjectSchema'
import type { CurriculumSubjectFormValues } from '../schemas/curriculumSubjectSchema'
import type { CurriculumSubject } from '../types'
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

  const itemsQuery = useQuery({
    queryKey: computed(() => [
      ...CURRICULUM_SUBJECTS_QUERY_KEY,
      curriculumId.value,
    ]),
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
      queryKey: [...CURRICULUM_SUBJECTS_QUERY_KEY, curriculumId.value],
    })
  }

  const updateMutation = useMutation({
    mutationFn: ({
      id,
      values,
    }: {
      id: string
      values: CurriculumSubjectFormValues
    }) =>
      curriculumSubjectApi.update(
        id,
        toCurriculumSubjectUpdatePayload(curriculumId.value, values),
      ),
    onSuccess: invalidate,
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

  async function saveCurriculumSubject(
    editing: CurriculumSubject,
    values: CurriculumSubjectFormValues,
  ) {
    await updateMutation.mutateAsync({ id: editing.id, values })
    toast.success('Berhasil memperbarui mata pelajaran kurikulum.')
  }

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
    isError: computed(() => itemsQuery.isError.value),
    isFetching: computed(() => itemsQuery.isFetching.value),
    isSaving: computed(
      () =>
        updateMutation.isPending.value || bulkCreateMutation.isPending.value,
    ),
    refetch: () => itemsQuery.refetch(),
    saveCurriculumSubject,
    bulkCreateCurriculumSubjects,
    deleteCurriculumSubject,
  }
}
