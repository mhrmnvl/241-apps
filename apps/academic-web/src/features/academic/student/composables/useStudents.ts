import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { classroomApi } from '@/features/academic/classroom'
import { gradeApi } from '@/features/academic/grade'
import { studentApi } from '../api/studentApi'
import { STUDENT_SORT_BY } from '../components/studentColumns'
import type { StudentSortBy } from '../types'
import { queryKeys } from '@/shared/queryKeys'

const STUDENTS_KEY = ['academic', 'students'] as const

const SORT_BY_TO_COLUMN = Object.fromEntries(
  Object.entries(STUDENT_SORT_BY).map(([col, key]) => [key, col]),
) as Record<StudentSortBy, string>

export function useStudents() {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()
  const canReadClassrooms = computed(() => can('classrooms.read'))

  const page = useQueryState<number>('page', {
    defaultValue: 1,
    parse: (v) => {
      const n = Number(v)
      return Number.isInteger(n) && n > 0 ? n : 1
    },
    serialize: (v) => String(v),
  })

  const pageSize = useQueryState('limit', queryPageSize())

  const search = useQueryState('search', queryString(''))
  const gradeId = useQueryState('gradeId', queryString('all'))
  const classroomId = useQueryState('classroomId', queryString('all'))
  const sortBy = useQueryState('sortBy', queryString(''))
  const sortOrder = useQueryState<'asc' | 'desc'>('sortOrder', {
    defaultValue: 'asc',
    parse: (v) => (v === 'desc' ? 'desc' : 'asc'),
    serialize: (v) => (v === 'asc' ? undefined : v),
  })

  const activeSortBy = computed<StudentSortBy | undefined>(() => {
    const val = sortBy.value
    return val && val in SORT_BY_TO_COLUMN ? (val as StudentSortBy) : undefined
  })

  const sort = computed<{ id: string; desc: boolean } | null>(() => {
    const key = activeSortBy.value
    if (!key) return null
    return { id: SORT_BY_TO_COLUMN[key], desc: sortOrder.value === 'desc' }
  })

  function setSort(next: { id: string; desc: boolean } | null) {
    if (!next || !(next.id in STUDENT_SORT_BY)) {
      sortBy.value = ''
      sortOrder.value = 'asc'
    } else {
      sortBy.value = STUDENT_SORT_BY[next.id] ?? ''
      sortOrder.value = next.desc ? 'desc' : 'asc'
    }
    page.value = 1
  }

  const listQuery = useQuery({
    queryKey: computed(() => [
      ...STUDENTS_KEY,
      page.value,
      pageSize.value,
      search.value,
      classroomId.value,
      gradeId.value,
      activeSortBy.value ?? '',
      sortOrder.value,
    ]),
    queryFn: () =>
      studentApi.list({
        page: page.value,
        limit: pageSize.value,
        search: search.value.trim() || undefined,
        classroomId:
          classroomId.value === 'all' ? undefined : classroomId.value,
        gradeId: gradeId.value === 'all' ? undefined : gradeId.value,
        sortBy: activeSortBy.value,
        sortOrder: activeSortBy.value ? sortOrder.value : undefined,
      }),
  })

  const gradesQuery = useQuery({
    queryKey: queryKeys.gradesActive,
    queryFn: async () =>
      (await gradeApi.list()).filter((grade) => grade.isActive),
    enabled: canReadClassrooms,
  })

  const classroomsQuery = useQuery({
    queryKey: computed(() => [
      'academic',
      'classrooms',
      'active',
      gradeId.value,
    ]),
    queryFn: () =>
      classroomApi.list({
        isActive: true,
        gradeId: gradeId.value === 'all' ? undefined : gradeId.value,
      }),
    enabled: canReadClassrooms,
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => studentApi.remove(id),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: STUDENTS_KEY })
    },
  })

  const toggleMutation = useMutation({
    mutationFn: ({ id, isActive }: { id: string; isActive: boolean }) =>
      studentApi.toggleActive(id, isActive),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: STUDENTS_KEY })
    },
  })

  function invalidateStudents() {
    void queryClient.invalidateQueries({ queryKey: STUDENTS_KEY })
  }

  return {
    students: computed(() => listQuery.data.value?.data ?? []),
    totalStudents: computed(() => listQuery.data.value?.meta.total ?? 0),
    isLoading: computed(() => listQuery.isPending.value),
    isError: computed(() => listQuery.isError.value),
    isFetching: computed(() => listQuery.isFetching.value),
    refetch: listQuery.refetch,
    grades: computed(() => gradesQuery.data.value ?? []),
    classrooms: computed(() => classroomsQuery.data.value ?? []),
    canReadClassrooms,
    page,
    pageSize,
    search,
    gradeId,
    classroomId,
    sort,
    setSort,
    deleteStudent: deleteMutation.mutateAsync,
    toggleActive: toggleMutation.mutateAsync,
    invalidateStudents,
  }
}
