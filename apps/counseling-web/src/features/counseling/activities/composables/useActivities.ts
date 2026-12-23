import { computed, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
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
import { extractCounselingError } from '@/shared/format'
import { activitiesService } from '../services/activitiesService'
import type {
  ActivitySortBy,
  CreateActivityInput,
  ListActivitiesQuery,
  UpdateActivityInput,
} from '../types'

const SORT_COLUMN_MAP: Record<string, ActivitySortBy> = {
  startDate: 'START_DATE',
  title: 'TITLE',
  status: 'STATUS',
  createdAt: 'CREATED_AT',
}

export function useActivities() {
  const queryClient = useQueryClient()
  const { hasPermission } = useAuthSession()
  const canReadDashboard = computed(() =>
    hasPermission('counseling-dashboard.read'),
  )
  const canManage = computed(() =>
    hasPermission('counseling-activities.manage'),
  )

  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const search = useQueryState('search', queryString(''))
  const category = useQueryState(
    'category',
    queryEnum(
      [
        'ALL',
        'LDKS',
        'MABIT',
        'MATSAMA',
        'TAHFIDZ',
        'COMPETITION',
        'SOCIAL',
        'OTHER',
      ] as const,
      'ALL',
    ),
  )
  const semesterId = useQueryState('semesterId', queryString('ALL'))
  const status = useQueryState(
    'status',
    queryEnum(
      ['ALL', 'PLANNED', 'ONGOING', 'COMPLETED', 'ARCHIVED'] as const,
      'ALL',
    ),
  )
  const sort = useQueryState('sort', querySort({ id: 'startDate', desc: true }))

  watch([search, category, semesterId, status, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<ListActivitiesQuery>(() => ({
    page: page.value,
    limit: pageSize.value,
    search: search.value.trim() || undefined,
    category: category.value === 'ALL' ? undefined : category.value,
    semesterId: semesterId.value === 'ALL' ? undefined : semesterId.value,
    status: status.value === 'ALL' ? undefined : status.value,
    sortBy: sort.value ? SORT_COLUMN_MAP[sort.value.id] : undefined,
    sortOrder: sort.value ? (sort.value.desc ? 'desc' : 'asc') : undefined,
  }))

  const listQuery = useQuery({
    queryKey: ['counseling', 'activities', queryParams],
    queryFn: () => activitiesService.list(queryParams.value),
  })

  const semestersQuery = useSemestersQuery({ enabled: canReadDashboard })
  const employeesQuery = useEmployeesQuery({
    enabled: computed(() => canReadDashboard.value && canManage.value),
  })

  async function invalidate() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ['counseling', 'activities'] }),
      queryClient.invalidateQueries({ queryKey: ['counseling', 'dashboard'] }),
    ])
  }

  const createMutation = useMutation({
    mutationFn: (payload: CreateActivityInput) =>
      activitiesService.create(payload),
    onSuccess: async (created) => {
      toast.success(`Kegiatan "${created.title}" berhasil dibuat.`)
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(extractCounselingError(err, 'Gagal menyimpan kegiatan baru.'))
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateActivityInput }) =>
      activitiesService.update(id, data),
    onSuccess: async (updated) => {
      toast.success(`Kegiatan "${updated.title}" berhasil diperbarui.`)
      await Promise.all([
        invalidate(),
        queryClient.invalidateQueries({
          queryKey: ['counseling', 'activity', updated.id],
        }),
      ])
    },
    onError: (err: unknown) => {
      toast.error(
        extractCounselingError(err, 'Gagal memperbarui data kegiatan.'),
      )
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => activitiesService.remove(id),
    onSuccess: async () => {
      toast.success('Arsip kegiatan berhasil dihapus.')
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(
        extractCounselingError(err, 'Gagal menghapus arsip kegiatan.'),
      )
    },
  })

  return {
    page,
    pageSize,
    search,
    category,
    semesterId,
    status,
    sort,
    activities: computed(() => listQuery.data.value?.data ?? []),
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
