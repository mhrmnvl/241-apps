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
  useClassroomsQuery,
  useSchoolProfileQuery,
  useSemestersQuery,
} from '@/features/counseling/references/composables/useCounselingReferences'
import { extractCounselingError } from '@/shared/format'
import { gatePassesService } from '../services/gatePassesService'
import type {
  CreateGatePassInput,
  GatePassSortBy,
  ListGatePassesQuery,
  UpdateGatePassInput,
} from '../types'

const SORT_COLUMN_MAP: Record<string, GatePassSortBy> = {
  passDate: 'PASS_DATE',
  departureTime: 'DEPARTURE_TIME',
  status: 'STATUS',
  createdAt: 'CREATED_AT',
}

export function useGatePasses() {
  const queryClient = useQueryClient()
  const { hasPermission } = useAuthSession()
  const canReadDashboard = computed(() =>
    hasPermission('counseling-dashboard.read'),
  )

  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const search = useQueryState('search', queryString(''))
  const direction = useQueryState(
    'direction',
    queryEnum(['ALL', 'EXIT_RETURN', 'EXIT_EARLY'] as const, 'ALL'),
  )
  const status = useQueryState(
    'status',
    queryEnum(
      ['ALL', 'OUT', 'RETURNED', 'COMPLETED', 'CANCELLED'] as const,
      'ALL',
    ),
  )
  const classroomId = useQueryState('classroomId', queryString('ALL'))
  const semesterId = useQueryState('semesterId', queryString('ALL'))
  const passDate = useQueryState('passDate', queryString(''))
  const studentId = useQueryState('studentId', queryString(''))
  const sort = useQueryState('sort', querySort({ id: 'passDate', desc: true }))

  watch(
    [
      search,
      direction,
      status,
      classroomId,
      semesterId,
      passDate,
      studentId,
      pageSize,
    ],
    () => {
      page.value = 1
    },
  )

  const queryParams = computed<ListGatePassesQuery>(() => ({
    page: page.value,
    limit: pageSize.value,
    search: search.value.trim() || undefined,
    direction: direction.value === 'ALL' ? undefined : direction.value,
    status: status.value === 'ALL' ? undefined : status.value,
    classroomId: classroomId.value === 'ALL' ? undefined : classroomId.value,
    semesterId: semesterId.value === 'ALL' ? undefined : semesterId.value,
    passDate: passDate.value.trim() || undefined,
    studentId: studentId.value.trim() || undefined,
    sortBy: sort.value ? SORT_COLUMN_MAP[sort.value.id] : undefined,
    sortOrder: sort.value ? (sort.value.desc ? 'desc' : 'asc') : undefined,
  }))

  const listQuery = useQuery({
    queryKey: ['counseling', 'gate-passes', queryParams],
    queryFn: () => gatePassesService.list(queryParams.value),
  })

  const classroomsQuery = useClassroomsQuery({ enabled: canReadDashboard })
  const semestersQuery = useSemestersQuery({ enabled: canReadDashboard })
  const schoolProfileQuery = useSchoolProfileQuery({
    enabled: canReadDashboard,
  })

  async function invalidate() {
    await Promise.all([
      queryClient.invalidateQueries({
        queryKey: ['counseling', 'gate-passes'],
      }),
      queryClient.invalidateQueries({ queryKey: ['counseling', 'dashboard'] }),
    ])
  }

  const createMutation = useMutation({
    mutationFn: (payload: CreateGatePassInput) =>
      gatePassesService.create(payload),
    onSuccess: async (created) => {
      toast.success(
        `Izin keluar ${created.studentNameSnapshot} (${created.passNumber}) tersimpan.`,
      )
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(
        extractCounselingError(err, 'Gagal mencatat izin keluar-masuk.'),
      )
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateGatePassInput }) =>
      gatePassesService.update(id, data),
    onSuccess: async (updated) => {
      if (updated.status === 'RETURNED') {
        toast.success(
          `${updated.studentNameSnapshot} ditandai telah kembali ke madrasah.`,
        )
      } else if (updated.status === 'CANCELLED') {
        toast.success(`Izin ${updated.passNumber} dibatalkan.`)
      } else {
        toast.success(`Izin ${updated.passNumber} berhasil diperbarui.`)
      }
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(
        extractCounselingError(err, 'Gagal memperbarui catatan izin.'),
      )
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => gatePassesService.remove(id),
    onSuccess: async () => {
      toast.success('Catatan izin keluar-masuk berhasil dihapus.')
      await invalidate()
    },
    onError: (err: unknown) => {
      toast.error(extractCounselingError(err, 'Gagal menghapus catatan izin.'))
    },
  })

  return {
    page,
    pageSize,
    search,
    direction,
    status,
    classroomId,
    semesterId,
    passDate,
    studentId,
    sort,
    gatePasses: computed(() => listQuery.data.value?.data ?? []),
    totalItems: computed(() => listQuery.data.value?.meta.total ?? 0),
    isPending: listQuery.isPending,
    isError: listQuery.isError,
    refetch: listQuery.refetch,
    classrooms: computed(() => classroomsQuery.data.value ?? []),
    semesters: computed(() => semestersQuery.data.value ?? []),
    schoolProfile: computed(() => schoolProfileQuery.data.value ?? null),
    createMutation,
    updateMutation,
    deleteMutation,
  }
}
