import { computed, ref } from 'vue'
import { watchDebounced } from '@vueuse/core'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { academicYearApi } from '@/features/academic/academic-year'
import { studentRosterApi } from '@/features/academic/shared/roster/rosterApi'
import { studentGraduationApi } from '../api/studentGraduationApi'
import type {
  CreateStudentGraduationPayload,
  UpdateStudentGraduationPayload,
} from '../types'
import { queryKeys } from '@/shared/queryKeys'

const KEY = ['academic', 'student-graduations'] as const

export function useStudentGraduations() {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()

  const canReadAcademicYears = computed(() => can('academic-years.read'))
  const canReadStudents = computed(() => can('students.read'))

  const page = useQueryState<number>('page', {
    defaultValue: 1,
    parse: (v) => {
      const n = Number(v)
      return Number.isInteger(n) && n > 0 ? n : 1
    },
    serialize: (v) => String(v),
  })

  const pageSize = useQueryState('limit', queryPageSize())

  const academicYearId = useQueryState('academicYearId', queryString(''))
  const search = useQueryState('search', queryString(''))

  const searchInput = ref(search.value)

  watchDebounced(
    searchInput,
    (val) => {
      search.value = val
      page.value = 1
    },
    { debounce: 300 },
  )

  function handleAcademicYearFilter(value: string) {
    academicYearId.value = value
    page.value = 1
  }

  const listQuery = useQuery({
    queryKey: computed(() => [
      ...KEY,
      page.value,
      pageSize.value,
      academicYearId.value,
      search.value,
    ]),
    queryFn: () =>
      studentGraduationApi.list({
        page: page.value,
        limit: pageSize.value,
        academicYearId: academicYearId.value || undefined,
        search: search.value.trim() || undefined,
      }),
  })

  const academicYearsQuery = useQuery({
    queryKey: queryKeys.academicYearsAll,
    queryFn: () => academicYearApi.list(),
    enabled: canReadAcademicYears,
  })

  const studentsQuery = useQuery({
    queryKey: queryKeys.rosterStudentsAll,
    queryFn: () => studentRosterApi.list(),
    enabled: canReadStudents,
  })

  const createMutation = useMutation({
    mutationFn: (payload: CreateStudentGraduationPayload) =>
      studentGraduationApi.create(payload),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: KEY })
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({
      id,
      payload,
    }: {
      id: string
      payload: UpdateStudentGraduationPayload
    }) => studentGraduationApi.update(id, payload),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: KEY })
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => studentGraduationApi.remove(id),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: KEY })
    },
  })

  return {
    items: computed(() => listQuery.data.value?.data ?? []),
    totalItems: computed(() => listQuery.data.value?.meta.total ?? 0),
    isLoading: computed(() => listQuery.isPending.value),
    isError: computed(() => listQuery.isError.value),
    isFetching: computed(() => listQuery.isFetching.value),
    refetch: listQuery.refetch,
    academicYears: computed(() => academicYearsQuery.data.value ?? []),
    students: computed(() => studentsQuery.data.value ?? []),
    canReadAcademicYears,
    canReadStudents,
    page,
    pageSize,
    academicYearId,
    searchInput,
    handleAcademicYearFilter,
    isSaving: computed(
      () => createMutation.isPending.value || updateMutation.isPending.value,
    ),
    createGraduation: createMutation.mutateAsync,
    updateGraduation: updateMutation.mutateAsync,
    deleteGraduation: deleteMutation.mutateAsync,
  }
}
