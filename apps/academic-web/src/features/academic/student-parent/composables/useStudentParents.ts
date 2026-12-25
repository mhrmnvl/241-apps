import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  queryPageSize,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { parentApi, type ParentRelation } from '@/features/academic/parent'
import { studentRosterApi } from '@/features/academic/shared/roster/rosterApi'
import { studentParentApi } from '../api/studentParentApi'
import type {
  CreateStudentParentPayload,
  UpdateStudentParentPayload,
} from '../types'
import { queryKeys } from '@/shared/queryKeys'

const KEY = ['academic', 'student-parents'] as const

const VALID_RELATIONS: readonly string[] = ['FATHER', 'MOTHER', 'GUARDIAN']

function toRelationFilter(val: string): ParentRelation | undefined {
  if (val === 'FATHER' || val === 'MOTHER' || val === 'GUARDIAN') return val
  return undefined
}

export function useStudentParents() {
  const queryClient = useQueryClient()
  const { can } = useRoleGuard()

  const canReadStudents = computed(() => can('students.read'))
  const canReadParents = computed(() => can('parents.read'))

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
  const relation = useQueryState<string>('relation', {
    defaultValue: 'all',
    parse: (v) => (v && VALID_RELATIONS.includes(v) ? v : 'all'),
    serialize: (v) => (v === 'all' ? undefined : v),
  })
  const isPrimary = useQueryState<string>('isPrimary', {
    defaultValue: 'all',
    parse: (v) => (v === 'true' || v === 'false' ? v : 'all'),
    serialize: (v) => (v === 'all' ? undefined : v),
  })

  const listQuery = useQuery({
    queryKey: computed(() => [
      ...KEY,
      page.value,
      pageSize.value,
      search.value,
      relation.value,
      isPrimary.value,
    ]),
    queryFn: () =>
      studentParentApi.list({
        page: page.value,
        limit: pageSize.value,
        search: search.value.trim() || undefined,
        relation: toRelationFilter(relation.value),
        isPrimary:
          isPrimary.value === 'all' ? undefined : isPrimary.value === 'true',
      }),
    enabled: canReadStudents,
  })

  const studentsQuery = useQuery({
    queryKey: queryKeys.rosterStudentsAll,
    queryFn: () => studentRosterApi.list(),
    enabled: canReadStudents,
  })

  const parentsQuery = useQuery({
    queryKey: queryKeys.parentsAll,
    queryFn: () => parentApi.listAll(),
    enabled: canReadParents,
  })

  const createMutation = useMutation({
    mutationFn: (payload: CreateStudentParentPayload) =>
      studentParentApi.create(payload),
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
      payload: UpdateStudentParentPayload
    }) => studentParentApi.update(id, payload),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: KEY })
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => studentParentApi.remove(id),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: KEY })
    },
  })

  return {
    items: computed(() => listQuery.data.value?.data ?? []),
    totalItems: computed(() => listQuery.data.value?.meta.total ?? 0),
    isLoading: computed(() => listQuery.isLoading.value),
    isError: computed(() => listQuery.isError.value),
    isFetching: computed(() => listQuery.isFetching.value),
    refetch: listQuery.refetch,
    students: computed(() => studentsQuery.data.value ?? []),
    parents: computed(() => parentsQuery.data.value ?? []),
    canReadStudents,
    canReadParents,
    page,
    pageSize,
    search,
    relation,
    isPrimary,
    isSaving: computed(
      () => createMutation.isPending.value || updateMutation.isPending.value,
    ),
    createRelation: createMutation.mutateAsync,
    updateRelation: updateMutation.mutateAsync,
    deleteRelation: deleteMutation.mutateAsync,
  }
}
