import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import {
  queryEnum,
  queryInt,
  queryPageSize,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { toast } from 'vue-sonner'
import { finesService } from '../services/finesService'
import type { FineStatus, ListFinesQuery, WaiveFineInput } from '../types'
import { queryKeys } from '@/shared/queryKeys'

const FINE_STATUS_FILTER: readonly (FineStatus | 'ALL')[] = [
  'ALL',
  'UNPAID',
  'PAID',
  'WAIVED',
]

export function useFines() {
  const queryClient = useQueryClient()
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const status = useQueryState(
    'status',
    queryEnum(FINE_STATUS_FILTER, 'UNPAID'),
  )

  watch([status, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<ListFinesQuery>(() => ({
    page: page.value,
    limit: pageSize.value,
    status: status.value === 'ALL' ? undefined : status.value,
  }))

  const query = useQuery({
    queryKey: queryKeys.finesList(queryParams),
    queryFn: () => finesService.list(queryParams.value),
  })

  async function invalidateAll() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: queryKeys.fines }),
      queryClient.invalidateQueries({
        queryKey: queryKeys.classroomClearance,
      }),
      queryClient.invalidateQueries({ queryKey: queryKeys.myFines }),
      queryClient.invalidateQueries({ queryKey: queryKeys.dashboard }),
    ])
  }

  const payMutation = useMutation({
    mutationFn: (id: string) => finesService.pay(id),
    onSuccess: async () => {
      toast.success('Pembayaran denda berhasil dicatat.')
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal mencatat pembayaran denda.'))
    },
  })

  const waiveMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: WaiveFineInput }) =>
      finesService.waive(id, data),
    onSuccess: async () => {
      toast.success('Denda berhasil dibebaskan.')
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal membebaskan denda.'))
    },
  })

  return {
    page,
    pageSize,
    status,
    fines: computed(() => query.data.value?.data ?? []),
    totalItems: computed(() => query.data.value?.meta.total ?? 0),
    isPending: query.isPending,
    isError: query.isError,
    refetch: query.refetch,
    payMutation,
    waiveMutation,
  }
}
