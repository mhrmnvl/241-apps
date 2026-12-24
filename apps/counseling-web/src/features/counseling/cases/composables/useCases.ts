import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import {
  queryEnum,
  queryInt,
  queryPageSize,
  querySort,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { toast } from 'vue-sonner'
import {
  useEmployeesQuery,
  useSemestersQuery,
} from '@/features/counseling/references/composables/useCounselingReferences'
import { casesService } from '../services/casesService'
import type {
  CaseSortBy,
  CreateCaseInput,
  ListCasesQuery,
  UpdateCaseInput,
} from '../types'
import { queryKeys } from '@/shared/queryKeys'

const SORT_COLUMN_MAP: Record<string, CaseSortBy> = {
  openedOn: 'OPENED_ON',
  status: 'STATUS',
  caseNumber: 'CASE_NUMBER',
  createdAt: 'CREATED_AT',
}

export function useCases() {
  const queryClient = useQueryClient()
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const search = useQueryState('search', queryString(''))
  const category = useQueryState(
    'category',
    queryEnum(
      [
        'ALL',
        'PERSONAL',
        'SOCIAL',
        'LEARNING',
        'WORSHIP_MORAL',
        'DISCIPLINE',
        'CAREER',
      ] as const,
      'ALL',
    ),
  )
  const status = useQueryState(
    'status',
    queryEnum(
      [
        'ALL',
        'OPEN',
        'IN_PROGRESS',
        'MONITORING',
        'RESOLVED',
        'CLOSED',
      ] as const,
      'ALL',
    ),
  )
  const semesterId = useQueryState('semesterId', queryString('ALL'))
  const studentId = useQueryState('studentId', queryString(''))
  const sort = useQueryState('sort', querySort({ id: 'openedOn', desc: true }))

  watch([search, category, status, semesterId, studentId, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<ListCasesQuery>(() => ({
    page: page.value,
    limit: pageSize.value,
    search: search.value.trim() || undefined,
    category: category.value === 'ALL' ? undefined : category.value,
    status: status.value === 'ALL' ? undefined : status.value,
    semesterId: semesterId.value === 'ALL' ? undefined : semesterId.value,
    studentId: studentId.value.trim() || undefined,
    sortBy: sort.value ? SORT_COLUMN_MAP[sort.value.id] : undefined,
    sortOrder: sort.value ? (sort.value.desc ? 'desc' : 'asc') : undefined,
  }))

  const listQuery = useQuery({
    queryKey: queryKeys.casesList(queryParams),
    queryFn: () => casesService.list(queryParams.value),
  })

  const semestersQuery = useSemestersQuery()
  const employeesQuery = useEmployeesQuery()

  async function invalidate() {
    await queryClient.invalidateQueries({ queryKey: queryKeys.cases })
  }

  const createMutation = useMutation({
    mutationFn: (payload: CreateCaseInput) => casesService.create(payload),
    onSuccess: async (created) => {
      toast.success(`Kasus "${created.caseNumber}" berhasil dibuka.`)
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal membuka kasus konseling.'))
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateCaseInput }) =>
      casesService.update(id, data),
    onSuccess: async (updated) => {
      toast.success(`Kasus "${updated.caseNumber}" berhasil diperbarui.`)
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal memperbarui kasus konseling.'))
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => casesService.remove(id),
    onSuccess: async () => {
      toast.success('Kasus konseling berhasil dihapus.')
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menghapus kasus konseling.'))
    },
  })

  return {
    page,
    pageSize,
    search,
    category,
    status,
    semesterId,
    studentId,
    sort,
    cases: computed(() => listQuery.data.value?.data ?? []),
    totalItems: computed(() => listQuery.data.value?.meta.total ?? 0),
    isPending: listQuery.isPending,
    isError: listQuery.isError,
    refetch: listQuery.refetch,
    semesters: computed(() => semestersQuery.data.value ?? []),
    employees: computed(() => employeesQuery.data.value ?? []),
    createMutation,
    updateMutation,
    deleteMutation,
  }
}
