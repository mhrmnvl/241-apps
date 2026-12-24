import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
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

  const listQuery = useQuery({
    queryKey: APPROVALS_QUERY_KEY,
    queryFn: () => approvalService.listPending(),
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

  const approvals = computed(() => listQuery.data.value ?? [])
  const loadError = computed(() =>
    listQuery.isError.value
      ? readServiceError(
          listQuery.error.value,
          'Gagal memuat daftar persetujuan peminjaman.',
        )
      : null,
  )

  return {
    approvals,
    isPending: listQuery.isPending,
    loadError,
    refetch: listQuery.refetch,
    processMutation,
  }
}
