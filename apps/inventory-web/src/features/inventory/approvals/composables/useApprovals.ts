import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import {
  queryInt,
  queryPageSize,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { toast } from 'vue-sonner'
import {
  ASSETS_QUERY_KEY,
  ASSET_UNITS_QUERY_KEY,
} from '../../assets/composables/useAssets'
import {
  HISTORIES_QUERY_KEY,
  LOANS_QUERY_KEY,
} from '../../circulation/composables/useLoans'
import { approvalService } from '../services/approvalService'
import type { ApproveActionInput } from '../types'
import { queryKeys } from '@/shared/queryKeys'

export const APPROVALS_QUERY_KEY = [
  'inventory',
  'approvals',
  'pending',
] as const

export function useApprovals() {
  const queryClient = useQueryClient()

  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())

  watch(pageSize, () => {
    page.value = 1
  })

  const queryParams = computed(() => ({
    page: page.value,
    limit: pageSize.value,
  }))

  const listQuery = useQuery({
    queryKey: computed(() => [...APPROVALS_QUERY_KEY, queryParams.value]),
    queryFn: () => approvalService.listPending(queryParams.value),
  })

  const processMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: ApproveActionInput }) =>
      approvalService.processAction(id, data),
    onSuccess: async (result) => {
      if (result.action === 'REJECT') {
        toast.success('Pengajuan peminjaman telah ditolak.')
      } else if (result.action === 'APPROVE_FINAL') {
        toast.success('Pengajuan peminjaman telah disetujui secara final.')
      } else {
        toast.success('Tahap persetujuan disetujui dan diteruskan.')
      }
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: queryKeys.approvals }),
        queryClient.invalidateQueries({ queryKey: LOANS_QUERY_KEY }),
        queryClient.invalidateQueries({ queryKey: HISTORIES_QUERY_KEY }),
        queryClient.invalidateQueries({ queryKey: ASSETS_QUERY_KEY }),
        queryClient.invalidateQueries({ queryKey: ASSET_UNITS_QUERY_KEY }),
        queryClient.invalidateQueries({ queryKey: queryKeys.dashboard }),
      ])
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memproses persetujuan.'))
    },
  })

  const approvals = computed(() => listQuery.data.value?.data ?? [])
  const totalItems = computed(() => listQuery.data.value?.meta.total ?? 0)
  const loadError = computed(() =>
    listQuery.isError.value
      ? readServiceError(
          listQuery.error.value,
          'Gagal memuat daftar persetujuan peminjaman.',
        )
      : null,
  )

  return {
    page,
    pageSize,
    approvals,
    totalItems,
    isPending: listQuery.isPending,
    isFetching: listQuery.isFetching,
    loadError,
    refetch: listQuery.refetch,
    processMutation,
  }
}
