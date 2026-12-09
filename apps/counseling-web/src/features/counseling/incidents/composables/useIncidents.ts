import { computed, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import {
  queryEnum,
  queryInt,
  querySort,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { toast } from 'vue-sonner'
import { ethicsService } from '@/features/counseling/ethics/services/ethicsService'
import {
  useClassroomsQuery,
  useSchoolProfileQuery,
  useSemestersQuery,
} from '@/features/counseling/references/composables/useCounselingReferences'
import { extractCounselingError } from '@/shared/format'
import { incidentsService } from '../services/incidentsService'
import type {
  CreateIncidentInput,
  IncidentSortBy,
  ListIncidentsQuery,
  UpdateIncidentInput,
} from '../types'

const SORT_COLUMN_MAP: Record<string, IncidentSortBy> = {
  occurredOn: 'OCCURRED_ON',
  severity: 'SEVERITY',
  status: 'STATUS',
  createdAt: 'CREATED_AT',
}

export function useIncidents() {
  const queryClient = useQueryClient()
  const kind = useQueryState(
    'kind',
    queryEnum(['VIOLATION', 'TARDINESS'] as const, 'VIOLATION'),
  )
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryInt(10))
  const search = useQueryState('search', queryString(''))
  const classroomId = useQueryState('classroomId', queryString('ALL'))
  const semesterId = useQueryState('semesterId', queryString('ALL'))
  const studentId = useQueryState('studentId', queryString(''))
  const severity = useQueryState(
    'severity',
    queryEnum(['ALL', 'LIGHT', 'MODERATE', 'SEVERE'] as const, 'ALL'),
  )
  const status = useQueryState(
    'status',
    queryEnum(['ALL', 'OPEN', 'FOLLOW_UP', 'RESOLVED'] as const, 'ALL'),
  )
  const sort = useQueryState(
    'sort',
    querySort({ id: 'occurredOn', desc: true }),
  )

  watch(
    [
      kind,
      search,
      classroomId,
      semesterId,
      studentId,
      severity,
      status,
      pageSize,
    ],
    () => {
      page.value = 1
    },
  )

  const queryParams = computed<ListIncidentsQuery>(() => ({
    kind: kind.value,
    page: page.value,
    limit: pageSize.value,
    search: search.value.trim() || undefined,
    classroomId: classroomId.value === 'ALL' ? undefined : classroomId.value,
    semesterId: semesterId.value === 'ALL' ? undefined : semesterId.value,
    studentId: studentId.value.trim() || undefined,
    severity:
      kind.value === 'VIOLATION' && severity.value !== 'ALL'
        ? severity.value
        : undefined,
    status: status.value === 'ALL' ? undefined : status.value,
    sortBy: sort.value ? SORT_COLUMN_MAP[sort.value.id] : undefined,
    sortOrder: sort.value ? (sort.value.desc ? 'desc' : 'asc') : undefined,
  }))

  const listQuery = useQuery({
    queryKey: ['counseling', 'incidents', queryParams],
    queryFn: () => incidentsService.list(queryParams.value),
  })

  const { hasPermission } = useAuthSession()
  const canLoadEthicsRules = computed(
    () =>
      (hasPermission('counseling-incidents.create') ||
        hasPermission('counseling-incidents.update')) &&
      hasPermission('counseling-ethics.read'),
  )

  const classroomsQuery = useClassroomsQuery()
  const semestersQuery = useSemestersQuery()
  const schoolProfileQuery = useSchoolProfileQuery()
  const ethicsRulesQuery = useQuery({
    queryKey: ['counseling', 'ethics', 'active-options'],
    queryFn: () => ethicsService.list({ isActive: true, limit: 100 }),
    enabled: canLoadEthicsRules,
    staleTime: 5 * 60_000,
  })

  async function invalidate() {
    await queryClient.invalidateQueries({
      queryKey: ['counseling', 'incidents'],
    })
  }

  const createMutation = useMutation({
    mutationFn: (payload: CreateIncidentInput) =>
      incidentsService.create(payload),
    onSuccess: async (created) => {
      toast.success(
        created.kind === 'TARDINESS'
          ? `Catatan kesiangan ${created.studentNameSnapshot} tersimpan.`
          : `Pelanggaran ${created.studentNameSnapshot} berhasil dicatat.`,
      )
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(
        extractCounselingError(error, 'Gagal menyimpan catatan insiden.'),
      )
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateIncidentInput }) =>
      incidentsService.update(id, data),
    onSuccess: async () => {
      toast.success('Catatan insiden berhasil diperbarui.')
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(
        extractCounselingError(error, 'Gagal memperbarui catatan insiden.'),
      )
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => incidentsService.remove(id),
    onSuccess: async () => {
      toast.success('Catatan insiden berhasil dihapus.')
      await invalidate()
    },
    onError: (error: unknown) => {
      toast.error(
        extractCounselingError(error, 'Gagal menghapus catatan insiden.'),
      )
    },
  })

  return {
    kind,
    page,
    pageSize,
    search,
    classroomId,
    semesterId,
    studentId,
    severity,
    status,
    sort,
    incidents: computed(() => listQuery.data.value?.data ?? []),
    totalItems: computed(() => listQuery.data.value?.meta.total ?? 0),
    isPending: listQuery.isPending,
    isError: listQuery.isError,
    refetch: listQuery.refetch,
    classrooms: computed(() => classroomsQuery.data.value ?? []),
    semesters: computed(() => semestersQuery.data.value ?? []),
    schoolProfile: computed(() => schoolProfileQuery.data.value ?? null),
    ethicsRules: computed(() => ethicsRulesQuery.data.value?.data ?? []),
    createMutation,
    updateMutation,
    deleteMutation,
  }
}
